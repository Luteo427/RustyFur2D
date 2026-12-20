# Записи 542001–543000

[По модулям](README.md) · [Предыдущий том](symbols-0542.md) · [Следующий том](symbols-0544.md)

<a id="sym-542001"></a>

## UOnlineHotfixManager::WantsHotfixProcessing

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 476 · prototype

```
UE_API bool UOnlineHotfixManager::WantsHotfixProcessing(const FCloudFileHeader & FileHeader)
```

[Разбор связанной реализации](symbols-0542.md#sym-541808)

Комментарий исходника

```
Override this method to look at the file information for any game specific hotfix processing
NOTE: Make sure to call Super to get default handling of files

@param FileHeader - the information about the file to determine if it needs custom processing

@return true if the file needs some kind of processing, false to have hotfixing ignore the file
```

<a id="sym-542002"></a>

## UOnlineHotfixManager::StartHotfixProcess

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 496 · prototype

```
UE_API void UOnlineHotfixManager::StartHotfixProcess()
```

[Разбор связанной реализации](symbols-0542.md#sym-541786)

Комментарий исходника

```
Starts the fetching of hotfix data from the OnlineTitleFileInterface that is registered for this game
```

<a id="sym-542003"></a>

## UOnlineHotfixManager::OnHotfixProcessSkipped

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 499 · prototype

```
UE_API void UOnlineHotfixManager::OnHotfixProcessSkipped()
```

[Разбор связанной реализации](symbols-0542.md#sym-541781)

Комментарий исходника

```
Called when the hotfix process is skipped entirely.
```

<a id="sym-542004"></a>

## UOnlineHotfixManager::CheckAvailability

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 511 · prototype

```
UE_API void UOnlineHotfixManager::CheckAvailability(FOnHotfixAvailableComplete & InCompletionDelegate)
```

[Разбор связанной реализации](symbols-0542.md#sym-541795)

Комментарий исходника

```
Check for available hotfix files (but do not apply them) 

@param InCompletionDelegate delegate to fire when the check is complete
```

<a id="sym-542005"></a>

## UOnlineHotfixManager::GetConfiguredHotfixManagerClass

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 513 · prototype

```
UE_API UClass * UOnlineHotfixManager::GetConfiguredHotfixManagerClass()
```

[Разбор связанной реализации](symbols-0542.md#sym-541776)

<a id="sym-542006"></a>

## UOnlineHotfixManager::Get

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 516 · prototype

```
UE_API UOnlineHotfixManager * UOnlineHotfixManager::Get(UWorld * World)
```

[Разбор связанной реализации](symbols-0542.md#sym-541777)

Комментарий исходника

```
Factory method that returns the configured hotfix manager
```

<a id="sym-542007"></a>

## UOnlineHotfixManager::ReloadObjectsAffectedByConfigFile

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 518 · prototype

```
UE_API void UOnlineHotfixManager::ReloadObjectsAffectedByConfigFile(const FString & IniDataFileName,const FString & IniData,const FString & ConfigFilename,TArray<FString> & ReloadedClassesPathNames,bool bUseLoadConfig)
```

[Разбор связанной реализации](symbols-0542.md#sym-541847)

<a id="sym-542008"></a>

## UOnlineHotfixManager::IsHotfixOnLoadEnabled

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 521 · function

```
bool UOnlineHotfixManager::IsHotfixOnLoadEnabled() const
```

AST · строки 521–521

```
521 Возвращает bHotfixOnLoadEnabled
```

<a id="sym-542009"></a>

## UOnlineHotfixManager::ConfigureHotfixOnLoad

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 531 · prototype

```
void UOnlineHotfixManager::ConfigureHotfixOnLoad()
```

[Разбор связанной реализации](symbols-0542.md#sym-541780)

Комментарий исходника

```
Evaluates the hotfix-on-load CVar and configures if enabled. Latched to run once.
```

<a id="sym-542010"></a>

## UOnlineHotfixManager::TeardownHotfixOnLoad

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 534 · prototype

```
void UOnlineHotfixManager::TeardownHotfixOnLoad()
```

[Разбор связанной реализации](symbols-0542.md#sym-541782)

Комментарий исходника

```
Tears down hotfix-on-load (unregisters asset classes, unbinds delegate). Idempotent.
```

<a id="sym-542011"></a>

## UOnlineHotfixManager::ValidateHotfixableAssetClasses

Plugins/Online/OnlineFramework/Source/Hotfix/Public/OnlineHotfixManager.h, строка 547 · prototype

```
void UOnlineHotfixManager::ValidateHotfixableAssetClasses(TConstArrayView<FName> AssetPaths)
```

[Разбор связанной реализации](symbols-0542.md#sym-541834)

Комментарий исходника

```
Validates that hotfix asset paths resolve to registered hotfixable classes in the asset registry.
```

<a id="sym-542012"></a>

## LexToString

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 68 · prototype

```
FString LexToString(EUpdateCompletionStatus Status)
```

[Разбор связанной реализации](symbols-0542.md#sym-541902)

<a id="sym-542013"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 103 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnUpdateHotfixProcessedFile,const FString &,const FString &)
```

Явное объявление · строки 103–103

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateHotfixProcessedFile,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-542014"></a>

## IUpdateManagerStatsCollector::~IUpdateManagerStatsCollector

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 141 · prototype

```
IUpdateManagerStatsCollector::~IUpdateManagerStatsCollector()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-542015"></a>

## IUpdateManagerStatsCollector::OnCheckStarted

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 153 · prototype

```
void IUpdateManagerStatsCollector::OnCheckStarted(FCheckStartedParams && Params)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542016"></a>

## IUpdateManagerStatsCollector::OnCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 154 · prototype

```
void IUpdateManagerStatsCollector::OnCheckComplete(EUpdateCompletionStatus Result)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542017"></a>

## IUpdateManagerStatsCollector::OnCheckStep_PatchCheckStarted

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 157 · prototype

```
void IUpdateManagerStatsCollector::OnCheckStep_PatchCheckStarted()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542018"></a>

## IUpdateManagerStatsCollector::OnCheckStep_PatchCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 158 · prototype

```
void IUpdateManagerStatsCollector::OnCheckStep_PatchCheckComplete(EInstallBundleManagerPatchCheckResult PatchResult)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542019"></a>

## IUpdateManagerStatsCollector::OnCheckStep_HotfixCheckStarted

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 159 · prototype

```
void IUpdateManagerStatsCollector::OnCheckStep_HotfixCheckStarted()
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542020"></a>

## IUpdateManagerStatsCollector::OnCheckStep_HotfixCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 160 · prototype

```
void IUpdateManagerStatsCollector::OnCheckStep_HotfixCheckComplete(EHotfixResult Result)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542021"></a>

## IUpdateManagerStatsCollector::OnCheckStep_InitialPreloadStarted

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 161 · prototype

```
void IUpdateManagerStatsCollector::OnCheckStep_InitialPreloadStarted()
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542022"></a>

## IUpdateManagerStatsCollector::OnCheckStep_InitialPreloadComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 162 · prototype

```
void IUpdateManagerStatsCollector::OnCheckStep_InitialPreloadComplete()
```

Явное объявление · строки 162–162

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542023"></a>

## UUpdateManager::UUpdateManager

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 192 · prototype

```
UE_API UUpdateManager::UUpdateManager()
```

[Разбор связанной реализации](symbols-0542.md#sym-541853)

<a id="sym-542024"></a>

## UUpdateManager::~UUpdateManager

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 193 · prototype

```
UE_API UUpdateManager::~UUpdateManager()
```

[Разбор связанной реализации](symbols-0542.md#sym-541854)

<a id="sym-542025"></a>

## UUpdateManager::Reset

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 198 · prototype

```
UE_API void UUpdateManager::Reset()
```

[Разбор связанной реализации](symbols-0542.md#sym-541857)

Комментарий исходника

```
Reset so you can call StartCheck again
```

<a id="sym-542026"></a>

## UUpdateManager::StartCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 206 · prototype

```
UUpdateManager::StartCheck(bool bInCheckHotfixOnly=false)
```

Комментарий исходника

```
Start an patch and hotfix check

@param bInCheckHotfixOnly check for the availability of a hotfix only (does not apply)
```

<a id="sym-542027"></a>

## UUpdateManager::StartUpdateCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 213 · prototype

```
UE_API void UUpdateManager::StartUpdateCheck(const FString & ContextName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541859)

Комментарий исходника

```
Start an update check using properties defined by context.

@param ContextName The context definitions to use when updating.
```

<a id="sym-542028"></a>

## UUpdateManager::GetLoadProgress

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 218 · prototype

```
UE_API float UUpdateManager::GetLoadProgress() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541888)

Комментарий исходника

```
@return the load progress (0..1)
```

<a id="sym-542029"></a>

## UUpdateManager::IsHotfixingEnabled

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 223 · prototype

```
UE_API bool UUpdateManager::IsHotfixingEnabled() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541889)

Комментарий исходника

```
@return true if hotfixing is enabled
```

<a id="sym-542030"></a>

## UUpdateManager::IsBlockingForInitialLoadEnabled

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 228 · prototype

```
UE_API bool UUpdateManager::IsBlockingForInitialLoadEnabled() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541890)

Комментарий исходника

```
@return true if blocking for initial load is enabled
```

<a id="sym-542031"></a>

## UUpdateManager::SetPending

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 233 · prototype

```
UE_API void UUpdateManager::SetPending()
```

[Разбор связанной реализации](symbols-0542.md#sym-541855)

Комментарий исходника

```
Put the update manager in a pending state so it can alert the game that a check is imminent
```

<a id="sym-542032"></a>

## UUpdateManager::HasCompletedInitialUpdate

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 238 · function

```
bool UUpdateManager::HasCompletedInitialUpdate() const
```

AST · строки 238–238

```
238 Возвращает bInitialUpdateFinished
```

<a id="sym-542033"></a>

## UUpdateManager::IsUpdating

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 243 · function

```
bool UUpdateManager::IsUpdating() const
```

AST · строки 243–243

```
243 Возвращает !bCheckHotfixAvailabilityOnly && (CurrentUpdateState != EUpdateState::UpdateIdle) && (CurrentUpdateState != EUpdateState::UpdateComplete)
```

<a id="sym-542034"></a>

## UUpdateManager::IsActivelyUpdating

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 248 · function

```
bool UUpdateManager::IsActivelyUpdating() const
```

AST · строки 248–248

```
248 Возвращает IsUpdating() && (CurrentUpdateState != EUpdateState::UpdatePending)
```

<a id="sym-542035"></a>

## UUpdateManager::RegisterStatsCollector

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 253 · prototype

```
UE_API void UUpdateManager::RegisterStatsCollector(const TSharedPtr<IUpdateManagerStatsCollector> & InStatsCollector)
```

[Разбор связанной реализации](symbols-0542.md#sym-541856)

Комментарий исходника

```
Register a collector for acquiring stats related to the update check process.
```

<a id="sym-542036"></a>

## UUpdateManager::GetUpdateState

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 258 · function

```
EUpdateState UUpdateManager::GetUpdateState() const
```

AST · строки 258–258

```
258 Возвращает CurrentUpdateState
```

<a id="sym-542037"></a>

## UUpdateManager::GetCompletionResult

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 263 · function

```
EUpdateCompletionStatus UUpdateManager::GetCompletionResult() const
```

Возвращает результат индексирования LastCompletionResult значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа LastCompletionResult.

AST · строки 263–263

```
263 Возвращает LastCompletionResult[0]
```

<a id="sym-542038"></a>

## UUpdateManager::OnUpdateStatusChanged

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 268 · function

```
FOnUpdateStatusChanged & UUpdateManager::OnUpdateStatusChanged()
```

Границы Ctags · строки 268–268

```
268 Возвращает UpdateStatusChangedDelegates
```

<a id="sym-542039"></a>

## UUpdateManager::OnUpdateCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 273 · function

```
FOnUpdateCheckComplete & UUpdateManager::OnUpdateCheckComplete()
```

Границы Ctags · строки 273–273

```
273 Возвращает UpdateCheckCompleteDelegates
```

<a id="sym-542040"></a>

## UUpdateManager::OnUpdateHotfixProgress

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 278 · function

```
FOnUpdateHotfixProgress & UUpdateManager::OnUpdateHotfixProgress()
```

Границы Ctags · строки 278–278

```
278 Возвращает UpdateHotfixProgressDelegate
```

<a id="sym-542041"></a>

## UUpdateManager::OnUpdateHotfixProcessedFile

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 283 · function

```
FOnUpdateHotfixProcessedFile & UUpdateManager::OnUpdateHotfixProcessedFile()
```

Границы Ctags · строки 283–283

```
283 Возвращает UpdateHotfixProcessedFile
```

<a id="sym-542042"></a>

## UUpdateManager::ChecksEnabled

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 298 · prototype

```
UE_API bool UUpdateManager::ChecksEnabled() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541869)

Комментарий исходника

```
@return true if update checks are enabled
```

<a id="sym-542043"></a>

## UUpdateManager::EnvironmentWantsPatchCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 301 · prototype

```
UUpdateManager::EnvironmentWantsPatchCheck() const
```

Комментарий исходника

```
@return true if the backend environment requires update checks
```

<a id="sym-542044"></a>

## UUpdateManager::StartCheckInternal

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 309 · prototype

```
UUpdateManager::StartCheckInternal(bool bInCheckHotfixOnly)
```

Комментарий исходника

```
Internal call for StartCheck

@return whether or not the check started, returned a cached value, or did nothing (already in progress)
```

<a id="sym-542045"></a>

## UUpdateManager::StartUpdateCheckInternal

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 316 · prototype

```
UE_API EUpdateStartResult UUpdateManager::StartUpdateCheckInternal(const FUpdateContextDefinition & ContextDefinition)
```

[Разбор связанной реализации](symbols-0542.md#sym-541861)

Комментарий исходника

```
Internal call for StartUpdateCheck

@return whether or not the check started, returned a cached value, or did nothing (already in progress)
```

<a id="sym-542046"></a>

## UUpdateManager::Tick

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 319 · prototype

```
UE_API bool UUpdateManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0542.md#sym-541885)

Комментарий исходника

```
Tick function during initial preload
```

<a id="sym-542047"></a>

## UUpdateManager::PostInitProperties

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 321 · prototype

```
UE_API void UUpdateManager::PostInitProperties()
```

[Разбор связанной реализации](symbols-0542.md#sym-541886)

<a id="sym-542048"></a>

## UUpdateManager::PostReloadConfig

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 322 · prototype

```
UE_API void UUpdateManager::PostReloadConfig(FProperty * PropertyThatWasLoaded)
```

[Разбор связанной реализации](symbols-0542.md#sym-541887)

<a id="sym-542049"></a>

## UUpdateManager::StartPatchCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 353 · prototype

```
UE_API void UUpdateManager::StartPatchCheck()
```

[Разбор связанной реализации](symbols-0542.md#sym-541868)

Комментарий исходника

```
Patch check
```

<a id="sym-542050"></a>

## UUpdateManager::InstallBundlePatchCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 354 · prototype

```
UE_API void UUpdateManager::InstallBundlePatchCheckComplete(EInstallBundleManagerPatchCheckResult PatchResult)
```

[Разбор связанной реализации](symbols-0542.md#sym-541873)

<a id="sym-542051"></a>

## UUpdateManager::PatchCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 355 · prototype

```
UE_API void UUpdateManager::PatchCheckComplete(EPatchCheckResult PatchResult)
```

[Разбор связанной реализации](symbols-0542.md#sym-541872)

<a id="sym-542052"></a>

## UUpdateManager::StartHotfixCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 360 · prototype

```
UE_API void UUpdateManager::StartHotfixCheck()
```

[Разбор связанной реализации](symbols-0542.md#sym-541874)

Комментарий исходника

```
Hotfix check
```

<a id="sym-542053"></a>

## UUpdateManager::OnHotfixProgress

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 361 · prototype

```
UE_API void UUpdateManager::OnHotfixProgress(uint32 NumDownloaded,uint32 TotalFiles,uint64 NumBytes,uint64 TotalBytes)
```

[Разбор связанной реализации](symbols-0542.md#sym-541875)

<a id="sym-542054"></a>

## UUpdateManager::OnHotfixProcessedFile

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 362 · prototype

```
UE_API void UUpdateManager::OnHotfixProcessedFile(const FString & FriendlyName,const FString & CachedName)
```

[Разбор связанной реализации](symbols-0542.md#sym-541876)

<a id="sym-542055"></a>

## UUpdateManager::OnHotfixCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 363 · prototype

```
UE_API void UUpdateManager::OnHotfixCheckComplete(EHotfixResult Result)
```

[Разбор связанной реализации](symbols-0542.md#sym-541877)

<a id="sym-542056"></a>

## UUpdateManager::StartHotfixAvailabilityCheck

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 366 · prototype

```
UE_API void UUpdateManager::StartHotfixAvailabilityCheck()
```

[Разбор связанной реализации](symbols-0542.md#sym-541879)

Комментарий исходника

```
Check for the availability of changed hotfix files only
```

<a id="sym-542057"></a>

## UUpdateManager::HotfixAvailabilityCheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 368 · prototype

```
UE_API void UUpdateManager::HotfixAvailabilityCheckComplete(EHotfixResult Result)
```

[Разбор связанной реализации](symbols-0542.md#sym-541880)

Комментарий исходника

```
Availability check complete
```

<a id="sym-542058"></a>

## UUpdateManager::StartInitialPreload

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 373 · prototype

```
UE_API void UUpdateManager::StartInitialPreload()
```

[Разбор связанной реализации](symbols-0542.md#sym-541882)

Комментарий исходника

```
Preload game assets after patch/hotfix check is complete but before game is alerted
```

<a id="sym-542059"></a>

## UUpdateManager::InitialPreloadComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 378 · prototype

```
UE_API void UUpdateManager::InitialPreloadComplete()
```

[Разбор связанной реализации](symbols-0542.md#sym-541883)

Комментарий исходника

```
Initial preload of assets is complete
```

<a id="sym-542060"></a>

## UUpdateManager::CheckComplete

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 386 · prototype

```
UE_API void UUpdateManager::CheckComplete(EUpdateCompletionStatus Result,bool bUpdateTimestamp=true)
```

[Разбор связанной реализации](symbols-0542.md#sym-541865)

Комментарий исходника

```
Announce that the update check has completed

@param Result result of the entire update check (patch/hotfix/etc)
@param bUpdateTimestamp whether or not to update the cache timer
```

<a id="sym-542061"></a>

## UUpdateManager::SetUpdateState

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 389 · prototype

```
UE_API void UUpdateManager::SetUpdateState(EUpdateState NewState)
```

[Разбор связанной реализации](symbols-0542.md#sym-541884)

Комментарий исходника

```
Change the state of the update manager
```

<a id="sym-542062"></a>

## UUpdateManager::RegisterDelegates

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 399 · prototype

```
UE_API void UUpdateManager::RegisterDelegates()
```

[Разбор связанной реализации](symbols-0542.md#sym-541891)

Комментарий исходника

```
Register deactivate/reactivate delegates
```

<a id="sym-542063"></a>

## UUpdateManager::UnregisterDelegates

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 401 · prototype

```
UE_API void UUpdateManager::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-0542.md#sym-541892)

Комментарий исходника

```
Unregister deactivate/reactivate delegates
```

<a id="sym-542064"></a>

## UUpdateManager::OnApplicationWillDeactivate

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 404 · prototype

```
UE_API void UUpdateManager::OnApplicationWillDeactivate()
```

[Разбор связанной реализации](symbols-0542.md#sym-541893)

Комментарий исходника

```
Called when application is about to be deactivated
```

<a id="sym-542065"></a>

## UUpdateManager::OnApplicationHasReactivated

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 406 · prototype

```
UE_API void UUpdateManager::OnApplicationHasReactivated()
```

[Разбор связанной реализации](symbols-0542.md#sym-541894)

Комментарий исходника

```
Called when application has been reactivated
```

<a id="sym-542066"></a>

## UUpdateManager::DelayResponse

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 465 · prototype

```
UE_API FTSTicker::FDelegateHandle UUpdateManager::DelayResponse(DelayCb && Delegate,float Delay)
```

[Разбор связанной реализации](symbols-0542.md#sym-541895)

<a id="sym-542067"></a>

## UUpdateManager::PopulateContextDefinitions

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 470 · prototype

```
UE_API void UUpdateManager::PopulateContextDefinitions()
```

[Разбор связанной реализации](symbols-0542.md#sym-541897)

<a id="sym-542068"></a>

## UUpdateManager::GetContextDefinition

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 471 · prototype

```
UE_API const FUpdateContextDefinition & UUpdateManager::GetContextDefinition(const FString & ContextName) const
```

[Разбор связанной реализации](symbols-0542.md#sym-541899)

<a id="sym-542069"></a>

## UUpdateManager::GetHotfixManager

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 489 · function

```
THotfixManager * UUpdateManager::GetHotfixManager() const
```

AST · строки 489–492

```
491 Возвращает Cast<THotfixManager>(THotfixManager::Get(GetWorld()))
```

<a id="sym-542070"></a>

## UUpdateManager::GetWorld

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 495 · prototype

```
UE_API UWorld * UUpdateManager::GetWorld() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541900)

Комментарий исходника

```
@return a pointer to the world
```

<a id="sym-542071"></a>

## UUpdateManager::GetGameInstance

Plugins/Online/OnlineFramework/Source/Hotfix/Public/UpdateManager.h, строка 498 · prototype

```
UE_API UGameInstance * UUpdateManager::GetGameInstance() const
```

[Разбор связанной реализации](symbols-0542.md#sym-541901)

Комментарий исходника

```
@return a pointer to the game instance
```

<a id="sym-542072"></a>

## ALobbyBeaconClient::ALobbyBeaconClient

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 17 · function

```
ALobbyBeaconClient::ALobbyBeaconClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–25

```
17 Инициализирует — : Super(ObjectInitializer), LobbyState(nullptr), PlayerState(nullptr), bLoggedIn(false), LobbyJoinServerState(ELobbyBeaconJoinState::None)
24 Записывает в bOnlyRelevantToOwner значение true
```

<a id="sym-542073"></a>

## ALobbyBeaconClient::GetLifetimeReplicatedProps

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 27 · function

```
void ALobbyBeaconClient::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 27–33

```
29 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
31 Вызывает DOREPLIFETIME(ALobbyBeaconClient, LobbyState)
32 Вызывает DOREPLIFETIME(ALobbyBeaconClient, PlayerState)
```

<a id="sym-542074"></a>

## ALobbyBeaconClient::EndPlay

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 35 · function

```
void ALobbyBeaconClient::EndPlay(EEndPlayReason::Type Reason)
```

AST · строки 35–51

```
37 Вызывает Super::EndPlay(Reason)
39 Если (PlayerState)
41   Если (PlayerState->ClientActor == this)
43     Записывает в PlayerState->ClientActor значение nullptr
46   Если (PlayerState->GetOwner() == this)
48     Вызывает PlayerState->SetOwner(nullptr)
```

<a id="sym-542075"></a>

## ALobbyBeaconClient::OnConnected

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 53 · function

```
void ALobbyBeaconClient::OnConnected()
```

AST · строки 53–59

```
55 Вызывает UE_LOGF(LogLobbyBeacon, Verbose, "Lobby beacon connection established.")
57 Вызывает OnLobbyConnectionEstablished().ExecuteIfBound()
58 Вызывает LoginLocalPlayers()
```

<a id="sym-542076"></a>

## ALobbyBeaconClient::ConnectToLobby

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 61 · function

```
void ALobbyBeaconClient::ConnectToLobby(const FOnlineSessionSearchResult & DesiredHost)
```

AST · строки 61–92

```
64 Объявляет — bool bSuccess = false;
65 Объявляет — IOnlineSubsystem* OnlineSub = Online::GetSubsystem(GetWorld());
66 Если (OnlineSub)
68   Объявляет — IOnlineSessionPtr SessionInt = OnlineSub->GetSessionInterface();
69   Если (SessionInt.IsValid())
71     Объявляет — FString ConnectInfo;
72     Если (SessionInt->GetResolvedConnectString(DesiredHost, NAME_BeaconPort, ConnectInfo))
74       Объявляет — FURL ConnectURL(NULL, *ConnectInfo, TRAVEL_Absolute);
75       Если (InitClient(ConnectURL) && DesiredHost.Session.SessionInfo.IsValid())
77         Записывает в DestSessionId значение DesiredHost.Session.SessionInfo->GetSessionId().ToString()
78         Записывает в bSuccess значение true
80       Иначе
82         Вызывает UE_LOGF(LogLobbyBeacon, Warning, "ConnectToLobby: Failure to init client beacon with %ls.", *ConnectURL.ToString())
88 Если (!bSuccess)
90   Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::InitFailure, TEXTVIEW("beacon_lobbyclient_init_failure"))
```

<a id="sym-542077"></a>

## ALobbyBeaconClient::ClientJoinGame_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 94 · function

```
void ALobbyBeaconClient::ClientJoinGame_Implementation()
```

AST · строки 94–101

```
96 Вызывает UE_LOGF(LogLobbyBeacon, Log, "ClientJoinGame signal %d", bLoggedIn)
97 Если (bLoggedIn)
99   Вызывает OnJoiningGame().ExecuteIfBound()
```

<a id="sym-542078"></a>

## ALobbyBeaconClient::ClientSetInviteFlags_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 103 · function

```
void ALobbyBeaconClient::ClientSetInviteFlags_Implementation(const FJoinabilitySettings & Settings)
```

AST · строки 103–113

```
105 Объявляет — UGameInstance* GameInstance = GetGameInstance();
106 Вызывает check(GameInstance)
108 Объявляет — UOnlineSessionClient* OnlineSessionClient = Cast<UOnlineSessionClient>(GameInstance->GetOnlineSession());
109 Если (OnlineSessionClient)
111   Вызывает OnlineSessionClient->SetInviteFlags(GetWorld(), Settings)
```

<a id="sym-542079"></a>

## ALobbyBeaconClient::SetPartyOwnerId

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 115 · function

```
void ALobbyBeaconClient::SetPartyOwnerId(const FUniqueNetIdRepl & InUniqueId,const FUniqueNetIdRepl & InPartyOwnerId)
```

AST · строки 115–129

```
117 Если (bLoggedIn)
119   Вызывает ServerSetPartyOwner(InUniqueId, InPartyOwnerId)
120   Если (PlayerState)
122     Записывает в PlayerState->PartyOwnerUniqueId значение InPartyOwnerId
125 Иначе
127   Вызывает UE_LOGF(LogLobbyBeacon, Warning, "Not logged in when calling SetPartyOwnerId")
```

<a id="sym-542080"></a>

## ALobbyBeaconClient::DisconnectFromLobby

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 131 · function

```
void ALobbyBeaconClient::DisconnectFromLobby()
```

AST · строки 131–143

```
133 Если (bLoggedIn)
135   Вызывает UE_LOGF(LogLobbyBeacon, Log, "DisconnectFromLobby %ls Id: %ls", *GetName(), PlayerState ? *PlayerState->UniqueId->ToString() : TEXT("Unknown"))
136   Вызывает ServerDisconnectFromLobby()
137   Записывает в bLoggedIn значение false
139 Иначе
141   Вызывает UE_LOGF(LogLobbyBeacon, Verbose, "Not logged in when calling DisconnectFromLobby")
```

<a id="sym-542081"></a>

## ALobbyBeaconClient::JoiningServer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 145 · function

```
void ALobbyBeaconClient::JoiningServer()
```

AST · строки 145–164

```
147 Если (bLoggedIn)
149   Если (LobbyJoinServerState == ELobbyBeaconJoinState::None)
151     Вызывает UE_LOGF(LogLobbyBeacon, Log, "JoiningServer %ls Id: %ls", *GetName(), PlayerState ? *PlayerState->UniqueId->ToString() : TEXT("Unknown"))
152     Записывает в LobbyJoinServerState значение ELobbyBeaconJoinState::SentJoinRequest
153     Вызывает ServerNotifyJoiningServer()
155   Иначе
157     Вызывает UE_LOGF(LogLobbyBeacon, Warning, "Already joining server, skipping %d", static_cast<int32>(LobbyJoinServerState))
160 Иначе
162   Вызывает UE_LOGF(LogLobbyBeacon, Warning, "Not logged in when calling JoiningServer")
```

<a id="sym-542082"></a>

## ALobbyBeaconClient::KickPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 166 · function

```
void ALobbyBeaconClient::KickPlayer(const FUniqueNetIdRepl & PlayerToKick,const FText & Reason)
```

AST · строки 166–176

```
168 Если (bLoggedIn)
170   Вызывает ServerKickPlayer(PlayerToKick, Reason)
172 Иначе
174   Вызывает UE_LOGF(LogLobbyBeacon, Warning, "Not logged in when calling KickPlayer")
```

<a id="sym-542083"></a>

## ALobbyBeaconClient::LoginLocalPlayers

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 178 · function

```
void ALobbyBeaconClient::LoginLocalPlayers()
```

AST · строки 178–217

```
180 Объявляет — FURL URL(nullptr, TEXT(""), TRAVEL_Absolute);
181 Объявляет — FUniqueNetIdRepl UniqueIdRepl;
183 Объявляет — UWorld* World = GetWorld();
184 Цикл — for (FConstPlayerControllerIterator Iterator = World->GetPlayerControllerIterator(); Iterator; ++Iterator)
186   Объявляет — APlayerController* PC = Iterator->Get();
187   Если (PC && PC->PlayerState && PC->PlayerState->GetUniqueId().IsValid())
189     Объявляет — ULocalPlayer* LP = Cast<ULocalPlayer>(PC->Player);
190     Если (LP)
193       Объявляет — FString OverrideName = LP->GetNickname();
194       Если (OverrideName.Len() > 0)
196         Вызывает URL.AddOption(*FString::Printf(TEXT("Name=%s"), *OverrideName))
200       Объявляет — FString GameUrlOptions = LP->GetGameLoginOptions();
201       Если (GameUrlOptions.Len() > 0)
203         Вызывает URL.AddOption(*FString::Printf(TEXT("%s"), *GameUrlOptions))
207       Записывает в UniqueIdRepl значение LP->GetPreferredUniqueNetId()
209       Объявляет — FString UrlString = URL.ToString();
210       Если (UniqueIdRepl.IsValid())
212         Вызывает ServerLoginPlayer(DestSessionId, UniqueIdRepl, UrlString)
```

<a id="sym-542084"></a>

## ALobbyBeaconClient::SetLobbyState

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 219 · function

```
void ALobbyBeaconClient::SetLobbyState(ALobbyBeaconState * InLobbyState)
```

AST · строки 219–226

```
221 Объявляет — AOnlineBeaconHostObject* BeaconHost = GetBeaconOwner();
222 Если (BeaconHost)
224   Записывает в LobbyState значение InLobbyState
```

<a id="sym-542085"></a>

## ALobbyBeaconClient::ServerLoginPlayer_Validate

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 228 · function

```
bool ALobbyBeaconClient::ServerLoginPlayer_Validate(const FString & InSessionId,const FUniqueNetIdRepl & InUniqueId,const FString & UrlString)
```

AST · строки 228–231

```
230 Возвращает !InSessionId.IsEmpty() && InUniqueId.IsValid() && !UrlString.IsEmpty()
```

<a id="sym-542086"></a>

## ALobbyBeaconClient::ServerLoginPlayer_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 233 · function

```
void ALobbyBeaconClient::ServerLoginPlayer_Implementation(const FString & InSessionId,const FUniqueNetIdRepl & InUniqueId,const FString & UrlString)
```

AST · строки 233–241

```
235 Вызывает UE_LOGF(LogLobbyBeacon, Log, "ServerLoginPlayer %ls %ls.", *InUniqueId.ToString(), *UrlString)
236 Объявляет — ALobbyBeaconHost* BeaconHost = Cast<ALobbyBeaconHost>(GetBeaconOwner());
237 Если (BeaconHost)
239   Вызывает BeaconHost->ProcessLogin(this, InSessionId, InUniqueId, UrlString)
```

<a id="sym-542087"></a>

## ALobbyBeaconClient::ClientLoginComplete_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 243 · function

```
void ALobbyBeaconClient::ClientLoginComplete_Implementation(const FUniqueNetIdRepl & InUniqueId,bool bWasSuccessful)
```

AST · строки 243–249

```
245 Вызывает UE_LOGF(LogLobbyBeacon, Log, "ClientLoginComplete %ls %ls.", *InUniqueId.ToString(), bWasSuccessful ? TEXT("Success") : TEXT("Failure"))
247 Записывает в bLoggedIn значение bWasSuccessful
248 Вызывает OnLoginComplete().ExecuteIfBound(bLoggedIn)
```

<a id="sym-542088"></a>

## ALobbyBeaconClient::ClientWasKicked_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 251 · function

```
void ALobbyBeaconClient::ClientWasKicked_Implementation(const FText & KickReason)
```

AST · строки 251–253

```
252 Пустое тело функции.
```

<a id="sym-542089"></a>

## ALobbyBeaconClient::ServerDisconnectFromLobby_Validate

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 255 · function

```
bool ALobbyBeaconClient::ServerDisconnectFromLobby_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 255–258

```
257 Возвращает true
```

<a id="sym-542090"></a>

## ALobbyBeaconClient::ServerDisconnectFromLobby_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 260 · function

```
void ALobbyBeaconClient::ServerDisconnectFromLobby_Implementation()
```

AST · строки 260–269

```
262 Вызывает UE_LOGF(LogLobbyBeacon, Log, "ServerDisconnectFromLobby %ls Id: %ls", *GetName(), PlayerState ? *PlayerState->UniqueId->ToString() : TEXT("Unknown"))
264 Объявляет — ALobbyBeaconHost* BeaconHost = Cast<ALobbyBeaconHost>(GetBeaconOwner());
265 Если (BeaconHost)
267   Вызывает BeaconHost->ProcessDisconnect(this)
```

<a id="sym-542091"></a>

## ALobbyBeaconClient::ServerNotifyJoiningServer_Validate

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 271 · function

```
bool ALobbyBeaconClient::ServerNotifyJoiningServer_Validate()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 271–274

```
273 Возвращает true
```

<a id="sym-542092"></a>

## ALobbyBeaconClient::ServerNotifyJoiningServer_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 276 · function

```
void ALobbyBeaconClient::ServerNotifyJoiningServer_Implementation()
```

AST · строки 276–284

```
278 Вызывает UE_LOGF(LogLobbyBeacon, Log, "ServerNotifyJoiningGame %ls Id: %ls", *GetName(), PlayerState ? *PlayerState->UniqueId->ToString() : TEXT("Unknown"))
279 Объявляет — ALobbyBeaconHost* BeaconHost = Cast<ALobbyBeaconHost>(GetBeaconOwner());
280 Если (BeaconHost)
282   Вызывает BeaconHost->ProcessJoinServer(this)
```

<a id="sym-542093"></a>

## ALobbyBeaconClient::AckJoiningServer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 286 · function

```
void ALobbyBeaconClient::AckJoiningServer()
```

AST · строки 286–294

```
288 Если (GetNetMode() < NM_Client)
290   Вызывает UE_LOGF(LogLobbyBeacon, Log, "AckJoiningServer %ls Id: %ls", *GetName(), PlayerState ? *PlayerState->UniqueId->ToString() : TEXT("Unknown"))
291   Записывает в LobbyJoinServerState значение ELobbyBeaconJoinState::JoinRequestAcknowledged
292   Вызывает ClientAckJoiningServer()
```

<a id="sym-542094"></a>

## ALobbyBeaconClient::ClientAckJoiningServer_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 296 · function

```
void ALobbyBeaconClient::ClientAckJoiningServer_Implementation()
```

AST · строки 296–301

```
298 Вызывает UE_LOGF(LogLobbyBeacon, Log, "ClientAckJoiningServer %ls Id: %ls LoggedIn: %d", *GetName(), PlayerState ? *PlayerState->UniqueId->ToString() : TEXT("Unknown"), bLoggedIn)
299 Записывает в LobbyJoinServerState значение ELobbyBeaconJoinState::JoinRequestAcknowledged
300 Вызывает OnJoiningGameAck().ExecuteIfBound()
```

<a id="sym-542095"></a>

## ALobbyBeaconClient::ServerKickPlayer_Validate

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 303 · function

```
bool ALobbyBeaconClient::ServerKickPlayer_Validate(const FUniqueNetIdRepl & PlayerToKick,const FText & Reason)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 303–306

```
305 Возвращает true
```

<a id="sym-542096"></a>

## ALobbyBeaconClient::ServerKickPlayer_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 308 · function

```
void ALobbyBeaconClient::ServerKickPlayer_Implementation(const FUniqueNetIdRepl & PlayerToKick,const FText & Reason)
```

AST · строки 308–318

```
310 Вызывает UE_LOGF(LogLobbyBeacon, Log, "ServerKickPlayer %ls -> %ls", (PlayerState != nullptr ? *PlayerState->UniqueId.ToString() : TEXT("")), *PlayerToKick.ToString())
313 Объявляет — ALobbyBeaconHost* BeaconHost = Cast<ALobbyBeaconHost>(GetBeaconOwner());
314 Если (BeaconHost)
316   Вызывает BeaconHost->ProcessKickPlayer(this, PlayerToKick, Reason)
```

<a id="sym-542097"></a>

## ALobbyBeaconClient::ServerSetPartyOwner_Validate

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 320 · function

```
bool ALobbyBeaconClient::ServerSetPartyOwner_Validate(const FUniqueNetIdRepl & InUniqueId,const FUniqueNetIdRepl & InPartyOwnerId)
```

AST · строки 320–323

```
322 Возвращает InUniqueId.IsValid() && InPartyOwnerId.IsValid()
```

<a id="sym-542098"></a>

## ALobbyBeaconClient::ServerSetPartyOwner_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 325 · function

```
void ALobbyBeaconClient::ServerSetPartyOwner_Implementation(const FUniqueNetIdRepl & InUniqueId,const FUniqueNetIdRepl & InPartyOwnerId)
```

AST · строки 325–327

```
326 Пустое тело функции.
```

<a id="sym-542099"></a>

## ALobbyBeaconClient::ClientPlayerJoined_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 329 · function

```
void ALobbyBeaconClient::ClientPlayerJoined_Implementation(const FText & NewPlayerName,const FUniqueNetIdRepl & InUniqueId)
```

AST · строки 329–344

```
331 Вызывает UE_LOGF(LogLobbyBeacon, Log, "ClientPlayerJoined %ls %ls.", *NewPlayerName.ToString(), *InUniqueId.ToDebugString())
333 Если (GetNetMode() != NM_Standalone)
335   Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(GetWorld());
336   Если (SessionInt.IsValid() && InUniqueId.IsValid())
339     Вызывает SessionInt->RegisterPlayer(NAME_GameSession, *InUniqueId, false)
343 Вызывает OnPlayerJoined().ExecuteIfBound(NewPlayerName, InUniqueId)
```

<a id="sym-542100"></a>

## ALobbyBeaconClient::ClientPlayerLeft_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 346 · function

```
void ALobbyBeaconClient::ClientPlayerLeft_Implementation(const FUniqueNetIdRepl & InUniqueId)
```

AST · строки 346–361

```
348 Вызывает UE_LOGF(LogLobbyBeacon, Log, "ClientPlayerLeft %ls", *InUniqueId.ToDebugString())
350 Если (GetNetMode() != NM_Standalone)
352   Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(GetWorld());
353   Если (SessionInt.IsValid() && InUniqueId.IsValid())
356     Вызывает SessionInt->UnregisterPlayer(NAME_GameSession, *InUniqueId)
360 Вызывает OnPlayerLeft().ExecuteIfBound(InUniqueId)
```

<a id="sym-542101"></a>

## ALobbyBeaconClient::ServerCheat_Validate

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 363 · function

```
bool ALobbyBeaconClient::ServerCheat_Validate(const FString & Msg)
```

Возвращает результат применения оператора ! к UE_BUILD_SHIPPING.

AST · строки 363–366

```
365 Возвращает !UE_BUILD_SHIPPING
```

<a id="sym-542102"></a>

## ALobbyBeaconClient::ServerCheat_Implementation

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconClient.cpp, строка 368 · function

```
void ALobbyBeaconClient::ServerCheat_Implementation(const FString & Msg)
```

AST · строки 368–379

```
370 Ветка препроцессора — #if !UE_BUILD_SHIPPING
372   Объявляет — UNetConnection* NetConnection = GetNetConnection();
373   Если (NetConnection)
375     Вызывает NetConnection->ConsoleCommand(Msg)
```

<a id="sym-542103"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogLobbyBeacon)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-542104"></a>

## ALobbyBeaconHost::ALobbyBeaconHost

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 21 · function

```
ALobbyBeaconHost::ALobbyBeaconHost(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–32

```
21 Инициализирует — : Super(ObjectInitializer), SessionName(NAME_None), LobbyState(nullptr)
26 Записывает в ClientBeaconActorClass значение ALobbyBeaconClient::StaticClass()
27 Записывает в LobbyStateClass значение ALobbyBeaconState::StaticClass()
29 Если (!HasAnyFlags(RF_ClassDefaultObject))
```

<a id="sym-542105"></a>

## ALobbyBeaconHost::Init

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 34 · function

```
bool ALobbyBeaconHost::Init(FName InSessionName)
```

AST · строки 34–46

```
36 Объявляет — bool bSuccess = false;
38 Записывает в SessionName значение InSessionName
39 Если (ensure(ClientBeaconActorClass))
41   Записывает в BeaconTypeName значение ClientBeaconActorClass->GetName()
42   Записывает в bSuccess значение true
45 Возвращает bSuccess
```

<a id="sym-542106"></a>

## ALobbyBeaconHost::SetupLobbyState

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 48 · function

```
void ALobbyBeaconHost::SetupLobbyState(int32 InMaxPlayers)
```

AST · строки 48–67

```
50 Если (!LobbyState)
52   Если (ensure(LobbyStateClass))
54     Объявляет — FActorSpawnParameters SpawnInfo;
55     Записывает в SpawnInfo.Owner значение this
56     Записывает в LobbyState значение GetWorld()->SpawnActor<ALobbyBeaconState>(LobbyStateClass.Get(), FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo)
59     Вызывает LobbyState->SetNetDriverName(GetNetDriverName())
63 Если (LobbyState)
65   Записывает в LobbyState->MaxPlayers значение InMaxPlayers
```

<a id="sym-542107"></a>

## ALobbyBeaconHost::UpdatePartyLeader

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 69 · function

```
void ALobbyBeaconHost::UpdatePartyLeader(const FUniqueNetIdRepl & PartyMemberId,const FUniqueNetIdRepl & NewPartyLeaderId)
```

AST · строки 69–75

```
71 Если (LobbyState)
73   Вызывает LobbyState->UpdatePartyLeader(PartyMemberId, NewPartyLeaderId)
```

<a id="sym-542108"></a>

## ALobbyBeaconHost::DoesSessionMatch

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 77 · function

```
bool ALobbyBeaconHost::DoesSessionMatch(const FString & InSessionId) const
```

AST · строки 77–89

```
79 Объявляет — UWorld* World = GetWorld();
81 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
82 Объявляет — FNamedOnlineSession* Session = SessionInt.IsValid() ? SessionInt->GetNamedSession(SessionName) : NULL;
83 Если (Session && Session->SessionInfo.IsValid() && !InSessionId.IsEmpty() && Session->SessionInfo->GetSessionId().ToString() == InSessionId)
85   Возвращает true
88 Возвращает false
```

<a id="sym-542109"></a>

## ALobbyBeaconHost::HandlePlayerLogin

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 91 · function

```
ALobbyBeaconPlayerState * ALobbyBeaconHost::HandlePlayerLogin(ALobbyBeaconClient * ClientActor,const FUniqueNetIdRepl & InUniqueId,const FString & Options)
```

AST · строки 91–127

```
93 Если (LobbyState != nullptr)
95   Объявляет — UWorld* World = GetWorld();
96   Вызывает check(World)
98   Объявляет — FString NewPlayerName = UGameplayStatics::ParseOption(Options, TEXT("Name")).Left(20);
99   Если (NewPlayerName.IsEmpty())
101     Записывает в NewPlayerName значение TEXT("UnknownUser")
104   Объявляет — FString InAuthTicket = UGameplayStatics::ParseOption(Options, TEXT("AuthTicket"));
105   Вызывает UE_LOGF(LogLobbyBeacon, Log, "Lobby beacon received AuthTicket from client for player: UniqueId:[%ls]", *InUniqueId.ToDebugString())
107   Если (GetNetMode() != NM_Standalone)
109     Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
110     Если (SessionInt.IsValid() && InUniqueId.IsValid())
113       Объявляет — bool bWasFromInvite = UGameplayStatics::HasOption(Options, TEXT("bIsFromInvite"));
114       Вызывает SessionInt->RegisterPlayer(NAME_GameSession, *InUniqueId, bWasFromInvite)
118   Объявляет — FText DisplayName = FText::FromString(NewPlayerName);
119   Объявляет — ALobbyBeaconPlayerState* NewLobbyPlayer = LobbyState->AddPlayer(DisplayName, InUniqueId);
120   Возвращает NewLobbyPlayer
122 Иначе
124   Вызывает UE_LOGF(LogLobbyBeacon, Warning, "No lobby state to handle user logging in!")
125   Возвращает nullptr
```

<a id="sym-542110"></a>

## ALobbyBeaconHost::ProcessLogin

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 129 · function

```
void ALobbyBeaconHost::ProcessLogin(ALobbyBeaconClient * ClientActor,const FString & InSessionId,const FUniqueNetIdRepl & InUniqueId,const FString & UrlString)
```

AST · строки 129–206

```
131 Вызывает UE_LOGF(LogLobbyBeacon, Verbose, "ProcessLogin %ls SessionId %ls %ls %ls from (%ls)", ClientActor ? *ClientActor->GetName() : TEXT("NULL"), *InSessionId, *InUniqueId.ToString(), *UrlString, ClientActor ? (ClientActor->GetNetConnection() ? *ClientActor->GetNetConnection()->LowLevelDescribe() : TEXT("NULL")) : TEXT("NULL"))
139 Если (ClientActor)
141   Объявляет — bool bSuccess = false;
142   Если (DoesSessionMatch(InSessionId) && InUniqueId.IsValid())
144     Объявляет — FURL InURL(NULL, *UrlString, TRAVEL_Absolute);
145     Если (InURL.Valid)
148       Объявляет — FString Options;
149       Цикл — for (int32 i = 0; i < InURL.Op.Num(); i++)
151         Обновляет Options операцией += с TEXT('?')
152         Обновляет Options операцией += с InURL.Op[i]
155       Если (PreLogin(InUniqueId, Options))
157         Объявляет — ALobbyBeaconPlayerState* NewPlayer = HandlePlayerLogin(ClientActor, InUniqueId, Options);
158         Если (NewPlayer && NewPlayer->IsValid())
160           Записывает в bSuccess значение true
162           Вызывает NewPlayer->SetOwner(ClientActor)
163           Записывает в ClientActor->PlayerState значение NewPlayer
164           Записывает в NewPlayer->ClientActor значение ClientActor
166           Вызывает ClientActor->SetLobbyState(LobbyState)
167           Перебор — for (AOnlineBeaconClient* ExistingClient : ClientActors)
169             Если (ExistingClient != ClientActor)
171               Объявляет — ALobbyBeaconClient* LBC = Cast<ALobbyBeaconClient>(ExistingClient);
172               Вызывает LBC->ClientPlayerJoined(NewPlayer->DisplayName, NewPlayer->UniqueId)
179     Если (LobbyState && !LobbyState->HasLobbyStarted())
181       Объявляет — int32 NumLobbyPlayers = LobbyState->GetNumPlayers();
182       Если (NumLobbyPlayers == LobbyState->GetMaxPlayers())
185         Вызывает LobbyState->StartLobby()
187       Иначе
187         Если (NumLobbyPlayers == 1)
190           Вызывает LobbyState->StartWaiting()
195   Вызывает ClientActor->ClientLoginComplete(InUniqueId, bSuccess)
196   Записывает в ClientActor->bLoggedIn значение bSuccess
197   Если (bSuccess)
199     Вызывает PostLogin(ClientActor)
201   Иначе
203     Вызывает DisconnectClient(ClientActor)
```

<a id="sym-542111"></a>

## ALobbyBeaconHost::PreLogin

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 208 · function

```
bool ALobbyBeaconHost::PreLogin(const FUniqueNetIdRepl & InUniqueId,const FString & Options)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 208–211

```
210 Возвращает true
```

<a id="sym-542112"></a>

## ALobbyBeaconHost::PostLogin

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 213 · function

```
void ALobbyBeaconHost::PostLogin(ALobbyBeaconClient * ClientActor)
```

AST · строки 213–216

```
214 Пустое тело функции.
```

<a id="sym-542113"></a>

## ALobbyBeaconHost::KickPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 218 · function

```
void ALobbyBeaconHost::KickPlayer(ALobbyBeaconClient * ClientActor,const FText & KickReason)
```

AST · строки 218–223

```
220 Вызывает UE_LOGF(LogLobbyBeacon, Log, "KickPlayer for %ls. IsValid %d UNetConnection %ls UNetDriver %ls State %d", *GetNameSafe(ClientActor), IsValid(ClientActor), *GetNameSafe(ClientActor->BeaconConnection), ClientActor->BeaconConnection ? *GetNameSafe(ClientActor->BeaconConnection->Driver) : TEXT("null"), ClientActor->BeaconConnection ? ClientActor->BeaconConnection->GetConnectionState() : -1)
221 Вызывает ClientActor->ClientWasKicked(KickReason)
222 Вызывает DisconnectClient(ClientActor)
```

<a id="sym-542114"></a>

## ALobbyBeaconHost::ProcessJoinServer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 225 · function

```
bool ALobbyBeaconHost::ProcessJoinServer(ALobbyBeaconClient * ClientActor)
```

AST · строки 225–250

```
227 Объявляет — bool bSuccess = false;
228 Если (LobbyState != nullptr)
230   Объявляет — ALobbyBeaconPlayerState* Player = LobbyState->GetPlayer(ClientActor);
231   Если (Player && Player->bInLobby)
233     Записывает в Player->bInLobby значение false
234     Вызывает ClientActor->AckJoiningServer()
236     Записывает в bSuccess значение true
238   Иначе
240     Объявляет — FString PlayerName = ClientActor ? (ClientActor->PlayerState ? *ClientActor->PlayerState->UniqueId.ToString() : TEXT("Unknown")) : TEXT("Unknown Client Actor");
241     Вызывает UE_LOGF(LogLobbyBeacon, Warning, "Player attempting to join server while not logged in %ls Id: %ls", *GetName(), *PlayerName)
244 Иначе
246   Вызывает UE_LOGF(LogLobbyBeacon, Warning, "No lobby state to handle user joining the game!")
249 Возвращает bSuccess
```

<a id="sym-542115"></a>

## ALobbyBeaconHost::ProcessDisconnect

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 252 · function

```
void ALobbyBeaconHost::ProcessDisconnect(ALobbyBeaconClient * ClientActor)
```

AST · строки 252–262

```
254 Если (ClientActor)
256   Объявляет — AOnlineBeaconHost* BeaconHost = Cast<AOnlineBeaconHost>(GetOwner());
257   Если (BeaconHost)
259     Вызывает DisconnectClient(ClientActor)
```

<a id="sym-542116"></a>

## ALobbyBeaconHost::ProcessKickPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 264 · function

```
bool ALobbyBeaconHost::ProcessKickPlayer(ALobbyBeaconClient * InInstigator,const FUniqueNetIdRepl & PlayerToKick,const FText & Reason)
```

AST · строки 264–290

```
266 Объявляет — bool bWasKicked = false;
267 Если (InInstigator && PlayerToKick.IsValid())
269   Перебор — for (AOnlineBeaconClient* ExistingClient : ClientActors)
271     Если (ExistingClient != InInstigator)
273       Объявляет — ALobbyBeaconClient* LBC = Cast<ALobbyBeaconClient>(ExistingClient);
274       Если (LBC && LBC->PlayerState && LBC->PlayerState->UniqueId == PlayerToKick)
277         Объявляет — bool bPartyLeaderKick = (InInstigator->PlayerState->UniqueId == LBC->PlayerState->PartyOwnerUniqueId);
278         Если (bPartyLeaderKick)
280           Объявляет — FText KickReason = NSLOCTEXT("NetworkErrors", "KickedPlayerFromParty", "Kicked from party.");
281           Вызывает KickPlayer(LBC, KickReason)
282           Записывает в bWasKicked значение true
284         Выходит из ближайшего цикла или switch — break;
289 Возвращает bWasKicked
```

<a id="sym-542117"></a>

## ALobbyBeaconHost::HandlePlayerLogout

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 292 · function

```
void ALobbyBeaconHost::HandlePlayerLogout(const FUniqueNetIdRepl & InUniqueId)
```

AST · строки 292–310

```
294 Если (InUniqueId.IsValid())
296   Перебор — for (AOnlineBeaconClient* ExistingClient : ClientActors)
298     Объявляет — ALobbyBeaconClient* LBC = CastChecked<ALobbyBeaconClient>(ExistingClient);
299     Если (LBC && LBC->PlayerState && LBC->PlayerState->UniqueId.IsValid() && LBC->PlayerState->UniqueId != InUniqueId)
301       Вызывает LBC->ClientPlayerLeft(InUniqueId)
305   Если (LobbyState)
307     Вызывает LobbyState->RemovePlayer(InUniqueId)
```

<a id="sym-542118"></a>

## ALobbyBeaconHost::NotifyClientDisconnected

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 312 · function

```
void ALobbyBeaconHost::NotifyClientDisconnected(AOnlineBeaconClient * LeavingClientActor)
```

AST · строки 312–338

```
314 Если (LobbyState)
316   Объявляет — ALobbyBeaconPlayerState* Player = LobbyState->GetPlayer(LeavingClientActor);
317   Если (Player && Player->bInLobby)
320     Объявляет — UWorld* World = GetWorld();
321     Вызывает check(World)
323     Объявляет — AGameModeBase* GameMode = World->GetAuthGameMode();
324     Вызывает check(GameMode)
325     Вызывает check(GameMode->GameSession)
328     Вызывает GameMode->GameSession->NotifyLogout(NAME_GameSession, Player->UniqueId)
329     Вызывает HandlePlayerLogout(Player->UniqueId)
332 Иначе
334   Вызывает UE_LOGF(LogLobbyBeacon, Warning, "No lobby beacon state to handle disconnection!")
337 Вызывает Super::NotifyClientDisconnected(LeavingClientActor)
```

<a id="sym-542119"></a>

## ALobbyBeaconHost::AdvertiseSessionJoinability

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 340 · function

```
void ALobbyBeaconHost::AdvertiseSessionJoinability(const FJoinabilitySettings & Settings)
```

AST · строки 340–342

```
341 Пустое тело функции.
```

<a id="sym-542120"></a>

## ALobbyBeaconHost::DumpState

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconHost.cpp, строка 344 · function

```
void ALobbyBeaconHost::DumpState() const
```

AST · строки 344–352

```
346 Вызывает UE_LOGF(LogLobbyBeacon, Display, "Lobby Beacon: %ls", *GetBeaconType())
348 Если (LobbyState)
350   Вызывает LobbyState->DumpState()
```

<a id="sym-542121"></a>

## ALobbyBeaconPlayerState::ALobbyBeaconPlayerState

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconPlayerState.cpp, строка 9 · function

```
ALobbyBeaconPlayerState::ALobbyBeaconPlayerState(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–17

```
9 Инициализирует — : Super(ObjectInitializer), bInLobby(false), ClientActor(nullptr)
14 Записывает в bReplicates значение true
15 Записывает в bAlwaysRelevant значение true
16 Записывает в NetDriverName значение NAME_BeaconNetDriver
```

<a id="sym-542122"></a>

## ALobbyBeaconPlayerState::PostInitializeComponents

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconPlayerState.cpp, строка 19 · function

```
void ALobbyBeaconPlayerState::PostInitializeComponents()
```

Передаёт управление Super::PostInitializeComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 19–23

```
21 Вызывает Super::PostInitializeComponents()
```

<a id="sym-542123"></a>

## ALobbyBeaconPlayerState::GetLifetimeReplicatedProps

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconPlayerState.cpp, строка 25 · function

```
void ALobbyBeaconPlayerState::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 25–34

```
27 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
29 Вызывает DOREPLIFETIME(ALobbyBeaconPlayerState, DisplayName)
30 Вызывает DOREPLIFETIME(ALobbyBeaconPlayerState, UniqueId)
31 Вызывает DOREPLIFETIME(ALobbyBeaconPlayerState, PartyOwnerUniqueId)
32 Вызывает DOREPLIFETIME(ALobbyBeaconPlayerState, bInLobby)
33 Вызывает DOREPLIFETIME_CONDITION(ALobbyBeaconPlayerState, ClientActor, COND_OwnerOnly)
```

<a id="sym-542124"></a>

## ALobbyBeaconPlayerState::IsNetRelevantFor

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconPlayerState.cpp, строка 36 · function

```
bool ALobbyBeaconPlayerState::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

AST · строки 36–40

```
38 Объявляет — UClass* BeaconClass = RealViewer->GetClass();
39 Возвращает (BeaconClass && BeaconClass->IsChildOf(ALobbyBeaconClient::StaticClass()))
```

<a id="sym-542125"></a>

## ALobbyBeaconPlayerState::IsValid

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconPlayerState.cpp, строка 42 · function

```
bool ALobbyBeaconPlayerState::IsValid() const
```

Возвращает результат UniqueId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает UniqueId.IsValid()
```

<a id="sym-542126"></a>

## ALobbyBeaconPlayerState::OnRep_UniqueId

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconPlayerState.cpp, строка 47 · function

```
void ALobbyBeaconPlayerState::OnRep_UniqueId()
```

AST · строки 47–53

```
49 Если (UniqueIdReplicatedEvent.IsBound())
51   Вызывает UniqueIdReplicatedEvent.Broadcast(UniqueId)
```

<a id="sym-542127"></a>

## ALobbyBeaconPlayerState::OnRep_PartyOwner

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconPlayerState.cpp, строка 55 · function

```
void ALobbyBeaconPlayerState::OnRep_PartyOwner()
```

AST · строки 55–61

```
57 Если (PartyOwnerChangedEvent.IsBound())
59   Вызывает PartyOwnerChangedEvent.Broadcast(UniqueId)
```

<a id="sym-542128"></a>

## ALobbyBeaconPlayerState::OnRep_InLobby

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconPlayerState.cpp, строка 63 · function

```
void ALobbyBeaconPlayerState::OnRep_InLobby()
```

AST · строки 63–69

```
65 Если (PlayerStateChangedEvent.IsBound())
67   Вызывает PlayerStateChangedEvent.Broadcast(UniqueId)
```

<a id="sym-542129"></a>

## FLobbyPlayerStateActorInfo::PreReplicatedRemove

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 13 · function

```
void FLobbyPlayerStateActorInfo::PreReplicatedRemove(const FLobbyPlayerStateInfoArray & InArraySerializer)
```

AST · строки 13–20

```
15 Вызывает check(InArraySerializer.ParentState)
16 Если (LobbyPlayerState)
18   Вызывает InArraySerializer.ParentState->OnPlayerLobbyStateRemoved().Broadcast(LobbyPlayerState)
```

<a id="sym-542130"></a>

## FLobbyPlayerStateActorInfo::PostReplicatedAdd

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 22 · function

```
void FLobbyPlayerStateActorInfo::PostReplicatedAdd(const FLobbyPlayerStateInfoArray & InArraySerializer)
```

AST · строки 22–33

```
24 Вызывает check(InArraySerializer.ParentState)
25 Если (LobbyPlayerState)
27   Вызывает InArraySerializer.ParentState->OnPlayerLobbyStateAdded().Broadcast(LobbyPlayerState)
29 Иначе
31   Вызывает UE_LOGF(LogLobbyBeacon, Verbose, "PostReplicatedAdd with a null LobbyPlayerState actor, expect a future PostReplicatedChange")
```

<a id="sym-542131"></a>

## FLobbyPlayerStateActorInfo::PostReplicatedChange

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 35 · function

```
void FLobbyPlayerStateActorInfo::PostReplicatedChange(const FLobbyPlayerStateInfoArray & InArraySerializer)
```

AST · строки 35–46

```
37 Вызывает check(InArraySerializer.ParentState)
38 Если (LobbyPlayerState)
40   Вызывает InArraySerializer.ParentState->OnPlayerLobbyStateAdded().Broadcast(LobbyPlayerState)
42 Иначе
44   Вызывает UE_LOGF(LogLobbyBeacon, Verbose, "PostReplicatedChange to a null LobbyPlayerState actor")
```

<a id="sym-542132"></a>

## FLobbyPlayerStateInfoArray::AddPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 48 · function

```
ALobbyBeaconPlayerState * FLobbyPlayerStateInfoArray::AddPlayer(const FText & PlayerName,const FUniqueNetIdRepl & UniqueId)
```

AST · строки 48–67

```
50 Вызывает check(ParentState)
51 Объявляет — UWorld* World = ParentState->GetWorld();
52 Вызывает check(World)
54 Объявляет — ALobbyBeaconPlayerState* NewPlayer = ParentState->CreateNewPlayer(PlayerName, UniqueId);
55 Если (NewPlayer)
57   Объявляет — int32 Idx = Players.Add(NewPlayer);
58   Вызывает MarkItemDirty(Players[Idx])
61   Вызывает Players[Idx].PostReplicatedAdd(*this)
63   Возвращает Players[Idx].LobbyPlayerState
66 Возвращает nullptr
```

<a id="sym-542133"></a>

## FLobbyPlayerStateInfoArray::RemovePlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 69 · function

```
void FLobbyPlayerStateInfoArray::RemovePlayer(const FUniqueNetIdRepl & UniqueId)
```

AST · строки 69–89

```
71 Цикл — for (int32 PlayerIdx = 0; PlayerIdx < Players.Num(); PlayerIdx++)
73   Объявляет — FLobbyPlayerStateActorInfo& Player = Players[PlayerIdx];
74   Если (Player.LobbyPlayerState && Player.LobbyPlayerState->UniqueId == UniqueId)
76     Если (Player.LobbyPlayerState->GetNetMode() < NM_Client)
79       Вызывает Player.PreReplicatedRemove(*this)
81       Вызывает Player.LobbyPlayerState->Destroy()
82       Записывает в Player.LobbyPlayerState значение nullptr
83       Вызывает Players.RemoveAtSwap(PlayerIdx)
84       Вызывает MarkArrayDirty()
85       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-542134"></a>

## FLobbyPlayerStateInfoArray::GetPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 91 · function

```
ALobbyBeaconPlayerState * FLobbyPlayerStateInfoArray::GetPlayer(const FUniqueNetIdRepl & UniqueId)
```

AST · строки 91–102

```
93 Перебор — for (FLobbyPlayerStateActorInfo& Player : Players)
95   Если (Player.LobbyPlayerState && Player.LobbyPlayerState->UniqueId == UniqueId)
97     Возвращает Player.LobbyPlayerState
101 Возвращает nullptr
```

<a id="sym-542135"></a>

## FLobbyPlayerStateInfoArray::GetPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 104 · function

```
ALobbyBeaconPlayerState * FLobbyPlayerStateInfoArray::GetPlayer(const AOnlineBeaconClient * ClientActor)
```

AST · строки 104–118

```
106 Если (ClientActor && ClientActor->GetNetMode() < NM_Client)
108   Перебор — for (FLobbyPlayerStateActorInfo& Player : Players)
110     Если (Player.LobbyPlayerState && Player.LobbyPlayerState->ClientActor == ClientActor)
112       Возвращает Player.LobbyPlayerState
117 Возвращает nullptr
```

<a id="sym-542136"></a>

## FLobbyPlayerStateInfoArray::DumpState

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 120 · function

```
void FLobbyPlayerStateInfoArray::DumpState() const
```

AST · строки 120–131

```
122 Объявляет — int32 Count = 0;
123 Перебор — for (const FLobbyPlayerStateActorInfo& PlayerState : Players)
125   Объявляет — const ALobbyBeaconPlayerState* Player = PlayerState.LobbyPlayerState;
126   Если (Player)
128     Вызывает UE_LOGF(LogLobbyBeacon, Display, "[%d] %ls %ls %ls", ++Count, *Player->DisplayName.ToString(), *Player->UniqueId.ToString(), Player->bInLobby ? TEXT("In Lobby") : TEXT("In Game"))
```

<a id="sym-542137"></a>

## ALobbyBeaconState::ALobbyBeaconState

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 133 · function

```
ALobbyBeaconState::ALobbyBeaconState(const FObjectInitializer & ObjectInitializer)
```

AST · строки 133–151

```
133 Инициализирует — : Super(ObjectInitializer), MaxPlayers(0), LobbyBeaconPlayerStateClass(nullptr), LastTickTime(0.0), bLobbyStarted(false), WaitForPlayersTimeRemaining(0.0f)
141 Записывает в bReplicates значение true
142 Записывает в bAlwaysRelevant значение true
143 Записывает в NetDriverName значение NAME_BeaconNetDriver
145 Записывает в LobbyBeaconPlayerStateClass значение ALobbyBeaconPlayerState::StaticClass()
147 Если (!HasAnyFlags(RF_ClassDefaultObject))
149   Записывает в Players.ParentState значение this
```

<a id="sym-542138"></a>

## ALobbyBeaconState::PostInitProperties

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 153 · function

```
void ALobbyBeaconState::PostInitProperties()
```

AST · строки 153–161

```
155 Вызывает Super::PostInitProperties()
156 Если (!HasAnyFlags(RF_ClassDefaultObject))
159   Записывает в WaitForPlayersTimeRemaining значение 0.0f
```

<a id="sym-542139"></a>

## ALobbyBeaconState::PostInitializeComponents

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 163 · function

```
void ALobbyBeaconState::PostInitializeComponents()
```

AST · строки 163–174

```
165 Вызывает Super::PostInitializeComponents()
167 Если (GetLocalRole() == ROLE_Authority)
169   Объявляет — FTimerDelegate TimerDelegate = FTimerDelegate::CreateUObject(this, &ALobbyBeaconState::OneSecTick);
170   Вызывает GetWorldTimerManager().SetTimer(OneSecTimerHandle, TimerDelegate, 1.0f, true)
172   Записывает в LastTickTime значение FPlatformTime::Seconds()
```

<a id="sym-542140"></a>

## ALobbyBeaconState::IsNetRelevantFor

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 176 · function

```
bool ALobbyBeaconState::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

AST · строки 176–180

```
178 Объявляет — UClass* BeaconClass = RealViewer->GetClass();
179 Возвращает (BeaconClass && BeaconClass->IsChildOf(ALobbyBeaconClient::StaticClass()))
```

<a id="sym-542141"></a>

## ALobbyBeaconState::GetLifetimeReplicatedProps

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 182 · function

```
void ALobbyBeaconState::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 182–189

```
184 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
186 Вызывает DOREPLIFETIME(ALobbyBeaconState, Players)
187 Вызывает DOREPLIFETIME(ALobbyBeaconState, bLobbyStarted)
188 Вызывает DOREPLIFETIME(ALobbyBeaconState, WaitForPlayersTimeRemaining)
```

<a id="sym-542142"></a>

## ALobbyBeaconState::StartWaiting

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 191 · function

```
void ALobbyBeaconState::StartWaiting()
```

AST · строки 191–200

```
193 Если (GetLocalRole() == ROLE_Authority)
195   Записывает в WaitForPlayersTimeRemaining значение GetClass()->GetDefaultObject<ALobbyBeaconState>()->WaitForPlayersTimeRemaining
196   Вызывает OnRep_WaitForPlayersTimeRemaining()
198   Записывает в LastTickTime значение FPlatformTime::Seconds()
```

<a id="sym-542143"></a>

## ALobbyBeaconState::StartLobby

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 202 · function

```
void ALobbyBeaconState::StartLobby()
```

AST · строки 202–214

```
204 Если (GetLocalRole() == ROLE_Authority)
206   Записывает в WaitForPlayersTimeRemaining значение 0.0f
207   Вызывает OnRep_WaitForPlayersTimeRemaining()
209   Записывает в LastTickTime значение FPlatformTime::Seconds()
211   Записывает в bLobbyStarted значение true
212   Вызывает OnRep_LobbyStarted()
```

<a id="sym-542144"></a>

## ALobbyBeaconState::OnRep_LobbyStarted

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 216 · function

```
void ALobbyBeaconState::OnRep_LobbyStarted()
```

AST · строки 216–222

```
218 Если (bLobbyStarted)
220   Вызывает OnLobbyStarted().Broadcast()
```

<a id="sym-542145"></a>

## ALobbyBeaconState::OnRep_WaitForPlayersTimeRemaining

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 224 · function

```
void ALobbyBeaconState::OnRep_WaitForPlayersTimeRemaining()
```

AST · строки 224–230

```
226 Если (!bLobbyStarted)
228   Вызывает OnLobbyWaitingForPlayersUpdate().Broadcast()
```

<a id="sym-542146"></a>

## ALobbyBeaconState::OneSecTick

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 232 · function

```
void ALobbyBeaconState::OneSecTick()
```

AST · строки 232–251

```
234 Если (GetLocalRole() == ROLE_Authority)
236   Объявляет — double CurrTime = FPlatformTime::Seconds();
237   Объявляет — double DeltaTime = (CurrTime - LastTickTime);
238   Записывает в LastTickTime значение CurrTime
241   Если (!bLobbyStarted)
243     Вызывает OnPreLobbyStartedTickInternal(DeltaTime)
246   Иначе
248     Вызывает OnPostLobbyStartedTickInternal(DeltaTime)
```

<a id="sym-542147"></a>

## ALobbyBeaconState::OnPreLobbyStartedTickInternal

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 253 · function

```
void ALobbyBeaconState::OnPreLobbyStartedTickInternal(double DeltaTime)
```

AST · строки 253–268

```
255 Объявляет — const bool bRequireFullLobby = RequireFullLobbyToStart();
259 Если (!bRequireFullLobby && WaitForPlayersTimeRemaining > 0.0f)
261   Обновляет WaitForPlayersTimeRemaining операцией -= с DeltaTime
262   Если (WaitForPlayersTimeRemaining <= 0.0f)
264     Записывает в WaitForPlayersTimeRemaining значение 0.0f
265     Вызывает StartLobby()
```

<a id="sym-542148"></a>

## ALobbyBeaconState::OnPostLobbyStartedTickInternal

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 270 · function

```
void ALobbyBeaconState::OnPostLobbyStartedTickInternal(double DeltaTime)
```

AST · строки 270–289

```
272 Ветка препроцессора — #if 0
273   Обновляет LobbyTimeRemaining операцией -= с DeltaTime
274   Если (LobbyTimeRemaining <= 0)
276     Записывает в LobbyTimeRemaining значение 0.0
277     Объявляет — TArray<FLobbyPlayerStateActorInfo>& AllPlayers = Players.GetAllPlayers();
278     Перебор — for (const FLobbyPlayerStateActorInfo& Player : AllPlayers)
280       Объявляет — ALobbyBeaconPlayerState* PlayerState = Player.LobbyPlayerState;
281       Если (PlayerState && PlayerState->bInLobby && PlayerState->ClientActor)
283         Объявляет — ALobbyBeaconClient* LobbyClient = Cast<ALobbyBeaconClient>(PlayerState->ClientActor);
284         Вызывает LobbyClient->ClientJoinGame()
```

<a id="sym-542149"></a>

## ALobbyBeaconState::CreateNewPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 291 · function

```
ALobbyBeaconPlayerState * ALobbyBeaconState::CreateNewPlayer(const FText & PlayerName,const FUniqueNetIdRepl & UniqueId)
```

AST · строки 291–312

```
293 Объявляет — UWorld* World = GetWorld();
294 Вызывает check(World)
296 Объявляет — ALobbyBeaconPlayerState* NewPlayer = nullptr;
297 Если (ensure(LobbyBeaconPlayerStateClass))
299   Объявляет — FActorSpawnParameters SpawnInfo;
300   Записывает в NewPlayer значение World->SpawnActor<ALobbyBeaconPlayerState>(LobbyBeaconPlayerStateClass, FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo)
301   Если (NewPlayer)
304     Вызывает NewPlayer->SetNetDriverName(NetDriverName)
305     Записывает в NewPlayer->DisplayName значение PlayerName
306     Записывает в NewPlayer->UniqueId значение UniqueId
307     Записывает в NewPlayer->bInLobby значение true
311 Возвращает NewPlayer
```

<a id="sym-542150"></a>

## ALobbyBeaconState::AddPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 314 · function

```
ALobbyBeaconPlayerState * ALobbyBeaconState::AddPlayer(const FText & PlayerName,const FUniqueNetIdRepl & UniqueId)
```

AST · строки 314–322

```
316 Если (GetLocalRole() == ROLE_Authority)
318   Возвращает Players.AddPlayer(PlayerName, UniqueId)
321 Возвращает nullptr
```

<a id="sym-542151"></a>

## ALobbyBeaconState::RemovePlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 324 · function

```
void ALobbyBeaconState::RemovePlayer(const FUniqueNetIdRepl & UniqueId)
```

AST · строки 324–330

```
326 Если (GetLocalRole() == ROLE_Authority)
328   Вызывает Players.RemovePlayer(UniqueId)
```

<a id="sym-542152"></a>

## ALobbyBeaconState::UpdatePartyLeader

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 332 · function

```
void ALobbyBeaconState::UpdatePartyLeader(const FUniqueNetIdRepl & PartyMemberId,const FUniqueNetIdRepl & NewPartyLeaderId)
```

AST · строки 332–354

```
334 Объявляет — ALobbyBeaconPlayerState* ReportingPlayer = GetPlayer(PartyMemberId);
335 Если (ReportingPlayer)
337   Объявляет — FUniqueNetIdRepl& OldPartyLeaderId = ReportingPlayer->PartyOwnerUniqueId;
338   Если (OldPartyLeaderId != NewPartyLeaderId)
340     Записывает в ReportingPlayer->PartyOwnerUniqueId значение NewPartyLeaderId
341     Если (OldPartyLeaderId.IsValid())
343       Объявляет — TArray<FLobbyPlayerStateActorInfo> PlayersArray = Players.GetAllPlayers();
344       Перебор — for (const FLobbyPlayerStateActorInfo& Item : PlayersArray)
346         Если (Item.LobbyPlayerState && Item.LobbyPlayerState != ReportingPlayer && Item.LobbyPlayerState->PartyOwnerUniqueId == OldPartyLeaderId)
348           Записывает в Item.LobbyPlayerState->PartyOwnerUniqueId значение NewPartyLeaderId
```

<a id="sym-542153"></a>

## ALobbyBeaconState::GetPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 356 · function

```
ALobbyBeaconPlayerState * ALobbyBeaconState::GetPlayer(const FUniqueNetIdRepl & UniqueId)
```

Возвращает результат Players.GetPlayer с аргументами UniqueId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–359

```
358 Возвращает Players.GetPlayer(UniqueId)
```

<a id="sym-542154"></a>

## ALobbyBeaconState::GetPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 361 · function

```
ALobbyBeaconPlayerState * ALobbyBeaconState::GetPlayer(const AOnlineBeaconClient * ClientActor)
```

AST · строки 361–369

```
363 Если (GetLocalRole() == ROLE_Authority)
365   Возвращает Players.GetPlayer(ClientActor)
368 Возвращает nullptr
```

<a id="sym-542155"></a>

## ALobbyBeaconState::GetPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 371 · function

```
ALobbyBeaconPlayerState * ALobbyBeaconState::GetPlayer(const FString & UniqueId)
```

AST · строки 371–384

```
373 Объявляет — TArray<FLobbyPlayerStateActorInfo> PlayersArray = Players.GetAllPlayers();
375 Перебор — for (const FLobbyPlayerStateActorInfo& Item : PlayersArray)
377   Если (Item.LobbyPlayerState && UniqueId.Equals(Item.LobbyPlayerState->UniqueId.ToString()))
379     Возвращает GetPlayer(Item.LobbyPlayerState->UniqueId)
383 Возвращает nullptr
```

<a id="sym-542156"></a>

## ALobbyBeaconState::DumpState

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 386 · function

```
void ALobbyBeaconState::DumpState() const
```

AST · строки 386–390

```
388 Вызывает UE_LOGF(LogLobbyBeacon, Display, "Players:")
389 Вызывает Players.DumpState()
```

<a id="sym-542157"></a>

## ALobbyBeaconState::RequireFullLobbyToStart

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyBeaconState.cpp, строка 392 · function

```
bool ALobbyBeaconState::RequireFullLobbyToStart() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 392–395

```
394 Возвращает false
```

<a id="sym-542158"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FLobbyModule,Lobby)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-542159"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogLobby)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-542160"></a>

## FLobbyModule::StartupModule

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyModule.cpp, строка 13 · function

```
void FLobbyModule::StartupModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-542161"></a>

## FLobbyModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/Lobby/Private/LobbyModule.cpp, строка 17 · function

```
void FLobbyModule::ShutdownModule()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-542162"></a>

## DECLARE_DELEGATE

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 21 · prototype

```
DECLARE_DELEGATE(FOnLobbyConnectionEstablished)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLobbyConnectionEstablished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-542163"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 26 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnLobbyPlayerJoined,const FText &,const FUniqueNetIdRepl &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLobbyPlayerJoined,const FText &,const FUniqueNetIdRepl &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-542164"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 31 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLobbyPlayerLeft,const FUniqueNetIdRepl &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLobbyPlayerLeft,const FUniqueNetIdRepl &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-542165"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 36 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLobbyLoginComplete,bool)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLobbyLoginComplete,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-542166"></a>

## DECLARE_DELEGATE

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 41 · prototype

```
DECLARE_DELEGATE(FOnJoiningGame)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnJoiningGame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-542167"></a>

## ALobbyBeaconClient::EndPlay

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 70 · prototype

```
UE_API void ALobbyBeaconClient::EndPlay(EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542074)

Комментарий исходника

```
Clear out any references to this in PlayerState
```

<a id="sym-542168"></a>

## ALobbyBeaconClient::OnConnected

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 73 · prototype

```
UE_API void ALobbyBeaconClient::OnConnected()
```

[Разбор связанной реализации](symbols-0543.md#sym-542075)

Комментарий исходника

```
~ Begin AOnlineBeaconClient Interface
```

<a id="sym-542169"></a>

## ALobbyBeaconClient::ConnectToLobby

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 81 · prototype

```
UE_API void ALobbyBeaconClient::ConnectToLobby(const FOnlineSessionSearchResult & DesiredHost)
```

[Разбор связанной реализации](symbols-0543.md#sym-542076)

Комментарий исходника

```
Initiate a connection to the lobby host beacon

@param DesiredHost desired host destination
```

<a id="sym-542170"></a>

## ALobbyBeaconClient::ClientJoinGame

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 87 · prototype

```
UE_API void ALobbyBeaconClient::ClientJoinGame()
```

Комментарий исходника

```
Tell the client to join the game
```

<a id="sym-542171"></a>

## ALobbyBeaconClient::DisconnectFromLobby

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 92 · prototype

```
UE_API void ALobbyBeaconClient::DisconnectFromLobby()
```

[Разбор связанной реализации](symbols-0543.md#sym-542080)

Комментарий исходника

```
Graceful disconnect from server with no intent of joining further
```

<a id="sym-542172"></a>

## ALobbyBeaconClient::JoiningServer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 97 · prototype

```
UE_API void ALobbyBeaconClient::JoiningServer()
```

[Разбор связанной реализации](symbols-0543.md#sym-542081)

Комментарий исходника

```
Graceful notification that this client is going to join the server
```

<a id="sym-542173"></a>

## ALobbyBeaconClient::KickPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 105 · prototype

```
UE_API void ALobbyBeaconClient::KickPlayer(const FUniqueNetIdRepl & PlayerToKick,const FText & Reason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542082)

Комментарий исходника

```
Ask the server to kick a given player (may not succeed)

@param PlayerToKick player kick request
@param Reason reason for the kick to tell client if this succeeds
```

<a id="sym-542174"></a>

## ALobbyBeaconClient::SetPartyOwnerId

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 113 · prototype

```
UE_API void ALobbyBeaconClient::SetPartyOwnerId(const FUniqueNetIdRepl & InUniqueId,const FUniqueNetIdRepl & InPartyOwnerId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542079)

Комментарий исходника

```
Tell the server to set a party owner

@param InUniqueId unique id of the player making the change
@param InPartyOwnerId unique id of the party owner
```

<a id="sym-542175"></a>

## ALobbyBeaconClient::ClientSetInviteFlags

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 117 · prototype

```
UE_API void ALobbyBeaconClient::ClientSetInviteFlags(const FJoinabilitySettings & Settings)
```

Комментарий исходника

```
Send updated session settings to client
```

<a id="sym-542176"></a>

## ALobbyBeaconClient::OnLobbyConnectionEstablished

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 120 · function

```
FOnLobbyConnectionEstablished & ALobbyBeaconClient::OnLobbyConnectionEstablished()
```

Границы Ctags · строки 120–120

```
120 Возвращает LobbyConnectionEstablished
```

<a id="sym-542177"></a>

## ALobbyBeaconClient::OnLoginComplete

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 122 · function

```
FOnLobbyLoginComplete & ALobbyBeaconClient::OnLoginComplete()
```

Границы Ctags · строки 122–122

```
122 Возвращает LoginCompleteDelegate
```

<a id="sym-542178"></a>

## ALobbyBeaconClient::OnPlayerJoined

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 124 · function

```
FOnLobbyPlayerJoined & ALobbyBeaconClient::OnPlayerJoined()
```

Границы Ctags · строки 124–124

```
124 Возвращает PlayerJoinedDelegate
```

<a id="sym-542179"></a>

## ALobbyBeaconClient::OnPlayerLeft

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 126 · function

```
FOnLobbyPlayerLeft & ALobbyBeaconClient::OnPlayerLeft()
```

Границы Ctags · строки 126–126

```
126 Возвращает PlayerLeftDelegate
```

<a id="sym-542180"></a>

## ALobbyBeaconClient::OnJoiningGame

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 128 · function

```
FOnJoiningGame & ALobbyBeaconClient::OnJoiningGame()
```

Границы Ctags · строки 128–128

```
128 Возвращает JoiningGame
```

<a id="sym-542181"></a>

## ALobbyBeaconClient::OnJoiningGameAck

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 130 · function

```
FOnJoiningGame & ALobbyBeaconClient::OnJoiningGameAck()
```

Границы Ctags · строки 130–130

```
130 Возвращает JoiningGameAck
```

<a id="sym-542182"></a>

## ALobbyBeaconClient::IsLoggedIn

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 134 · function

```
bool ALobbyBeaconClient::IsLoggedIn() const
```

AST · строки 134–134

```
134 Возвращает bLoggedIn
```

<a id="sym-542183"></a>

## ALobbyBeaconClient::ServerCheat

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 138 · prototype

```
UE_API void ALobbyBeaconClient::ServerCheat(const FString & Msg)
```

Явное объявление · строки 138–138

```
138 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerCheat_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0543.md#sym-542102)

<a id="sym-542184"></a>

## ALobbyBeaconClient::SetLobbyState

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 169 · prototype

```
UE_API void ALobbyBeaconClient::SetLobbyState(ALobbyBeaconState * InLobbyState)
```

[Разбор связанной реализации](symbols-0543.md#sym-542084)

Комментарий исходника

```
Set the lobby state for this client beacon

@param InLobbyState reference to the lobby state
```

<a id="sym-542185"></a>

## ALobbyBeaconClient::LoginLocalPlayers

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 174 · prototype

```
UE_API void ALobbyBeaconClient::LoginLocalPlayers()
```

[Разбор связанной реализации](symbols-0543.md#sym-542083)

Комментарий исходника

```
Internal function to log in a local players when first connected to the beacon
```

<a id="sym-542186"></a>

## ALobbyBeaconClient::ServerLoginPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 184 · prototype

```
UE_API void ALobbyBeaconClient::ServerLoginPlayer(const FString & InSessionId,const FUniqueNetIdRepl & InUniqueId,const FString & UrlString)
```

Комментарий исходника

```
Attempt to login a single local player with the lobby beacon

@param InSessionId session id that the client is expecting to connect with
@param InUniqueId unique id of the new player
@param UrlString URL containing player options (name, etc)
```

<a id="sym-542187"></a>

## ALobbyBeaconClient::ServerDisconnectFromLobby

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 190 · prototype

```
UE_API void ALobbyBeaconClient::ServerDisconnectFromLobby()
```

Комментарий исходника

```
Make a graceful disconnect with the server
```

<a id="sym-542188"></a>

## ALobbyBeaconClient::ServerNotifyJoiningServer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 196 · prototype

```
UE_API void ALobbyBeaconClient::ServerNotifyJoiningServer()
```

Комментарий исходника

```
Make a graceful request to actually join the server
```

<a id="sym-542189"></a>

## ALobbyBeaconClient::AckJoiningServer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 201 · prototype

```
UE_API void ALobbyBeaconClient::AckJoiningServer()
```

[Разбор связанной реализации](symbols-0543.md#sym-542093)

Комментарий исходника

```
Acknowledge that client is traveling
```

<a id="sym-542190"></a>

## ALobbyBeaconClient::ClientAckJoiningServer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 203 · prototype

```
UE_API void ALobbyBeaconClient::ClientAckJoiningServer()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 292](symbols-0543.md#sym-542093)

<a id="sym-542191"></a>

## ALobbyBeaconClient::ServerKickPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 212 · prototype

```
UE_API void ALobbyBeaconClient::ServerKickPlayer(const FUniqueNetIdRepl & PlayerToKick,const FText & Reason)
```

Комментарий исходника

```
Make a request to kick a given player

@param PlayerToKick player kick request
@param Reason reason for the kick to tell client if this succeeds
```

<a id="sym-542192"></a>

## ALobbyBeaconClient::ServerSetPartyOwner

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 221 · prototype

```
UE_API void ALobbyBeaconClient::ServerSetPartyOwner(const FUniqueNetIdRepl & InUniqueId,const FUniqueNetIdRepl & InPartyOwnerId)
```

Явное объявление · строки 221–221

```
221 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetPartyOwner_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0543.md#sym-542098)

<a id="sym-542193"></a>

## ALobbyBeaconClient::ClientLoginComplete

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 230 · prototype

```
UE_API void ALobbyBeaconClient::ClientLoginComplete(const FUniqueNetIdRepl & InUniqueId,bool bWasSuccessful)
```

Комментарий исходника

```
Client notification result for a single login attempt

@param InUniqueId id of player involved
@param bWasSuccessful result of the login attempt
```

<a id="sym-542194"></a>

## ALobbyBeaconClient::ClientWasKicked

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 238 · prototype

```
UE_API void ALobbyBeaconClient::ClientWasKicked(const FText & KickReason)
```

Комментарий исходника

```
This was client was kicked by the server

@param KickReason reason the server kicked the local player
```

<a id="sym-542195"></a>

## ALobbyBeaconClient::ClientPlayerJoined

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 247 · prototype

```
UE_API void ALobbyBeaconClient::ClientPlayerJoined(const FText & NewPlayerName,const FUniqueNetIdRepl & InUniqueId)
```

Комментарий исходника

```
Client notification that another player has joined the lobby

@param NewPlayerName display name of new player
@param InUniqueId unique id of new player
```

<a id="sym-542196"></a>

## ALobbyBeaconClient::ClientPlayerLeft

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconClient.h, строка 255 · prototype

```
UE_API void ALobbyBeaconClient::ClientPlayerLeft(const FUniqueNetIdRepl & InUniqueId)
```

Комментарий исходника

```
Client notification that another player has left the lobby

@param InUniqueId unique id of new player
```

<a id="sym-542197"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLobbyBeacon,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-542198"></a>

## ALobbyBeaconHost::NotifyClientDisconnected

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 29 · prototype

```
UE_API void ALobbyBeaconHost::NotifyClientDisconnected(AOnlineBeaconClient * LeavingClientActor)
```

[Разбор связанной реализации](symbols-0543.md#sym-542118)

Комментарий исходника

```
~ Begin AOnlineBeaconHostObject Interface
```

<a id="sym-542199"></a>

## ALobbyBeaconHost::Init

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 37 · prototype

```
UE_API bool ALobbyBeaconHost::Init(FName InSessionName)
```

[Разбор связанной реализации](symbols-0543.md#sym-542105)

Комментарий исходника

```
Initialize the lobby beacon, creating an object to maintain state

@param InSessionName name of session the beacon is associated with
```

<a id="sym-542200"></a>

## ALobbyBeaconHost::SetupLobbyState

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 44 · prototype

```
UE_API void ALobbyBeaconHost::SetupLobbyState(int32 InMaxPlayers)
```

[Разбор связанной реализации](symbols-0543.md#sym-542106)

Комментарий исходника

```
Create the lobby game state and associate it with the game

@param InMaxPlayers max number of players allowed in the lobby
```

<a id="sym-542201"></a>

## ALobbyBeaconHost::UpdatePartyLeader

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 52 · prototype

```
UE_API void ALobbyBeaconHost::UpdatePartyLeader(const FUniqueNetIdRepl & PartyMemberId,const FUniqueNetIdRepl & NewPartyLeaderId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542107)

Комментарий исходника

```
Update the party leader for a given player

@param PartyMemberId player reporting a new party leader
@param NewPartyLeaderId the new party leader
```

<a id="sym-542202"></a>

## ALobbyBeaconHost::KickPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 60 · prototype

```
UE_API void ALobbyBeaconHost::KickPlayer(ALobbyBeaconClient * ClientActor,const FText & KickReason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542113)

Комментарий исходника

```
Actually kick a given player from the lobby

@param ClientActor client connection to kick
@param KickReason reason for the kick
```

<a id="sym-542203"></a>

## ALobbyBeaconHost::HandlePlayerLogout

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 67 · prototype

```
UE_API void ALobbyBeaconHost::HandlePlayerLogout(const FUniqueNetIdRepl & InUniqueId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542117)

Комментарий исходника

```
Handle a detected disconnect of an existing player on the server

@param InUniqueId unique id of the player
```

<a id="sym-542204"></a>

## ALobbyBeaconHost::AdvertiseSessionJoinability

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 74 · prototype

```
UE_API void ALobbyBeaconHost::AdvertiseSessionJoinability(const FJoinabilitySettings & Settings)
```

[Разбор связанной реализации](symbols-0543.md#sym-542119)

Комментарий исходника

```
Tell all connected beacon clients about the current joinability settings

@param Setting current joinability settings
```

<a id="sym-542205"></a>

## ALobbyBeaconHost::DoesSessionMatch

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 83 · prototype

```
UE_API bool ALobbyBeaconHost::DoesSessionMatch(const FString & InSessionId) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542108)

Комментарий исходника

```
Does the session associated with the beacon match the incoming request

@param InSessionId incoming session id

@return true if sessions match, false otherwise
```

<a id="sym-542206"></a>

## ALobbyBeaconHost::DumpState

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 88 · prototype

```
UE_API void ALobbyBeaconHost::DumpState() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542120)

Комментарий исходника

```
Output current state of beacon to log
```

<a id="sym-542207"></a>

## ALobbyBeaconHost::PreLogin

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 104 · prototype

```
UE_API bool ALobbyBeaconHost::PreLogin(const FUniqueNetIdRepl & InUniqueId,const FString & Options)
```

[Разбор связанной реализации](symbols-0543.md#sym-542111)

<a id="sym-542208"></a>

## ALobbyBeaconHost::PostLogin

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 111 · prototype

```
UE_API void ALobbyBeaconHost::PostLogin(ALobbyBeaconClient * ClientActor)
```

[Разбор связанной реализации](symbols-0543.md#sym-542112)

Комментарий исходника

```
Notification call that a new lobby connection has been successfully establish

@param ClientActor new lobby client connection
```

<a id="sym-542209"></a>

## ALobbyBeaconHost::ProcessLogin

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 121 · prototype

```
UE_API void ALobbyBeaconHost::ProcessLogin(ALobbyBeaconClient * ClientActor,const FString & InSessionId,const FUniqueNetIdRepl & InUniqueId,const FString & UrlString)
```

[Разбор связанной реализации](symbols-0543.md#sym-542110)

Комментарий исходника

```
Process the login for a given connection

@param Client client beacon making the request
@param InSessionId id of the session that is being checked
@param InUniqueId id of the player logging in
@param UrlString URL containing player options (name, etc)
```

<a id="sym-542210"></a>

## ALobbyBeaconHost::ProcessJoinServer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 128 · prototype

```
UE_API bool ALobbyBeaconHost::ProcessJoinServer(ALobbyBeaconClient * ClientActor)
```

[Разбор связанной реализации](symbols-0543.md#sym-542114)

Комментарий исходника

```
Handle a request from a client when they are actually joining the server (needed for keeping player around when lobby beacon disconnects)

@param ClientActor client that is making the request
```

<a id="sym-542211"></a>

## ALobbyBeaconHost::ProcessDisconnect

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 136 · prototype

```
UE_API void ALobbyBeaconHost::ProcessDisconnect(ALobbyBeaconClient * ClientActor)
```

[Разбор связанной реализации](symbols-0543.md#sym-542115)

Комментарий исходника

```
Handle a request to disconnect a given client from the lobby beacon
Notifies the owning beacon host to do its own cleanup

@param ClientActor client that is making the request
```

<a id="sym-542212"></a>

## ALobbyBeaconHost::ProcessKickPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 147 · prototype

```
UE_API bool ALobbyBeaconHost::ProcessKickPlayer(ALobbyBeaconClient * Instigator,const FUniqueNetIdRepl & PlayerToKick,const FText & Reason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542116)

Комментарий исходника

```
Handle a request from a client to kick another player (may not succeed)

@param Instigator player making the request
@param PlayerToKick id of the player to kick
@param Reason reason for the kick

@return true if the player was kicked, false if not
```

<a id="sym-542213"></a>

## ALobbyBeaconHost::HandlePlayerLogin

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconHost.h, строка 158 · prototype

```
UE_API ALobbyBeaconPlayerState * ALobbyBeaconHost::HandlePlayerLogin(ALobbyBeaconClient * ClientActor,const FUniqueNetIdRepl & InUniqueId,const FString & Options)
```

[Разбор связанной реализации](symbols-0543.md#sym-542109)

Комментарий исходника

```
Handle a player logging in via the host beacon

@param ClientActor client that is making the request
@param InUniqueId unique id of the player
@param Options game options passed in by the client at login

@return new player state object for the logged in player, null if there was any failure
```

<a id="sym-542214"></a>

## ALobbyBeaconPlayerState::PostInitializeComponents

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconPlayerState.h, строка 24 · prototype

```
UE_API void ALobbyBeaconPlayerState::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0543.md#sym-542122)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-542215"></a>

## ALobbyBeaconPlayerState::IsNetRelevantFor

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconPlayerState.h, строка 25 · prototype

```
UE_API bool ALobbyBeaconPlayerState::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542124)

<a id="sym-542216"></a>

## ALobbyBeaconPlayerState::IsValid

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconPlayerState.h, строка 29 · prototype

```
UE_API bool ALobbyBeaconPlayerState::IsValid() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542125)

Комментарий исходника

```
@return true if this data structure is valid
```

<a id="sym-542217"></a>

## ALobbyBeaconPlayerState::DECLARE_EVENT_OneParam

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconPlayerState.h, строка 56 · prototype

```
ALobbyBeaconPlayerState::DECLARE_EVENT_OneParam(ALobbyBeaconPlayerState,FOnPlayerStateChanged,const FUniqueNetIdRepl &)
```

Явное объявление · строки 56–56

```
Объявляет событие. Аргументы объявления — (ALobbyBeaconPlayerState,FOnPlayerStateChanged,const FUniqueNetIdRepl &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-542218"></a>

## ALobbyBeaconPlayerState::OnUniqueIdReplicated

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconPlayerState.h, строка 59 · function

```
FOnPlayerStateChanged & ALobbyBeaconPlayerState::OnUniqueIdReplicated()
```

Границы Ctags · строки 59–59

```
59 Возвращает UniqueIdReplicatedEvent
```

<a id="sym-542219"></a>

## ALobbyBeaconPlayerState::OnPlayerStateChanged

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconPlayerState.h, строка 61 · function

```
FOnPlayerStateChanged & ALobbyBeaconPlayerState::OnPlayerStateChanged()
```

Границы Ctags · строки 61–61

```
61 Возвращает PlayerStateChangedEvent
```

<a id="sym-542220"></a>

## ALobbyBeaconPlayerState::OnPartyOwnerChanged

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconPlayerState.h, строка 63 · function

```
FOnPlayerStateChanged & ALobbyBeaconPlayerState::OnPartyOwnerChanged()
```

Границы Ctags · строки 63–63

```
63 Возвращает PartyOwnerChangedEvent
```

<a id="sym-542221"></a>

## ALobbyBeaconPlayerState::OnRep_UniqueId

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconPlayerState.h, строка 69 · prototype

```
UE_API void ALobbyBeaconPlayerState::OnRep_UniqueId()
```

[Разбор связанной реализации](symbols-0543.md#sym-542126)

Комментарий исходника

```
Unique Id has replicated
```

<a id="sym-542222"></a>

## ALobbyBeaconPlayerState::OnRep_PartyOwner

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconPlayerState.h, строка 73 · prototype

```
UE_API void ALobbyBeaconPlayerState::OnRep_PartyOwner()
```

[Разбор связанной реализации](symbols-0543.md#sym-542127)

Комментарий исходника

```
Party owner has changed
```

<a id="sym-542223"></a>

## ALobbyBeaconPlayerState::OnRep_InLobby

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconPlayerState.h, строка 77 · prototype

```
UE_API void ALobbyBeaconPlayerState::OnRep_InLobby()
```

[Разбор связанной реализации](symbols-0543.md#sym-542128)

Комментарий исходника

```
Player has joined or left the lobby
```

<a id="sym-542224"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnLobbyStarted)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLobbyStarted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-542225"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 34 · prototype

```
FOnLobbyWaitingForPlayersUpdate DECLARE_MULTICAST_DELEGATE_OneParam(FOnPlayerLobbyStateChanged,ALobbyBeaconPlayerState *)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlayerLobbyStateChanged,ALobbyBeaconPlayerState *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-542226"></a>

## FLobbyPlayerStateActorInfo::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 42 · function

```
FLobbyPlayerStateActorInfo::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 42–49

```
49 Пустое тело функции.
```

<a id="sym-542227"></a>

## FLobbyPlayerStateActorInfo::FLobbyPlayerStateActorInfo

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 51 · function

```
FLobbyPlayerStateActorInfo::FLobbyPlayerStateActorInfo(ALobbyBeaconPlayerState * InPlayerState)
```

AST · строки 51–53

```
51 Инициализирует — : LobbyPlayerState(InPlayerState)
53 Пустое тело функции.
```

<a id="sym-542228"></a>

## FLobbyPlayerStateActorInfo::PreReplicatedRemove

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 60 · prototype

```
void FLobbyPlayerStateActorInfo::PreReplicatedRemove(const FLobbyPlayerStateInfoArray & InArraySerializer)
```

[Разбор связанной реализации](symbols-0543.md#sym-542129)

Комментарий исходника

```
Player state removal
```

<a id="sym-542229"></a>

## FLobbyPlayerStateActorInfo::PostReplicatedAdd

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 67 · prototype

```
void FLobbyPlayerStateActorInfo::PostReplicatedAdd(const FLobbyPlayerStateInfoArray & InArraySerializer)
```

[Разбор связанной реализации](symbols-0543.md#sym-542130)

Комментарий исходника

```
Player state additions 
This may only be a notification that the array is growing and the actor data 
isn't available yet, in which case the actual element will be null
```

<a id="sym-542230"></a>

## FLobbyPlayerStateActorInfo::PostReplicatedChange

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 75 · prototype

```
void FLobbyPlayerStateActorInfo::PostReplicatedChange(const FLobbyPlayerStateInfoArray & InArraySerializer)
```

[Разбор связанной реализации](symbols-0543.md#sym-542131)

Комментарий исходника

```
Player state element has changed
In this specific case only happens when the actor pointer is set.
This should only occur if the player state actor was already 
serialized to the client at the time of the PostReplicatedAdd call
```

<a id="sym-542231"></a>

## FLobbyPlayerStateInfoArray::GENERATED_USTRUCT_BODY

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 82 · function

```
FLobbyPlayerStateInfoArray::GENERATED_USTRUCT_BODY()
```

Границы Ctags · строки 82–88

```
87 Возвращает FFastArraySerializer::FastArrayDeltaSerialize<FLobbyPlayerStateActorInfo, FLobbyPlayerStateInfoArray>(Players, DeltaParms, *this)
```

<a id="sym-542232"></a>

## FLobbyPlayerStateInfoArray::AddPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 98 · prototype

```
ALobbyBeaconPlayerState * FLobbyPlayerStateInfoArray::AddPlayer(const FText & PlayerName,const FUniqueNetIdRepl & UniqueId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542132)

Комментарий исходника

```
Create and replicate the appropriate player state for the new player

@param PlayerName display name of new player
@param UniqueId unique id of the new player

@return player state representation of the new player
```

<a id="sym-542233"></a>

## FLobbyPlayerStateInfoArray::RemovePlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 105 · prototype

```
void FLobbyPlayerStateInfoArray::RemovePlayer(const FUniqueNetIdRepl & UniqueId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542133)

Комментарий исходника

```
Remove an existing player from the lobby

@param UniqueId unique id of the player to remove
```

<a id="sym-542234"></a>

## FLobbyPlayerStateInfoArray::GetPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 114 · prototype

```
ALobbyBeaconPlayerState * FLobbyPlayerStateInfoArray::GetPlayer(const FUniqueNetIdRepl & UniqueId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542134)

Комментарий исходника

```
Get an existing player

@param UniqueId unique id for the player of interest

@return player state representation of an existing player
```

<a id="sym-542235"></a>

## FLobbyPlayerStateInfoArray::GetPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 123 · prototype

```
ALobbyBeaconPlayerState * FLobbyPlayerStateInfoArray::GetPlayer(const AOnlineBeaconClient * ClientActor)
```

[Разбор связанной реализации](symbols-0543.md#sym-542135)

Комментарий исходника

```
Get an existing player

@param ClientActor beacon actor for the player of interest

@return player state representation of an existing player
```

<a id="sym-542236"></a>

## FLobbyPlayerStateInfoArray::GetAllPlayers

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 130 · function

```
TArray<FLobbyPlayerStateActorInfo> & FLobbyPlayerStateInfoArray::GetAllPlayers()
```

Границы Ctags · строки 130–130

```
130 Возвращает Players
```

<a id="sym-542237"></a>

## FLobbyPlayerStateInfoArray::GetAllPlayers

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 131 · function

```
const TArray<FLobbyPlayerStateActorInfo> & FLobbyPlayerStateInfoArray::GetAllPlayers() const
```

Границы Ctags · строки 131–131

```
131 Возвращает Players
```

<a id="sym-542238"></a>

## FLobbyPlayerStateInfoArray::GetNumPlayers

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 134 · function

```
int32 FLobbyPlayerStateInfoArray::GetNumPlayers() const
```

Возвращает результат Players.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает Players.Num()
```

<a id="sym-542239"></a>

## FLobbyPlayerStateInfoArray::DumpState

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 139 · prototype

```
void FLobbyPlayerStateInfoArray::DumpState() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542136)

Комментарий исходника

```
Output current state of players to log
```

<a id="sym-542240"></a>

## ALobbyBeaconState::PostInitProperties

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 176 · prototype

```
UE_API void ALobbyBeaconState::PostInitProperties()
```

[Разбор связанной реализации](symbols-0543.md#sym-542138)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-542241"></a>

## ALobbyBeaconState::PostInitializeComponents

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 180 · prototype

```
UE_API void ALobbyBeaconState::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0543.md#sym-542139)

Комментарий исходника

```
~ Begin AActor Interface
```

<a id="sym-542242"></a>

## ALobbyBeaconState::IsNetRelevantFor

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 181 · prototype

```
UE_API bool ALobbyBeaconState::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542140)

<a id="sym-542243"></a>

## ALobbyBeaconState::StartLobby

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 187 · prototype

```
UE_API void ALobbyBeaconState::StartLobby()
```

[Разбор связанной реализации](symbols-0543.md#sym-542143)

Комментарий исходника

```
Start the lobby for incoming players
```

<a id="sym-542244"></a>

## ALobbyBeaconState::StartWaiting

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 192 · prototype

```
UE_API void ALobbyBeaconState::StartWaiting()
```

[Разбор связанной реализации](symbols-0543.md#sym-542142)

Комментарий исходника

```
Start the waiting for other players (first player logged in success)
```

<a id="sym-542245"></a>

## ALobbyBeaconState::RequireFullLobbyToStart

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 199 · prototype

```
UE_API bool ALobbyBeaconState::RequireFullLobbyToStart() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542157)

Комментарий исходника

```
Determines whether the beacon state requires a full game before allowing a lobby to start; False by default

@return Whether the beacon state requires a full game before allowing a lobby to start; False by default
```

<a id="sym-542246"></a>

## ALobbyBeaconState::AddPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 209 · prototype

```
UE_API ALobbyBeaconPlayerState * ALobbyBeaconState::AddPlayer(const FText & PlayerName,const FUniqueNetIdRepl & UniqueId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542150)

Комментарий исходника

```
Create and replicate the appropriate player state for the new player

@param PlayerName display name of new player
@param UniqueId unique id of the new player

@return player state representation of the new player
```

<a id="sym-542247"></a>

## ALobbyBeaconState::RemovePlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 216 · prototype

```
UE_API void ALobbyBeaconState::RemovePlayer(const FUniqueNetIdRepl & UniqueId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542151)

Комментарий исходника

```
Remove an existing player from the lobby

@param UniqueId unique id of the player to remove
```

<a id="sym-542248"></a>

## ALobbyBeaconState::UpdatePartyLeader

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 224 · prototype

```
UE_API void ALobbyBeaconState::UpdatePartyLeader(const FUniqueNetIdRepl & PartyMemberId,const FUniqueNetIdRepl & NewPartyLeaderId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542152)

Комментарий исходника

```
Update the party leader for a given player

@param PartyMemberId player reporting a new party leader
@param NewPartyLeaderId the new party leader
```

<a id="sym-542249"></a>

## ALobbyBeaconState::GetPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 233 · prototype

```
UE_API ALobbyBeaconPlayerState * ALobbyBeaconState::GetPlayer(const FUniqueNetIdRepl & UniqueId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542153)

Комментарий исходника

```
Get an existing player in the lobby

@param UniqueId unique id for the player of interest

@return player state representation of an existing player
```

<a id="sym-542250"></a>

## ALobbyBeaconState::GetPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 242 · prototype

```
UE_API ALobbyBeaconPlayerState * ALobbyBeaconState::GetPlayer(const FString & UniqueId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542155)

Комментарий исходника

```
Get an existing player in the lobby

@param UniqueId unique id for the player of interest passed as string

@return player state representation of an existing player
```

<a id="sym-542251"></a>

## ALobbyBeaconState::GetPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 251 · prototype

```
UE_API ALobbyBeaconPlayerState * ALobbyBeaconState::GetPlayer(const AOnlineBeaconClient * ClientActor)
```

[Разбор связанной реализации](symbols-0543.md#sym-542154)

Комментарий исходника

```
Get an existing player in the lobby

@param ClientActor beacon actor for the player of interest

@return player state representation of an existing player
```

<a id="sym-542252"></a>

## ALobbyBeaconState::OnPlayerLobbyStateAdded

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 254 · function

```
FOnPlayerLobbyStateChanged & ALobbyBeaconState::OnPlayerLobbyStateAdded()
```

Границы Ctags · строки 254–254

```
254 Возвращает PlayerLobbyStateAdded
```

<a id="sym-542253"></a>

## ALobbyBeaconState::OnPlayerLobbyStateRemoved

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 257 · function

```
FOnPlayerLobbyStateChanged & ALobbyBeaconState::OnPlayerLobbyStateRemoved()
```

Границы Ctags · строки 257–257

```
257 Возвращает PlayerLobbyStateRemoved
```

<a id="sym-542254"></a>

## ALobbyBeaconState::OnLobbyStarted

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 260 · function

```
FOnLobbyStarted & ALobbyBeaconState::OnLobbyStarted()
```

Границы Ctags · строки 260–260

```
260 Возвращает LobbyStarted
```

<a id="sym-542255"></a>

## ALobbyBeaconState::OnLobbyWaitingForPlayersUpdate

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 263 · function

```
FOnLobbyWaitingForPlayersUpdate & ALobbyBeaconState::OnLobbyWaitingForPlayersUpdate()
```

Границы Ctags · строки 263–263

```
263 Возвращает LobbyWaitingForPlayersUpdate
```

<a id="sym-542256"></a>

## ALobbyBeaconState::HasLobbyStarted

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 266 · function

```
bool ALobbyBeaconState::HasLobbyStarted() const
```

AST · строки 266–266

```
266 Возвращает bLobbyStarted
```

<a id="sym-542257"></a>

## ALobbyBeaconState::GetNumPlayers

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 269 · function

```
int32 ALobbyBeaconState::GetNumPlayers() const
```

Возвращает результат Players.GetNumPlayers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает Players.GetNumPlayers()
```

<a id="sym-542258"></a>

## ALobbyBeaconState::GetMaxPlayers

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 272 · function

```
int32 ALobbyBeaconState::GetMaxPlayers() const
```

AST · строки 272–272

```
272 Возвращает MaxPlayers
```

<a id="sym-542259"></a>

## ALobbyBeaconState::DumpState

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 277 · prototype

```
UE_API void ALobbyBeaconState::DumpState() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542156)

Комментарий исходника

```
Output current state of lobby to log
```

<a id="sym-542260"></a>

## ALobbyBeaconState::OnRep_LobbyStarted

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 306 · prototype

```
UE_API void ALobbyBeaconState::OnRep_LobbyStarted()
```

[Разбор связанной реализации](symbols-0543.md#sym-542144)

Комментарий исходника

```
Handle the lobby starting
```

<a id="sym-542261"></a>

## ALobbyBeaconState::OnRep_WaitForPlayersTimeRemaining

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 310 · prototype

```
UE_API void ALobbyBeaconState::OnRep_WaitForPlayersTimeRemaining()
```

[Разбор связанной реализации](symbols-0543.md#sym-542145)

Комментарий исходника

```
Handle notification of time left to wait for lobby to start
```

<a id="sym-542262"></a>

## ALobbyBeaconState::CreateNewPlayer

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 335 · prototype

```
UE_API ALobbyBeaconPlayerState * ALobbyBeaconState::CreateNewPlayer(const FText & PlayerName,const FUniqueNetIdRepl & UniqueId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542149)

Комментарий исходника

```
Create a new player for this lobby beacon state

@param PlayerName name of the player
@param UniqueId uniqueid of the player

@return new player state actor or nullptr if the player should be disconnected
```

<a id="sym-542263"></a>

## ALobbyBeaconState::OneSecTick

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 338 · prototype

```
UE_API void ALobbyBeaconState::OneSecTick()
```

[Разбор связанной реализации](symbols-0543.md#sym-542146)

Комментарий исходника

```
One sec tick function to handle countdowns
```

<a id="sym-542264"></a>

## ALobbyBeaconState::OnPreLobbyStartedTickInternal

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 345 · prototype

```
UE_API void ALobbyBeaconState::OnPreLobbyStartedTickInternal(double DeltaTime)
```

[Разбор связанной реализации](symbols-0543.md#sym-542147)

Комментарий исходника

```
Internal helper function called as part of OneSecTick if the lobby hasn't been started yet

@param DeltaTime	Time slice since last tick
```

<a id="sym-542265"></a>

## ALobbyBeaconState::OnPostLobbyStartedTickInternal

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyBeaconState.h, строка 352 · prototype

```
UE_API void ALobbyBeaconState::OnPostLobbyStartedTickInternal(double DeltaTime)
```

[Разбор связанной реализации](symbols-0543.md#sym-542148)

Комментарий исходника

```
Internal helper function called as part of OneSecTick if the lobby has been started already

@Param DeltaTime	Time slice since last tick
```

<a id="sym-542266"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyModule.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLobby,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logging related to parties
```

<a id="sym-542267"></a>

## FLobbyModule::Get

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyModule.h, строка 31 · function

```
FLobbyModule & FLobbyModule::Get()
```

Границы Ctags · строки 31–34

```
33 Возвращает FModuleManager::LoadModuleChecked<FLobbyModule>("Lobby")
```

<a id="sym-542268"></a>

## FLobbyModule::IsAvailable

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyModule.h, строка 41 · function

```
bool FLobbyModule::IsAvailable()
```

AST · строки 41–44

```
43 Возвращает FModuleManager::Get().IsModuleLoaded("Lobby")
```

<a id="sym-542269"></a>

## FLobbyModule::StartupModule

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyModule.h, строка 54 · prototype

```
void FLobbyModule::StartupModule()
```

[Разбор связанной реализации](symbols-0543.md#sym-542160)

Комментарий исходника

```
Called when lobby module is loaded
Initialize platform specific parts of Lobby handling
```

<a id="sym-542270"></a>

## FLobbyModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/Lobby/Public/LobbyModule.h, строка 60 · prototype

```
void FLobbyModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0543.md#sym-542161)

Комментарий исходника

```
Called when lobby module is unloaded
Shutdown platform specific parts of Lobby handling
```

<a id="sym-542271"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(LogLoginFlow)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-542272"></a>

## FLoginFlowManager::FLoginFlowManager

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 54 · function

```
FLoginFlowManager::FLoginFlowManager()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-542273"></a>

## FLoginFlowManager::~FLoginFlowManager

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 58 · function

```
FLoginFlowManager::~FLoginFlowManager()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает Reset()
```

<a id="sym-542274"></a>

## FLoginFlowManager::Reset

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 63 · function

```
void FLoginFlowManager::Reset()
```

AST · строки 63–98

```
66 Если (PendingLogin.IsValid())
68   Вызывает PendingLogin->OnPopupDismissed.ExecuteIfBound()
69   Записывает в PendingLogin значение nullptr
72 Если (PendingAccountCreation.IsValid())
74   Вызывает PendingAccountCreation->OnPopupDismissed.ExecuteIfBound()
75   Записывает в PendingAccountCreation значение nullptr
78 Перебор — for (auto& OnlineParamPair : OnlineSubsystemsMap)
80   Объявляет — FOnlineParams& OnlineParams = OnlineParamPair.Value;
81   Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get(OnlineParams.OnlineIdentifier);
82   Если (OnlineSub != nullptr)
84     Объявляет — IOnlineExternalUIPtr OnlineExternalUI = OnlineSub->GetExternalUIInterface();
85     Объявляет — IOnlineIdentityPtr OnlineIdentity = OnlineSub->GetIdentityInterface();
86     Если (OnlineExternalUI.IsValid())
88       Вызывает OnlineExternalUI->ClearOnLoginFlowUIRequiredDelegate_Handle(OnlineParams.LoginFlowUIRequiredDelegateHandle)
89       Вызывает OnlineExternalUI->ClearOnCreateAccountFlowUIRequiredDelegate_Handle(OnlineParams.AccountCreationFlowUIRequiredDelegateHandle)
91     Если (OnlineIdentity.IsValid())
93       Вызывает OnlineIdentity->ClearOnLoginFlowLogoutDelegate_Handle(OnlineParams.LoginFlowLogoutDelegateHandle)
97 Вызывает OnlineSubsystemsMap.Empty()
```

<a id="sym-542275"></a>

## FLoginFlowManager::AddLoginFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 100 · function

```
bool FLoginFlowManager::AddLoginFlow(FName OnlineIdentifier,const FOnDisplayPopup & InPopupDelegate,const FOnDisplayPopup & InCreationFlowPopupDelegate,bool bPersistCookies,bool bConsumeInput)
```

AST · строки 100–144

```
102 Объявляет — bool bSuccess = false;
104 Объявляет — FOnlineParams* Params = OnlineSubsystemsMap.Find(OnlineIdentifier);
105 Если (Params == nullptr)
107   Объявляет — IOnlineSubsystem* OnlineSub = IOnlineSubsystem::Get(OnlineIdentifier);
108   Если (OnlineSub != nullptr)
111     Объявляет — IOnlineIdentityPtr OnlineIdentity = OnlineSub->GetIdentityInterface();
112     Объявляет — IOnlineExternalUIPtr OnlineExternalUI = OnlineSub->GetExternalUIInterface();
113     Если (OnlineIdentity.IsValid() && OnlineExternalUI.IsValid())
115       Объявляет — FString ContextName = FString::Printf(TEXT("LoginFlowContext_%s"), *OnlineIdentifier.ToString());
117       Объявляет — FOnlineParams& NewParams = OnlineSubsystemsMap.Add(OnlineIdentifier);
118       Записывает в NewParams.OnlineIdentifier значение OnlineIdentifier
119       Записывает в NewParams.OnLoginFlowPopup значение InPopupDelegate
120       Записывает в NewParams.OnAccountCreationFlowPopup значение InCreationFlowPopupDelegate
121       Записывает в NewParams.BrowserContextSettings значение MakeShared<FBrowserContextSettings>(ContextName)
122       Записывает в NewParams.BrowserContextSettings->bPersistSessionCookies значение bPersistCookies
123       Записывает в NewParams.bRegisteredContext значение false
124       Записывает в NewParams.bConsumeInput значение bConsumeInput
126       Записывает в NewParams.LoginFlowLogoutDelegateHandle значение OnlineIdentity->AddOnLoginFlowLogoutDelegate_Handle(FOnLoginFlowLogoutDelegate::CreateSP(this, &FLoginFlowManager::OnLoginFlowLogout, OnlineIdentifier))
128       Записывает в NewParams.LoginFlowUIRequiredDelegateHandle значение OnlineExternalUI->AddOnLoginFlowUIRequiredDelegate_Handle(FOnLoginFlowUIRequiredDelegate::CreateSP(this, &FLoginFlowManager::OnLoginFlowStarted, OnlineIdentifier))
129       Записывает в NewParams.AccountCreationFlowUIRequiredDelegateHandle значение OnlineExternalUI->AddOnCreateAccountFlowUIRequiredDelegate_Handle(FOnCreateAccountFlowUIRequiredDelegate::CreateSP(this, &FLoginFlowManager::OnAccountCreationFlowStarted, OnlineIdentifier))
130       Записывает в bSuccess значение true
133   Иначе
135     Вызывает UE_LOGF(LogLoginFlow, Warning, "No OSS specified. Login flow will be disabled.")
138 Иначе
140   Вызывает UE_LOGF(LogLoginFlow, Warning, "OSS already registered, skipping [%ls]", *OnlineIdentifier.ToString())
143 Возвращает bSuccess
```

<a id="sym-542276"></a>

## FLoginFlowManager::RegisterBrowserContext

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 146 · function

```
void FLoginFlowManager::RegisterBrowserContext(FOnlineParams * Params)
```

AST · строки 146–169

```
148 Если (!Params->bRegisteredContext)
150   Объявляет — IWebBrowserSingleton* WebBrowserSingleton = IWebBrowserModule::Get().GetSingleton();
151   Ветка препроцессора — #if !UE_BUILD_SHIPPING
152     Вызывает WebBrowserSingleton->SetDevToolsShortcutEnabled(true)
154   Если (Params->BrowserContextSettings->bPersistSessionCookies)
157     Объявляет — FString CachePath(FPaths::Combine(WebBrowserSingleton->ApplicationCacheDir(), TEXT("webcache")));
158     Записывает в CachePath значение FPaths::ConvertRelativePathToFull(CachePath)
159     Записывает в Params->BrowserContextSettings->CookieStorageLocation значение CachePath
162   Если (!WebBrowserSingleton->RegisterContext(*Params->BrowserContextSettings))
164     Вызывает UE_LOGF(LogLoginFlow, Warning, "Failed to register context in web browser singleton for %ls", *Params->BrowserContextSettings->Id)
167   Записывает в Params->bRegisteredContext значение true
```

<a id="sym-542277"></a>

## FLoginFlowManager::HasLoginFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 171 · function

```
bool FLoginFlowManager::HasLoginFlow(FName OnlineIdentifier)
```

AST · строки 171–174

```
173 Возвращает OnlineSubsystemsMap.Find(OnlineIdentifier) != nullptr
```

<a id="sym-542278"></a>

## FLoginFlowManager::OnLoginFlowStarted

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 176 · function

```
void FLoginFlowManager::OnLoginFlowStarted(const FString & RequestedURL,const FOnLoginRedirectURL & OnRedirectURL,const FOnLoginFlowComplete & OnLoginFlowComplete,bool & bOutShouldContinueLogin,FName InOnlineIdentifier)
```

AST · строки 176–241

```
178 Записывает в bOutShouldContinueLogin значение false
180 Объявляет — FOnlineParams* Params = OnlineSubsystemsMap.Find(InOnlineIdentifier);
181 Если (Params)
184   Если (IsFlowInProgress())
186     Вызывает UE_LOGF(LogLoginFlow, Error, "Simultaneous login flows not supported")
187     Завершает вызов без значения
191   Если (!Params->OnLoginFlowPopup.IsBound())
193     Вызывает UE_LOGF(LogLoginFlow, Error, "Login did not have display code bound to OnLoginFlowStarted.")
194     Завершает вызов без значения
197   Записывает в bOutShouldContinueLogin значение true
199   Вызывает RegisterBrowserContext(Params)
202   Записывает в PendingLogin значение MakeUnique<FLoginFlowProperties>()
203   Записывает в PendingLogin->InstanceId значение FGuid::NewGuid().ToString()
204   Записывает в PendingLogin->OnRedirectURL значение OnRedirectURL
205   Записывает в PendingLogin->OnComplete значение OnLoginFlowComplete
206   Записывает в PendingLogin->bIsDisplayed значение false
209   Вызывает SAssignNew(PendingLogin->PopupHolder, SBox)
212   Записывает в PendingLogin->OnPopupDismissed значение Params->OnLoginFlowPopup.Execute(PendingLogin->PopupHolder.ToSharedRef())
215   Объявляет — ILoginFlowModule::FCreateSettings CreateSettings;
216   Записывает в CreateSettings.Url значение RequestedURL
217   Записывает в CreateSettings.bConsumeInput значение Params->bConsumeInput
218   Записывает в CreateSettings.BrowserContextSettings значение Params->BrowserContextSettings
221   Записывает в CreateSettings.CloseCallback значение FOnLoginFlowRequestClose::CreateSP(this, &FLoginFlowManager::OnLoginFlow_Close, PendingLogin->InstanceId)
222   Записывает в CreateSettings.ErrorCallback значение FOnLoginFlowError::CreateSP(this, &FLoginFlowManager::OnLoginFlow_Error, PendingLogin->InstanceId)
223   Записывает в CreateSettings.RedirectCallback значение FOnLoginFlowRedirectURL::CreateSP(this, &FLoginFlowManager::OnLoginFlow_RedirectURL, PendingLogin->InstanceId)
224   Объявляет — TSharedRef<SWidget> LoginFlowWidget = ILoginFlowModule::Get().CreateLoginFlowWidget(CreateSettings);
227   Если (PendingLogin.IsValid())
230     Вызывает PendingLogin->PopupHolder->SetContent(LoginFlowWidget)
231     Записывает в PendingLogin->bIsDisplayed значение true
234     Вызывает FSlateApplication::Get().SetKeyboardFocus(LoginFlowWidget, EFocusCause::SetDirectly)
237 Иначе
239   Вызывает UE_LOGF(LogLoginFlow, Error, "Online platform requesting login flow not registered [%ls]", *InOnlineIdentifier.ToString())
```

<a id="sym-542279"></a>

## FLoginFlowManager::OnLoginFlow_Error

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 243 · function

```
void FLoginFlowManager::OnLoginFlow_Error(ELoginFlowErrorResult ErrorType,const FString & ErrorInfo,FString InstanceId)
```

AST · строки 243–268

```
245 Если (!PendingLogin.IsValid() || PendingLogin->InstanceId != InstanceId)
248   Завершает вызов без значения
251 Объявляет — FString ErrorString = ErrorInfo;
252 Если (ErrorString.IsEmpty())
255   Выбор ветви — switch (ErrorType)
257     Ветка ELoginFlowErrorResult::LoadFail
258       Записывает в ErrorString значение PendingLogin->bIsDisplayed ? LOGIN_PAGELOADFAILED : LOGIN_CEFLOADFAILED
259       Выходит из ближайшего цикла или switch — break;
260     Ветка default
261       Записывает в ErrorString значение LOGIN_ERROR_UNKNOWN
262       Выходит из ближайшего цикла или switch — break;
266 Вызывает PendingLogin->Result.Error.SetFromErrorCode(ErrorString)
267 Вызывает FinishLogin()
```

<a id="sym-542280"></a>

## FLoginFlowManager::OnLoginFlow_Close

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 270 · function

```
void FLoginFlowManager::OnLoginFlow_Close(const FString & CloseInfo,FString InstanceId)
```

AST · строки 270–280

```
272 Если (!PendingLogin.IsValid() || PendingLogin->InstanceId != InstanceId)
275   Завершает вызов без значения
278 Вызывает PendingLogin->Result.Error.SetFromErrorCode(CloseInfo)
279 Вызывает FinishLogin()
```

<a id="sym-542281"></a>

## FLoginFlowManager::OnLoginFlow_RedirectURL

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 282 · function

```
bool FLoginFlowManager::OnLoginFlow_RedirectURL(const FString & RedirectURL,FString InstanceId)
```

AST · строки 282–298

```
284 Если (!PendingLogin.IsValid() || PendingLogin->InstanceId != InstanceId)
286   Возвращает false
289 Объявляет — FLoginFlowResult Result = PendingLogin->OnRedirectURL.Execute(RedirectURL);
290 Если (Result.IsComplete())
292   Записывает в PendingLogin->Result значение Result
293   Вызывает FinishLogin()
294   Возвращает true
297 Возвращает false
```

<a id="sym-542282"></a>

## FLoginFlowManager::CancelLoginFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 300 · function

```
void FLoginFlowManager::CancelLoginFlow()
```

AST · строки 300–309

```
302 Если (!PendingLogin.IsValid() || PendingLogin->Result.IsComplete())
304   Завершает вызов без значения
307 Вызывает PendingLogin->Result.Error.SetFromErrorCode(LOGIN_CANCELLED)
308 Вызывает FinishLogin()
```

<a id="sym-542283"></a>

## FLoginFlowManager::FinishLogin

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 311 · function

```
void FLoginFlowManager::FinishLogin()
```

AST · строки 311–328

```
313 Вызывает check(PendingLogin.IsValid())
315 Если (!PendingLogin->Result.Error.WasSuccessful())
317   Вызывает UE_LOGF(LogLoginFlow, Warning, "Login Flow failed with error: %ls", *PendingLogin->Result.Error.ToLogString())
321 Вызывает PendingLogin->OnComplete.ExecuteIfBound(PendingLogin->Result)
324 Вызывает PendingLogin->OnPopupDismissed.ExecuteIfBound()
327 Вызывает PendingLogin.Reset()
```

<a id="sym-542284"></a>

## FLoginFlowManager::OnAccountCreationFlow_Error

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 331 · function

```
void FLoginFlowManager::OnAccountCreationFlow_Error(ELoginFlowErrorResult ErrorType,const FString & ErrorInfo,FString InstanceId)
```

AST · строки 331–356

```
333 Если (!PendingAccountCreation.IsValid() || PendingAccountCreation->InstanceId != InstanceId)
336   Завершает вызов без значения
339 Объявляет — FString ErrorString = ErrorInfo;
340 Если (ErrorString.IsEmpty())
343   Выбор ветви — switch (ErrorType)
345     Ветка ELoginFlowErrorResult::LoadFail
346       Записывает в ErrorString значение PendingAccountCreation->bIsDisplayed ? LOGIN_PAGELOADFAILED : LOGIN_CEFLOADFAILED
347       Выходит из ближайшего цикла или switch — break;
348     Ветка default
349       Записывает в ErrorString значение LOGIN_ERROR_UNKNOWN
350       Выходит из ближайшего цикла или switch — break;
354 Вызывает PendingAccountCreation->Result.Error.SetFromErrorCode(ErrorString)
355 Вызывает FinishAccountCreation()
```

<a id="sym-542285"></a>

## FLoginFlowManager::OnAccountCreationFlow_Close

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 358 · function

```
void FLoginFlowManager::OnAccountCreationFlow_Close(const FString & CloseInfo,FString InstanceId)
```

AST · строки 358–368

```
360 Если (!PendingAccountCreation.IsValid() || PendingAccountCreation->InstanceId != InstanceId)
363   Завершает вызов без значения
366 Вызывает PendingAccountCreation->Result.Error.SetFromErrorCode(CloseInfo)
367 Вызывает FinishAccountCreation()
```

<a id="sym-542286"></a>

## FLoginFlowManager::OnAccountCreationFlow_RedirectURL

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 370 · function

```
bool FLoginFlowManager::OnAccountCreationFlow_RedirectURL(const FString & RedirectURL,FString InstanceId)
```

AST · строки 370–386

```
372 Если (!PendingAccountCreation.IsValid() || PendingAccountCreation->InstanceId != InstanceId)
374   Возвращает false
377 Объявляет — FLoginFlowResult Result = PendingAccountCreation->OnRedirectURL.Execute(RedirectURL);
378 Если (Result.IsComplete())
380   Записывает в PendingAccountCreation->Result значение Result
381   Вызывает FinishAccountCreation()
382   Возвращает true
385 Возвращает false
```

<a id="sym-542287"></a>

## FLoginFlowManager::OnAccountCreationFlowStarted

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 388 · function

```
void FLoginFlowManager::OnAccountCreationFlowStarted(const FString & RequestedURL,const FOnLoginRedirectURL & OnRedirectURL,const FOnLoginFlowComplete & OnAccountCreationFlowComplete,bool & bOutShouldContinueAccountCreation,FName InOnlineIdentifier)
```

AST · строки 388–452

```
390 Записывает в bOutShouldContinueAccountCreation значение false
392 Объявляет — FOnlineParams* Params = OnlineSubsystemsMap.Find(InOnlineIdentifier);
393 Если (Params)
396   Если (IsFlowInProgress())
398     Вызывает UE_LOGF(LogLoginFlow, Error, "Simultaneous login flows not supported")
399     Завершает вызов без значения
403   Если (!Params->OnAccountCreationFlowPopup.IsBound())
405     Вызывает UE_LOGF(LogLoginFlow, Error, "Account creation did not have display code bound to OnLoginFlowStarted.")
406     Завершает вызов без значения
409   Записывает в bOutShouldContinueAccountCreation значение true
411   Вызывает RegisterBrowserContext(Params)
414   Записывает в PendingAccountCreation значение MakeUnique<FAccountCreationFlowProperties>()
415   Записывает в PendingAccountCreation->InstanceId значение FGuid::NewGuid().ToString()
416   Записывает в PendingAccountCreation->OnRedirectURL значение OnRedirectURL
417   Записывает в PendingAccountCreation->OnComplete значение OnAccountCreationFlowComplete
418   Записывает в PendingAccountCreation->bIsDisplayed значение false
421   Вызывает SAssignNew(PendingAccountCreation->PopupHolder, SBox)
424   Записывает в PendingAccountCreation->OnPopupDismissed значение Params->OnAccountCreationFlowPopup.Execute(PendingAccountCreation->PopupHolder.ToSharedRef())
427   Объявляет — ILoginFlowModule::FCreateSettings CreateSettings;
428   Записывает в CreateSettings.Url значение RequestedURL
429   Записывает в CreateSettings.BrowserContextSettings значение Params->BrowserContextSettings
432   Записывает в CreateSettings.CloseCallback значение FOnLoginFlowRequestClose::CreateSP(this, &FLoginFlowManager::OnAccountCreationFlow_Close, PendingAccountCreation->InstanceId)
433   Записывает в CreateSettings.ErrorCallback значение FOnLoginFlowError::CreateSP(this, &FLoginFlowManager::OnAccountCreationFlow_Error, PendingAccountCreation->InstanceId)
434   Записывает в CreateSettings.RedirectCallback значение FOnLoginFlowRedirectURL::CreateSP(this, &FLoginFlowManager::OnAccountCreationFlow_RedirectURL, PendingAccountCreation->InstanceId)
435   Объявляет — TSharedRef<SWidget> AccountCreationFlowWidget = ILoginFlowModule::Get().CreateLoginFlowWidget(CreateSettings);
438   Если (PendingAccountCreation.IsValid())
441     Вызывает PendingAccountCreation->PopupHolder->SetContent(AccountCreationFlowWidget)
442     Записывает в PendingAccountCreation->bIsDisplayed значение true
445     Вызывает FSlateApplication::Get().SetKeyboardFocus(AccountCreationFlowWidget, EFocusCause::SetDirectly)
448 Иначе
450   Вызывает UE_LOGF(LogLoginFlow, Error, "Online platform requesting account creation flow not registered [%ls]", *InOnlineIdentifier.ToString())
```

<a id="sym-542288"></a>

## FLoginFlowManager::CancelAccountCreationFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 454 · function

```
void FLoginFlowManager::CancelAccountCreationFlow()
```

AST · строки 454–463

```
456 Если (!PendingAccountCreation.IsValid() || PendingAccountCreation->Result.IsComplete())
458   Завершает вызов без значения
461 Вызывает PendingAccountCreation->Result.Error.SetFromErrorCode(LOGIN_CANCELLED)
462 Вызывает FinishAccountCreation()
```

<a id="sym-542289"></a>

## FLoginFlowManager::FinishAccountCreation

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 465 · function

```
void FLoginFlowManager::FinishAccountCreation()
```

AST · строки 465–482

```
467 Вызывает check(PendingAccountCreation.IsValid())
469 Если (!PendingAccountCreation->Result.Error.WasSuccessful())
471   Вызывает UE_LOGF(LogLoginFlow, Warning, "Account Creation Flow failed with error: %ls", *PendingAccountCreation->Result.Error.ToLogString())
475 Вызывает PendingAccountCreation->OnComplete.ExecuteIfBound(PendingAccountCreation->Result)
478 Вызывает PendingAccountCreation->OnPopupDismissed.ExecuteIfBound()
481 Вызывает PendingAccountCreation.Reset()
```

<a id="sym-542290"></a>

## FLoginFlowManager::OnLoginFlowLogout

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowManager.cpp, строка 484 · function

```
void FLoginFlowManager::OnLoginFlowLogout(const TArray<FString> & LoginDomains,FName InOnlineIdentifier)
```

AST · строки 484–514

```
486 Объявляет — FOnlineParams* Params = OnlineSubsystemsMap.Find(InOnlineIdentifier);
487 Если (Params)
489   Если (LoginDomains.Num() > 0)
491     Объявляет — IWebBrowserSingleton* WebBrowserSingleton = IWebBrowserModule::Get().GetSingleton();
492     Если (WebBrowserSingleton)
494       Объявляет — TOptional<FString> ContextId;
495       Если (Params->BrowserContextSettings.IsValid())
497         Записывает в ContextId значение Params->BrowserContextSettings->Id
499       Объявляет — TSharedPtr<IWebBrowserCookieManager> CookieManager = WebBrowserSingleton->GetCookieManager(ContextId);
500       Если (CookieManager.IsValid())
502         Перебор — for (const FString& LoginDomain : LoginDomains)
504           Вызывает CookieManager->DeleteCookies(LoginDomain)
510 Иначе
512   Вызывает UE_LOGF(LogLoginFlow, Error, "No login flow registered for online subsystem %ls", *InOnlineIdentifier.ToString())
```

<a id="sym-542291"></a>

## FLoginFlowModule::CreateLoginFlowManager

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowModule.cpp, строка 17 · function

```
TSharedPtr<ILoginFlowManager> FLoginFlowModule::CreateLoginFlowManager() const
```

AST · строки 17–20

```
19 Возвращает MakeShared<FLoginFlowManager>()
```

<a id="sym-542292"></a>

## FLoginFlowModule::CreateLoginFlowWidget

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowModule.cpp, строка 22 · function

```
TSharedRef<class SWidget> FLoginFlowModule::CreateLoginFlowWidget(const ILoginFlowModule::FCreateSettings & Settings) const
```

AST · строки 22–43

```
24 Объявляет — TSharedRef<FLoginFlowViewModel> LoginFlowViewModel = FLoginFlowViewModelFactory::Create( Settings.Url, Settings.BrowserContextSettings, Settings.CloseCallback, Settings.ErrorCallback, Settings.RedirectCallback, Settings.bConsumeInput);
32 Объявляет — TSharedPtr<SWidget> LoginFlowWidget = nullptr;
33 Если (Settings.StyleSet)
35   Записывает в LoginFlowWidget значение SNew(SLoginFlow, LoginFlowViewModel).StyleSet(Settings.StyleSet)
37 Иначе
39   Записывает в LoginFlowWidget значение SNew(SLoginFlow, LoginFlowViewModel)
42 Возвращает LoginFlowWidget.ToSharedRef()
```

<a id="sym-542293"></a>

## FLoginFlowModule::StartupModule

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowModule.cpp, строка 50 · function

```
void FLoginFlowModule::StartupModule()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-542294"></a>

## FLoginFlowModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowModule.cpp, строка 54 · function

```
void FLoginFlowModule::ShutdownModule()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-542295"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowModule.cpp, строка 60 · prototype

```
IMPLEMENT_MODULE(FLoginFlowModule,LoginFlow)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-542296"></a>

## FLoginFlowViewModelImpl::~FLoginFlowViewModelImpl

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 16 · function

```
FLoginFlowViewModelImpl::~FLoginFlowViewModelImpl()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-542297"></a>

## FLoginFlowViewModelImpl::GetLoginFlowUrl

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 20 · function

```
FString FLoginFlowViewModelImpl::GetLoginFlowUrl()
```

AST · строки 20–23

```
22 Возвращает LoginFlowStartingUrl
```

<a id="sym-542298"></a>

## FLoginFlowViewModelImpl::HandleRequestClose

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 25 · function

```
void FLoginFlowViewModelImpl::HandleRequestClose(const FString & CloseInfo)
```

Передаёт управление OnRequestClose.ExecuteIfBound с аргументами CloseInfo. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает OnRequestClose.ExecuteIfBound(CloseInfo)
```

<a id="sym-542299"></a>

## FLoginFlowViewModelImpl::HandleLoadError

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 30 · function

```
void FLoginFlowViewModelImpl::HandleLoadError()
```

AST · строки 30–33

```
32 Вызывает OnError.ExecuteIfBound(ELoginFlowErrorResult::LoadFail, TEXT(""))
```

<a id="sym-542300"></a>

## FLoginFlowViewModelImpl::HandleBrowserUrlChanged

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 35 · function

```
bool FLoginFlowViewModelImpl::HandleBrowserUrlChanged(const FText & Url)
```

AST · строки 35–46

```
37 Ветка препроцессора — #if (0) // HandleBeforeBrowse seems to do all that is required atm
39   Если (OnRedirectURL.IsBound())
41     Возвращает OnRedirectURL.Execute(Url.ToString())
45 Возвращает false
```

<a id="sym-542301"></a>

## FLoginFlowViewModelImpl::HandleBeforeBrowse

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 48 · function

```
bool FLoginFlowViewModelImpl::HandleBeforeBrowse(const FString & Url)
```

AST · строки 48–55

```
50 Если (OnRedirectURL.IsBound())
52   Возвращает OnRedirectURL.Execute(Url)
54 Возвращает false
```

<a id="sym-542302"></a>

## FLoginFlowViewModelImpl::HandleNavigation

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 57 · function

```
bool FLoginFlowViewModelImpl::HandleNavigation(const FString & Url)
```

AST с фрагментами · строки 57–63

```
59 Объявляет — bool bHandled = true;
60 Вызывает check(!Url.IsEmpty())
61 Вызывает FPlatformProcess::LaunchURL(*Url, nullptr, nullptr)
62 Возвращает bHandled
```

<a id="sym-542303"></a>

## FLoginFlowViewModelImpl::GetBrowserContextSettings

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 65 · function

```
const TSharedPtr<FBrowserContextSettings> & FLoginFlowViewModelImpl::GetBrowserContextSettings() const
```

Границы Ctags · строки 65–68

```
67 Возвращает BrowserContextSettings
```

<a id="sym-542304"></a>

## FLoginFlowViewModelImpl::ShouldConsumeInput

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 70 · function

```
bool FLoginFlowViewModelImpl::ShouldConsumeInput() const
```

AST · строки 70–73

```
72 Возвращает bConsumeInput
```

<a id="sym-542305"></a>

## FLoginFlowViewModelImpl::FLoginFlowViewModelImpl

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 77 · function

```
FLoginFlowViewModelImpl::FLoginFlowViewModelImpl(const FString & InLoginFlowStartingUrl,const TSharedPtr<FBrowserContextSettings> & InBrowserContextSettings,const FOnLoginFlowRequestClose & InOnRequestClose,const FOnLoginFlowError & InOnError,const FOnLoginFlowRedirectURL & InOnRedirectURL,bool bInConsumeInput)
```

AST · строки 77–90

```
84 Инициализирует — : LoginFlowStartingUrl(InLoginFlowStartingUrl) , BrowserContextSettings(InBrowserContextSettings) , OnRequestClose(InOnRequestClose) , OnError(InOnError) , OnRedirectURL(InOnRedirectURL) , bConsumeInput(bInConsumeInput)
90 Пустое тело функции.
```

<a id="sym-542306"></a>

## FLoginFlowViewModelImpl::Initialize

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 92 · function

```
void FLoginFlowViewModelImpl::Initialize()
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-542307"></a>

## FLoginFlowViewModelFactory::Create

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.cpp, строка 108 · function

```
TSharedRef<FLoginFlowViewModel> FLoginFlowViewModelFactory::Create(const FString & LoginFlowStartingUrl,const TSharedPtr<FBrowserContextSettings> & BrowserContextSettings,const FOnLoginFlowRequestClose & OnRequestClose,const FOnLoginFlowError & OnError,const FOnLoginFlowRedirectURL & OnRedirectURL,bool bConsumeInput)
```

AST · строки 108–126

```
116 Объявляет — TSharedRef< FLoginFlowViewModelImpl > ViewModel = MakeShareable( new FLoginFlowViewModelImpl( LoginFlowStartingUrl, BrowserContextSettings, OnRequestClose, OnError, OnRedirectURL, bConsumeInput));
124 Вызывает ViewModel->Initialize()
125 Возвращает ViewModel
```

<a id="sym-542308"></a>

## FLoginFlowViewModel::~FLoginFlowViewModel

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.h, строка 16 · prototype

```
FLoginFlowViewModel::~FLoginFlowViewModel()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-542309"></a>

## FLoginFlowViewModel::GetLoginFlowUrl

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.h, строка 19 · prototype

```
FString FLoginFlowViewModel::GetLoginFlowUrl()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542310"></a>

## FLoginFlowViewModel::HandleRequestClose

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.h, строка 26 · prototype

```
void FLoginFlowViewModel::HandleRequestClose(const FString & CloseInfo)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542311"></a>

## FLoginFlowViewModel::HandleLoadError

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.h, строка 31 · prototype

```
void FLoginFlowViewModel::HandleLoadError()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542312"></a>

## FLoginFlowViewModel::HandleBrowserUrlChanged

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.h, строка 38 · prototype

```
bool FLoginFlowViewModel::HandleBrowserUrlChanged(const FText & Url)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542313"></a>

## FLoginFlowViewModel::HandleBeforeBrowse

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.h, строка 40 · prototype

```
bool FLoginFlowViewModel::HandleBeforeBrowse(const FString & Url)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542314"></a>

## FLoginFlowViewModel::HandleNavigation

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.h, строка 42 · prototype

```
bool FLoginFlowViewModel::HandleNavigation(const FString & Url)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542315"></a>

## FLoginFlowViewModel::GetBrowserContextSettings

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.h, строка 45 · prototype

```
const TSharedPtr<FBrowserContextSettings> & FLoginFlowViewModel::GetBrowserContextSettings() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542316"></a>

## FLoginFlowViewModel::ShouldConsumeInput

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.h, строка 48 · prototype

```
bool FLoginFlowViewModel::ShouldConsumeInput() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542317"></a>

## FACTORY

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/LoginFlowViewModel.h, строка 51 · prototype

```
FACTORY(TSharedRef<FLoginFlowViewModel>,FLoginFlowViewModel,const FString & HomePage,const TSharedPtr<FBrowserContextSettings> & BrowserContextSettings,const FOnLoginFlowRequestClose & OnRequestClose,const FOnLoginFlowError & OnError,const FOnLoginFlowRedirectURL & OnRedirectURL,const bool bConsumeInput)
```

[Одноимённые определения макроса](macros.md#macro-533)

<a id="sym-542318"></a>

## SLoginFlowImpl::Construct

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 17 · function

```
void SLoginFlowImpl::Construct(const FArguments & InArgs,const TSharedRef<FLoginFlowViewModel> & InViewModel)
```

AST · строки 17–75

```
19 Записывает в bEncounteredError значение false
20 Записывает в bOpenDevTools значение false
21 Записывает в ViewModel значение InViewModel
22 Записывает в StyleSet значение InArgs._StyleSet
24 Объявляет — FString HomeUrl = ViewModel->GetLoginFlowUrl();
26 Вызывает SUserWidget::Construct(SUserWidget::FArguments() [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(BrowserContainer, SOverlay) + SOverlay::Slot() [ SAssignNew(MainBrowser, SWebBrowserView) .ShowErrorMessage(false) .SupportsTransparency(true) .InitialURL(HomeUrl) .BackgroundColor(StyleSet->GetColor("LoginFlow.ContentArea.BackgroundColor").ToFColor(true)) .OnLoadError(this, &SLoginFlowImpl::HandleLoadError) .OnLoadUrl(this, &SLoginFlowImpl::HandleLoadUrl) .OnUrlChanged(this, &SLoginFlowImpl::HandleBrowserUrlChanged) .OnBeforePopup(this, &SLoginFlowImpl::HandleBeforePopup) .OnBeforeNavigation(this, &SLoginFlowImpl::HandleBrowserBeforeBrowse) .OnCreateWindow(this, &SLoginFlowImpl::HandleBrowserCreateWindow) .OnCloseWindow(this, &SLoginFlowImpl::HandleBrowserCloseWindow) .OnShowDialog(this, &SLoginFlowImpl::HandleShowDialog) .OnUnhandledKeyDown(this, &SLoginFlowImpl::HandleKey) .OnUnhandledKeyUp(this, &SLoginFlowImpl::HandleKey) .OnUnhandledKeyChar(this, &SLoginFlowImpl::HandleKeyChar) .ContextSettings(ViewModel->GetBrowserContextSettings().IsValid() ? *ViewModel->GetBrowserContextSettings() : TOptional<FBrowserContextSettings>()) ] ] + SOverlay::Slot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() + SHorizontalBox::Slot() .Padding(0, 50, 70, 0) .VAlign(VAlign_Top) .AutoWidth() [ SNew(SButton) //.ButtonStyle(StyleSet, "LoginFlow.ContentArea.CloseButton") .OnClicked(this, &SLoginFlowImpl::HandleCloseOverlayClicked) .Visibility(this, &SLoginFlowImpl::GetCloseOverlayVisibility) .Cursor(EMouseCursor::Hand) ] ] ])
71 Если (HomeUrl.IsEmpty())
73   Записывает в bEncounteredError значение true
```

<a id="sym-542319"></a>

## SLoginFlowImpl::Tick

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 77 · function

```
void SLoginFlowImpl::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 77–96

```
79 Вызывает check(IsInGameThread())
81 Если (bEncounteredError)
83   Вызывает HandleLoadError()
88 Объявляет — FScopeLock ScopeLock(&NavigationQueueCS);
89 Цикл с условием — while(NavigationQueue.Num())
91   Объявляет — FString Url = NavigationQueue[0];
92   Вызывает NavigationQueue.RemoveAt(0)
93   Вызывает HandleBeforePopup(Url, TEXT(""))
```

<a id="sym-542320"></a>

## SLoginFlowImpl::SupportsKeyboardFocus

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 98 · function

```
bool SLoginFlowImpl::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–101

```
100 Возвращает true
```

<a id="sym-542321"></a>

## SLoginFlowImpl::OnFocusReceived

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 103 · function

```
FReply SLoginFlowImpl::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 103–113

```
105 Объявляет — FReply Reply = FReply::Handled();
107 Если (InFocusEvent.GetCause() != EFocusCause::Cleared)
109   Вызывает Reply.SetUserFocus(MainBrowser.ToSharedRef(), InFocusEvent.GetCause())
112 Возвращает Reply
```

<a id="sym-542322"></a>

## SLoginFlowImpl::OnKeyDown

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 115 · function

```
FReply SLoginFlowImpl::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 115–132

```
117 Если (InKeyEvent.GetKey() == EKeys::Escape)
120   Если (IsShowingOverlay())
122     Вызывает CloseTopOverlayBrowser()
124   Иначе
126     Вызывает ViewModel->HandleRequestClose(TEXT("Escape"))
129   Возвращает FReply::Handled()
131 Возвращает FReply::Unhandled()
```

<a id="sym-542323"></a>

## SLoginFlowImpl::~SLoginFlowImpl

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 134 · function

```
SLoginFlowImpl::~SLoginFlowImpl()
```

AST · строки 134–136

```
135 Пустое тело функции.
```

<a id="sym-542324"></a>

## SLoginFlowImpl::AddWebOverlay

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 140 · function

```
void SLoginFlowImpl::AddWebOverlay(const TSharedRef<SWidget> & Content)
```

AST · строки 140–150

```
142 Если (BrowserContainer.IsValid())
144   Операция — BrowserContainer->AddSlot() .Padding(35.0f) [ Content ]
```

<a id="sym-542325"></a>

## SLoginFlowImpl::IsShowingOverlay

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 152 · function

```
bool SLoginFlowImpl::IsShowingOverlay() const
```

AST · строки 152–156

```
155 Возвращает BrowserContainer->GetNumWidgets() > 1
```

<a id="sym-542326"></a>

## SLoginFlowImpl::RemoveWebOverlay

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 158 · function

```
void SLoginFlowImpl::RemoveWebOverlay(const TSharedRef<SWidget> & Content)
```

AST · строки 158–164

```
160 Если (IsShowingOverlay())
162   Вызывает BrowserContainer->RemoveSlot(Content)
```

<a id="sym-542327"></a>

## SLoginFlowImpl::CloseTopOverlayBrowser

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 166 · function

```
void SLoginFlowImpl::CloseTopOverlayBrowser()
```

AST · строки 166–188

```
168 Если (IsShowingOverlay())
171   Объявляет — const auto BrowserContainerChildren = BrowserContainer->GetChildren();
172   Объявляет — TSharedRef<SWidget> LastSlotWidget = BrowserContainerChildren->GetChildAt(BrowserContainerChildren->Num() - 1);
175   Перебор — for (auto& Kvp : BrowserOverlayWidgets)
177     Объявляет — const TSharedPtr<SWebBrowserView> FoundBrowserViewWidget = Kvp.Value.Pin();
178     Если (FoundBrowserViewWidget.IsValid() && FoundBrowserViewWidget == LastSlotWidget)
180       Объявляет — TSharedPtr<IWebBrowserWindow> WebBrowserWindow = Kvp.Key.Pin();
181       Если (WebBrowserWindow->IsValid() && !WebBrowserWindow->IsClosing())
183         Вызывает WebBrowserWindow->CloseBrowser(false)
```

<a id="sym-542328"></a>

## SLoginFlowImpl::HandleCloseOverlayClicked

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 190 · function

```
FReply SLoginFlowImpl::HandleCloseOverlayClicked()
```

AST · строки 190–194

```
192 Вызывает CloseTopOverlayBrowser()
193 Возвращает FReply::Handled()
```

<a id="sym-542329"></a>

## SLoginFlowImpl::GetCloseOverlayVisibility

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 196 · function

```
EVisibility SLoginFlowImpl::GetCloseOverlayVisibility() const
```

AST · строки 196–199

```
198 Возвращает IsShowingOverlay() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-542330"></a>

## SLoginFlowImpl::HandleBeforePopup

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 202 · function

```
bool SLoginFlowImpl::HandleBeforePopup(FString Url,FString Target)
```

AST · строки 202–232

```
204 Вызывает UE_LOGF(LogLoginFlow, Log, "HandleBeforePopup %ls %ls", *Url, *Target)
207 Если (Url.Contains(TEXT("chrome-devtools")))
209   Записывает в bOpenDevTools значение true
210   Возвращает false
214 Если (!Target.IsEmpty() && !Target.StartsWith("_blank") && !Target.StartsWith("blank"))
218   Возвращает false
222 Если (IsInGameThread())
224   Вызывает ViewModel->HandleNavigation(Url)
226 Иначе
228   Объявляет — FScopeLock ScopeLock(&NavigationQueueCS);
229   Вызывает NavigationQueue.Add(Url)
231 Возвращает true
```

<a id="sym-542331"></a>

## SLoginFlowImpl::HandleLoadError

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 234 · function

```
void SLoginFlowImpl::HandleLoadError()
```

AST · строки 234–240

```
236 Вызывает UE_LOGF(LogLoginFlow, Warning, "HandleLoadError")
238 Вызывает ViewModel->HandleLoadError()
239 Записывает в bEncounteredError значение false
```

<a id="sym-542332"></a>

## SLoginFlowImpl::HandleOverlayBrowserLoadError

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 242 · function

```
void SLoginFlowImpl::HandleOverlayBrowserLoadError(TWeakPtr<IWebBrowserWindow> BrowserWindowPtr)
```

AST · строки 242–253

```
244 Вызывает UE_LOGF(LogLoginFlow, Warning, "HandleOverlayBrowserLoadError")
246 Объявляет — TSharedPtr<IWebBrowserWindow> WebBrowserWindow = BrowserWindowPtr.Pin();
247 Если (WebBrowserWindow->IsValid() && !WebBrowserWindow->IsClosing())
251   Вызывает WebBrowserWindow->CloseBrowser(false)
```

<a id="sym-542333"></a>

## SLoginFlowImpl::HandleLoadUrl

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 255 · function

```
bool SLoginFlowImpl::HandleLoadUrl(const FString & Method,const FString & Url,FString & OutResponse)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 255–259

```
258 Возвращает false
```

<a id="sym-542334"></a>

## SLoginFlowImpl::HandleBrowserUrlChanged

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 261 · function

```
void SLoginFlowImpl::HandleBrowserUrlChanged(const FText & Url)
```

AST · строки 261–271

```
263 Ветка препроцессора — #if (0) // HandleBrowserBeforeBrowse seems to do all that is required atm
265   Объявляет — FString CurrentURL = MainBrowser->GetUrl();
266   Вызывает UE_LOGF(LogLoginFlow, Log, "HandleBrowserUrlChanged Current: %ls New: %ls", *CurrentURL, *Url.ToString())
268   Вызывает ViewModel->HandleBrowserUrlChanged(Url)
```

<a id="sym-542335"></a>

## SLoginFlowImpl::HandleBrowserCloseWindow

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 273 · function

```
bool SLoginFlowImpl::HandleBrowserCloseWindow(const TWeakPtr<IWebBrowserWindow> & BrowserWindowPtr)
```

AST · строки 273–316

```
275 Вызывает UE_LOGF(LogLoginFlow, Log, "HandleBrowserCloseWindow")
277 Объявляет — TSharedPtr<IWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
278 Если (BrowserWindow.IsValid())
280   Если (!BrowserWindow->IsClosing())
283     Вызывает BrowserWindow->CloseBrowser(false)
285   Иначе
288     Объявляет — const TWeakPtr<SWebBrowserView>* FoundBrowserViewWidgetPtr = BrowserOverlayWidgets.Find(BrowserWindow);
289     Если (FoundBrowserViewWidgetPtr != nullptr)
291       Объявляет — TSharedPtr<SWebBrowserView> FoundBrowserViewWidget = FoundBrowserViewWidgetPtr->Pin();
292       Если (FoundBrowserViewWidget.IsValid())
294         Вызывает RemoveWebOverlay(FoundBrowserViewWidget.ToSharedRef())
296       Вызывает BrowserOverlayWidgets.Remove(BrowserWindow)
297       Возвращает true
301     Объявляет — const TWeakPtr<SWindow>* FoundBrowserWindowWidgetPtr = BrowserWindowWidgets.Find(BrowserWindow);
302     Если (FoundBrowserWindowWidgetPtr != nullptr)
304       Объявляет — TSharedPtr<SWindow> FoundBrowserWindowWidget = FoundBrowserWindowWidgetPtr->Pin();
305       Если (FoundBrowserWindowWidget.IsValid())
307         Вызывает FoundBrowserWindowWidget->RequestDestroyWindow()
309       Вызывает BrowserWindowWidgets.Remove(BrowserWindow)
310       Возвращает true
315 Возвращает false
```

<a id="sym-542336"></a>

## SLoginFlowImpl::HandleBrowserCreateWindow

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 318 · function

```
bool SLoginFlowImpl::HandleBrowserCreateWindow(const TWeakPtr<IWebBrowserWindow> & NewBrowserWindow,const TWeakPtr<IWebBrowserPopupFeatures> & PopupFeatures)
```

AST с фрагментами · строки 318–434

```
320 Вызывает UE_LOGF(LogLoginFlow, Log, "HandleBrowserCreateWindow")
322 Объявляет — TSharedPtr<IWebBrowserPopupFeatures> PopupFeaturesSP = PopupFeatures.Pin();
323 Вызывает check(PopupFeatures.IsValid())
326 Если (bOpenDevTools)
328   Записывает в bOpenDevTools значение false
330   Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(SharedThis(this));
331   Если (ParentWindow.IsValid())
333     Объявляет — const int PosX = PopupFeaturesSP->IsXSet() ? PopupFeaturesSP->GetX() : 100;
334     Объявляет — const int PosY = PopupFeaturesSP->IsYSet() ? PopupFeaturesSP->GetY() : 100;
335     Объявляет — const FVector2D BrowserWindowPosition(PosX, PosY);
337     Объявляет — const int Width = PopupFeaturesSP->IsWidthSet() ? PopupFeaturesSP->GetWidth() : 800;
338     Объявляет — const int Height = PopupFeaturesSP->IsHeightSet() ? PopupFeaturesSP->GetHeight() : 600;
339     Объявляет — const FVector2D BrowserWindowSize(Width, Height);
341     Объявляет — const ESizingRule SizeingRule = PopupFeaturesSP->IsResizable() ? ESizingRule::UserSized : ESizingRule::FixedSize;
343     Объявляет — TSharedPtr<IWebBrowserWindow> NewBrowserWindowSP = NewBrowserWindow.Pin();
344     Вызывает check(NewBrowserWindowSP.IsValid())
346     Объявляет — TSharedRef<SWindow> BrowserWindowWidget = SNew(SWindow) .Title(FText::GetEmpty()) .ClientSize(BrowserWindowSize) .ScreenPosition(BrowserWindowPosition) .AutoCenter(EAutoCenter::None) .SizingRule(SizeingRule) .SupportsMaximize(SizeingRule != ESizingRule::FixedSize) .SupportsMinimize(SizeingRule != ESizingRule::FixedSize) .HasCloseButton(true) .CreateTitleBar(true) .IsInitiallyMaximized(PopupFeaturesSP->IsFullscreen()) .LayoutBorder(FMargin(0));
361     Объявляет — TSharedPtr<SWebBrowser> BrowserWidget;
362     Вызывает BrowserWindowWidget->SetContent( SNew(SBorder) .VAlign(VAlign_Fill) .HAlign(HAlign_Fill) .Padding(0) [ SAssignNew(BrowserWidget, SWebBrowser, NewBrowserWindowSP) .ShowControls(PopupFeaturesSP->IsToolBarVisible()) .ShowAddressBar(PopupFeaturesSP->IsLocationBarVisible()) .OnCreateWindow(this, &SLoginFlowImpl::HandleBrowserCreateWindow) .OnCloseWindow(this, &SLoginFlowImpl::HandleBrowserCloseWindow) .OnShowDialog(this, &SLoginFlowImpl::HandleShowDialog) ])
378     Операция — struct FLocal { static void RequestDestroyWindowOverride(const TSharedRef<SWindow>& Window, TWeakPtr<IWebBrowserWindow> BrowserWindowPtr) { TSharedPtr<IWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin(); if (BrowserWindow.IsValid()) { if (BrowserWindow->IsClosing()) { FSlateApplicationBase::Get().RequestDestroyWindow(Window); } else { // Notify the browser window that we would like to close it. On the CEF side, this will // result in a call to FWebBrowserHandler::DoClose only if the JavaScript onbeforeunload // event handler allows it. BrowserWindow->CloseBrowser(false); } } } }
400     Вызывает BrowserWindowWidget->SetRequestDestroyWindowOverride(FRequestDestroyWindowOverride::CreateStatic(&FLocal::RequestDestroyWindowOverride, TWeakPtr<IWebBrowserWindow>(NewBrowserWindow)))
403     Вызывает FSlateApplication::Get().AddWindow(BrowserWindowWidget)
404     Вызывает BrowserWindowWidget->BringToFront()
405     Вызывает FSlateApplication::Get().SetKeyboardFocus(BrowserWidget, EFocusCause::SetDirectly)
407     Вызывает BrowserWindowWidgets.Add(NewBrowserWindow, BrowserWindowWidget)
408     Возвращает true
411 Иначе
413   Объявляет — TSharedPtr<IWebBrowserWindow> NewBrowserWindowSP = NewBrowserWindow.Pin();
414   Вызывает check(NewBrowserWindowSP.IsValid())
416   Объявляет — TSharedRef<SWebBrowserView> NewBrowserToOverlay = SNew(SWebBrowserView, NewBrowserWindowSP) .ShowErrorMessage(false) .SupportsTransparency(true) .OnLoadError(this, &SLoginFlowImpl::HandleOverlayBrowserLoadError, NewBrowserWindow) .OnBeforePopup(this, &SLoginFlowImpl::HandleBeforePopup) .OnCreateWindow(this, &SLoginFlowImpl::HandleBrowserCreateWindow) .OnCloseWindow(this, &SLoginFlowImpl::HandleBrowserCloseWindow) .OnBeforeNavigation(this, &SLoginFlowImpl::HandleBrowserBeforeBrowse) .OnShowDialog(this, &SLoginFlowImpl::HandleShowDialog);
427   Вызывает AddWebOverlay(NewBrowserToOverlay)
428   Вызывает BrowserOverlayWidgets.Add(NewBrowserWindow, NewBrowserToOverlay)
430   Возвращает true
433 Возвращает false
```

<a id="sym-542337"></a>

## SLoginFlowImpl::HandleBrowserCreateWindow::FLocal::RequestDestroyWindowOverride

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 380 · function

```
void SLoginFlowImpl::HandleBrowserCreateWindow::FLocal::RequestDestroyWindowOverride(const TSharedRef<SWindow> & Window,TWeakPtr<IWebBrowserWindow> BrowserWindowPtr)
```

AST · строки 380–397

```
382 Объявляет — TSharedPtr<IWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
383 Если (BrowserWindow.IsValid())
385   Если (BrowserWindow->IsClosing())
387     Вызывает FSlateApplicationBase::Get().RequestDestroyWindow(Window)
389   Иначе
394     Вызывает BrowserWindow->CloseBrowser(false)
```

<a id="sym-542338"></a>

## SLoginFlowImpl::HandleBrowserBeforeBrowse

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 436 · function

```
bool SLoginFlowImpl::HandleBrowserBeforeBrowse(const FString & Url,const FWebNavigationRequest & Request)
```

AST · строки 436–440

```
438 Вызывает UE_LOGF(LogLoginFlow, Log, "HandleBrowserBeforeBrowse Main:%d Redirect:%d URL: %ls", Request.bIsMainFrame, Request.bIsRedirect, *Url)
439 Возвращает ViewModel->HandleBeforeBrowse(Url)
```

<a id="sym-542339"></a>

## SLoginFlowImpl::HandleShowDialog

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 442 · function

```
EWebBrowserDialogEventResponse SLoginFlowImpl::HandleShowDialog(const TWeakPtr<IWebBrowserDialog> & DialogPtr)
```

AST · строки 442–447

```
445 Объявляет — EWebBrowserDialogEventResponse WebDialogHandling = EWebBrowserDialogEventResponse::Continue;
446 Возвращает WebDialogHandling
```

<a id="sym-542340"></a>

## SLoginFlowImpl::HandleKey

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 449 · function

```
bool SLoginFlowImpl::HandleKey(const FKeyEvent & KeyEvent)
```

Возвращает результат ViewModel->ShouldConsumeInput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–452

```
451 Возвращает ViewModel->ShouldConsumeInput()
```

<a id="sym-542341"></a>

## SLoginFlowImpl::HandleKeyChar

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 454 · function

```
bool SLoginFlowImpl::HandleKeyChar(const FCharacterEvent & CharacterEvent)
```

Возвращает результат ViewModel->ShouldConsumeInput без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает ViewModel->ShouldConsumeInput()
```

<a id="sym-542342"></a>

## SLoginFlow::New

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.cpp, строка 482 · function

```
TSharedRef<SLoginFlow> SLoginFlow::New()
```

AST · строки 482–485

```
484 Возвращает MakeShareable(new SLoginFlowImpl())
```

<a id="sym-542343"></a>

## SLoginFlow::SLATE_USER_ARGS

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.h, строка 18 · function

```
SLoginFlow::SLATE_USER_ARGS(SLoginFlow)
```

AST · строки 18–20

```
19 Инициализирует — : _StyleSet(&FCoreStyle::Get())
20 Пустое тело функции.
```

<a id="sym-542344"></a>

## SLoginFlow::SLATE_ARGUMENT

Plugins/Online/OnlineFramework/Source/LoginFlow/Private/SLoginFlow.h, строка 21 · prototype

```
SLoginFlow::SLATE_ARGUMENT(const ISlateStyle *,StyleSet)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-542345"></a>

## ILoginFlowManager::ILoginFlowManager

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowManager.h, строка 18 · function

```
ILoginFlowManager::ILoginFlowManager()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-542346"></a>

## ILoginFlowManager::~ILoginFlowManager

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowManager.h, строка 19 · prototype

```
ILoginFlowManager::~ILoginFlowManager()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-542347"></a>

## ILoginFlowManager::DECLARE_DELEGATE

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowManager.h, строка 24 · prototype

```
ILoginFlowManager::DECLARE_DELEGATE(FOnPopupDismissed)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPopupDismissed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-542348"></a>

## ILoginFlowManager::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowManager.h, строка 32 · prototype

```
ILoginFlowManager::DECLARE_DELEGATE_RetVal_OneParam(FOnPopupDismissed,FOnDisplayPopup,const TSharedRef<SWidget> &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPopupDismissed,FOnDisplayPopup,const TSharedRef<SWidget> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-542349"></a>

## ILoginFlowManager::AddLoginFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowManager.h, строка 44 · prototype

```
bool ILoginFlowManager::AddLoginFlow(FName OnlineIdentifier,const FOnDisplayPopup & InPopupDelegate,const FOnDisplayPopup & InCreationFlowPopupDelegate,bool bPersistCookies=true,bool bConsumeInput=false)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542350"></a>

## ILoginFlowManager::HasLoginFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowManager.h, строка 51 · prototype

```
bool ILoginFlowManager::HasLoginFlow(FName OnlineIdentifier)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542351"></a>

## ILoginFlowManager::CancelLoginFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowManager.h, строка 54 · prototype

```
void ILoginFlowManager::CancelLoginFlow()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542352"></a>

## ILoginFlowManager::CancelAccountCreationFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowManager.h, строка 56 · prototype

```
void ILoginFlowManager::CancelAccountCreationFlow()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542353"></a>

## ILoginFlowManager::Reset

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowManager.h, строка 59 · prototype

```
void ILoginFlowManager::Reset()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542354"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLoginFlow,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-542355"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowModule.h, строка 25 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnLoginFlowError,ELoginFlowErrorResult,const FString &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLoginFlowError,ELoginFlowErrorResult,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-542356"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowModule.h, строка 32 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLoginFlowRequestClose,const FString &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLoginFlowRequestClose,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-542357"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowModule.h, строка 41 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnLoginFlowRedirectURL,const FString &)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnLoginFlowRedirectURL,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-542358"></a>

## ILoginFlowModule::Get

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowModule.h, строка 59 · function

```
ILoginFlowModule & ILoginFlowModule::Get()
```

Границы Ctags · строки 59–62

```
61 Возвращает FModuleManager::LoadModuleChecked<ILoginFlowModule>("LoginFlow")
```

<a id="sym-542359"></a>

## ILoginFlowModule::IsAvailable

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowModule.h, строка 69 · function

```
bool ILoginFlowModule::IsAvailable()
```

AST · строки 69–72

```
71 Возвращает FModuleManager::Get().IsModuleLoaded("LoginFlow")
```

<a id="sym-542360"></a>

## ILoginFlowModule::CreateLoginFlowManager

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowModule.h, строка 77 · prototype

```
TSharedPtr<ILoginFlowManager> ILoginFlowModule::CreateLoginFlowManager() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542361"></a>

## ILoginFlowModule::FCreateSettings::FCreateSettings

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowModule.h, строка 96 · function

```
ILoginFlowModule::FCreateSettings::FCreateSettings()
```

AST · строки 96–99

```
97 Инициализирует — : StyleSet(nullptr) , bConsumeInput(false)
99 Пустое тело функции.
```

<a id="sym-542362"></a>

## ILoginFlowModule::CreateLoginFlowWidget

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowModule.h, строка 107 · prototype

```
TSharedRef<class SWidget> ILoginFlowModule::CreateLoginFlowWidget(const FCreateSettings & Settings) const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-542363"></a>

## ILoginFlowModule::~ILoginFlowModule

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/ILoginFlowModule.h, строка 112 · prototype

```
ILoginFlowModule::~ILoginFlowModule()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-542364"></a>

## FLoginFlowManager::FLoginFlowManager

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 24 · prototype

```
FLoginFlowManager::FLoginFlowManager()
```

[Разбор связанной реализации](symbols-0543.md#sym-542272)

<a id="sym-542365"></a>

## FLoginFlowManager::~FLoginFlowManager

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 25 · prototype

```
FLoginFlowManager::~FLoginFlowManager()
```

[Разбор связанной реализации](symbols-0543.md#sym-542273)

<a id="sym-542366"></a>

## FLoginFlowManager::AddLoginFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 28 · prototype

```
bool FLoginFlowManager::AddLoginFlow(FName OnlineIdentifier,const FOnDisplayPopup & InPopupDelegate,const FOnDisplayPopup & InCreationFlowPopupDelegate,bool bPersistCookies,bool bConsumeInput)
```

[Разбор связанной реализации](symbols-0543.md#sym-542275)

Комментарий исходника

```
~ Begin ILoginFlowManager interface
```

<a id="sym-542367"></a>

## FLoginFlowManager::HasLoginFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 29 · prototype

```
bool FLoginFlowManager::HasLoginFlow(FName OnlineIdentifier)
```

[Разбор связанной реализации](symbols-0543.md#sym-542277)

<a id="sym-542368"></a>

## FLoginFlowManager::CancelLoginFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 30 · prototype

```
void FLoginFlowManager::CancelLoginFlow()
```

[Разбор связанной реализации](symbols-0543.md#sym-542282)

<a id="sym-542369"></a>

## FLoginFlowManager::CancelAccountCreationFlow

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 31 · prototype

```
void FLoginFlowManager::CancelAccountCreationFlow()
```

[Разбор связанной реализации](symbols-0543.md#sym-542288)

<a id="sym-542370"></a>

## FLoginFlowManager::Reset

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 32 · prototype

```
void FLoginFlowManager::Reset()
```

[Разбор связанной реализации](symbols-0543.md#sym-542274)

<a id="sym-542371"></a>

## FLoginFlowManager::OnLoginFlow_Error

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 42 · prototype

```
void FLoginFlowManager::OnLoginFlow_Error(ELoginFlowErrorResult ErrorType,const FString & ErrorInfo,FString InstanceId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542279)

Комментарий исходника

```
Delegate fired by the web engine on any error
```

<a id="sym-542372"></a>

## FLoginFlowManager::OnLoginFlow_Close

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 44 · prototype

```
void FLoginFlowManager::OnLoginFlow_Close(const FString & CloseInfo,FString InstanceId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542280)

Комментарий исходника

```
Delegate fired when the browser window is closed
```

<a id="sym-542373"></a>

## FLoginFlowManager::OnLoginFlow_RedirectURL

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 46 · prototype

```
bool FLoginFlowManager::OnLoginFlow_RedirectURL(const FString & RedirectURL,FString InstanceId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542281)

Комментарий исходника

```
Delegate fired when the browser window indicates a URL redirect
```

<a id="sym-542374"></a>

## FLoginFlowManager::OnLoginFlowStarted

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 48 · prototype

```
void FLoginFlowManager::OnLoginFlowStarted(const FString & RequestedURL,const FOnLoginRedirectURL & OnRedirectURL,const FOnLoginFlowComplete & OnLoginFlowComplete,bool & bOutShouldContinueLogin,FName InOnlineIdentifier)
```

[Разбор связанной реализации](symbols-0543.md#sym-542278)

Комментарий исходника

```
Delegate fired when a login flow is requested by an external provider
```

<a id="sym-542375"></a>

## FLoginFlowManager::FinishLogin

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 50 · prototype

```
void FLoginFlowManager::FinishLogin()
```

[Разбор связанной реализации](symbols-0543.md#sym-542283)

Комментарий исходника

```
Finish login flow, notifying listeners
```

<a id="sym-542376"></a>

## FLoginFlowManager::OnLoginFlowLogout

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 53 · prototype

```
void FLoginFlowManager::OnLoginFlowLogout(const TArray<FString> & LoginDomains,FName OnlineIdentifier)
```

[Разбор связанной реализации](symbols-0543.md#sym-542290)

Комментарий исходника

```
Delegate fired by online identity when a logout/cleanup is requested
```

<a id="sym-542377"></a>

## FLoginFlowManager::OnAccountCreationFlow_Error

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 62 · prototype

```
void FLoginFlowManager::OnAccountCreationFlow_Error(ELoginFlowErrorResult ErrorType,const FString & ErrorInfo,FString InstanceId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542284)

Комментарий исходника

```
Delegate fired by the web engine on any error
```

<a id="sym-542378"></a>

## FLoginFlowManager::OnAccountCreationFlow_Close

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 64 · prototype

```
void FLoginFlowManager::OnAccountCreationFlow_Close(const FString & CloseInfo,FString InstanceId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542285)

Комментарий исходника

```
Delegate fired when the browser window is closed
```

<a id="sym-542379"></a>

## FLoginFlowManager::OnAccountCreationFlow_RedirectURL

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 66 · prototype

```
bool FLoginFlowManager::OnAccountCreationFlow_RedirectURL(const FString & RedirectURL,FString InstanceId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542286)

Комментарий исходника

```
Delegate fired when the browser window indicates a URL redirect
```

<a id="sym-542380"></a>

## FLoginFlowManager::OnAccountCreationFlowStarted

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 68 · prototype

```
void FLoginFlowManager::OnAccountCreationFlowStarted(const FString & RequestedURL,const FOnLoginRedirectURL & OnRedirectURL,const FOnLoginFlowComplete & OnAccountCreationFlowComplete,bool & bOutShouldContinueAccountCreation,FName InOnlineIdentifier)
```

[Разбор связанной реализации](symbols-0543.md#sym-542287)

Комментарий исходника

```
Delegate fired when an account creation flow is requested by an external provider
```

<a id="sym-542381"></a>

## FLoginFlowManager::FinishAccountCreation

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 70 · prototype

```
void FLoginFlowManager::FinishAccountCreation()
```

[Разбор связанной реализации](symbols-0543.md#sym-542289)

Комментарий исходника

```
Finish account creation flow, notifying listeners
```

<a id="sym-542382"></a>

## FLoginFlowManager::IsFlowInProgress

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 75 · function

```
bool FLoginFlowManager::IsFlowInProgress() const
```

AST · строки 75–75

```
75 Возвращает PendingLogin.IsValid() || PendingAccountCreation.IsValid()
```

<a id="sym-542383"></a>

## FLoginFlowManager::RegisterBrowserContext

Plugins/Online/OnlineFramework/Source/LoginFlow/Public/LoginFlowManager.h, строка 104 · prototype

```
void FLoginFlowManager::RegisterBrowserContext(FOnlineParams * Params)
```

[Разбор связанной реализации](symbols-0543.md#sym-542276)

Комментарий исходника

```
Register a flow with the web browser singleton

@param Params online flow parameters to register
```

<a id="sym-542384"></a>

## FAutoCompleteStruct::FAutoCompleteStruct

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 10 · function

```
FAutoCompleteStruct::FAutoCompleteStruct(const FString & InFullString,const TWeakPtr<const FChatSlashCommand> & InCmd,TWeakObjectPtr<USocialUser> InOptionalTargetUser)
```

AST · строки 10–14

```
11 Инициализирует — : FullString(InFullString), SlashCommand(InCmd), OptionalTargetUser(InOptionalTargetUser)
13 Вызывает FRegisteredSlashCommands::TokenizeMessage(FullString, Tokens)
```

<a id="sym-542385"></a>

## FRegisteredSlashCommands::TryExecuteCommandByMatchingText

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 16 · function

```
bool FRegisteredSlashCommands::TryExecuteCommandByMatchingText(const FString & UserTypedText)
```

AST · строки 16–38

```
18 Если (UserTypedText.StartsWith(TEXT("/")))
21   Перебор — for (TSharedPtr<FAutoCompleteStruct>& AutoCompleteDatum : AutoCompleteData)
23     Если (AutoCompleteDatum.IsValid())
25       Если (AutoCompleteDatum->FullString == UserTypedText)
27         Если (AutoCompleteDatum->SlashCommand.IsValid())
29           Вызывает AutoCompleteDatum->SlashCommand.Pin()->ExecuteSlashCommand( AutoCompleteDatum->OptionalTargetUser.Get() )
30           Возвращает true
37 Возвращает false
```

<a id="sym-542386"></a>

## FRegisteredSlashCommands::RegisterCommand

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 40 · function

```
void FRegisteredSlashCommands::RegisterCommand(const TSharedPtr<FChatSlashCommand> & NewSlashCommand)
```

AST · строки 40–74

```
42 Если (NewSlashCommand.IsValid())
44   Перебор — for (const TSharedPtr<FChatSlashCommand>& Cmd : RegisteredCustomSlashCommands)
46     Если (Cmd.IsValid())
48       Если (Cmd->GetCommandNameString() == NewSlashCommand->GetCommandNameString())
50         Вызывает UE_LOGF(LogParty, Warning, "Attempting to register duplicate slash command")
51         Завершает вызов без значения
55   Перебор — for (const TSharedPtr<FChatSlashCommand> Cmd : RegisteredInteractionSlashCommands)
57     Если (Cmd.IsValid())
59       Если (Cmd->GetCommandNameString() == NewSlashCommand->GetCommandNameString())
61         Вызывает UE_LOGF(LogParty, Warning, "Attempting to register duplicate slash command")
62         Завершает вызов без значения
67   Если (USocialToolkit* Toolkit = MyToolkit.Get())
69     Вызывает NewSlashCommand->Init(*Toolkit)
72   Вызывает RegisteredCustomSlashCommands.Add(NewSlashCommand)
```

<a id="sym-542387"></a>

## FRegisteredSlashCommands::IsEnabled

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 76 · function

```
bool FRegisteredSlashCommands::IsEnabled()
```

AST · строки 76–83

```
78 Если (USocialToolkit* Toolkit = MyToolkit.Get())
80   Возвращает Toolkit->GetChatManager().AreSlashCommandsEnabled()
82 Возвращает false
```

<a id="sym-542388"></a>

## FRegisteredSlashCommands::NotifyUserTextChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 85 · function

```
bool FRegisteredSlashCommands::NotifyUserTextChanged(const FText & InText)
```

AST · строки 85–146

```
87 Объявляет — FString InTextAsString = InText.ToString();
88 Объявляет — TArray<FString> Tokens;
89 Вызывает TokenizeMessage(InTextAsString, Tokens)
91 Если (InTextAsString.Len() > 0 && InTextAsString[0] == TEXT("/")[0])
93   Вызывает AutoCompleteData.Reset()
94   Вызывает PrepareInteractionAutocompleteStrings(Tokens)
95   Перебор — for (const TSharedPtr<FChatSlashCommand>& Cmd : RegisteredCustomSlashCommands)
97     Вызывает Cmd->GetAutoCompleteStrings(AutoCompleteData, Tokens)
100 Иначе
100   Если (InTextAsString.Len() == 0)
102     Вызывает AutoCompleteData.Reset()
105 Если (SpaceWasJustTyped(InTextAsString))
108   Перебор — for (TSharedPtr<FAutoCompleteStruct>& AutoCompleteDatum : AutoCompleteData)
110     Если (AutoCompleteDatum)
112       Если (TokensExactMatch(AutoCompleteDatum->Tokens, Tokens))
114         Объявляет — TSharedPtr<const FChatSlashCommand> Cmd = AutoCompleteDatum->SlashCommand.Pin();
115         Если (Cmd->HasSpacebarExecuteFunctionality())
117           Если (Cmd->RequiresUserForExecution())
119             Если (AutoCompleteDatum->OptionalTargetUser.IsValid())
121               Вызывает Cmd->ExecuteSlashCommand(AutoCompleteDatum->OptionalTargetUser.Get())
122               Возвращает true
125           Иначе
127             Вызывает Cmd->ExecuteSlashCommand(AutoCompleteDatum->OptionalTargetUser.Get())
128             Возвращает true
135   Перебор — for (const TSharedPtr<FChatSlashCommand>& Cmd : RegisteredCustomSlashCommands)
137     Если (Cmd->CanExecuteSpacebarFromPartialTokens(Tokens))
139       Вызывает Cmd->ExecuteSlashCommand(nullptr)
140       Возвращает true
145 Возвращает false
```

<a id="sym-542389"></a>

## FRegisteredSlashCommands::Init

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 148 · function

```
void FRegisteredSlashCommands::Init(USocialToolkit & Toolkit)
```

AST · строки 148–164

```
150 Объявляет — const TArray<FSocialInteractionHandle> RegisteredInteractions = USocialManager::GetRegisteredInteractions();
151 Перебор — for (FSocialInteractionHandle Interaction : RegisteredInteractions)
153   Если (Interaction.GetSlashCommandToken().Len() > 0)
155     Объявляет — TSharedPtr<FInteractionCommandWrapper> SlashCommand = MakeShared<FInteractionCommandWrapper>(Interaction);
156     Вызывает SlashCommand->Init(Toolkit)
157     Вызывает RegisteredInteractionSlashCommands.Add(SlashCommand)
161 Вызывает FInternationalization::Get().OnCultureChanged().AddSP(SharedThis(this), &FRegisteredSlashCommands::HandleCultureChanged)
163 Записывает в MyToolkit значение &Toolkit
```

<a id="sym-542390"></a>

## FRegisteredSlashCommands::TokenizeMessage

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 166 · function

```
void FRegisteredSlashCommands::TokenizeMessage(const FString & InChatText,TArray<FString> & Tokens)
```

AST · строки 166–170

```
169 Вызывает InChatText.ParseIntoArray(Tokens, TEXT(" "), true)
```

<a id="sym-542391"></a>

## FRegisteredSlashCommands::TokensExactMatch

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 172 · function

```
bool FRegisteredSlashCommands::TokensExactMatch(TArray<FString> & TokensLHS,TArray<FString> & TokensRHS)
```

AST · строки 172–189

```
174 Если (TokensRHS.Num() != TokensLHS.Num())
176   Возвращает false
179 Объявляет — int32 NumTokens = TokensLHS.Num();
181 Цикл — for (int Token = 0; Token < NumTokens; ++Token)
183   Если (TokensLHS[Token] != TokensRHS[Token])
185     Возвращает false
188 Возвращает true
```

<a id="sym-542392"></a>

## FRegisteredSlashCommands::CmdMatchesFirstToken

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 191 · function

```
bool FRegisteredSlashCommands::CmdMatchesFirstToken(const FString & CmdString,const TArray<FString> & Tokens)
```

AST · строки 191–209

```
193 Объявляет — int32 NumTokens = Tokens.Num();
195 Если (NumTokens == 0)
197   Возвращает false
199 Иначе
199   Если (NumTokens == 1)
202     Возвращает CmdString.StartsWith(Tokens[0])
204   Иначе
207     Возвращает Tokens[0] == CmdString
```

<a id="sym-542393"></a>

## FRegisteredSlashCommands::PrepareInteractionAutocompleteStrings

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 211 · function

```
void FRegisteredSlashCommands::PrepareInteractionAutocompleteStrings(const TArray<FString> & UserTextTokens)
```

AST · строки 211–270

```
213 Если (USocialToolkit* Toolkit = MyToolkit.Get())
215   Если (UserTextTokens.Num() != 0)
217     Объявляет — TArray<TSharedPtr<FInteractionCommandWrapper>> RelevantCommands;
218     Перебор — for (const TSharedPtr<FInteractionCommandWrapper>& InteractionCmd : RegisteredInteractionSlashCommands)
220       Если (CmdMatchesFirstToken(InteractionCmd->GetCommandNameString(), UserTextTokens))
222         Вызывает RelevantCommands.Add(InteractionCmd)
227     Если (RelevantCommands.Num() == 1)
230       Объявляет — const TSharedPtr<FInteractionCommandWrapper>& OnlyViableCmd = RelevantCommands[0];
233       Если (!bValidUsersCached)
235         Перебор — for (USocialUser* User : Toolkit->GetAllUsers())
237           Если (User)
239             Вызывает OnlyViableCmd->TryCacheValidAutoCompleteUser(*User, UserTextTokens)
242         Записывает в bValidUsersCached значение true
244       Вызывает OnlyViableCmd->GetAutoCompleteStrings(AutoCompleteData, UserTextTokens)
246     Иначе
249       Если (bValidUsersCached)
251         Перебор — for (const TSharedPtr<FInteractionCommandWrapper>& InteractionCmd : RegisteredInteractionSlashCommands)
253           Вызывает InteractionCmd->ResetUserCache()
256       Записывает в bValidUsersCached значение false
259       Перебор — for (const TSharedPtr<FInteractionCommandWrapper>& InteractionCmd : RelevantCommands)
261         Вызывает InteractionCmd->GetAutoCompleteStrings(AutoCompleteData, UserTextTokens)
266 Иначе
268   Вызывает UE_LOGF(LogParty, Warning, "Warning: Slash Command Component not initialized with a toolkit. Slash commands will be disabled until intialization.")
```

<a id="sym-542394"></a>

## FRegisteredSlashCommands::HandleCultureChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 272 · function

```
void FRegisteredSlashCommands::HandleCultureChanged() const
```

AST · строки 272–282

```
274 Перебор — for (const TSharedPtr<FChatSlashCommand>& CustomCmd : RegisteredCustomSlashCommands)
276   Вызывает CustomCmd->RecacheForLocalization()
278 Перебор — for (const TSharedPtr<FChatSlashCommand> InteractionCmd : RegisteredInteractionSlashCommands)
280   Вызывает InteractionCmd->RecacheForLocalization()
```

<a id="sym-542395"></a>

## FRegisteredSlashCommands::SpaceWasJustTyped

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 284 · function

```
bool FRegisteredSlashCommands::SpaceWasJustTyped(const FString & NewUserText)
```

AST · строки 284–299

```
286 Объявляет — bool bSpaceTyped = false;
287 Объявляет — uint32 NewLen = NewUserText.Len();
289 Объявляет — bool bUserAddedChar = NewLen > LastQueryTextLen;
290 Если (bUserAddedChar && NewLen != 0)
292   Записывает в bSpaceTyped значение NewUserText[NewLen - 1] == TEXT(" ")[0]
296 Записывает в LastQueryTextLen значение NewLen
298 Возвращает bSpaceTyped
```

<a id="sym-542396"></a>

## FChatSlashCommand::RecacheForLocalization

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 303 · function

```
void FChatSlashCommand::RecacheForLocalization() const
```

AST · строки 303–307

```
306 Записывает в CommandNameString значение CommandNameTextSrc.ToString()
```

<a id="sym-542397"></a>

## FChatSlashCommand::FChatSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 312 · function

```
FChatSlashCommand::FChatSlashCommand(const FText & InCommandName)
```

AST · строки 312–317

```
313 Инициализирует — : CommandNameTextSrc(InCommandName)
316 Записывает в CommandNameString значение InCommandName.ToString()
```

<a id="sym-542398"></a>

## FChatSlashCommand::Init

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 319 · function

```
void FChatSlashCommand::Init(USocialToolkit & InToolkit)
```

AST · строки 319–322

```
321 Записывает в MyToolkit значение &InToolkit
```

<a id="sym-542399"></a>

## FChatSlashCommand::GetAutoCompleteStrings

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 324 · function

```
void FChatSlashCommand::GetAutoCompleteStrings(TArray<TSharedPtr<FAutoCompleteStruct>> & OutStringContainer,const TArray<FString> & UserTextTokens) const
```

AST · строки 324–331

```
327 Если (FRegisteredSlashCommands::CmdMatchesFirstToken(CommandNameString, UserTextTokens) && IsEnabled())
329   Вызывает OutStringContainer.Add(MakeShared<FAutoCompleteStruct>(CommandNameString, SharedThis(this), nullptr))
```

<a id="sym-542400"></a>

## FInteractionCommandWrapper::FInteractionCommandWrapper

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 334 · function

```
FInteractionCommandWrapper::FInteractionCommandWrapper(FSocialInteractionHandle Interaction)
```

AST · строки 334–339

```
335 Инициализирует — : FChatSlashCommand(FText::FromString(Interaction.GetSlashCommandToken())), WrappedInteraction(Interaction)
338 Вызывает CacheStringDataForLocalization()
```

<a id="sym-542401"></a>

## FInteractionCommandWrapper::ExecuteSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 341 · function

```
void FInteractionCommandWrapper::ExecuteSlashCommand(USocialUser * OptionalTargetUser) const
```

AST · строки 341–347

```
343 Если (OptionalTargetUser)
345   Вызывает WrappedInteraction.ExecuteInteraction(*OptionalTargetUser)
```

<a id="sym-542402"></a>

## FInteractionCommandWrapper::ResetUserCache

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 349 · function

```
void FInteractionCommandWrapper::ResetUserCache()
```

Передаёт управление CachedValidUsers.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 349–352

```
351 Вызывает CachedValidUsers.Reset()
```

<a id="sym-542403"></a>

## FInteractionCommandWrapper::TryCacheValidAutoCompleteUser

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 354 · function

```
void FInteractionCommandWrapper::TryCacheValidAutoCompleteUser(USocialUser & User,const TArray<FString> & UserTextTokens)
```

AST · строки 354–371

```
357 Если (UserTextTokens.Num() > 1)
359   Объявляет — const FString& TypedUserName = UserTextTokens.Last();
360   Если (!User.GetDisplayName().StartsWith(TypedUserName))
363     Завершает вызов без значения
367 Если (WrappedInteraction.IsAvailable(User))
369   Вызывает CachedValidUsers.Add(&User)
```

<a id="sym-542404"></a>

## FInteractionCommandWrapper::GetAutoCompleteStrings

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 373 · function

```
void FInteractionCommandWrapper::GetAutoCompleteStrings(TArray<TSharedPtr<FAutoCompleteStruct>> & OutStringContainer,const TArray<FString> & UserTextTokens) const
```

AST · строки 373–405

```
375 Если (FRegisteredSlashCommands::CmdMatchesFirstToken(GetCommandNameString(), UserTextTokens))
377   Если (CachedValidUsers.Num() != 0)
379     Перебор — for (TWeakObjectPtr<USocialUser> CachedUser : CachedValidUsers)
381       Если (CachedUser.IsValid())
383         Объявляет — bool bUserMatchesText = true;
385         Если (UserTextTokens.Num() >= 2)
387           Объявляет — const FString& TypedUserName = UserTextTokens.Last();
388           Записывает в bUserMatchesText значение CachedUser->GetDisplayName().StartsWith(TypedUserName)
391         Если (bUserMatchesText)
393           Объявляет — FString AutoCompleteStringForUser = GetCommandNameString() + TEXT(" ") + CachedUser->GetDisplayName();
394           Вызывает OutStringContainer.Add(MakeShared<FAutoCompleteStruct>(AutoCompleteStringForUser, SharedThis(this), CachedUser))
399   Иначе
402     Вызывает OutStringContainer.Add(MakeShared<FAutoCompleteStruct>(GetCommandNameString(), SharedThis(this), nullptr))
```

<a id="sym-542405"></a>

## FInteractionCommandWrapper::RecacheForLocalization

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 407 · function

```
void FInteractionCommandWrapper::RecacheForLocalization() const
```

Передаёт управление CacheStringDataForLocalization без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 407–411

```
410 Вызывает CacheStringDataForLocalization()
```

<a id="sym-542406"></a>

## FInteractionCommandWrapper::CacheStringDataForLocalization

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/ChatSlashCommands.cpp, строка 413 · function

```
void FInteractionCommandWrapper::CacheStringDataForLocalization() const
```

AST · строки 413–434

```
415 Если (WrappedInteraction.IsValid())
418   Записывает в CommandNameString значение TEXT("/") + WrappedInteraction.GetSlashCommandToken()
421   Объявляет — TArray<FString> TokensToCompress;
422   Вызывает FRegisteredSlashCommands::TokenizeMessage(CommandNameString, TokensToCompress)
423   Объявляет — FString TokensCompressed = TEXT("");
424   Перебор — for (FString& Token : TokensToCompress)
426     Обновляет TokensCompressed операцией += с Token
428   Записывает в CommandNameString значение TokensCompressed
430 Иначе
```

<a id="sym-542407"></a>

## FChannelChangeSlashCommand::FChannelChangeSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 8 · function

```
FChannelChangeSlashCommand::FChannelChangeSlashCommand(const FText & CommandText,ESocialChannelType InChannelType)
```

AST · строки 8–12

```
8 Инициализирует — : FChatSlashCommand(CommandText), ChannelType(InChannelType)
11 Пустое тело функции.
```

<a id="sym-542408"></a>

## FChannelChangeSlashCommand::ExecuteSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 14 · function

```
void FChannelChangeSlashCommand::ExecuteSlashCommand(USocialUser * OptionalTargetUser) const
```

AST · строки 14–23

```
16 Если (USocialToolkit* Tookit = GetToolkit())
18   Если (USocialChatChannel* Channel = Tookit->GetChatManager().GetChatRoomForType(ChannelType))
20     Вызывает Tookit->GetChatManager().FocusChatChannel(*Channel)
```

<a id="sym-542409"></a>

## FChannelChangeSlashCommand::IsEnabled

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 25 · function

```
bool FChannelChangeSlashCommand::IsEnabled() const
```

AST · строки 25–35

```
27 Если (USocialToolkit* Tookit = GetToolkit())
29   Если (USocialChatChannel* Channel = Tookit->GetChatManager().GetChatRoomForType(ChannelType))
31     Возвращает true
34 Возвращает false
```

<a id="sym-542410"></a>

## FChannelChangeSlashCommand::CanExecuteSpacebarFromPartialTokens

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 37 · function

```
bool FChannelChangeSlashCommand::CanExecuteSpacebarFromPartialTokens(const TArray<FString> & UserTextTokens) const
```

AST · строки 37–44

```
39 Если (UserTextTokens.Num() == 1 && GetCommandNameString().StartsWith(UserTextTokens[0]))
41   Возвращает true
43 Возвращает false
```

<a id="sym-542411"></a>

## FPartyChannelSlashCommand::FPartyChannelSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 49 · function

```
FPartyChannelSlashCommand::FPartyChannelSlashCommand()
```

AST · строки 49–52

```
49 Инициализирует — : FChannelChangeSlashCommand(NSLOCTEXT("SlashCommands", "PartySlashCommand", "/party"), ESocialChannelType::Party)
51 Пустое тело функции.
```

<a id="sym-542412"></a>

## FGlobalChannelSlashCommand::FGlobalChannelSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 54 · function

```
FGlobalChannelSlashCommand::FGlobalChannelSlashCommand()
```

AST · строки 54–57

```
54 Инициализирует — : FChannelChangeSlashCommand(NSLOCTEXT("SlashCommands", "GlobalSlashCommand", "/global"), ESocialChannelType::General)
56 Пустое тело функции.
```

<a id="sym-542413"></a>

## FTeamChannelSlashCommand::FTeamChannelSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 59 · function

```
FTeamChannelSlashCommand::FTeamChannelSlashCommand()
```

AST · строки 59–62

```
59 Инициализирует — : FChannelChangeSlashCommand(NSLOCTEXT("SlashCommands", "TeamSlashCommand", "/team"), ESocialChannelType::Team)
61 Пустое тело функции.
```

<a id="sym-542414"></a>

## FFounderChannelSlashCommand::FFounderChannelSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 64 · function

```
FFounderChannelSlashCommand::FFounderChannelSlashCommand()
```

AST · строки 64–67

```
64 Инициализирует — : FChannelChangeSlashCommand(NSLOCTEXT("SlashCommands", "FounderSlashCommand", "/founder"), ESocialChannelType::Founder)
66 Пустое тело функции.
```

<a id="sym-542415"></a>

## FReplySlashCommand::FReplySlashCommand

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 71 · function

```
FReplySlashCommand::FReplySlashCommand()
```

AST · строки 71–73

```
71 Инициализирует — : FChatSlashCommand(NSLOCTEXT("SlashCommands", "ReplySlashCommand", "/reply"))
73 Пустое тело функции.
```

<a id="sym-542416"></a>

## FReplySlashCommand::Init

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 75 · function

```
void FReplySlashCommand::Init(USocialToolkit & InToolkit)
```

AST · строки 75–82

```
77 Вызывает FChatSlashCommand::Init(InToolkit)
79 Объявляет — USocialChatManager& ChatManager = InToolkit.GetChatManager();
80 Вызывает ChatManager.OnChannelCreated().AddSP(this, &FReplySlashCommand::HandleChannelCreated)
81 Вызывает ChatManager.OnChannelLeft().AddSP(this, &FReplySlashCommand::HandleChannelLeft)
```

<a id="sym-542417"></a>

## FReplySlashCommand::ExecuteSlashCommand

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 84 · function

```
void FReplySlashCommand::ExecuteSlashCommand(USocialUser * OptionalTargetUser) const
```

AST · строки 84–94

```
87 Если (USocialToolkit* Tookit = GetToolkit())
89   Если (LastUserChannel.IsValid())
91     Вызывает Tookit->GetChatManager().FocusChatChannel(*LastUserChannel)
```

<a id="sym-542418"></a>

## FReplySlashCommand::IsEnabled

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 96 · function

```
bool FReplySlashCommand::IsEnabled() const
```

Результат определяет оператор != для левого операнда this->LastUserChannel и правого операнда nullptr.

AST · строки 96–99

```
98 Возвращает this->LastUserChannel != nullptr
```

<a id="sym-542419"></a>

## FReplySlashCommand::HandleChannelCreated

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 101 · function

```
void FReplySlashCommand::HandleChannelCreated(USocialChatChannel & NewChannel)
```

AST · строки 101–113

```
103 Если (ESocialChannelType::Private == NewChannel.GetChannelType())
105   Объявляет — TWeakPtr<FChatSlashCommand> WeakThisPtr = this->AsShared();
106   Вызывает NewChannel.OnMessageReceived().AddLambda([WeakThisPtr, &NewChannel, this](FSocialChatMessageRef Messsage) { if (WeakThisPtr.IsValid()) { this->LastUserChannel = &NewChannel; } })
```

<a id="sym-542420"></a>

## FReplySlashCommand::HandleChannelCreated::__anonf3c6386b0102

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 106 · function

```
FReplySlashCommand::HandleChannelCreated::__anonf3c6386b0102(FSocialChatMessageRef Messsage)
```

Лямбда AST · строки 106–111

```
106 Захват лямбды — [WeakThisPtr, &NewChannel, this]
107 Если (WeakThisPtr.IsValid())
109   Записывает в this->LastUserChannel значение &NewChannel
```

<a id="sym-542421"></a>

## FReplySlashCommand::HandleChannelLeft

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/CommonSlashCommands.cpp, строка 115 · function

```
void FReplySlashCommand::HandleChannelLeft(USocialChatChannel & LeavingChannel)
```

AST · строки 115–126

```
117 Вызывает LeavingChannel.OnMessageReceived().RemoveAll(this)
119 Если (LastUserChannel.IsValid())
121   Если (LastUserChannel == &LeavingChannel)
123     Записывает в LastUserChannel значение nullptr
```

<a id="sym-542422"></a>

## USocialChatChannel::InjectLocalMessage

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 11 · function

```
void USocialChatChannel::InjectLocalMessage(const TSharedRef<FSocialLocalChatMessage> & LocalMessage)
```

AST · строки 11–14

```
12 Пустое тело функции.
```

<a id="sym-542423"></a>

## USocialChatChannel::NotifyUserJoinedChannel

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 16 · function

```
void USocialChatChannel::NotifyUserJoinedChannel(USocialUser & User)
```

AST · строки 16–27

```
18 Объявляет — static FText UserJoinedMessage = LOCTEXT("SocialChatRoom_MemberJoined", "{0} has joined.");
20 Если (ChannelType == ESocialChannelType::Party || ChannelType == ESocialChannelType::Team)
23   Вызывает AddSystemMessage(FText::Format(UserJoinedMessage, FText::FromString(User.GetDisplayName())))
26 Вызывает OnUserJoinedChannel().Broadcast(User)
```

<a id="sym-542424"></a>

## USocialChatChannel::NotifyUserLeftChannel

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 29 · function

```
void USocialChatChannel::NotifyUserLeftChannel(USocialUser & User)
```

AST · строки 29–40

```
31 Объявляет — static FText UserLeftMessage = LOCTEXT("SocialChatRoom_MemberExit", "{0} has left.");
33 Если (ChannelType == ESocialChannelType::Party || ChannelType == ESocialChannelType::Team)
36   Вызывает AddSystemMessage(FText::Format(UserLeftMessage, FText::FromString(User.GetDisplayName())))
39 Вызывает OnUserLeftChannel().Broadcast(User)
```

<a id="sym-542425"></a>

## USocialChatChannel::NotifyChannelUserChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 42 · function

```
void USocialChatChannel::NotifyChannelUserChanged(USocialUser & User)
```

AST · строки 42–45

```
44 Вызывает OnChannelUserChanged().Broadcast(User)
```

<a id="sym-542426"></a>

## USocialChatChannel::NotifyMessageReceived

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 47 · function

```
void USocialChatChannel::NotifyMessageReceived(const TSharedRef<FChatMessage> & ChatMessage)
```

AST · строки 47–55

```
49 Объявляет — USocialUser* SendingUser = GetOwningToolkit().FindUser(ChatMessage->GetUserId());
50 Если (ensure(SendingUser))
52   Объявляет — FSocialChatMessageRef UserChatMessage = FSocialUserChatMessage::Create(*SendingUser, ChatMessage.Get(), ChannelType);
53   Вызывает AddMessageInternal(UserChatMessage)
```

<a id="sym-542427"></a>

## USocialChatChannel::GetChatInterface

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 57 · function

```
IOnlineChatPtr USocialChatChannel::GetChatInterface() const
```

AST · строки 57–61

```
59 Объявляет — IOnlineSubsystem* OSS = GetOwningToolkit().GetSocialOss(ESocialSubsystem::Primary);
60 Возвращает OSS ? OSS->GetChatInterface() : nullptr
```

<a id="sym-542428"></a>

## USocialChatChannel::SanitizeMessage

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 63 · function

```
void USocialChatChannel::SanitizeMessage(FString & RawMessage) const
```

AST · строки 63–70

```
65 Вызывает RawMessage.ReplaceInline(TEXT("&amp;"), TEXT("&"))
66 Вызывает RawMessage.ReplaceInline(TEXT("&quot;"), TEXT("\""))
67 Вызывает RawMessage.ReplaceInline(TEXT("&apos;"), TEXT("'"))
68 Вызывает RawMessage.ReplaceInline(TEXT("&lt;"), TEXT("<"))
69 Вызывает RawMessage.ReplaceInline(TEXT("&gt;"), TEXT(">"))
```

<a id="sym-542429"></a>

## USocialChatChannel::AddSystemMessage

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 72 · function

```
void USocialChatChannel::AddSystemMessage(const FText & MessageBody)
```

AST · строки 72–75

```
74 Вызывает AddMessageInternal(FSocialSystemChatMessage::Create(TEXT("System"), MessageBody.ToString(), ChannelType, EChatSystemMessagePurpose::Info))
```

<a id="sym-542430"></a>

## USocialChatChannel::AddMessageInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 77 · function

```
void USocialChatChannel::AddMessageInternal(FSocialChatMessageRef NewMessage)
```

AST · строки 77–93

```
83 Если (!MessageHistory.Contains(NewMessage))
85   Если (MessageHistory.Num() > 0)
87     Вызывает NewMessage->SetPreviousMessage(MessageHistory.Last())
90   Вызывает MessageHistory.Add(NewMessage)
91   Вызывает OnMessageReceived().Broadcast(NewMessage)
```

<a id="sym-542431"></a>

## USocialChatChannel::GetOwningToolkit

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 95 · function

```
USocialToolkit & USocialChatChannel::GetOwningToolkit() const
```

Границы Ctags · строки 95–100

```
97 Объявляет — USocialChatManager* OwningChatManager = GetOuterUSocialChatManager();
98 Вызывает check(OwningChatManager)
99 Возвращает OwningChatManager->GetOwningToolkit()
```

<a id="sym-542432"></a>

## USocialChatChannel::ListenToChannel

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 102 · function

```
void USocialChatChannel::ListenToChannel(USocialChatChannel & SourceChannel)
```

AST · строки 102–108

```
104 Если (ensure(this != &SourceChannel))
106   Вызывает SourceChannel.OnMessageReceived().AddUObject(this, &USocialChatChannel::HandleListenedChannelMessageReceived, &SourceChannel)
```

<a id="sym-542433"></a>

## USocialChatChannel::HandleListenedChannelMessageReceived

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 110 · function

```
void USocialChatChannel::HandleListenedChannelMessageReceived(const FSocialChatMessageRef & Message,USocialChatChannel * SourceChannel)
```

Передаёт управление AddMessageInternal с аргументами Message. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает AddMessageInternal(Message)
```

<a id="sym-542434"></a>

## USocialChatChannel::SetChannelDisplayName

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 115 · function

```
void USocialChatChannel::SetChannelDisplayName(const FText & InDisplayName)
```

AST · строки 115–120

```
117 Записывает в ChannelDisplayName значение InDisplayName
119 Вызывает OnChannelDisplayNameChanged().Broadcast(InDisplayName)
```

<a id="sym-542435"></a>

## USocialChatChannel::SetIsHidden

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 122 · function

```
void USocialChatChannel::SetIsHidden(bool InValue)
```

AST · строки 122–129

```
124 Если (InValue != bIsHidden)
126   Записывает в bIsHidden значение InValue
127   Вызывает OnHiddenChanged().Broadcast(bIsHidden)
```

<a id="sym-542436"></a>

## USocialChatChannel::AddMirroredMessage

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatChannel.cpp, строка 131 · function

```
void USocialChatChannel::AddMirroredMessage(FSocialChatMessageRef NewMessage)
```

Передаёт управление AddMessageInternal с аргументами NewMessage. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает AddMessageInternal(NewMessage)
```

<a id="sym-542437"></a>

## FSocialUserChatMessage::GetSourceName

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatMessage.cpp, строка 5 · function

```
FString FSocialUserChatMessage::GetSourceName() const
```

AST · строки 5–15

```
7 Если (FromUser.IsValid())
9   Возвращает FromUser->GetDisplayName()
11 Иначе
13   Возвращает TEXT("(source name unavailable)")
```

<a id="sym-542438"></a>

## USocialChatRoom::Initialize

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatRoom.cpp, строка 11 · function

```
void USocialChatRoom::Initialize(USocialUser * InSocialUser,const FChatRoomId & InChannelId,ESocialChannelType InSourceChannelType)
```

AST · строки 11–16

```
13 Вызывает SetRoomId(InChannelId)
14 Вызывает SetChannelType(InSourceChannelType)
15 Вызывает SetChannelDisplayName(DetermineChannelDisplayName(InSourceChannelType, InChannelId))
```

<a id="sym-542439"></a>

## USocialChatRoom::SendMessage

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatRoom.cpp, строка 18 · function

```
bool USocialChatRoom::SendMessage(const FString & Message)
```

AST · строки 18–42

```
20 Если (Message.Len() > 0)
22   Объявляет — IOnlineChatPtr ChatInterface = GetChatInterface();
23   Если (ChatInterface.IsValid())
25     Объявляет — USocialUser& LocalUser = GetOwningToolkit().GetLocalUser();
26     Объявляет — FUniqueNetIdRepl LocalUserId = LocalUser.GetUserId(ESocialSubsystem::Primary);
27     Если (ensure(LocalUserId.IsValid()))
29       Объявляет — FString MessageToSend = Message;
30       Вызывает SanitizeMessage(MessageToSend)
32       Если (ChatInterface->SendRoomChat(*LocalUserId, RoomId, MessageToSend))
36         Возвращает true
41 Возвращает false
```

<a id="sym-542440"></a>

## USocialChatRoom::DetermineChannelDisplayName

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialChatRoom.cpp, строка 44 · function

```
const FText USocialChatRoom::DetermineChannelDisplayName(ESocialChannelType InSourceChannelType,const FChatRoomId & InRoomId)
```

AST · строки 44–60

```
46 Выбор ветви — switch (InSourceChannelType)
48   Ветка ESocialChannelType::Party
49     Возвращает LOCTEXT("SocialChatRoomPartyTab", "Party")
50   Ветка ESocialChannelType::Team
51     Возвращает LOCTEXT("SocialChatRoomTeamTab", "Team")
52   Ветка ESocialChannelType::System
53     Возвращает LOCTEXT("SocialChatRoomSystemTab", "System")
54   Ветка ESocialChannelType::General
55     Возвращает LOCTEXT("SocialChatRoomGeneralTab", "Global")
56   Ветка ESocialChannelType::Founder
57     Возвращает LOCTEXT("SocialChatRoomFoundersTab", "Founders")
59 Возвращает FText::FromString(InRoomId)
```

<a id="sym-542441"></a>

## USocialGroupChannel::USocialGroupChannel

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialGroupChannel.cpp, строка 8 · function

```
USocialGroupChannel::USocialGroupChannel()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-542442"></a>

## USocialGroupChannel::Initialize

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialGroupChannel.cpp, строка 12 · function

```
void USocialGroupChannel::Initialize(IOnlineGroupsPtr InGroupInterface,USocialUser & InSocialUser,const FUniqueNetId & InGroupId)
```

AST · строки 12–21

```
14 Записывает в GroupId значение InGroupId.AsShared()
15 Записывает в SocialUser значение &InSocialUser
16 Записывает в GroupInterfacePtr значение InGroupInterface
18 Объявляет — const FUniqueNetIdRepl UserId = SocialUser->GetUserId(ESocialSubsystem::Primary);
19 Вызывает InGroupInterface->QueryGroupInfo(*UserId, *GroupId, FOnGroupsRequestCompleted::CreateUObject(this, &ThisClass::RefreshCompleted_GroupInfo))
20 Вызывает InGroupInterface->QueryGroupRoster(*UserId, *GroupId, FOnGroupsRequestCompleted::CreateUObject(this, &ThisClass::RefreshCompleted_Roster))
```

<a id="sym-542443"></a>

## USocialGroupChannel::RefreshCompleted_GroupInfo

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialGroupChannel.cpp, строка 23 · function

```
void USocialGroupChannel::RefreshCompleted_GroupInfo(FGroupsResult Result)
```

AST · строки 23–36

```
25 Объявляет — IOnlineGroupsPtr GroupInterface = GroupInterfacePtr.Pin();
27 Если (GroupInterface.IsValid())
29   Объявляет — const FUniqueNetIdRepl UserId = SocialUser->GetUserId(ESocialSubsystem::Primary);
30   Объявляет — TSharedPtr<const IGroupInfo> Info = GroupInterface->GetCachedGroupInfo(*UserId, *GroupId);
31   Если (Info.IsValid())
```

<a id="sym-542444"></a>

## USocialGroupChannel::RefreshCompleted_Roster

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialGroupChannel.cpp, строка 38 · function

```
void USocialGroupChannel::RefreshCompleted_Roster(FGroupsResult Result)
```

AST · строки 38–62

```
40 Объявляет — IOnlineGroupsPtr GroupInterface = GroupInterfacePtr.Pin();
42 Если (GroupInterface.IsValid())
44   Объявляет — USocialToolkit& OwningToolkit = SocialUser->GetOwningToolkit();
45   Объявляет — const FUniqueNetIdRepl UserId = SocialUser->GetUserId(ESocialSubsystem::Primary);
47   Объявляет — TSharedPtr<const IGroupRoster> Roster = GroupInterface->GetCachedGroupRoster(*UserId, *GroupId);
48   Если (Roster.IsValid())
50     Объявляет — TArray<FGroupMember> GroupMembers;
51     Вызывает Roster->CopyEntries(GroupMembers)
53     Вызывает Members.Reset()
54     Перебор — for (const FGroupMember& GroupMember : GroupMembers)
57       Объявляет — USocialUser* NewUser = OwningToolkit.FindUser(GroupMember.GetId());
58       Вызывает Members.Add(NewUser)
```

<a id="sym-542445"></a>

## USocialPartyChatRoom::Initialize

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialPartyChatRoom.cpp, строка 14 · function

```
void USocialPartyChatRoom::Initialize(USocialUser * InSocialUser,const FChatRoomId & InChannelId,ESocialChannelType InSourceChannelType)
```

AST · строки 14–27

```
16 Вызывает Super::Initialize(InSocialUser, InChannelId, InSourceChannelType)
18 Если (USocialParty* SocialParty = GetOwningToolkit().GetSocialManager().GetPersistentParty())
20   Объявляет — TArray<UPartyMember*> PartyMembers = SocialParty->GetPartyMembers();
21   Перебор — for (UPartyMember* PartyMember : PartyMembers)
23     Вызывает PartyMember->OnLeftParty().AddUObject(this, &USocialPartyChatRoom::HandlePartyMemberLeft)
25   Вызывает SocialParty->OnPartyMemberCreated().AddUObject(this, &USocialPartyChatRoom::HandlePartyMemberJoined)
```

<a id="sym-542446"></a>

## USocialPartyChatRoom::HandlePartyMemberLeft

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialPartyChatRoom.cpp, строка 29 · function

```
void USocialPartyChatRoom::HandlePartyMemberLeft(EMemberExitedReason Reason)
```

AST · строки 29–38

```
31 Если (USocialParty* SocialParty = GetOwningToolkit().GetSocialManager().GetPersistentParty())
33   Если (SocialParty->GetNumPartyMembers() <= 1)
35     Вызывает SetIsHidden(true)
```

<a id="sym-542447"></a>

## USocialPartyChatRoom::HandlePartyMemberJoined

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialPartyChatRoom.cpp, строка 40 · function

```
void USocialPartyChatRoom::HandlePartyMemberJoined(UPartyMember & NewPartyMember)
```

AST · строки 40–50

```
42 Вызывает NewPartyMember.OnLeftParty().AddUObject(this, &USocialPartyChatRoom::HandlePartyMemberLeft)
43 Если (USocialParty* SocialParty = GetOwningToolkit().GetSocialManager().GetPersistentParty())
45   Если (GetIsHidden() && SocialParty->GetNumPartyMembers() > 1)
47     Вызывает SetIsHidden(false)
```

<a id="sym-542448"></a>

## USocialPrivateMessageChannel::Initialize

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialPrivateMessageChannel.cpp, строка 10 · function

```
void USocialPrivateMessageChannel::Initialize(USocialUser * InSocialUser,const FChatRoomId & InChannelId,ESocialChannelType InSourceChannelType)
```

AST · строки 10–16

```
12 Вызывает check(InSocialUser)
13 Вызывает SetTargetUser(*InSocialUser)
14 Вызывает SetChannelType(ESocialChannelType::Private)
15 Вызывает SetChannelDisplayName(FText::FromString(InSocialUser->GetDisplayName()))
```

<a id="sym-542449"></a>

## USocialPrivateMessageChannel::SendMessage

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialPrivateMessageChannel.cpp, строка 18 · function

```
bool USocialPrivateMessageChannel::SendMessage(const FString & InMessage)
```

AST · строки 18–45

```
20 Если (InMessage.Len() > 0)
22   Объявляет — USocialUser& LocalUser = GetOwningToolkit().GetLocalUser();
23   Объявляет — IOnlineChatPtr ChatInterface = GetChatInterface();
24   Если (ChatInterface.IsValid() && TargetUser && TargetUser != &LocalUser && TargetUser->IsFriend(ESocialSubsystem::Primary))
29     Объявляет — FUniqueNetIdRepl LocalUserId = LocalUser.GetUserId(ESocialSubsystem::Primary);
30     Объявляет — FUniqueNetIdRepl TargetUserId = TargetUser->GetUserId(ESocialSubsystem::Primary);
31     Если (LocalUserId.IsValid() && TargetUserId.IsValid() && ChatInterface->IsChatAllowed(*LocalUserId, *TargetUserId))
33       Объявляет — FString MessageToSend(InMessage);
34       Вызывает SanitizeMessage(MessageToSend)
36       Если (ChatInterface->SendPrivateChat(*LocalUserId, *TargetUserId, MessageToSend))
38         Вызывает AddMessageInternal(FSocialUserChatMessage::Create(LocalUser, MessageToSend, ChannelType))
39         Возвращает true
44 Возвращает false
```

<a id="sym-542450"></a>

## USocialPrivateMessageChannel::SetTargetUser

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialPrivateMessageChannel.cpp, строка 47 · function

```
void USocialPrivateMessageChannel::SetTargetUser(USocialUser & InTargetUser)
```

AST · строки 47–50

```
49 Записывает в TargetUser значение &InTargetUser
```

<a id="sym-542451"></a>

## USocialPrivateMessageChannel::GetTargetUser

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialPrivateMessageChannel.cpp, строка 52 · function

```
USocialUser & USocialPrivateMessageChannel::GetTargetUser() const
```

Границы Ctags · строки 52–56

```
54 Вызывает check(TargetUser)
55 Возвращает *TargetUser
```

<a id="sym-542452"></a>

## USocialReadOnlyChatChannel::Initialize

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialReadOnlyChatChannel.cpp, строка 8 · function

```
void USocialReadOnlyChatChannel::Initialize(USocialUser * InSocialUser,const FChatRoomId & InChannelId,ESocialChannelType InSourceChannelType)
```

AST · строки 8–12

```
10 Вызывает SetChannelType(ESocialChannelType::General)
11 Вызывает SetChannelDisplayName(NSLOCTEXT("AllChatChannelNS","AllChatChannelKey","All"))
```

<a id="sym-542453"></a>

## USocialReadOnlyChatChannel::SendMessage

Plugins/Online/OnlineFramework/Source/Party/Private/Chat/SocialReadOnlyChatChannel.cpp, строка 14 · function

```
bool USocialReadOnlyChatChannel::SendMessage(const FString & InMessage)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 14–17

```
16 Возвращает false
```

<a id="sym-542454"></a>

## GetLocalUserNickName

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 11 · function

```
FString GetLocalUserNickName(UWorld * World,const FUniqueNetId & LocalUserId)
```

AST · строки 11–23

```
13 Вызывает check(World)
14 Объявляет — UGameInstance* GameInstance = World->GetGameInstance();
15 Вызывает check(GameInstance)
16 Объявляет — ULocalPlayer* LP = GameInstance->FindLocalPlayerFromUniqueNetId(LocalUserId);
17 Если (LP)
19   Возвращает LP->GetNickname()
22 Возвращает TEXT("INVALID")
```

<a id="sym-542455"></a>

## UChatroom::UChatroom

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 25 · function

```
UChatroom::UChatroom()
```

AST · строки 25–29

```
26 Инициализирует — : MaxChatRoomRetries(5) , NumChatRoomRetries(0)
28 Пустое тело функции.
```

<a id="sym-542456"></a>

## UChatroom::UnregisterDelegates

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 31 · function

```
void UChatroom::UnregisterDelegates()
```

AST · строки 31–42

```
33 Объявляет — IOnlineChatPtr ChatInt = Online::GetChatInterface(GetWorld());
34 Если (ChatInt.IsValid())
36   Если (ChatRoomCreatedDelegateHandle.IsValid())
39     Вызывает ChatInt->ClearOnChatRoomCreatedDelegate_Handle(ChatRoomCreatedDelegateHandle)
```

<a id="sym-542457"></a>

## UChatroom::CreateOrJoinChatRoom

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 44 · function

```
void UChatroom::CreateOrJoinChatRoom(FUniqueNetIdRepl LocalUserId,FChatRoomId ChatRoomId,FOnChatRoomCreatedOrJoined CompletionDelegate,FChatRoomConfig RoomConfig)
```

AST · строки 44–110

```
46 Объявляет — bool bShouldFireDelegate = false;
47 Если (!ChatRoomId.IsEmpty())
49   Если (LocalUserId.IsValid())
51     Объявляет — UWorld* World = GetWorld();
52     Объявляет — IOnlineChatPtr ChatInt = Online::GetChatInterface(World);
53     Если (ChatInt.IsValid())
55       Если (!IsAlreadyInChatRoom(LocalUserId, ChatRoomId))
57         Если (CurrentChatRoomId.IsEmpty())
59           Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::CreateOrJoinChatRoom] attempting to join %ls", *ChatRoomId)
60           Записывает в CurrentChatRoomId значение ChatRoomId
62           Объявляет — FTimerManager& TM = GetTimerManager();
63           Если (TM.GetTimerRemaining(ChatRoomRetryTimerHandle) > 0)
65             Вызывает TM.ClearTimer(ChatRoomRetryTimerHandle)
68           Объявляет — FOnChatRoomJoinPublicDelegate ChatRoomDelegate;
69           Вызывает ChatRoomDelegate.BindUObject(this, &ThisClass::OnChatRoomCreatedOrJoined, CompletionDelegate, RoomConfig)
72           Записывает в ChatRoomCreatedDelegateHandle значение ChatInt->AddOnChatRoomCreatedDelegate_Handle(ChatRoomDelegate)
73           Вызывает ChatInt->CreateRoom(*LocalUserId, ChatRoomId, GetLocalUserNickName(World, *LocalUserId), RoomConfig)
75         Иначе
77           Если (ChatRoomId == CurrentChatRoomId)
79             Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::CreateOrJoinChatRoom] already joining %ls", *ChatRoomId)
81           Иначе
83             Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::CreateOrJoinChatRoom] can't join %ls already joining %ls", *ChatRoomId, *CurrentChatRoomId)
84             Записывает в bShouldFireDelegate значение true
88       Иначе
90         Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::CreateOrJoinChatRoom] already joined %ls", *ChatRoomId)
94   Иначе
96     Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::CreateOrJoinChatRoom] invalid user id")
97     Записывает в bShouldFireDelegate значение true
100 Иначе
102   Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::CreateOrJoinChatRoom] invalid chat room id")
103   Записывает в bShouldFireDelegate значение true
106 Если (bShouldFireDelegate)
108   Вызывает CompletionDelegate.ExecuteIfBound(ChatRoomId, false)
```

<a id="sym-542458"></a>

## UChatroom::OnChatRoomCreatedOrJoined

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 112 · function

```
void UChatroom::OnChatRoomCreatedOrJoined(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error,FOnChatRoomCreatedOrJoined CompletionDelegate,FChatRoomConfig RoomConfig)
```

AST · строки 112–173

```
114 Если (CurrentChatRoomId == RoomId)
116   Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::OnChatRoomCreatedOrJoined] %ls joined room %ls Success: %d%ls", *LocalUserId.ToString(), *RoomId, bWasSuccessful, !Error.IsEmpty() ? *FString::Printf(TEXT(" %s"), *Error) : TEXT(""))
119   Объявляет — const bool bAlreadyJoining = !Error.IsEmpty() && Error.Contains(TEXT("operation pending"));
120   Если (!bAlreadyJoining)
122     Объявляет — IOnlineChatPtr ChatInt = Online::GetChatInterface(GetWorld());
123     Если (ChatInt.IsValid())
125       Вызывает ChatInt->ClearOnChatRoomCreatedDelegate_Handle(ChatRoomCreatedDelegateHandle)
128     Если (bWasSuccessful)
130       Объявляет — FTimerDelegate Delegate = FTimerDelegate::CreateLambda([RoomId, CompletionDelegate, bWasSuccessful]() { // Announce that chat is available CompletionDelegate.ExecuteIfBound(RoomId, bWasSuccessful); });
136       Вызывает GetTimerManager().SetTimerForNextTick(Delegate)
138     Иначе
140       Если (NumChatRoomRetries < MaxChatRoomRetries)
142         Операция — NumChatRoomRetries++
143         Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::OnChatRoomCreatedOrJoined] retry %d/%d", NumChatRoomRetries, MaxChatRoomRetries)
145         Объявляет — FUniqueNetIdRepl StrongUserId(LocalUserId.AsShared());
147         Объявляет — auto RetryDelegate = FTimerDelegate::CreateWeakLambda(this, [this, StrongUserId, RoomId, CompletionDelegate, RoomConfig] () { // Attempt to rejoin room shortly CreateOrJoinChatRoom(StrongUserId, RoomId, CompletionDelegate, RoomConfig); });
153         Вызывает GetTimerManager().SetTimer(ChatRoomRetryTimerHandle, RetryDelegate, .3f, false)
155       Иначе
157         Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::OnChatRoomCreatedOrJoined] exceeded %d retries", MaxChatRoomRetries)
161       Вызывает CurrentChatRoomId.Empty()
164   Иначе
166     Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::OnChatRoomCreatedForRejoin] already attempting to join %ls", *CurrentChatRoomId)
169 Иначе
171   Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::OnChatRoomCreatedForRejoin] other chat room detected %ls, waiting for %ls", *RoomId, *CurrentChatRoomId)
```

<a id="sym-542459"></a>

## UChatroom::OnChatRoomCreatedOrJoined::__anon5fb08ea30102

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 131 · function

```
UChatroom::OnChatRoomCreatedOrJoined::__anon5fb08ea30102()
```

Лямбда AST · строки 131–134

```
130 Захват лямбды — [RoomId, CompletionDelegate, bWasSuccessful]
133 Вызывает CompletionDelegate.ExecuteIfBound(RoomId, bWasSuccessful)
```

<a id="sym-542460"></a>

## UChatroom::OnChatRoomCreatedOrJoined::__anon5fb08ea30202

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 148 · function

```
UChatroom::OnChatRoomCreatedOrJoined::__anon5fb08ea30202()
```

Лямбда AST · строки 148–151

```
147 Захват лямбды — [this, StrongUserId, RoomId, CompletionDelegate, RoomConfig]
150 Вызывает CreateOrJoinChatRoom(StrongUserId, RoomId, CompletionDelegate, RoomConfig)
```

<a id="sym-542461"></a>

## UChatroom::LeaveChatRoom

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 175 · function

```
void UChatroom::LeaveChatRoom(const FUniqueNetIdRepl & LocalUserId,const FOnChatRoomLeft & CompletionDelegate)
```

AST · строки 175–216

```
177 Если (!CurrentChatRoomId.IsEmpty())
179   Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::LeaveChatRoom] %ls leaving chat room %ls", *LocalUserId.ToString(), *CurrentChatRoomId)
184   Вызывает GetTimerManager().ClearTimer(ChatRoomRetryTimerHandle)
185   Вызывает ChatRoomRetryTimerHandle.Invalidate()
186   Записывает в NumChatRoomRetries значение 0
189   Объявляет — FChatRoomId ChatRoomIdCpy = CurrentChatRoomId;
190   Вызывает CurrentChatRoomId.Empty()
192   Если (IsOnline())
195     Объявляет — IOnlineChatPtr ChatInt = Online::GetChatInterface(GetWorld());
196     Если (ensure(ChatInt.IsValid()))
198       Объявляет — FOnChatRoomCreatedDelegate ChatRoomDelegate;
199       Вызывает ChatRoomDelegate.BindUObject(this, &ThisClass::OnChatRoomLeft, ChatRoomIdCpy, CompletionDelegate)
201       Записывает в ChatRoomLeftDelegateHandle значение ChatInt->AddOnChatRoomExitDelegate_Handle(ChatRoomDelegate)
202       Вызывает ChatInt->ExitRoom(*LocalUserId, ChatRoomIdCpy)
205   Иначе
207     Вызывает UE_LOGF(LogOnlineChat, Display, "[UChatroom::LeaveChatRoom] Left chat while not logged in")
209     Вызывает ChatRoomLeftInternal(ChatRoomIdCpy, CompletionDelegate)
212 Иначе
214   Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::LeaveChatRoom] %ls no chat room to leave.", *LocalUserId.ToDebugString())
```

<a id="sym-542462"></a>

## UChatroom::OnChatRoomLeft

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 218 · function

```
void UChatroom::OnChatRoomLeft(const FUniqueNetId & LocalUserId,const FChatRoomId & RoomId,bool bWasSuccessful,const FString & Error,FChatRoomId ChatRoomIdCopy,FOnChatRoomLeft CompletionDelegate)
```

AST · строки 218–237

```
220 Если (ChatRoomIdCopy == RoomId)
223   Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::OnChatRoomLeft] %ls left chat room %ls Success: %d%ls", *LocalUserId.ToDebugString(), *RoomId, bWasSuccessful, !Error.IsEmpty() ? *FString::Printf(TEXT(" %s"), *Error) : TEXT(""))
225   Объявляет — IOnlineChatPtr ChatInt = Online::GetChatInterface(GetWorld());
226   Если (ensure(ChatInt.IsValid()))
228     Вызывает ChatInt->ClearOnChatRoomExitDelegate_Handle(ChatRoomLeftDelegateHandle)
231   Вызывает ChatRoomLeftInternal(RoomId, CompletionDelegate)
233 Иначе
235   Вызывает UE_LOGF(LogOnlineChat, Verbose, "[UChatroom::OnChatRoomLeft] other chat room detected %ls, waiting for %ls", *RoomId, *ChatRoomIdCopy)
```

<a id="sym-542463"></a>

## UChatroom::ChatRoomLeftInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 239 · function

```
void UChatroom::ChatRoomLeftInternal(const FChatRoomId & RoomId,const FOnChatRoomLeft & CompletionDelegate)
```

AST · строки 239–246

```
241 Вызывает GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateLambda([CompletionDelegate, RoomId]() { // Announce that chat is available CompletionDelegate.ExecuteIfBound(RoomId); }))
```

<a id="sym-542464"></a>

## UChatroom::ChatRoomLeftInternal::__anon5fb08ea30302

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 242 · function

```
UChatroom::ChatRoomLeftInternal::__anon5fb08ea30302()
```

Лямбда AST · строки 242–245

```
241 Захват лямбды — [CompletionDelegate, RoomId]
244 Вызывает CompletionDelegate.ExecuteIfBound(RoomId)
```

<a id="sym-542465"></a>

## UChatroom::IsOnline

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 248 · function

```
bool UChatroom::IsOnline() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 248–251

```
250 Возвращает true
```

<a id="sym-542466"></a>

## UChatroom::IsAlreadyInChatRoom

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 253 · function

```
bool UChatroom::IsAlreadyInChatRoom(const FUniqueNetIdRepl & LocalUserId,const FChatRoomId & ChatRoomId) const
```

AST · строки 253–274

```
255 Если (ensure(LocalUserId.IsValid()))
257   Объявляет — UWorld* World = GetWorld();
258   Объявляет — IOnlineChatPtr ChatInt = Online::GetChatInterface(World);
259   Если (ensure(ChatInt.IsValid()))
261     Объявляет — TArray<FChatRoomId> JoinedRooms;
262     Вызывает ChatInt->GetJoinedRooms(*LocalUserId, JoinedRooms)
264     Объявляет — auto Pred = [&ChatRoomId](const FChatRoomId& OtherChatRoomId) { return OtherChatRoomId == ChatRoomId; };
269     Возвращает JoinedRooms.ContainsByPredicate(Pred)
273 Возвращает false
```

<a id="sym-542467"></a>

## UChatroom::IsAlreadyInChatRoom::__anon5fb08ea30402

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 265 · function

```
UChatroom::IsAlreadyInChatRoom::__anon5fb08ea30402(const FChatRoomId& OtherChatRoomId)
```

Лямбда AST · строки 265–267

```
264 Захват лямбды — [&ChatRoomId]
266 Возвращает OtherChatRoomId == ChatRoomId
```

<a id="sym-542468"></a>

## UChatroom::GetWorld

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 276 · function

```
UWorld * UChatroom::GetWorld() const
```

AST · строки 276–289

```
278 Если (HasAnyFlags(RF_ClassDefaultObject))
280   Вызывает UE_LOGF(LogOnlineChat, Warning, "[UChatroom::GetWorld] Called GetWorld on the CDO")
281   Возвращает nullptr
283 Иначе
285   Объявляет — UWorld* World = GetOuter() ? GetOuter()->GetWorld() : nullptr;
286   Вызывает checkf(World, TEXT("[UChatroom::GetWorld] Should have an outer that can access a world"))
287   Возвращает World
```

<a id="sym-542469"></a>

## UChatroom::GetTimerManager

Plugins/Online/OnlineFramework/Source/Party/Private/Chatroom.cpp, строка 291 · function

```
FTimerManager & UChatroom::GetTimerManager() const
```

Границы Ctags · строки 291–296

```
293 Объявляет — UWorld* World = GetWorld();
294 Вызывает check(World)
295 Возвращает World->GetTimerManager()
```

<a id="sym-542470"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 16 · function

```
DEFINE_SOCIAL_INTERACTION(AddFriend)
```

Границы Ctags · строки 16–25

```
20 Если (User.IsFriend(ESocialSubsystem::Platform))
22   Возвращает LOCTEXT("AddEpicFriend", "Add Epic friend")
24 Возвращает LOCTEXT("AddFriend", "Add friend")
```

<a id="sym-542471"></a>

## FSocialInteraction_AddFriend::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 27 · function

```
FString FSocialInteraction_AddFriend::GetSlashCommandToken()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FString()
```

<a id="sym-542472"></a>

## FSocialInteraction_AddFriend::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 32 · function

```
bool FSocialInteraction_AddFriend::CanExecute(const USocialUser & User)
```

Возвращает результат User.CanSendFriendInvite с аргументами ESocialSubsystem::Primary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает User.CanSendFriendInvite(ESocialSubsystem::Primary)
```

<a id="sym-542473"></a>

## FSocialInteraction_AddFriend::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 37 · function

```
void FSocialInteraction_AddFriend::ExecuteInteraction(USocialUser & User)
```

Передаёт управление User.SendFriendInvite с аргументами ESocialSubsystem::Primary. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает User.SendFriendInvite(ESocialSubsystem::Primary)
```

<a id="sym-542474"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 46 · function

```
DEFINE_SOCIAL_INTERACTION(AddPlatformFriend)
```

Границы Ctags · строки 46–60

```
50 Объявляет — const FName PlatformOssName = USocialManager::GetSocialOssName(ESocialSubsystem::Platform);
51 Если (PlatformOssName == PS4_SUBSYSTEM || USocialSettings::IsSonyOSS(PlatformOssName))
53   Возвращает LOCTEXT("AddPlatformFriend_PSN", "Add Playstation Network Friend")
55 Иначе
55   Если (PlatformOssName == TENCENT_SUBSYSTEM)
57     Возвращает LOCTEXT("AddPlatformFriend_Tencent", "Add WeGame Friend")
59 Возвращает LOCTEXT("AddPlatformFriend_Unknown", "Add Platform Friend")
```

<a id="sym-542475"></a>

## FSocialInteraction_AddPlatformFriend::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 62 · function

```
FString FSocialInteraction_AddPlatformFriend::GetSlashCommandToken()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает TEXT("")
```

<a id="sym-542476"></a>

## FSocialInteraction_AddPlatformFriend::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 67 · function

```
bool FSocialInteraction_AddPlatformFriend::CanExecute(const USocialUser & User)
```

Возвращает результат User.CanSendFriendInvite с аргументами ESocialSubsystem::Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает User.CanSendFriendInvite(ESocialSubsystem::Platform)
```

<a id="sym-542477"></a>

## FSocialInteraction_AddPlatformFriend::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 72 · function

```
void FSocialInteraction_AddPlatformFriend::ExecuteInteraction(USocialUser & User)
```

Передаёт управление User.SendFriendInvite с аргументами ESocialSubsystem::Platform. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает User.SendFriendInvite(ESocialSubsystem::Platform)
```

<a id="sym-542478"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 81 · function

```
DEFINE_SOCIAL_INTERACTION(RemoveFriend)
```

Возвращает результат LOCTEXT с аргументами "RemoveFriend", "Remove friend". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–86

```
85 Возвращает LOCTEXT("RemoveFriend", "Remove friend")
```

<a id="sym-542479"></a>

## FSocialInteraction_RemoveFriend::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 88 · function

```
FString FSocialInteraction_RemoveFriend::GetSlashCommandToken()
```

AST · строки 88–91

```
90 Возвращает LOCTEXT("SlashCommand_Unfriend", "unfriend").ToString()
```

<a id="sym-542480"></a>

## FSocialInteraction_RemoveFriend::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 93 · function

```
bool FSocialInteraction_RemoveFriend::CanExecute(const USocialUser & User)
```

Возвращает результат User.IsFriend с аргументами ESocialSubsystem::Primary. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает User.IsFriend(ESocialSubsystem::Primary)
```

<a id="sym-542481"></a>

## FSocialInteraction_RemoveFriend::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 98 · function

```
void FSocialInteraction_RemoveFriend::ExecuteInteraction(USocialUser & User)
```

Передаёт управление User.EndFriendship с аргументами ESocialSubsystem::Primary. Сам вызов записан как отдельная инструкция.

AST · строки 98–102

```
101 Вызывает User.EndFriendship(ESocialSubsystem::Primary)
```

<a id="sym-542482"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 108 · function

```
DEFINE_SOCIAL_INTERACTION(AcceptFriendInvite)
```

Возвращает результат LOCTEXT с аргументами "AcceptFriendInvite", "Accept". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 108–113

```
112 Возвращает LOCTEXT("AcceptFriendInvite", "Accept")
```

<a id="sym-542483"></a>

## FSocialInteraction_AcceptFriendInvite::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 115 · function

```
FString FSocialInteraction_AcceptFriendInvite::GetSlashCommandToken()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает FString()
```

<a id="sym-542484"></a>

## FSocialInteraction_AcceptFriendInvite::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 120 · function

```
bool FSocialInteraction_AcceptFriendInvite::CanExecute(const USocialUser & User)
```

AST · строки 120–123

```
122 Возвращает User.GetFriendInviteStatus(ESocialSubsystem::Primary) == EInviteStatus::PendingInbound
```

<a id="sym-542485"></a>

## FSocialInteraction_AcceptFriendInvite::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 125 · function

```
void FSocialInteraction_AcceptFriendInvite::ExecuteInteraction(USocialUser & User)
```

Передаёт управление User.AcceptFriendInvite с аргументами ESocialSubsystem::Primary. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает User.AcceptFriendInvite(ESocialSubsystem::Primary)
```

<a id="sym-542486"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 134 · function

```
DEFINE_SOCIAL_INTERACTION(RejectFriendInvite)
```

Возвращает результат LOCTEXT с аргументами "RejectFriendInvite", "Reject". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–139

```
138 Возвращает LOCTEXT("RejectFriendInvite", "Reject")
```

<a id="sym-542487"></a>

## FSocialInteraction_RejectFriendInvite::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 141 · function

```
FString FSocialInteraction_RejectFriendInvite::GetSlashCommandToken()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает FString()
```

<a id="sym-542488"></a>

## FSocialInteraction_RejectFriendInvite::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 146 · function

```
bool FSocialInteraction_RejectFriendInvite::CanExecute(const USocialUser & User)
```

AST · строки 146–149

```
148 Возвращает User.GetFriendInviteStatus(ESocialSubsystem::Primary) == EInviteStatus::PendingInbound
```

<a id="sym-542489"></a>

## FSocialInteraction_RejectFriendInvite::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 151 · function

```
void FSocialInteraction_RejectFriendInvite::ExecuteInteraction(USocialUser & User)
```

Передаёт управление User.RejectFriendInvite с аргументами ESocialSubsystem::Primary. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает User.RejectFriendInvite(ESocialSubsystem::Primary)
```

<a id="sym-542490"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 160 · function

```
DEFINE_SOCIAL_INTERACTION(Block)
```

Возвращает результат LOCTEXT с аргументами "BlockUser", "Block". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 160–165

```
164 Возвращает LOCTEXT("BlockUser", "Block")
```

<a id="sym-542491"></a>

## FSocialInteraction_Block::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 167 · function

```
FString FSocialInteraction_Block::GetSlashCommandToken()
```

AST · строки 167–170

```
169 Возвращает LOCTEXT("SlashCommand_BlockUser", "block").ToString()
```

<a id="sym-542492"></a>

## FSocialInteraction_Block::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 172 · function

```
bool FSocialInteraction_Block::CanExecute(const USocialUser & User)
```

AST · строки 172–175

```
174 Возвращает User.HasSubsystemInfo(ESocialSubsystem::Primary) && !User.IsBlocked(ESocialSubsystem::Primary) && !User.IsLocalUser()
```

<a id="sym-542493"></a>

## FSocialInteraction_Block::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 177 · function

```
void FSocialInteraction_Block::ExecuteInteraction(USocialUser & User)
```

Передаёт управление User.BlockUser с аргументами ESocialSubsystem::Primary. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает User.BlockUser(ESocialSubsystem::Primary)
```

<a id="sym-542494"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 186 · function

```
DEFINE_SOCIAL_INTERACTION(Unblock)
```

Возвращает результат LOCTEXT с аргументами "UnblockUser", "Unblock". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 186–191

```
190 Возвращает LOCTEXT("UnblockUser", "Unblock")
```

<a id="sym-542495"></a>

## FSocialInteraction_Unblock::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 193 · function

```
FString FSocialInteraction_Unblock::GetSlashCommandToken()
```

AST · строки 193–196

```
195 Возвращает LOCTEXT("SlashCommand_Unblock", "unblock").ToString()
```

<a id="sym-542496"></a>

## FSocialInteraction_Unblock::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 198 · function

```
bool FSocialInteraction_Unblock::CanExecute(const USocialUser & User)
```

AST · строки 198–201

```
200 Возвращает User.HasSubsystemInfo(ESocialSubsystem::Primary) && User.IsBlocked(ESocialSubsystem::Primary)
```

<a id="sym-542497"></a>

## FSocialInteraction_Unblock::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 203 · function

```
void FSocialInteraction_Unblock::ExecuteInteraction(USocialUser & User)
```

Передаёт управление User.UnblockUser с аргументами ESocialSubsystem::Primary. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает User.UnblockUser(ESocialSubsystem::Primary)
```

<a id="sym-542498"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 212 · function

```
DEFINE_SOCIAL_INTERACTION(PrivateMessage)
```

Возвращает результат LOCTEXT с аргументами "SendPrivateMessage", "Whisper". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 212–217

```
216 Возвращает LOCTEXT("SendPrivateMessage", "Whisper")
```

<a id="sym-542499"></a>

## FSocialInteraction_PrivateMessage::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 219 · function

```
FString FSocialInteraction_PrivateMessage::GetSlashCommandToken()
```

AST · строки 219–222

```
221 Возвращает LOCTEXT("SlashCommand_PrivateMessage", "whisper").ToString()
```

<a id="sym-542500"></a>

## FSocialInteraction_PrivateMessage::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 224 · function

```
bool FSocialInteraction_PrivateMessage::CanExecute(const USocialUser & User)
```

AST · строки 224–230

```
227 Возвращает !User.GetOwningToolkit().GetChatManager().IsChatRestricted() && (USocialManager::ShouldReadPresenceFromOnlineServices() ? User.GetOnlineStatusV2() != UE::Online::EUserPresenceStatus::Offline : User.GetOnlineStatus() != EOnlinePresenceState::Offline) && User.IsFriend()
```

<a id="sym-542501"></a>

## FSocialInteraction_PrivateMessage::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 232 · function

```
void FSocialInteraction_PrivateMessage::ExecuteInteraction(USocialUser & User)
```

AST · строки 232–237

```
234 Объявляет — USocialChatManager& ChatManager = User.GetOwningToolkit().GetChatManager();
235 Вызывает ChatManager.CreateChatChannel(User)
236 Вызывает ChatManager.FocusChatChannel(User)
```

<a id="sym-542502"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 243 · function

```
DEFINE_SOCIAL_INTERACTION(ShowPlatformProfile)
```

Возвращает результат LOCTEXT с аргументами "ShowPlatformProfile", "View Profile". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 243–248

```
247 Возвращает LOCTEXT("ShowPlatformProfile", "View Profile")
```

<a id="sym-542503"></a>

## FSocialInteraction_ShowPlatformProfile::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 250 · function

```
FString FSocialInteraction_ShowPlatformProfile::GetSlashCommandToken()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает TEXT("")
```

<a id="sym-542504"></a>

## FSocialInteraction_ShowPlatformProfile::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 255 · function

```
bool FSocialInteraction_ShowPlatformProfile::CanExecute(const USocialUser & User)
```

AST · строки 255–258

```
257 Возвращает USocialManager::GetLocalUserPlatform().IsConsole() && User.GetUserId(ESocialSubsystem::Platform).IsValid()
```

<a id="sym-542505"></a>

## FSocialInteraction_ShowPlatformProfile::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/CoreInteractions.cpp, строка 260 · function

```
void FSocialInteraction_ShowPlatformProfile::ExecuteInteraction(USocialUser & User)
```

Передаёт управление User.ShowPlatformProfile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает User.ShowPlatformProfile()
```

<a id="sym-542506"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 16 · function

```
DEFINE_SOCIAL_INTERACTION(InviteToParty)
```

Возвращает результат LOCTEXT с аргументами "InviteToParty", "Invite to party". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–21

```
20 Возвращает LOCTEXT("InviteToParty", "Invite to party")
```

<a id="sym-542507"></a>

## FSocialInteraction_InviteToParty::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 23 · function

```
FString FSocialInteraction_InviteToParty::GetSlashCommandToken()
```

AST · строки 23–26

```
25 Возвращает (LOCTEXT("SlashCommand_InviteToParty", "invite")).ToString()
```

<a id="sym-542508"></a>

## FSocialInteraction_InviteToParty::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 28 · function

```
bool FSocialInteraction_InviteToParty::CanExecute(const USocialUser & User)
```

AST · строки 28–31

```
30 Возвращает User.CanInviteToParty(IOnlinePartySystem::GetPrimaryPartyTypeId())
```

<a id="sym-542509"></a>

## FSocialInteraction_InviteToParty::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 33 · function

```
void FSocialInteraction_InviteToParty::ExecuteInteraction(USocialUser & User)
```

AST · строки 33–36

```
35 Вызывает User.InviteToParty(IOnlinePartySystem::GetPrimaryPartyTypeId())
```

<a id="sym-542510"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 42 · function

```
DEFINE_SOCIAL_INTERACTION(JoinParty)
```

Возвращает результат LOCTEXT с аргументами "JoinParty", "Join party". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–47

```
46 Возвращает LOCTEXT("JoinParty", "Join party")
```

<a id="sym-542511"></a>

## FSocialInteraction_JoinParty::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 49 · function

```
FString FSocialInteraction_JoinParty::GetSlashCommandToken()
```

AST · строки 49–52

```
51 Возвращает LOCTEXT("SlashCommand_JoinParty", "join").ToString()
```

<a id="sym-542512"></a>

## FSocialInteraction_JoinParty::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 54 · function

```
bool FSocialInteraction_JoinParty::CanExecute(const USocialUser & User)
```

AST · строки 54–58

```
56 Объявляет — FJoinPartyResult MockJoinResult = User.CheckPartyJoinability(IOnlinePartySystem::GetPrimaryPartyTypeId());
57 Возвращает MockJoinResult.WasSuccessful() && User.IsFriend()
```

<a id="sym-542513"></a>

## FSocialInteraction_JoinParty::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 60 · function

```
void FSocialInteraction_JoinParty::ExecuteInteraction(USocialUser & User)
```

AST · строки 60–63

```
62 Вызывает User.JoinParty(IOnlinePartySystem::GetPrimaryPartyTypeId(), PartyJoinMethod::Presence)
```

<a id="sym-542514"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 69 · function

```
DEFINE_SOCIAL_INTERACTION(RequestToJoinParty)
```

Возвращает результат LOCTEXT с аргументами "RequestToJoinParty", "Request to join". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 69–74

```
73 Возвращает LOCTEXT("RequestToJoinParty", "Request to join")
```

<a id="sym-542515"></a>

## FSocialInteraction_RequestToJoinParty::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 76 · function

```
FString FSocialInteraction_RequestToJoinParty::GetSlashCommandToken()
```

AST · строки 76–79

```
78 Возвращает LOCTEXT("SlashCommand_RequestToJoinParty", "requesttojoin").ToString()
```

<a id="sym-542516"></a>

## FSocialInteraction_RequestToJoinParty::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 81 · function

```
bool FSocialInteraction_RequestToJoinParty::CanExecute(const USocialUser & User)
```

AST · строки 81–84

```
83 Возвращает User.CanRequestToJoin() && User.IsFriend()
```

<a id="sym-542517"></a>

## FSocialInteraction_RequestToJoinParty::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 86 · function

```
void FSocialInteraction_RequestToJoinParty::ExecuteInteraction(USocialUser & User)
```

Передаёт управление User.RequestToJoinParty с аргументами PartyJoinMethod::RequestToJoin. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает User.RequestToJoinParty(PartyJoinMethod::RequestToJoin)
```

<a id="sym-542518"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 95 · function

```
DEFINE_SOCIAL_INTERACTION(AcceptJoinRequest)
```

Возвращает результат LOCTEXT с аргументами "AcceptJoinRequest", "Accept request". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 95–100

```
99 Возвращает LOCTEXT("AcceptJoinRequest", "Accept request")
```

<a id="sym-542519"></a>

## FSocialInteraction_AcceptJoinRequest::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 102 · function

```
FString FSocialInteraction_AcceptJoinRequest::GetSlashCommandToken()
```

AST · строки 102–105

```
104 Возвращает LOCTEXT("SlashCommand_AcceptJoinRequest", "acceptjoinrequest").ToString()
```

<a id="sym-542520"></a>

## FSocialInteraction_AcceptJoinRequest::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 107 · function

```
bool FSocialInteraction_AcceptJoinRequest::CanExecute(const USocialUser & User)
```

Возвращает результат User.HasRequestedToJoinUs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает User.HasRequestedToJoinUs()
```

<a id="sym-542521"></a>

## FSocialInteraction_AcceptJoinRequest::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 112 · function

```
void FSocialInteraction_AcceptJoinRequest::ExecuteInteraction(USocialUser & User)
```

Передаёт управление User.AcceptRequestToJoinParty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает User.AcceptRequestToJoinParty()
```

<a id="sym-542522"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 121 · function

```
DEFINE_SOCIAL_INTERACTION(DismissJoinRequest)
```

Возвращает результат LOCTEXT с аргументами "DismissJoinRequest", "Dismiss request". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 121–126

```
125 Возвращает LOCTEXT("DismissJoinRequest", "Dismiss request")
```

<a id="sym-542523"></a>

## FSocialInteraction_DismissJoinRequest::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 128 · function

```
FString FSocialInteraction_DismissJoinRequest::GetSlashCommandToken()
```

AST · строки 128–131

```
130 Возвращает LOCTEXT("SlashCommand_DismissJoinRequest", "dismissjoinrequest").ToString()
```

<a id="sym-542524"></a>

## FSocialInteraction_DismissJoinRequest::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 133 · function

```
bool FSocialInteraction_DismissJoinRequest::CanExecute(const USocialUser & User)
```

Возвращает результат User.HasRequestedToJoinUs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает User.HasRequestedToJoinUs()
```

<a id="sym-542525"></a>

## FSocialInteraction_DismissJoinRequest::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 138 · function

```
void FSocialInteraction_DismissJoinRequest::ExecuteInteraction(USocialUser & User)
```

Передаёт управление User.DismissRequestToJoinParty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает User.DismissRequestToJoinParty()
```

<a id="sym-542526"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 147 · function

```
DEFINE_SOCIAL_INTERACTION(AcceptPartyInvite)
```

Возвращает результат LOCTEXT с аргументами "AcceptPartyInvite", "Accept invite". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 147–152

```
151 Возвращает LOCTEXT("AcceptPartyInvite", "Accept invite")
```

<a id="sym-542527"></a>

## FSocialInteraction_AcceptPartyInvite::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 154 · function

```
FString FSocialInteraction_AcceptPartyInvite::GetSlashCommandToken()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–158

```
157 Возвращает FString()
```

<a id="sym-542528"></a>

## FSocialInteraction_AcceptPartyInvite::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 160 · function

```
bool FSocialInteraction_AcceptPartyInvite::CanExecute(const USocialUser & User)
```

AST · строки 160–163

```
162 Возвращает User.HasSentPartyInvite(IOnlinePartySystem::GetPrimaryPartyTypeId()) && User.CheckPartyJoinability(IOnlinePartySystem::GetPrimaryPartyTypeId()).WasSuccessful()
```

<a id="sym-542529"></a>

## FSocialInteraction_AcceptPartyInvite::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 165 · function

```
void FSocialInteraction_AcceptPartyInvite::ExecuteInteraction(USocialUser & User)
```

AST · строки 165–168

```
167 Вызывает User.JoinParty(IOnlinePartySystem::GetPrimaryPartyTypeId(), PartyJoinMethod::Invitation)
```

<a id="sym-542530"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 174 · function

```
DEFINE_SOCIAL_INTERACTION(RejectPartyInvite)
```

Возвращает результат LOCTEXT с аргументами "RejectPartyInvite", "Reject invite". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 174–179

```
178 Возвращает LOCTEXT("RejectPartyInvite", "Reject invite")
```

<a id="sym-542531"></a>

## FSocialInteraction_RejectPartyInvite::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 181 · function

```
FString FSocialInteraction_RejectPartyInvite::GetSlashCommandToken()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает FString()
```

<a id="sym-542532"></a>

## FSocialInteraction_RejectPartyInvite::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 186 · function

```
bool FSocialInteraction_RejectPartyInvite::CanExecute(const USocialUser & User)
```

AST · строки 186–189

```
188 Возвращает User.HasSentPartyInvite(IOnlinePartySystem::GetPrimaryPartyTypeId())
```

<a id="sym-542533"></a>

## FSocialInteraction_RejectPartyInvite::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 191 · function

```
void FSocialInteraction_RejectPartyInvite::ExecuteInteraction(USocialUser & User)
```

AST · строки 191–194

```
193 Вызывает User.RejectPartyInvite(IOnlinePartySystem::GetPrimaryPartyTypeId())
```

<a id="sym-542534"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 200 · function

```
DEFINE_SOCIAL_INTERACTION(LeaveParty)
```

Возвращает результат LOCTEXT с аргументами "LeaveParty", "Leave party". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 200–205

```
204 Возвращает LOCTEXT("LeaveParty", "Leave party")
```

<a id="sym-542535"></a>

## FSocialInteraction_LeaveParty::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 207 · function

```
FString FSocialInteraction_LeaveParty::GetSlashCommandToken()
```

AST · строки 207–210

```
209 Возвращает LOCTEXT("SlashCommand_LeaveParty", "leave").ToString()
```

<a id="sym-542536"></a>

## FSocialInteraction_LeaveParty::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 212 · function

```
bool FSocialInteraction_LeaveParty::CanExecute(const USocialUser & User)
```

AST · строки 212–227

```
214 Если (User.IsLocalUser())
216   Объявляет — const USocialToolkit& OwningToolkit = User.GetOwningToolkit();
217   Объявляет — const ULocalPlayer* LocalPlayer = OwningToolkit.GetOwningLocalPlayerPtr();
218   Если (!LocalPlayer || !LocalPlayer->IsPrimaryPlayer())
220     Возвращает false
223   Объявляет — const UPartyMember* LocalMember = User.GetPartyMember(IOnlinePartySystem::GetPrimaryPartyTypeId());
224   Возвращает LocalMember && LocalMember->GetParty().GetNumPartyMembers() > 1
226 Возвращает false
```

<a id="sym-542537"></a>

## FSocialInteraction_LeaveParty::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 229 · function

```
void FSocialInteraction_LeaveParty::ExecuteInteraction(USocialUser & User)
```

AST · строки 229–235

```
231 Если (const UPartyMember* LocalMember = User.GetPartyMember(IOnlinePartySystem::GetPrimaryPartyTypeId()))
233   Вызывает LocalMember->GetParty().LeaveParty()
```

<a id="sym-542538"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 241 · function

```
DEFINE_SOCIAL_INTERACTION(KickPartyMember)
```

Возвращает результат LOCTEXT с аргументами "KickPartyMember", "Kick". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 241–246

```
245 Возвращает LOCTEXT("KickPartyMember", "Kick")
```

<a id="sym-542539"></a>

## FSocialInteraction_KickPartyMember::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 248 · function

```
FString FSocialInteraction_KickPartyMember::GetSlashCommandToken()
```

AST · строки 248–251

```
250 Возвращает LOCTEXT("SlashCommand_KickMember", "kick").ToString()
```

<a id="sym-542540"></a>

## FSocialInteraction_KickPartyMember::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 253 · function

```
bool FSocialInteraction_KickPartyMember::CanExecute(const USocialUser & User)
```

AST · строки 253–258

```
255 Объявляет — const ULocalPlayer* LocalPlayer = User.GetOwningToolkit().GetOwningLocalPlayerPtr();
256 Объявляет — const UPartyMember* PartyMember = User.GetPartyMember(IOnlinePartySystem::GetPrimaryPartyTypeId());
257 Возвращает LocalPlayer && PartyMember && PartyMember->CanKickFromParty(*LocalPlayer)
```

<a id="sym-542541"></a>

## FSocialInteraction_KickPartyMember::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 260 · function

```
void FSocialInteraction_KickPartyMember::ExecuteInteraction(USocialUser & User)
```

AST · строки 260–268

```
262 Объявляет — const ULocalPlayer* LocalPlayer = User.GetOwningToolkit().GetOwningLocalPlayerPtr();
263 Объявляет — UPartyMember* PartyMember = User.GetPartyMember(IOnlinePartySystem::GetPrimaryPartyTypeId());
264 Если (LocalPlayer && PartyMember)
266   Вызывает PartyMember->KickFromParty(*LocalPlayer)
```

<a id="sym-542542"></a>

## DEFINE_SOCIAL_INTERACTION

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 274 · function

```
DEFINE_SOCIAL_INTERACTION(PromoteToPartyLeader)
```

Возвращает результат LOCTEXT с аргументами "PromoteToPartyLeader", "Promote". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 274–279

```
278 Возвращает LOCTEXT("PromoteToPartyLeader", "Promote")
```

<a id="sym-542543"></a>

## FSocialInteraction_PromoteToPartyLeader::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 281 · function

```
FString FSocialInteraction_PromoteToPartyLeader::GetSlashCommandToken()
```

AST · строки 281–284

```
283 Возвращает LOCTEXT("SlashCommand_PromoteToLeader", "promote").ToString()
```

<a id="sym-542544"></a>

## FSocialInteraction_PromoteToPartyLeader::CanExecute

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 286 · function

```
bool FSocialInteraction_PromoteToPartyLeader::CanExecute(const USocialUser & User)
```

AST · строки 286–291

```
288 Объявляет — const ULocalPlayer* LocalPlayer = User.GetOwningToolkit().GetOwningLocalPlayerPtr();
289 Объявляет — const UPartyMember* PartyMember = User.GetPartyMember(IOnlinePartySystem::GetPrimaryPartyTypeId());
290 Возвращает LocalPlayer && PartyMember && PartyMember->CanPromoteToLeader(*LocalPlayer)
```

<a id="sym-542545"></a>

## FSocialInteraction_PromoteToPartyLeader::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/PartyInteractions.cpp, строка 293 · function

```
void FSocialInteraction_PromoteToPartyLeader::ExecuteInteraction(USocialUser & User)
```

AST · строки 293–301

```
295 Объявляет — const ULocalPlayer* LocalPlayer = User.GetOwningToolkit().GetOwningLocalPlayerPtr();
296 Объявляет — UPartyMember* PartyMember = User.GetPartyMember(IOnlinePartySystem::GetPrimaryPartyTypeId());
297 Если (LocalPlayer && PartyMember)
299   Вызывает PartyMember->PromoteToPartyLeader(*LocalPlayer)
```

<a id="sym-542546"></a>

## FSocialInteractionHandle::FSocialInteractionHandle

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/SocialInteractionHandle.cpp, строка 6 · function

```
FSocialInteractionHandle::FSocialInteractionHandle(const ISocialInteractionWrapper & Wrapper)
```

AST · строки 6–8

```
7 Инициализирует — : InteractionWrapper(&Wrapper)
8 Пустое тело функции.
```

<a id="sym-542547"></a>

## FSocialInteractionHandle::IsValid

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/SocialInteractionHandle.cpp, строка 10 · function

```
bool FSocialInteractionHandle::IsValid() const
```

Результат определяет оператор != для левого операнда InteractionWrapper и правого операнда nullptr.

AST · строки 10–13

```
12 Возвращает InteractionWrapper != nullptr
```

<a id="sym-542548"></a>

## FSocialInteractionHandle::operator ==

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/SocialInteractionHandle.cpp, строка 15 · function

```
bool FSocialInteractionHandle::operator ==(const FSocialInteractionHandle & Other) const
```

Результат определяет оператор == для левого операнда InteractionWrapper и правого операнда Other.InteractionWrapper.

AST · строки 15–18

```
17 Возвращает InteractionWrapper == Other.InteractionWrapper
```

<a id="sym-542549"></a>

## FSocialInteractionHandle::GetInteractionName

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/SocialInteractionHandle.cpp, строка 20 · function

```
FName FSocialInteractionHandle::GetInteractionName() const
```

AST · строки 20–23

```
22 Возвращает InteractionWrapper ? InteractionWrapper->GetInteractionName() : NAME_None
```

<a id="sym-542550"></a>

## FSocialInteractionHandle::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/SocialInteractionHandle.cpp, строка 25 · function

```
FText FSocialInteractionHandle::GetDisplayName(const USocialUser & User) const
```

AST · строки 25–28

```
27 Возвращает InteractionWrapper ? InteractionWrapper->GetDisplayName(User) : FText::GetEmpty()
```

<a id="sym-542551"></a>

## FSocialInteractionHandle::GetSlashCommandToken

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/SocialInteractionHandle.cpp, строка 30 · function

```
FString FSocialInteractionHandle::GetSlashCommandToken() const
```

AST · строки 30–33

```
32 Возвращает InteractionWrapper ? InteractionWrapper->GetSlashCommandToken() : FString()
```

<a id="sym-542552"></a>

## FSocialInteractionHandle::IsAvailable

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/SocialInteractionHandle.cpp, строка 35 · function

```
bool FSocialInteractionHandle::IsAvailable(const USocialUser & User) const
```

AST · строки 35–38

```
37 Возвращает InteractionWrapper ? InteractionWrapper->IsAvailable(User) : false
```

<a id="sym-542553"></a>

## FSocialInteractionHandle::ExecuteInteraction

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/SocialInteractionHandle.cpp, строка 40 · function

```
void FSocialInteractionHandle::ExecuteInteraction(USocialUser & User) const
```

AST · строки 40–46

```
42 Если (InteractionWrapper)
44   Вызывает InteractionWrapper->ExecuteInteraction(User)
```

<a id="sym-542554"></a>

## FSocialInteractionHandle::ExecuteInteractionWithContext

Plugins/Online/OnlineFramework/Source/Party/Private/Interactions/SocialInteractionHandle.cpp, строка 48 · function

```
void FSocialInteractionHandle::ExecuteInteractionWithContext(USocialUser & User,const TMap<FString,FString> & AnalyticsContext) const
```

AST · строки 48–54

```
50 Если (InteractionWrapper)
52   Вызывает InteractionWrapper->ExecuteInteractionWithContext(User, AnalyticsContext)
```

<a id="sym-542555"></a>

## USocialSettingsXbl::USocialSettingsXbl

Plugins/Online/OnlineFramework/Source/Party/Private/Microsoft/SocialSettingsXbl.cpp, строка 5 · function

```
USocialSettingsXbl::USocialSettingsXbl()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-542556"></a>

## USocialSettingsXbl::ShouldApplyPlatformInvitePermissionsLive

Plugins/Online/OnlineFramework/Source/Party/Private/Microsoft/SocialSettingsXbl.cpp, строка 9 · function

```
bool USocialSettingsXbl::ShouldApplyPlatformInvitePermissionsLive()
```

AST · строки 9–13

```
11 Объявляет — const USocialSettingsXbl& SettingsCDO = *GetDefault<USocialSettingsXbl>();
12 Возвращает SettingsCDO.bApplyPlatformInvitePermissionsLive
```

<a id="sym-542557"></a>

## USocialSettingsXbl::ShouldApplyPlatformInvitePermissionsCrossplay

Plugins/Online/OnlineFramework/Source/Party/Private/Microsoft/SocialSettingsXbl.cpp, строка 15 · function

```
bool USocialSettingsXbl::ShouldApplyPlatformInvitePermissionsCrossplay()
```

AST · строки 15–19

```
17 Объявляет — const USocialSettingsXbl& SettingsCDO = *GetDefault<USocialSettingsXbl>();
18 Возвращает SettingsCDO.bApplyPlatformInvitePermissionsCrossplay
```

<a id="sym-542558"></a>

## USocialSettingsXbl::USocialSettingsXbl

Plugins/Online/OnlineFramework/Source/Party/Private/Microsoft/SocialSettingsXbl.h, строка 19 · prototype

```
USocialSettingsXbl::USocialSettingsXbl()
```

[Разбор связанной реализации](symbols-0543.md#sym-542555)

<a id="sym-542559"></a>

## USocialSettingsXbl::ShouldApplyPlatformInvitePermissionsLive

Plugins/Online/OnlineFramework/Source/Party/Private/Microsoft/SocialSettingsXbl.h, строка 22 · prototype

```
bool USocialSettingsXbl::ShouldApplyPlatformInvitePermissionsLive()
```

[Разбор связанной реализации](symbols-0543.md#sym-542556)

Комментарий исходника

```
Should GDK permissions be checked for invites received from other xbl users
```

<a id="sym-542560"></a>

## USocialSettingsXbl::ShouldApplyPlatformInvitePermissionsCrossplay

Plugins/Online/OnlineFramework/Source/Party/Private/Microsoft/SocialSettingsXbl.h, строка 24 · prototype

```
bool USocialSettingsXbl::ShouldApplyPlatformInvitePermissionsCrossplay()
```

[Разбор связанной реализации](symbols-0543.md#sym-542557)

Комментарий исходника

```
Should GDK permissions be checked for invites received from non-xbl users
```

<a id="sym-542561"></a>

## USocialToolkit::CanReceiveInviteFrom

Plugins/Online/OnlineFramework/Source/Party/Private/Microsoft/SocialToolkitXbl.cpp, строка 16 · function

```
void USocialToolkit::CanReceiveInviteFrom(USocialUser & User,const IOnlinePartyJoinInfoConstRef & Invite,TFunction<void (const bool)> && CompletionFunc)
```

AST · строки 16–111

```
18 Объявляет — bool bQueryStarted = false;
19 Если (FOnlineSubsystemGDK* OssGDK = static_cast<FOnlineSubsystemGDK*>(IOnlineSubsystem::Get(GDK_SUBSYSTEM)))
21   Если (FOnlineUserGDKPtr UserInterface = OssGDK->GetUsersGDK())
23     Объявляет — FUniqueNetIdRepl LocalUserPlatformId = GetLocalUserNetId(ESocialSubsystem::Platform);
24     Если (LocalUserPlatformId.IsValid())
27       Объявляет — const FString LocalExternalAccountType = FUserPlatform(IOnlineSubsystem::GetLocalPlatformName()).GetPlatformDescription().ExternalAccountType;
28       Объявляет — const FString InviterExternalAccountType = FUserPlatform(Invite->GetSourcePlatform()).GetPlatformDescription().ExternalAccountType;
30       Если (LocalExternalAccountType == InviterExternalAccountType && USocialSettingsXbl::ShouldApplyPlatformInvitePermissionsLive())
33         Объявляет — FUniqueNetIdRepl SocialUserPlatformId = User.GetUserId(ESocialSubsystem::Platform);
34         Если (ensure(SocialUserPlatformId.IsValid() && (SocialUserPlatformId.GetType() == GDK_SUBSYSTEM)))
36           Вызывает UE_LOGF(LogParty, Log, "%ls Inviter=[%ls] InviterPlatformId=[%ls] checking XBL invite permissions", ANSI_TO_TCHAR(__FUNCTION__), *User.ToDebugString(), *SocialUserPlatformId->ToDebugString())
39           Объявляет — const FUniqueNetIdRef& SocialUserPlatformNetIdRef = SocialUserPlatformId.GetUniqueNetId().ToSharedRef();
40           Вызывает UserInterface->QueryUserCommunicationPermissions( *LocalUserPlatformId.GetUniqueNetId(), { SocialUserPlatformNetIdRef }, // No explicit invite permission, apparently have to check for Text+Voice comms, see https://learn.microsoft.com/gaming/gdk/_content/gc/policies/XR/XR015 { XblPermission::CommunicateUsingText, XblPermission::CommunicateUsingVoice }, FOnGDKCommunicationPermissionsQueryComplete::CreateWeakLambda(this, [this, SocialUserPlatformNetIdRef, CompletionFunc](const FOnlineError& RequestStatus, const FUniqueNetIdRef& /*RequestingUser*/, const FCommunicationPermissionResultsMap& Results) { bool bCanReceiveInvites = true; if (RequestStatus.WasSuccessful()) { if (const bool* bCanCommunicate = Results.Find(SocialUserPlatformNetIdRef)) { bCanReceiveInvites = *bCanCommunicate; } } CompletionFunc(bCanReceiveInvites); }))
58           Записывает в bQueryStarted значение true
60         Иначе
62           Вызывает UE_LOGF(LogParty, Warning, "%ls SocialUserPlatformId=[%ls] ExternalAccountTypes match, but NetId unexpected", ANSI_TO_TCHAR(__FUNCTION__), *SocialUserPlatformId.ToDebugString())
65       Иначе
65         Если (LocalExternalAccountType != InviterExternalAccountType && USocialSettingsXbl::ShouldApplyPlatformInvitePermissionsCrossplay())
68           Вызывает UE_LOGF(LogParty, Log, "%ls Inviter=[%ls] checking crossplay invite permissions", ANSI_TO_TCHAR(__FUNCTION__), *User.ToDebugString())
71           Объявляет — const XblAnonymousUserType UserType = User.IsFriend(ESocialSubsystem::Primary) ? XblAnonymousUserType::CrossNetworkFriend : XblAnonymousUserType::CrossNetworkUser;
72           Вызывает UserInterface->QueryAnonymousUserCommunicationPermissions( *LocalUserPlatformId.GetUniqueNetId(), { UserType }, { XblPermission::CommunicateUsingText, XblPermission::CommunicateUsingVoice }, FOnGDKAnonymousUserCommunicationPermissionsQueryComplete::CreateWeakLambda(this, [this, UserType, CompletionFunc](const FOnlineError& RequestStatus, const FAnonymousUserCommunicationPermissionResultsMap& Results) { bool bCanReceiveInvites = true; if (RequestStatus.WasSuccessful()) { if (const bool* bCanCommunicate = Results.Find(UserType)) { bCanReceiveInvites = *bCanCommunicate; } } CompletionFunc(bCanReceiveInvites); }))
89           Записывает в bQueryStarted значение true
92     Иначе
94       Вызывает UE_LOGF(LogParty, Warning, "%ls LocalUserPlatformId=[%ls] invalid", ANSI_TO_TCHAR(__FUNCTION__), *LocalUserPlatformId.ToDebugString())
97   Иначе
99     Вызывает UE_LOGF(LogParty, Warning, "%ls UserInterface=nullptr", ANSI_TO_TCHAR(__FUNCTION__))
102 Иначе
104   Вызывает UE_LOGF(LogParty, Warning, "%ls OssGDK=nullptr", ANSI_TO_TCHAR(__FUNCTION__))
107 Если (!bQueryStarted)
109   Вызывает CompletionFunc(true)
```

<a id="sym-542562"></a>

## USocialToolkit::CanReceiveInviteFrom::__anonac48e8720102

Plugins/Online/OnlineFramework/Source/Party/Private/Microsoft/SocialToolkitXbl.cpp, строка 47 · function

```
USocialToolkit::CanReceiveInviteFrom::__anonac48e8720102(const FOnlineError& RequestStatus, const FUniqueNetIdRef& , const FCommunicationPermissionResultsMap& Results)
```

Лямбда AST · строки 47–57

```
46 Захват лямбды — [this, SocialUserPlatformNetIdRef, CompletionFunc]
48 Объявляет — bool bCanReceiveInvites = true;
49 Если (RequestStatus.WasSuccessful())
51   Если (const bool* bCanCommunicate = Results.Find(SocialUserPlatformNetIdRef))
53     Записывает в bCanReceiveInvites значение *bCanCommunicate
56 Вызывает CompletionFunc(bCanReceiveInvites)
```

<a id="sym-542563"></a>

## USocialToolkit::CanReceiveInviteFrom::__anonac48e8720202

Plugins/Online/OnlineFramework/Source/Party/Private/Microsoft/SocialToolkitXbl.cpp, строка 78 · function

```
USocialToolkit::CanReceiveInviteFrom::__anonac48e8720202(const FOnlineError& RequestStatus, const FAnonymousUserCommunicationPermissionResultsMap& Results)
```

Лямбда AST · строки 78–88

```
77 Захват лямбды — [this, UserType, CompletionFunc]
79 Объявляет — bool bCanReceiveInvites = true;
80 Если (RequestStatus.WasSuccessful())
82   Если (const bool* bCanCommunicate = Results.Find(UserType))
84     Записывает в bCanReceiveInvites значение *bCanCommunicate
87 Вызывает CompletionFunc(bCanReceiveInvites)
```

<a id="sym-542564"></a>

## UE::Party::IsRepDataAsyncLoadingEnabled

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyDataReplicator.cpp, строка 20 · function

```
bool UE::Party::IsRepDataAsyncLoadingEnabled()
```

AST · строки 20–23

```
22 Возвращает PartyDataCvars::bAsyncLoadingEnabled
```

<a id="sym-542565"></a>

## FPartyDataReplicatorHelper::ReplicateDataToMembers

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyDataReplicator.cpp, строка 26 · function

```
void FPartyDataReplicatorHelper::ReplicateDataToMembers(const FOnlinePartyRepDataBase & RepDataInstance,const UScriptStruct & RepDataType,const FOnlinePartyData & ReplicationPayload)
```

AST · строки 26–56

```
28 Если (const USocialParty* OwnerParty = static_cast<const FOnlinePartyRepDataBase*>(&RepDataInstance)->GetOwnerParty())
30   Объявляет — FUniqueNetIdRepl LocalUserId = OwnerParty->GetOwningLocalUserId();
31   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterface(OwnerParty->GetWorld());
32   Если (LocalUserId.IsValid() && PartyInterface.IsValid())
34     Объявляет — const FOnlinePartyId& PartyId = OwnerParty->GetPartyId();
35     Если (RepDataType.IsChildOf(FPartyRepData::StaticStruct()))
37       Вызывает UE_LOGF(LogParty, VeryVerbose, "Sending rep data update for party [%ls].", *OwnerParty->ToDebugString())
38       Вызывает PartyInterface->UpdatePartyData(*LocalUserId, OwnerParty->GetPartyId(), DefaultPartyDataNamespace, ReplicationPayload)
40     Иначе
40       Если (RepDataType.IsChildOf(FPartyMemberRepData::StaticStruct()))
42         Если (const UPartyMember* Owner = static_cast<const FOnlinePartyRepDataBase*>(&RepDataInstance)->GetOwningMember())
44           Записывает в LocalUserId значение Owner->GetPrimaryNetId()
45           Вызывает UE_LOGF(LogParty, VeryVerbose, "Sending rep data update for member within party [%ls].", *OwnerParty->ToDebugString())
46           Вызывает PartyInterface->UpdatePartyMemberData(*LocalUserId, OwnerParty->GetPartyId(), DefaultPartyDataNamespace, ReplicationPayload)
48         Иначе
50           Вызывает UE_LOGF(LogParty, Warning, "Sending rep data update for member within party [%ls] Could not identidy owner.", *OwnerParty->ToDebugString())
51           Вызывает PartyInterface->UpdatePartyMemberData(*LocalUserId, OwnerParty->GetPartyId(), DefaultPartyDataNamespace, ReplicationPayload)
```

<a id="sym-542566"></a>

## FPartyMemberRepData::SetOwningMember

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 18 · function

```
void FPartyMemberRepData::SetOwningMember(const UPartyMember & InOwnerMember)
```

AST · строки 18–21

```
20 Записывает в OwnerMember значение &InOwnerMember
```

<a id="sym-542567"></a>

## FPartyMemberRepData::MarkOwnerless

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 23 · function

```
void FPartyMemberRepData::MarkOwnerless()
```

Выполняет присваивание bAllowOwnerless из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–26

```
25 Записывает в bAllowOwnerless значение true
```

<a id="sym-542568"></a>

## FPartyMemberRepData::CanEditData

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 28 · function

```
bool FPartyMemberRepData::CanEditData() const
```

AST · строки 28–31

```
30 Возвращает bAllowOwnerless || (OwnerMember.IsValid() && OwnerMember->IsLocalPlayer())
```

<a id="sym-542569"></a>

## FPartyMemberRepData::CompareAgainst

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 33 · function

```
void FPartyMemberRepData::CompareAgainst(const FOnlinePartyRepDataBase & OldData) const
```

AST · строки 33–43

```
35 Объявляет — const FPartyMemberRepData& TypedOldData = static_cast<const FPartyMemberRepData&>(OldData);
37 Вызывает ComparePlatformDataPlatform(TypedOldData)
38 Вызывает ComparePlatformDataUniqueId(TypedOldData)
39 Вызывает ComparePlatformDataSessionId(TypedOldData)
40 Вызывает CompareCrossplayPreference(TypedOldData)
41 Вызывает CompareJoinInProgressDataRequest(TypedOldData)
42 Вызывает CompareJoinInProgressDataResponses(TypedOldData)
```

<a id="sym-542570"></a>

## FPartyMemberRepData::GetOwnerParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 45 · function

```
const USocialParty * FPartyMemberRepData::GetOwnerParty() const
```

AST · строки 45–48

```
47 Возвращает OwnerMember.IsValid() ? &OwnerMember->GetParty() : nullptr
```

<a id="sym-542571"></a>

## FPartyMemberRepData::GetOwningMember

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 50 · function

```
const UPartyMember * FPartyMemberRepData::GetOwningMember() const
```

AST · строки 50–53

```
52 Возвращает OwnerMember.IsValid() ? OwnerMember.Get() : nullptr
```

<a id="sym-542572"></a>

## ENUM_CLASS_FLAGS

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 59 · prototype

```
ENUM_CLASS_FLAGS(UPartyMember::EInitializingFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-542573"></a>

## UPartyMember::FDebugInitializer::FDebugInitializer

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 64 · prototype

```
UPartyMember::FDebugInitializer::FDebugInitializer(UPartyMember & InParent)
```

[Разбор связанной реализации](symbols-0543.md#sym-542620)

<a id="sym-542574"></a>

## UPartyMember::FDebugInitializer::~FDebugInitializer

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 65 · prototype

```
UPartyMember::FDebugInitializer::~FDebugInitializer()
```

[Разбор связанной реализации](symbols-0543.md#sym-542621)

<a id="sym-542575"></a>

## UPartyMember::FDebugInitializer::AddPendingAction

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 67 · prototype

```
void UPartyMember::FDebugInitializer::AddPendingAction(FString && ActionName)
```

[Разбор связанной реализации](symbols-0543.md#sym-542622)

<a id="sym-542576"></a>

## UPartyMember::FDebugInitializer::RemovePendingAction

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 68 · prototype

```
void UPartyMember::FDebugInitializer::RemovePendingAction(FString && ActionName)
```

[Разбор связанной реализации](symbols-0543.md#sym-542623)

<a id="sym-542577"></a>

## UPartyMember::FDebugInitializer::SetupWarningTimers

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 70 · prototype

```
void UPartyMember::FDebugInitializer::SetupWarningTimers()
```

[Разбор связанной реализации](symbols-0543.md#sym-542624)

<a id="sym-542578"></a>

## UPartyMember::FDebugInitializer::ClearWarningTimers

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 71 · prototype

```
void UPartyMember::FDebugInitializer::ClearWarningTimers()
```

[Разбор связанной реализации](symbols-0543.md#sym-542627)

<a id="sym-542579"></a>

## UPartyMember::FDebugInitializer::GetWaitingForString

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 72 · prototype

```
FString UPartyMember::FDebugInitializer::GetWaitingForString() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542628)

<a id="sym-542580"></a>

## __anon96eb470d0111::GetLocalToolkits

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 84 · function

```
TArray<USocialToolkit * > __anon96eb470d0111::GetLocalToolkits(const UPartyMember & InPartyMember)
```

AST · строки 84–107

```
90 Объявляет — TArray<USocialToolkit*> Toolkits;
91 Если (UGameInstance* GameInstance = InPartyMember.GetWorld()->GetGameInstance())
93   Перебор — for (ULocalPlayer* LocalPlayer : GameInstance->GetLocalPlayers())
95     Если (LIKELY(LocalPlayer != nullptr))
97       Объявляет — USocialToolkit& SocialToolkit = InPartyMember.GetParty().GetSocialManager().GetSocialToolkit(*LocalPlayer);
99       Если (SocialToolkit.IsOwnerLoggedIn() || InPartyMember.GetParty().GetPartyMember(SocialToolkit.GetLocalUserNetId(ESocialSubsystem::Primary)) != nullptr)
101         Вызывает Toolkits.Emplace(&SocialToolkit)
106 Возвращает Toolkits
```

<a id="sym-542581"></a>

## __anon96eb470d0111::AreAllSocialUsersInitialized

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 110 · function

```
bool __anon96eb470d0111::AreAllSocialUsersInitialized(const UPartyMember & InPartyMember)
```

AST · строки 110–126

```
112 Объявляет — TArray<USocialToolkit*> SocialToolkits = GetLocalToolkits(InPartyMember);
113 Если (UNLIKELY(SocialToolkits.Num() == 0))
115   Возвращает false
117 Перебор — for (USocialToolkit* SocialToolkit : SocialToolkits)
119   Если (USocialUser* SocialUser = SocialToolkit->FindUser(InPartyMember.GetPrimaryNetId()); !ensure(SocialUser != nullptr) || !SocialUser->IsInitialized())
122     Возвращает false
125 Возвращает true
```

<a id="sym-542582"></a>

## UPartyMember::UPartyMember

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 129 · function

```
UPartyMember::UPartyMember()
```

AST · строки 129–131

```
130 Пустое тело функции.
```

<a id="sym-542583"></a>

## UPartyMember::BeginDestroy

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 133 · function

```
void UPartyMember::BeginDestroy()
```

AST · строки 133–141

```
135 Вызывает Super::BeginDestroy()
137 Если (!IsTemplate())
139   Вызывает Shutdown()
```

<a id="sym-542584"></a>

## UPartyMember::InitializePartyMember

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 143 · function

```
void UPartyMember::InitializePartyMember(const FOnlinePartyMemberConstRef & InOssMember,FSimpleDelegate && OnInitComplete)
```

AST · строки 143–202

```
145 Вызывает checkf(MemberDataReplicator.IsValid(), TEXT("Child classes of UPartyMember MUST call MemberRepData.EstablishRepDataInstance with a valid FPartyMemberRepData struct instance in their constructor."))
146 Вызывает MemberDataReplicator->SetOwningMember(*this)
148 Записывает в InitializingFlags значение EInitializingFlags::InitialMemberData | EInitializingFlags::SocialUsers
149 Если (ensureAlways(!OssPartyMember.IsValid()))
151   Записывает в OssPartyMember значение InOssMember
152   Вызывает OssPartyMember->OnMemberConnectionStatusChanged().AddUObject(this, &ThisClass::HandleMemberConnectionStatusChanged)
153   Вызывает OssPartyMember->OnMemberAttributeChanged().AddUObject(this, &ThisClass::HandleMemberAttributeChanged)
155   Если (bEnableDebugInitializer)
157     Записывает в DebugInitializer значение MakeUnique<FDebugInitializer>(*this)
161   Объявляет — USocialToolkit* OwnerToolkit = GetParty().GetSocialManager().GetSocialToolkit(OssPartyMember->GetUserId());
163   Если (OwnerToolkit == nullptr)
165     Записывает в OwnerToolkit значение GetParty().GetSocialManager().GetFirstLocalUserToolkit()
167   Вызывает check(OwnerToolkit)
169   Вызывает OwnerToolkit->QueueUserDependentAction(InOssMember->GetUserId(), [this] (USocialUser& User) { DefaultSocialUser = &User; }, false)
177   Если (IsLocalPlayer())
179     Вызывает EnumRemoveFlags(InitializingFlags, EInitializingFlags::InitialMemberData)
181   Иначе
181     Если (DebugInitializer)
183       Вызывает DebugInitializer->AddPendingAction(TEXT("InitialMemberData"))
186   Вызывает OnInitializationComplete().Add(MoveTemp(OnInitComplete))
188   Объявляет — TArray<USocialToolkit*> Toolkits = GetLocalToolkits(*this);
191   Перебор — for (USocialToolkit* Toolkit : Toolkits)
193     Вызывает InitializeSocialUserForToolkit(*Toolkit)
197   Вызывает GetParty().GetSocialManager().OnSocialToolkitCreated().AddUObject(this, &UPartyMember::OnSocialToolkitCreated)
198   Вызывает GetParty().GetSocialManager().OnSocialToolkitDestroyed().AddUObject(this, &UPartyMember::OnSocialToolkitDestroyed)
200   Вызывает UE_LOGF(LogParty, Verbose, "Created new party member [%ls]", *ToDebugString())
```

<a id="sym-542585"></a>

## UPartyMember::InitializePartyMember::__anon96eb470d0202

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 171 · function

```
UPartyMember::InitializePartyMember::__anon96eb470d0202(USocialUser& User)
```

Лямбда AST · строки 171–173

```
170 Захват лямбды — [this]
172 Записывает в DefaultSocialUser значение &User
```

<a id="sym-542586"></a>

## UPartyMember::InitializeLocalMemberRepData

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 204 · function

```
void UPartyMember::InitializeLocalMemberRepData()
```

AST · строки 204–236

```
206 Вызывает UE_LOGF(LogParty, Verbose, "Initializing rep data for local member [%ls]", *ToDebugString())
208 Вызывает MemberDataReplicator->SetPlatformDataPlatform(IOnlineSubsystem::GetLocalPlatformName())
209 Вызывает MemberDataReplicator->SetPlatformDataUniqueId(DefaultSocialUser->GetUserId(ESocialSubsystem::Platform))
211 Объявляет — const USocialParty& CurrentParty = GetParty();
213 Объявляет — FString JoinMethod;
214 Если (const USocialManager::FJoinPartyAttempt* JoinAttempt = CurrentParty.GetSocialManager().GetJoinAttemptInProgress(CurrentParty.GetPartyTypeId()))
216   Записывает в JoinMethod значение JoinAttempt->JoinMethod.ToString()
217   Вызывает UE_LOGF(LogParty, Verbose, "Join method from join attempt for local member is %ls.", *JoinMethod)
219 Иначе
221   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
222   Объявляет — FOnlinePartyDataConstPtr PartyMemberData = PartyInterface.IsValid() ? PartyInterface->GetPartyMemberData(*CurrentParty.GetOwningLocalUserId(), CurrentParty.GetPartyId(), *GetPrimaryNetId(), DefaultPartyDataNamespace) : nullptr;
224   Если (PartyMemberData.IsValid())
226     Объявляет — FVariantData AttrValue;
227     Если (PartyMemberData->GetAttribute(TEXT("JoinMethod"), AttrValue))
229       Записывает в JoinMethod значение AttrValue.ToString()
230       Вызывает UE_LOGF(LogParty, Verbose, "Join method recovered from the Party member data is %ls.", *JoinMethod)
235 Вызывает MemberDataReplicator->SetJoinMethod(JoinMethod)
```

<a id="sym-542587"></a>

## UPartyMember::Shutdown

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 238 · function

```
void UPartyMember::Shutdown()
```

Передаёт управление MemberDataReplicator.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает MemberDataReplicator.Reset()
```

<a id="sym-542588"></a>

## UPartyMember::CanPromoteToLeader

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 243 · function

```
bool UPartyMember::CanPromoteToLeader(const ULocalPlayer & PerformingPlayer) const
```

AST · строки 243–246

```
245 Возвращает GetParty().CanPromoteMember(PerformingPlayer, *this)
```

<a id="sym-542589"></a>

## UPartyMember::PromoteToPartyLeader

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 248 · function

```
bool UPartyMember::PromoteToPartyLeader(const ULocalPlayer & PerformingPlayer)
```

AST · строки 248–251

```
250 Возвращает GetParty().TryPromoteMember(PerformingPlayer, *this)
```

<a id="sym-542590"></a>

## UPartyMember::CanKickFromParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 253 · function

```
bool UPartyMember::CanKickFromParty(const ULocalPlayer & PerformingPlayer) const
```

AST · строки 253–256

```
255 Возвращает GetParty().CanKickMember(PerformingPlayer, *this)
```

<a id="sym-542591"></a>

## UPartyMember::KickFromParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 258 · function

```
bool UPartyMember::KickFromParty(const ULocalPlayer & PerformingPlayer)
```

AST · строки 258–261

```
260 Возвращает GetParty().TryKickMember(PerformingPlayer, *this)
```

<a id="sym-542592"></a>

## UPartyMember::IsInitialized

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 263 · function

```
bool UPartyMember::IsInitialized() const
```

Результат определяет оператор == для левого операнда InitializingFlags и правого операнда EInitializingFlags::Done.

AST · строки 263–266

```
265 Возвращает InitializingFlags == EInitializingFlags::Done
```

<a id="sym-542593"></a>

## UPartyMember::GetParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 268 · function

```
USocialParty & UPartyMember::GetParty() const
```

Границы Ctags · строки 268–271

```
270 Возвращает *GetTypedOuter<USocialParty>()
```

<a id="sym-542594"></a>

## UPartyMember::GetPrimaryNetId

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 273 · function

```
FUniqueNetIdRepl UPartyMember::GetPrimaryNetId() const
```

AST · строки 273–277

```
275 Вызывает check(OssPartyMember.IsValid())
276 Возвращает OssPartyMember->GetUserId()
```

<a id="sym-542595"></a>

## UPartyMember::GetSocialUser

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 279 · function

```
USocialUser & UPartyMember::GetSocialUser() const
```

Границы Ctags · строки 279–282

```
281 Возвращает *DefaultSocialUser
```

<a id="sym-542596"></a>

## UPartyMember::GetSocialUser

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 284 · function

```
USocialUser * UPartyMember::GetSocialUser(const FUniqueNetIdRepl & InLocalUserId) const
```

AST · строки 284–291

```
286 Если (USocialToolkit* SocialToolkit = GetParty().GetSocialManager().GetSocialToolkit(InLocalUserId))
288   Возвращает SocialToolkit->FindUser(GetPrimaryNetId())
290 Возвращает nullptr
```

<a id="sym-542597"></a>

## UPartyMember::GetDisplayName

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 293 · function

```
FString UPartyMember::GetDisplayName() const
```

AST · строки 293–296

```
295 Возвращает OssPartyMember->GetDisplayName(GetRepData().GetPlatformDataPlatform())
```

<a id="sym-542598"></a>

## UPartyMember::GetPlatformOssName

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 298 · function

```
FName UPartyMember::GetPlatformOssName() const
```

AST · строки 298–301

```
300 Возвращает MemberDataReplicator->GetPlatformDataUniqueId().GetType()
```

<a id="sym-542599"></a>

## UPartyMember::ToDebugString

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 303 · function

```
FString UPartyMember::ToDebugString(bool bIncludePartyId) const
```

AST · строки 303–319

```
305 Объявляет — FString MemberIdentifierStr;
307 Ветка препроцессора — #if UE_BUILD_SHIPPING
308   Записывает в MemberIdentifierStr значение GetPrimaryNetId().ToDebugString()
309   Ветка препроцессора — #else
311     Записывает в MemberIdentifierStr значение FString::Printf(TEXT("%s (%s)"), *GetDisplayName(), *GetPrimaryNetId().ToDebugString())
314 Если (bIncludePartyId)
316   Возвращает FString::Printf(TEXT("%s, Party (%s)"), *MemberIdentifierStr, *GetParty().GetPartyId().ToDebugString())
318 Возвращает MemberIdentifierStr
```

<a id="sym-542600"></a>

## UPartyMember::IsPartyLeader

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 321 · function

```
bool UPartyMember::IsPartyLeader() const
```

AST · строки 321–324

```
323 Возвращает GetParty().GetPartyLeader() == this
```

<a id="sym-542601"></a>

## UPartyMember::IsLocalPlayer

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 326 · function

```
bool UPartyMember::IsLocalPlayer() const
```

AST · строки 326–329

```
328 Возвращает GetParty().GetSocialManager().IsLocalUser(GetPrimaryNetId(), ESocialSubsystem::Primary)
```

<a id="sym-542602"></a>

## UPartyMember::NotifyMemberDataReceived

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 331 · function

```
void UPartyMember::NotifyMemberDataReceived(const FOnlinePartyData & MemberData)
```

AST · строки 331–350

```
333 Вызывает UE_LOGF(LogParty, VeryVerbose, "Received updated rep data for member [%ls]", *ToDebugString())
335 Вызывает check(MemberDataReplicator.IsValid())
336 Вызывает MemberDataReplicator.ProcessReceivedData(this, MemberData/*, bHasReceivedInitialData*/)
338 Если (EnumHasAnyFlags(InitializingFlags, EInitializingFlags::InitialMemberData))
340   Если (DebugInitializer)
342     Вызывает DebugInitializer->RemovePendingAction(TEXT("InitialMemberData"))
344   Вызывает EnumRemoveFlags(InitializingFlags, EInitializingFlags::InitialMemberData)
345   Если (InitializingFlags == EInitializingFlags::Done)
347     Вызывает FinishInitializing()
```

<a id="sym-542603"></a>

## UPartyMember::NotifyMemberPromoted

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 352 · function

```
void UPartyMember::NotifyMemberPromoted()
```

AST · строки 352–356

```
354 Вызывает UE_LOGF(LogParty, Log, "Member [%ls] promoted to party leader.", *ToDebugString())
355 Вызывает OnMemberPromotedInternal()
```

<a id="sym-542604"></a>

## UPartyMember::NotifyMemberDemoted

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 358 · function

```
void UPartyMember::NotifyMemberDemoted()
```

AST · строки 358–362

```
360 Вызывает UE_LOGF(LogParty, Log, "Member [%ls] is no longer party leader.", *ToDebugString())
361 Вызывает OnMemberDemotedInternal()
```

<a id="sym-542605"></a>

## UPartyMember::NotifyRemovedFromParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 364 · function

```
void UPartyMember::NotifyRemovedFromParty(EMemberExitedReason ExitReason)
```

AST · строки 364–368

```
366 Вызывает UE_LOGF(LogParty, Log, "Member [%ls] is no longer in the party. Reason = [%ls]", *ToDebugString(), ToString(ExitReason))
367 Вызывает OnRemovedFromPartyInternal(ExitReason)
```

<a id="sym-542606"></a>

## UPartyMember::FinishInitializing

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 370 · function

```
void UPartyMember::FinishInitializing()
```

AST · строки 370–385

```
372 Вызывает check(InitializingFlags == EInitializingFlags::Done)
373 Вызывает DebugInitializer.Reset()
375 Вызывает DefaultSocialUser->SetUserLocalAttribute(ESocialSubsystem::Primary, USER_ATTR_PREFERRED_DISPLAYNAME, OssPartyMember->GetDisplayName())
377 Если (IsLocalPlayer())
379   Вызывает InitializeLocalMemberRepData()
382 Вызывает UE_LOGF(LogParty, Verbose, "PartyMember [%ls] is now fully initialized.", *ToDebugString())
383 Вызывает OnInitializationComplete().Broadcast()
384 Вызывает OnInitializationComplete().Clear()
```

<a id="sym-542607"></a>

## UPartyMember::OnMemberPromotedInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 387 · function

```
void UPartyMember::OnMemberPromotedInternal()
```

AST · строки 387–390

```
389 Вызывает OnPromotedToLeader().Broadcast()
```

<a id="sym-542608"></a>

## UPartyMember::OnMemberDemotedInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 392 · function

```
void UPartyMember::OnMemberDemotedInternal()
```

AST · строки 392–395

```
394 Вызывает OnDemoted().Broadcast()
```

<a id="sym-542609"></a>

## UPartyMember::OnRemovedFromPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 397 · function

```
void UPartyMember::OnRemovedFromPartyInternal(EMemberExitedReason ExitReason)
```

AST · строки 397–400

```
399 Вызывает OnLeftParty().Broadcast(ExitReason)
```

<a id="sym-542610"></a>

## UPartyMember::InitializeSocialUserForToolkit

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 402 · function

```
void UPartyMember::InitializeSocialUserForToolkit(USocialToolkit & Toolkit)
```

AST · строки 402–428

```
405 Объявляет — USocialUser* ToolkitUser = nullptr;
406 Вызывает Toolkit.QueueUserDependentAction(OssPartyMember->GetUserId(), [&ToolkitUser] (USocialUser& User) { ToolkitUser = &User; }, /*bExecutePostInit=*/false)
411 Вызывает check(ToolkitUser)
413 Объявляет — FUniqueNetIdRepl LocalUserId = Toolkit.GetLocalUserNetId(ESocialSubsystem::Primary);
414 Вызывает UE_LOGF(LogParty, Verbose, "%s - QUDA returned SocialUser [%ls (%p)] for %ls", __FUNCTION__, *GetFullNameSafe(ToolkitUser), ToolkitUser, *LocalUserId.ToDebugString())
418 Если (EnumHasAnyFlags(InitializingFlags, EInitializingFlags::SocialUsers))
420   Вызывает UE_LOGF(LogParty, Log, "%s - Registering Init Complete Handler for [%ls (%p)]", __FUNCTION__, *GetFullNameSafe(ToolkitUser), ToolkitUser)
422   Если (DebugInitializer)
424     Вызывает DebugInitializer->AddPendingAction(LocalUserId.ToString())
426   Вызывает ToolkitUser->RegisterInitCompleteHandler(FOnNewSocialUserInitialized::CreateUObject(this, &UPartyMember::HandleSocialUserInitialized))
```

<a id="sym-542611"></a>

## UPartyMember::InitializeSocialUserForToolkit::__anon96eb470d0302

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 408 · function

```
UPartyMember::InitializeSocialUserForToolkit::__anon96eb470d0302(USocialUser& User)
```

Лямбда AST · строки 408–410

```
407 Захват лямбды — [&ToolkitUser]
409 Записывает в ToolkitUser значение &User
```

<a id="sym-542612"></a>

## UPartyMember::HandleSocialUserInitialized

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 430 · function

```
void UPartyMember::HandleSocialUserInitialized(USocialUser & InitializedUser)
```

AST · строки 430–450

```
432 Объявляет — FUniqueNetIdRepl LocalUserId = InitializedUser.GetOwningToolkit().GetLocalUserNetId(ESocialSubsystem::Primary);
433 Вызывает UE_LOGF(LogParty, VeryVerbose, "PartyMember [%ls]'s underlying SocialUser has been initialized for local user [%ls]", *ToDebugString(), *LocalUserId.ToDebugString())
435 Если (EnumHasAnyFlags(InitializingFlags, EInitializingFlags::SocialUsers))
437   Если (DebugInitializer)
439     Вызывает DebugInitializer->RemovePendingAction(LocalUserId.ToString())
441   Если (AreAllSocialUsersInitialized(*this))
443     Вызывает EnumRemoveFlags(InitializingFlags, EInitializingFlags::SocialUsers)
444     Если (InitializingFlags == EInitializingFlags::Done)
446       Вызывает FinishInitializing()
```

<a id="sym-542613"></a>

## UPartyMember::GetMemberConnectionStatus

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 452 · function

```
EMemberConnectionStatus UPartyMember::GetMemberConnectionStatus() const
```

AST · строки 452–459

```
454 Если (OssPartyMember.IsValid())
456   Возвращает OssPartyMember->MemberConnectionStatus
458 Возвращает EMemberConnectionStatus::Uninitialized
```

<a id="sym-542614"></a>

## UPartyMember::HandleMemberConnectionStatusChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 461 · function

```
void UPartyMember::HandleMemberConnectionStatusChanged(const FUniqueNetId & ChangedUserId,const EMemberConnectionStatus NewMemberConnectionStatus,const EMemberConnectionStatus PreviousMemberConnectionStatus)
```

AST · строки 461–464

```
463 Вызывает OnMemberConnectionStatusChanged().Broadcast()
```

<a id="sym-542615"></a>

## UPartyMember::HandleMemberAttributeChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 466 · function

```
void UPartyMember::HandleMemberAttributeChanged(const FUniqueNetId & ChangedUserId,const FString & Attribute,const FString & NewValue,const FString & OldValue)
```

AST · строки 466–472

```
468 Если (Attribute == USER_ATTR_DISPLAYNAME)
470   Вызывает OnDisplayNameChanged().Broadcast()
```

<a id="sym-542616"></a>

## UPartyMember::OnSocialToolkitCreated

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 474 · function

```
void UPartyMember::OnSocialToolkitCreated(USocialToolkit & Toolkit)
```

AST · строки 474–491

```
476 Если (Toolkit.IsOwnerLoggedIn())
478   Вызывает OnSocialToolkitLoggedIn(Toolkit)
480 Иначе
482   Вызывает Toolkit.OnLoginChanged().AddWeakLambda(this, [this, Toolkit = TObjectPtr<USocialToolkit>(&Toolkit)](bool bLoggedIn) { if (bLoggedIn) { OnSocialToolkitLoggedIn(*Toolkit); Toolkit->OnLoginChanged().RemoveAll(this); } })
```

<a id="sym-542617"></a>

## UPartyMember::OnSocialToolkitCreated::__anon96eb470d0402

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 483 · function

```
UPartyMember::OnSocialToolkitCreated::__anon96eb470d0402(bool bLoggedIn)
```

Лямбда AST · строки 483–489

```
482 Захват лямбды — [this, Toolkit = TObjectPtr<USocialToolkit>(&Toolkit)]
484 Если (bLoggedIn)
486   Вызывает OnSocialToolkitLoggedIn(*Toolkit)
487   Вызывает Toolkit->OnLoginChanged().RemoveAll(this)
```

<a id="sym-542618"></a>

## UPartyMember::OnSocialToolkitLoggedIn

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 493 · function

```
void UPartyMember::OnSocialToolkitLoggedIn(USocialToolkit & Toolkit)
```

Передаёт управление InitializeSocialUserForToolkit с аргументами Toolkit. Сам вызов записан как отдельная инструкция.

AST · строки 493–496

```
495 Вызывает InitializeSocialUserForToolkit(Toolkit)
```

<a id="sym-542619"></a>

## UPartyMember::OnSocialToolkitDestroyed

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 498 · function

```
void UPartyMember::OnSocialToolkitDestroyed(USocialToolkit & Toolkit)
```

AST · строки 498–516

```
500 Если (EnumHasAnyFlags(InitializingFlags, EInitializingFlags::SocialUsers))
502   Если (DebugInitializer)
504     Объявляет — FUniqueNetIdRepl LocalUserId = Toolkit.GetLocalUserNetId(ESocialSubsystem::Primary);
505     Вызывает DebugInitializer->RemovePendingAction(LocalUserId.ToString())
507   Если (AreAllSocialUsersInitialized(*this))
509     Вызывает EnumRemoveFlags(InitializingFlags, EInitializingFlags::SocialUsers)
510     Если (InitializingFlags == EInitializingFlags::Done)
512       Вызывает FinishInitializing()
```

<a id="sym-542620"></a>

## UPartyMember::FDebugInitializer::FDebugInitializer

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 518 · function

```
UPartyMember::FDebugInitializer::FDebugInitializer(UPartyMember & InParent)
```

Передаёт управление SetupWarningTimers без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 518–523

```
522 Вызывает SetupWarningTimers()
```

<a id="sym-542621"></a>

## UPartyMember::FDebugInitializer::~FDebugInitializer

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 525 · function

```
UPartyMember::FDebugInitializer::~FDebugInitializer()
```

Границы Ctags · строки 525–536

```
527 Вызывает ClearWarningTimers()
528 Если (Parent.InitializingFlags == UPartyMember::EInitializingFlags::Done)
530   Вызывает UE_LOGF(LogParty, VeryVerbose, "%ls [%0.2f] Complete", *ParentDebugString, FPlatformTime::Seconds() - StartTime)
532 Иначе
534   Вызывает UE_LOGF(LogParty, Verbose, "%ls [%0.2f] destroyed before initializing completed", *ParentDebugString, FPlatformTime::Seconds() - StartTime)
```

<a id="sym-542622"></a>

## UPartyMember::FDebugInitializer::AddPendingAction

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 538 · function

```
void UPartyMember::FDebugInitializer::AddPendingAction(FString && InAction)
```

Границы Ctags · строки 538–542

```
540 Вызывает UE_LOGF(LogParty, VeryVerbose, "%ls Waiting for [%ls]", *ParentDebugString, *InAction)
541 Вызывает PendingActions.AddUnique(MoveTemp(InAction))
```

<a id="sym-542623"></a>

## UPartyMember::FDebugInitializer::RemovePendingAction

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 544 · function

```
void UPartyMember::FDebugInitializer::RemovePendingAction(FString && InAction)
```

Границы Ctags · строки 544–548

```
546 Вызывает UE_LOGF(LogParty, VeryVerbose, "%ls No longer waiting for [%ls]. Time elapsed %0.2f", *ParentDebugString, *InAction, FPlatformTime::Seconds() - StartTime)
547 Вызывает PendingActions.Remove(MoveTemp(InAction))
```

<a id="sym-542624"></a>

## UPartyMember::FDebugInitializer::SetupWarningTimers

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 550 · function

```
void UPartyMember::FDebugInitializer::SetupWarningTimers()
```

Границы Ctags · строки 550–573

```
552 Объявляет — double WarningTimeSeconds = 10.0;
553 Вызывает GConfig->GetDouble(TEXT("/Script/Party.PartyMember"), TEXT("DebugInitializer.WarnSeconds"), WarningTimeSeconds, GGameIni)
554 Если (WarningTimeSeconds > 0.0)
556   Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("UPartyMember::FDebugInitializer"), WarningTimeSeconds, [this, WarningTimeSeconds](float)->bool { UE_LOGF(LogParty, Warning, "%ls [%0.2f] Initialization not complete. Waiting for: %ls", *ParentDebugString, FPlatformTime::Seconds() - StartTime, *GetWaitingForString()); double ErrorTimeSeconds = 30.0; GConfig->GetDouble(TEXT("/Script/Party.PartyMember"), TEXT("DebugInitializer.ErrorSeconds"), ErrorTimeSeconds, GGameIni); if ((ErrorTimeSeconds - WarningTimeSeconds) > 0.0) { TickHandle = FTSTicker::GetCoreTicker().AddTicker(TEXT("UPartyMember::FDebugInitializer"), (ErrorTimeSeconds - WarningTimeSeconds), [this](float)->bool { UE_LOGF(LogParty, Error, "%ls [%0.2f] Initialization not complete. Waiting for: %ls", *ParentDebugString, FPlatformTime::Seconds() - StartTime, *GetWaitingForString()); TickHandle.Reset(); return false; }); } return false; })
```

<a id="sym-542625"></a>

## UPartyMember::FDebugInitializer::SetupWarningTimers::__anon96eb470d0502

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 557 · function

```
bool UPartyMember::FDebugInitializer::SetupWarningTimers::__anon96eb470d0502(float)
```

Лямбда AST · строки 557–571

```
556 Захват лямбды — [this, WarningTimeSeconds]
558 Вызывает UE_LOGF(LogParty, Warning, "%ls [%0.2f] Initialization not complete. Waiting for: %ls", *ParentDebugString, FPlatformTime::Seconds() - StartTime, *GetWaitingForString())
559 Объявляет — double ErrorTimeSeconds = 30.0;
560 Вызывает GConfig->GetDouble(TEXT("/Script/Party.PartyMember"), TEXT("DebugInitializer.ErrorSeconds"), ErrorTimeSeconds, GGameIni)
561 Если ((ErrorTimeSeconds - WarningTimeSeconds) > 0.0)
563   Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("UPartyMember::FDebugInitializer"), (ErrorTimeSeconds - WarningTimeSeconds), [this](float)->bool { UE_LOGF(LogParty, Error, "%ls [%0.2f] Initialization not complete. Waiting for: %ls", *ParentDebugString, FPlatformTime::Seconds() - StartTime, *GetWaitingForString()); TickHandle.Reset(); return false; })
570 Возвращает false
```

<a id="sym-542626"></a>

## UPartyMember::FDebugInitializer::SetupWarningTimers::__anon96eb470d0502::__anon96eb470d0602

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 564 · function

```
bool UPartyMember::FDebugInitializer::SetupWarningTimers::__anon96eb470d0502::__anon96eb470d0602(float)
```

Лямбда AST · строки 564–568

```
563 Захват лямбды — [this]
565 Вызывает UE_LOGF(LogParty, Error, "%ls [%0.2f] Initialization not complete. Waiting for: %ls", *ParentDebugString, FPlatformTime::Seconds() - StartTime, *GetWaitingForString())
566 Вызывает TickHandle.Reset()
567 Возвращает false
```

<a id="sym-542627"></a>

## UPartyMember::FDebugInitializer::ClearWarningTimers

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 575 · function

```
void UPartyMember::FDebugInitializer::ClearWarningTimers()
```

Границы Ctags · строки 575–581

```
577 Если (TickHandle.IsValid())
579   Вызывает FTSTicker::RemoveTicker(TickHandle)
```

<a id="sym-542628"></a>

## UPartyMember::FDebugInitializer::GetWaitingForString

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 583 · function

```
FString UPartyMember::FDebugInitializer::GetWaitingForString() const
```

Границы Ctags · строки 583–600

```
585 Объявляет — TArray<FString> WaitingForStrings;
586 Вызывает WaitingForStrings.Emplace(TEXT("Flags: ") + FString::JoinBy(MakeFlagsRange(Parent.InitializingFlags), TEXT("|"), [](UPartyMember::EInitializingFlags Flag) { switch (Flag) { case UPartyMember::EInitializingFlags::SocialUsers: return TEXT("SocialUsers"); case UPartyMember::EInitializingFlags::InitialMemberData: return TEXT("InitialMemberData"); default: return TEXT("Unknown"); } }))
595 Перебор — for (const FString& PendingAction : PendingActions)
597   Вызывает WaitingForStrings.Emplace(PendingAction)
599 Возвращает FString::Join(WaitingForStrings, TEXT(","))
```

<a id="sym-542629"></a>

## UPartyMember::FDebugInitializer::GetWaitingForString::__anon96eb470d0702

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 587 · function

```
UPartyMember::FDebugInitializer::GetWaitingForString::__anon96eb470d0702(UPartyMember::EInitializingFlags Flag)
```

Лямбда AST · строки 587–594

```
586 Захват лямбды — []
588 Выбор ветви — switch (Flag)
590   Ветка UPartyMember::EInitializingFlags::SocialUsers
590     Возвращает TEXT("SocialUsers")
591   Ветка UPartyMember::EInitializingFlags::InitialMemberData
591     Возвращает TEXT("InitialMemberData")
592   Ветка default
592     Возвращает TEXT("Unknown")
```

<a id="sym-542630"></a>

## UE::OnlineFramework::OnPartyMemberInitializeComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyMember.cpp, строка 604 · function

```
void UE::OnlineFramework::OnPartyMemberInitializeComplete(UPartyMember & InPartyMember,FSimpleDelegate && InDelegate)
```

AST · строки 604–614

```
606 Если (InPartyMember.IsInitialized())
608   Вызывает InDelegate.ExecuteIfBound()
610 Иначе
612   Вызывает InPartyMember.OnInitializationComplete().Add(MoveTemp(InDelegate))
```

<a id="sym-542631"></a>

## IsTencentPlatform

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 19 · function

```
bool IsTencentPlatform()
```

AST · строки 19–22

```
21 Возвращает USocialManager::GetSocialOssName(ESocialSubsystem::Platform) == TENCENT_SUBSYSTEM
```

<a id="sym-542632"></a>

## FindPlatformDescriptionByOss

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 110 · function

```
const FSocialPlatformDescription * FindPlatformDescriptionByOss(FName OssName)
```

Возвращает результат USocialSettings::GetSocialPlatformDescriptionForOnlineSubsystem с аргументами OssName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает USocialSettings::GetSocialPlatformDescriptionForOnlineSubsystem(OssName)
```

<a id="sym-542633"></a>

## FPartyPlatformSessionManager::DoesOssNeedPartySession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 115 · function

```
bool FPartyPlatformSessionManager::DoesOssNeedPartySession(FName OssName)
```

AST · строки 115–119

```
117 Объявляет — const FSocialPlatformDescription* const PlatformDescription = FindPlatformDescriptionByOss(OssName);
118 Возвращает PlatformDescription && !PlatformDescription->SessionType.IsEmpty()
```

<a id="sym-542634"></a>

## FPartyPlatformSessionManager::GetOssPartySessionType

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 121 · function

```
TOptional<FString> FPartyPlatformSessionManager::GetOssPartySessionType(FName OssName)
```

AST · строки 121–130

```
123 Объявляет — TOptional<FString> SessionType;
124 Объявляет — const FSocialPlatformDescription* const PlatformDescription = FindPlatformDescriptionByOss(OssName);
125 Если (PlatformDescription && !PlatformDescription->SessionType.IsEmpty())
127   Вызывает SessionType.Emplace(PlatformDescription->SessionType)
129 Возвращает SessionType
```

<a id="sym-542635"></a>

## FPartyPlatformSessionManager::Create

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 132 · function

```
TSharedRef<FPartyPlatformSessionManager> FPartyPlatformSessionManager::Create(USocialManager & InSocialManager)
```

AST · строки 132–137

```
134 Объявляет — TSharedRef<FPartyPlatformSessionManager> NewManager = MakeShareable(new FPartyPlatformSessionManager(InSocialManager));
135 Вызывает NewManager->InitSessionManager()
136 Возвращает NewManager
```

<a id="sym-542636"></a>

## FPartyPlatformSessionManager::FPartyPlatformSessionManager

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 139 · function

```
FPartyPlatformSessionManager::FPartyPlatformSessionManager(USocialManager & InSocialManager)
```

AST · строки 139–144

```
140 Инициализирует — : SocialManager(InSocialManager) , PlatformOssName(USocialManager::GetSocialOssName(ESocialSubsystem::Platform))
143 Вызывает check(FPartyPlatformSessionManager::DoesOssNeedPartySession(PlatformOssName))
```

<a id="sym-542637"></a>

## FPartyPlatformSessionManager::InitSessionManager

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 146 · function

```
void FPartyPlatformSessionManager::InitSessionManager()
```

AST · строки 146–149

```
148 Вызывает SocialManager.OnPartyJoined().AddSP(this, &FPartyPlatformSessionManager::HandlePartyJoined)
```

<a id="sym-542638"></a>

## FPartyPlatformSessionManager::CreateMonitor

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 151 · function

```
void FPartyPlatformSessionManager::CreateMonitor(USocialParty & Party)
```

AST · строки 151–156

```
153 Объявляет — TSharedRef<FPartyPlatformSessionMonitor> NewMonitor = FPartyPlatformSessionMonitor::Create(AsShared(), Party);
154 Вызывает ActiveMonitors.Add(NewMonitor)
155 Вызывает NewMonitor->OnShutdownComplete.BindSP(this, &FPartyPlatformSessionManager::HandleMonitorShutdownComplete)
```

<a id="sym-542639"></a>

## FPartyPlatformSessionManager::FindSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 158 · function

```
bool FPartyPlatformSessionManager::FindSession(const USocialUser & User,const FOnFindSessionAttemptComplete & OnAttemptComplete)
```

AST · строки 158–174

```
160 Вызывает UE_LOGF(LogParty, Log, "FPartyPlatformSessionManager finding party platform session of user [%ls]", *User.GetDisplayName())
162 Объявляет — FSessionId SessionId;
163 Объявляет — FUniqueNetIdRepl UserPlatformId;
164 Если (const FOnlineUserPresence* PlatformPresence = User.GetFriendPresenceInfo(ESocialSubsystem::Platform))
166   Если (PlatformPresence->SessionId)
168     Записывает в SessionId значение PlatformPresence->SessionId->ToString()
171   Записывает в UserPlatformId значение User.GetUserId(ESocialSubsystem::Platform)
173 Возвращает FindSessionInternal(SessionId, UserPlatformId, OnAttemptComplete)
```

<a id="sym-542640"></a>

## FPartyPlatformSessionManager::FindSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 176 · function

```
bool FPartyPlatformSessionManager::FindSession(const FPartyPlatformSessionInfo & SessionInfo,const FOnFindSessionAttemptComplete & OnAttemptComplete)
```

AST · строки 176–190

```
178 Вызывает UE_LOGF(LogParty, Log, "FPartyPlatformSessionManager finding party platform session [%ls]", *SessionInfo.ToDebugString())
180 Объявляет — const USocialToolkit* SocialToolkit = SocialManager.GetFirstLocalUserToolkit();
181 Вызывает check(SocialToolkit)
184 Объявляет — const USocialUser* SessionOwnerUser = SocialToolkit->FindUser(SessionInfo.OwnerPrimaryId);
185 Если (ensure(SessionOwnerUser))
187   Возвращает FindSessionInternal(SessionInfo.SessionId, SessionOwnerUser->GetUserId(ESocialSubsystem::Platform), OnAttemptComplete)
189 Возвращает false
```

<a id="sym-542641"></a>

## FPartyPlatformSessionManager::GetSessionInterface

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 192 · function

```
IOnlineSessionPtr FPartyPlatformSessionManager::GetSessionInterface()
```

AST · строки 192–195

```
194 Возвращает Online::GetSessionInterfaceChecked(SocialManager.GetWorld(), PlatformOssName)
```

<a id="sym-542642"></a>

## FPartyPlatformSessionManager::GetFriendsInterface

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 197 · function

```
IOnlineFriendsPtr FPartyPlatformSessionManager::GetFriendsInterface()
```

AST · строки 197–200

```
199 Возвращает Online::GetFriendsInterfaceChecked(SocialManager.GetWorld(), PlatformOssName)
```

<a id="sym-542643"></a>

## FPartyPlatformSessionManager::GetLocalUserPlatformId

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 202 · function

```
FUniqueNetIdRepl FPartyPlatformSessionManager::GetLocalUserPlatformId() const
```

Возвращает результат SocialManager.GetFirstLocalUserId с аргументами ESocialSubsystem::Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает SocialManager.GetFirstLocalUserId(ESocialSubsystem::Platform)
```

<a id="sym-542644"></a>

## FPartyPlatformSessionManager::FindSessionInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 207 · function

```
bool FPartyPlatformSessionManager::FindSessionInternal(const FSessionId & SessionIdString,const FUniqueNetIdRepl & SessionOwnerId,const FOnFindSessionAttemptComplete & OnAttemptComplete)
```

AST · строки 207–256

```
209 Если (!SessionIdString.IsEmpty() && SessionOwnerId.IsValid())
211   Объявляет — const FUniqueNetIdRepl& LocalUserPlatformId = GetLocalUserPlatformId();
212   Если (ensure(LocalUserPlatformId.IsValid()))
214     Объявляет — const IOnlineSessionPtr& SessionInterface = GetSessionInterface();
215     Объявляет — FUniqueNetIdPtr SessionId = SessionInterface->CreateSessionIdFromString(SessionIdString);
216     Если (SessionId.IsValid())
218       Ветка препроцессора — #if !UE_BUILD_SHIPPING
219         Объявляет — float DelaySeconds = FMath::Max(0.f, PlatformSessionFindDelay);
220         Если (DelaySeconds > 0.f || ForcePlatformSessionFindFailure != 0)
222           Вызывает UE_LOGF(LogParty, Warning, "PartyPlatformSessionMonitor adding artificial delay of %0.2fs to session find attempt", DelaySeconds)
224           Объявляет — TWeakPtr<FPartyPlatformSessionManager> AsWeakPtr = SharedThis(this);
225           Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [AsWeakPtr, SessionId, SessionIdString, SessionOwnerId, LocalUserPlatformId, OnAttemptComplete, this](float) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FPartyPlatformSessionManager_FindSessionAttempt); if (AsWeakPtr.IsValid()) { if (ForcePlatformSessionFindFailure != 0) { UE_LOGF(LogParty, Warning, "Forcing session find failure"); ProcessCompletedSessionSearch(SocialManager.GetFirstLocalUserNum(), false, FOnlineSessionSearchResult(), SessionIdString, SessionOwnerId, OnAttemptComplete); } else { GetSessionInterface()->FindSessionById(*LocalUserPlatformId, *SessionId, *SessionOwnerId.GetV1(), FOnSingleSessionResultCompleteDelegate::CreateSP(this, &FPartyPlatformSessionManager::HandleFindSessionByIdComplete, SessionIdString, SessionOwnerId, OnAttemptComplete)); } } return false; // Don't retick }), DelaySeconds)
243           Возвращает ForcePlatformSessionFindFailure != 0
247       Возвращает SessionInterface->FindSessionById(*LocalUserPlatformId, *SessionId, *SessionOwnerId.GetV1(), FOnSingleSessionResultCompleteDelegate::CreateSP(this, &FPartyPlatformSessionManager::HandleFindSessionByIdComplete, SessionIdString, SessionOwnerId, OnAttemptComplete))
249     Иначе
251       Вызывает UE_LOGF(LogParty, Warning, "PartyPlatformSessionMonitor could not create a session id from string [%ls]", *SessionIdString)
255 Возвращает false
```

<a id="sym-542645"></a>

## FPartyPlatformSessionManager::FindSessionInternal::__anon40a64e460102

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 227 · function

```
FPartyPlatformSessionManager::FindSessionInternal::__anon40a64e460102(float)
```

Лямбда AST · строки 227–242

```
226 Захват лямбды — [AsWeakPtr, SessionId, SessionIdString, SessionOwnerId, LocalUserPlatformId, OnAttemptComplete, this]
228 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPartyPlatformSessionManager_FindSessionAttempt)
229 Если (AsWeakPtr.IsValid())
231   Если (ForcePlatformSessionFindFailure != 0)
233     Вызывает UE_LOGF(LogParty, Warning, "Forcing session find failure")
234     Вызывает ProcessCompletedSessionSearch(SocialManager.GetFirstLocalUserNum(), false, FOnlineSessionSearchResult(), SessionIdString, SessionOwnerId, OnAttemptComplete)
236   Иначе
238     Вызывает GetSessionInterface()->FindSessionById(*LocalUserPlatformId, *SessionId, *SessionOwnerId.GetV1(), FOnSingleSessionResultCompleteDelegate::CreateSP(this, &FPartyPlatformSessionManager::HandleFindSessionByIdComplete, SessionIdString, SessionOwnerId, OnAttemptComplete))
241 Возвращает false
```

<a id="sym-542646"></a>

## FPartyPlatformSessionManager::HandleFindSessionByIdComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 258 · function

```
void FPartyPlatformSessionManager::HandleFindSessionByIdComplete(int32 LocalUserNum,bool bWasSuccessful,const FOnlineSessionSearchResult & FoundSession,FSessionId SessionId,FUniqueNetIdRepl SessionOwnerId,FOnFindSessionAttemptComplete OnAttemptComplete)
```

AST · строки 258–294

```
260 Вызывает UE_LOGF(LogParty, Log, "FPartyPlatformSessionManager completed attempt to find platform session [%ls] of user [%ls] by SessionId with result [%d]", *SessionId, *SessionOwnerId.ToDebugString(), (int32)bWasSuccessful)
262 Если (bWasSuccessful && FoundSession.IsSessionInfoValid())
264   Вызывает ProcessCompletedSessionSearch(LocalUserNum, true, FoundSession, SessionId, SessionOwnerId, OnAttemptComplete)
266 Иначе
268   Ветка препроцессора — #if PARTY_PLATFORM_SESSIONS_PSN
273     Если (!bHasAlreadyRequeriedPSNFriends)
275       Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionManager failed to find PSN party session, requerying PSN friends list now.")
277       Записывает в bHasAlreadyRequeriedPSNFriends значение true
278       Вызывает Online::GetFriendsInterfaceChecked(SocialManager.GetWorld(), USocialManager::GetSocialOssName(ESocialSubsystem::Platform))->ReadFriendsList(LocalUserNum, EFriendsLists::ToString(EFriendsLists::Default), FOnReadFriendsListComplete::CreateSP(this, &FPartyPlatformSessionManager::HandleReadPSNFriendsListComplete, SessionId, SessionOwnerId, OnAttemptComplete))
279       Завершает вызов без значения
282   Если (IsTencentPlatform())
285     Объявляет — const IOnlineSessionPtr& SessionInterface = GetSessionInterface();
286     Вызывает SessionInterface->AddOnFindFriendSessionCompleteDelegate_Handle(LocalUserNum, FOnFindFriendSessionCompleteDelegate::CreateSP(this, &FPartyPlatformSessionManager::HandleFindFriendSessionsComplete, SessionId, SessionOwnerId, OnAttemptComplete))
287     Вызывает SessionInterface->FindFriendSession(LocalUserNum, *SessionOwnerId)
289   Иначе
291     Вызывает OnAttemptComplete.ExecuteIfBound(false, FoundSession)
```

<a id="sym-542647"></a>

## FPartyPlatformSessionManager::ProcessCompletedSessionSearch

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 296 · function

```
void FPartyPlatformSessionManager::ProcessCompletedSessionSearch(int32 LocalUserNum,bool bWasSuccessful,const FOnlineSessionSearchResult & FoundSession,const FSessionId & SessionId,const FUniqueNetIdRepl & SessionOwnerId,const FOnFindSessionAttemptComplete & OnAttemptComplete)
```

AST · строки 296–304

```
298 Ветка препроцессора — #if PARTY_PLATFORM_SESSIONS_PSN
299   Записывает в bHasAlreadyRequeriedPSNFriends значение false
302 Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionManager has fully completed its search for session [%ls] associated with user [%ls] with result [%d]", *SessionId, *SessionOwnerId.ToDebugString(), (int32)bWasSuccessful)
303 Вызывает OnAttemptComplete.ExecuteIfBound(bWasSuccessful, FoundSession)
```

<a id="sym-542648"></a>

## FPartyPlatformSessionManager::HandleReadPSNFriendsListComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 307 · function

```
void FPartyPlatformSessionManager::HandleReadPSNFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr,FSessionId OriginalSessionId,FUniqueNetIdRepl SessionOwnerId,FOnFindSessionAttemptComplete OnAttemptComplete)
```

AST · строки 307–330

```
309 Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionManager completed requery of the PSN friends list for user [%ls] with result [%d] and Error [%ls]", *SessionOwnerId.ToDebugString(), (int32)bWasSuccessful, *ErrorStr)
311 Если (bWasSuccessful)
313   Если (USocialToolkit* SocialToolkit = SocialManager.GetSocialToolkit(LocalUserNum))
315     Вызывает SocialToolkit->NotifyPSNFriendsListRebuilt()
319   Объявляет — USocialUser* TargetUser = SocialManager.GetSocialToolkit(LocalUserNum)->FindUser(SessionOwnerId);
320   Объявляет — const FOnlineUserPresence* PSNPresence = ensure(TargetUser) ? TargetUser->GetFriendPresenceInfo(ESocialSubsystem::Platform) : nullptr;
321   Если (PSNPresence && PSNPresence->SessionId.IsValid())
323     Вызывает FindSessionInternal(PSNPresence->SessionId->ToString(), SessionOwnerId, OnAttemptComplete)
324     Завершает вызов без значения
329 Вызывает ProcessCompletedSessionSearch(LocalUserNum, false, FOnlineSessionSearchResult(), OriginalSessionId, SessionOwnerId, OnAttemptComplete)
```

<a id="sym-542649"></a>

## FPartyPlatformSessionManager::HandleFindFriendSessionsComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 333 · function

```
void FPartyPlatformSessionManager::HandleFindFriendSessionsComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FOnlineSessionSearchResult> & FoundSessions,FSessionId SessionId,FUniqueNetIdRepl SessionOwnerId,FOnFindSessionAttemptComplete OnAttemptComplete)
```

AST · строки 333–342

```
335 Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionManager found [%d] sessions searching by friend ID [%ls] (bWasSuccessful=%d)", FoundSessions.Num(), *SessionOwnerId.ToDebugString(), (int32)bWasSuccessful)
337 Вызывает GetSessionInterface()->ClearOnFindFriendSessionCompleteDelegates(LocalUserNum, this)
340 Объявляет — const FOnlineSessionSearchResult& SearchResult = bWasSuccessful && FoundSessions.Num() > 0 ? FoundSessions[0] : FOnlineSessionSearchResult();
341 Вызывает ProcessCompletedSessionSearch(LocalUserNum, bWasSuccessful, SearchResult, SessionId, SessionOwnerId, OnAttemptComplete)
```

<a id="sym-542650"></a>

## FPartyPlatformSessionManager::HandlePartyJoined

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 344 · function

```
void FPartyPlatformSessionManager::HandlePartyJoined(USocialParty & NewParty)
```

AST · строки 344–354

```
346 Перебор — for (const TSharedRef<FPartyPlatformSessionMonitor>& Monitor : ActiveMonitors)
348   Если (Monitor->GetMonitoredPartyTypeId() == NewParty.GetPartyTypeId())
350     Завершает вызов без значения
353 Вызывает CreateMonitor(NewParty)
```

<a id="sym-542651"></a>

## FPartyPlatformSessionManager::HandleMonitorShutdownComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 356 · function

```
void FPartyPlatformSessionManager::HandleMonitorShutdownComplete(TSharedRef<FPartyPlatformSessionMonitor> Monitor)
```

AST · строки 356–365

```
358 Вызывает ActiveMonitors.Remove(Monitor)
360 Объявляет — USocialParty* CurrentParty = SocialManager.GetParty(Monitor->GetMonitoredPartyTypeId());
361 Если (CurrentParty && !CurrentParty->IsCurrentlyLeaving())
363   Вызывает CreateMonitor(*CurrentParty)
```

<a id="sym-542652"></a>

## FPartyPlatformSessionMonitor::Create

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 376 · function

```
TSharedRef<FPartyPlatformSessionMonitor> FPartyPlatformSessionMonitor::Create(const TSharedRef<FPartyPlatformSessionManager> & InSessionManager,USocialParty & PartyToMonitor)
```

AST · строки 376–381

```
378 Объявляет — TSharedRef<FPartyPlatformSessionMonitor> SessionMonitor = MakeShareable(new FPartyPlatformSessionMonitor(InSessionManager, PartyToMonitor));
379 Вызывает SessionMonitor->Initialize()
380 Возвращает SessionMonitor
```

<a id="sym-542653"></a>

## FPartyPlatformSessionMonitor::FPartyPlatformSessionMonitor

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 383 · function

```
FPartyPlatformSessionMonitor::FPartyPlatformSessionMonitor(const TSharedRef<FPartyPlatformSessionManager> & InSessionManager,USocialParty & PartyToMonitor)
```

AST · строки 383–388

```
384 Инициализирует — : SessionManager(InSessionManager) , MonitoredParty(&PartyToMonitor) , PartyTypeId(PartyToMonitor.GetPartyTypeId())
387 Пустое тело функции.
```

<a id="sym-542654"></a>

## FPartyPlatformSessionMonitor::ShutdownMonitor

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 390 · function

```
void FPartyPlatformSessionMonitor::ShutdownMonitor()
```

AST · строки 390–405

```
392 Если (ShutdownState == EMonitorShutdownState::None)
394   Записывает в ShutdownState значение EMonitorShutdownState::Requested
395   Объявляет — const EOnlineSessionState::Type CurrentState = GetOssSessionState();
396   Если (CurrentState >= EOnlineSessionState::Pending && CurrentState <= EOnlineSessionState::Ended)
398     Вызывает LeaveSession()
400   Иначе
400     Если (CurrentState == EOnlineSessionState::NoSession || !ensureMsgf(!RetryTickerHandle.IsValid(), TEXT("We should never be registered for a retry at establishing the session if we aren't in the NoSession state.")))
402       Вызывает ShutdownInternal()
```

<a id="sym-542655"></a>

## FPartyPlatformSessionMonitor::~FPartyPlatformSessionMonitor

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 407 · function

```
FPartyPlatformSessionMonitor::~FPartyPlatformSessionMonitor()
```

AST · строки 407–419

```
409 Если (ShutdownState != EMonitorShutdownState::Complete)
411   Вызывает UE_LOGF(LogParty, Error, "PartyPlatformSessionMonitor instance is being destructed without properly shutting down. Undesired and inaccurate session membership will result!")
413   Если (ShutdownState == EMonitorShutdownState::None)
416     Вызывает LeaveSession()
```

<a id="sym-542656"></a>

## FPartyPlatformSessionMonitor::GetMonitoredPartyTypeId

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 421 · function

```
const FOnlinePartyTypeId & FPartyPlatformSessionMonitor::GetMonitoredPartyTypeId() const
```

Границы Ctags · строки 421–424

```
423 Возвращает PartyTypeId
```

<a id="sym-542657"></a>

## FPartyPlatformSessionMonitor::GetOssSessionState

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 426 · function

```
EOnlineSessionState::Type FPartyPlatformSessionMonitor::GetOssSessionState() const
```

AST · строки 426–430

```
428 Объявляет — FNamedOnlineSession* PlatformSession = SessionManager->GetSessionInterface()->GetNamedSession(NAME_PartySession);
429 Возвращает PlatformSession ? PlatformSession->SessionState : EOnlineSessionState::NoSession
```

<a id="sym-542658"></a>

## FPartyPlatformSessionMonitor::EvaluateCurrentSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 432 · function

```
void FPartyPlatformSessionMonitor::EvaluateCurrentSession()
```

AST · строки 432–507

```
435 Если (!ensure(MonitoredParty.IsValid()) || !TargetSessionId.IsEmpty())
437   Завершает вызов без значения
440 Объявляет — const IOnlineSessionPtr& SessionInterface = SessionManager->GetSessionInterface();
441 Если (const FNamedOnlineSession* Session = SessionInterface->GetNamedSession(NAME_PartySession))
445   Объявляет — UPartyMember& LocalUserMember = MonitoredParty->GetOwningLocalMember();
446   Объявляет — const FSessionId& ReplicatedSessionId = LocalUserMember.GetRepData().GetPlatformDataSessionId();
447   Объявляет — const FSessionId TrueSessionId = Session->GetSessionIdStr();
448   Если (ReplicatedSessionId != TrueSessionId && ensure(DoesLocalUserOwnPlatformSession()))
450     Вызывает UE_CLOGF(!ReplicatedSessionId.IsEmpty(), LogParty, Warning, "PartyPlatformSessionMonitor: Local player's session [%ls] does not match replicated session [%ls]", *TrueSessionId, *ReplicatedSessionId)
451     Вызывает LocalUserMember.GetMutableRepData().SetPlatformDataSessionId(TrueSessionId)
454 Иначе
454   Если (const FPartyPlatformSessionInfo* ExistingSessionInfo = FindLocalPlatformSessionInfo())
456     Если (!ExistingSessionInfo->SessionId.IsEmpty())
460       Объявляет — bool bAnyMemberInParty = MonitoredParty->GetPartyMembers().ContainsByPredicate([this, ExistingSessionInfo](const UPartyMember* Member) { if (Member->GetRepData().GetPlatformDataSessionId() == ExistingSessionInfo->SessionId) { if (LastAttemptedFindSessionId.IsSet() && LastAttemptedFindSessionId.GetValue() == ExistingSessionInfo->SessionId) { return false; } // Someone else is claiming to be in the session already, so go find it now return true; } return false; });
474       Если (bAnyMemberInParty || MonitoredParty->ShouldAlwaysJoinPlatformSession(ExistingSessionInfo->SessionId))
476         Вызывает FindSession(*ExistingSessionInfo)
479     Иначе
481       Если (ShouldAlwaysCreateLocalPlatformSession())
483         Вызывает CreateSession(SessionManager->GetLocalUserPlatformId())
485       Иначе
487         Перебор — for (UPartyMember* Member : MonitoredParty->GetPartyMembers())
489           Если (Member->IsLocalPlayer())
491             Если (ExistingSessionInfo->IsSessionOwner(*Member))
494               Вызывает CreateSession(Member->GetRepData().GetPlatformDataUniqueId())
495               Выходит из ближайшего цикла или switch — break;
502   Иначе
```

<a id="sym-542659"></a>

## FPartyPlatformSessionMonitor::EvaluateCurrentSession::__anon40a64e460202

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 461 · function

```
FPartyPlatformSessionMonitor::EvaluateCurrentSession::__anon40a64e460202(const UPartyMember* Member)
```

Лямбда AST · строки 461–472

```
460 Захват лямбды — [this, ExistingSessionInfo]
462 Если (Member->GetRepData().GetPlatformDataSessionId() == ExistingSessionInfo->SessionId)
464   Если (LastAttemptedFindSessionId.IsSet() && LastAttemptedFindSessionId.GetValue() == ExistingSessionInfo->SessionId)
466     Возвращает false
469   Возвращает true
471 Возвращает false
```

<a id="sym-542660"></a>

## FPartyPlatformSessionMonitor::Initialize

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 509 · function

```
void FPartyPlatformSessionMonitor::Initialize()
```

AST · строки 509–531

```
511 Вызывает check(MonitoredParty.IsValid())
513 Объявляет — USocialParty& Party = *MonitoredParty;
514 Вызывает UE_LOGF(LogParty, Log, "Initializing PartyPlatformSessionMonitor for party [%ls]", *Party.GetPartyId().ToDebugString())
516 Вызывает Party.OnPartyMemberCreated().AddSP(this, &FPartyPlatformSessionMonitor::HandlePartyMemberCreated)
517 Вызывает Party.OnPartyConfigurationChanged().AddSP(this, &FPartyPlatformSessionMonitor::HandlePartyConfigurationChanged)
518 Вызывает Party.GetRepData().OnPlatformSessionsChanged().AddSP(this, &FPartyPlatformSessionMonitor::HandlePlatformSessionsChanged)
519 Вызывает Party.OnPartyLeft().AddSP(this, &FPartyPlatformSessionMonitor::HandlePartyLeft)
520 Вызывает Party.OnPartyMemberLeft().AddSP(this, &FPartyPlatformSessionMonitor::HandlePartyMemberLeft)
521 Вызывает Party.OnPlatformSessionUpdateRequested().AddSP(this, &FPartyPlatformSessionMonitor::QueuePlatformSessionUpdate)
523 Вызывает EvaluateCurrentSession()
525 Ветка препроцессора — #if PARTY_PLATFORM_SESSIONS_XBL
526   Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
528     Вызывает UpdateRecentPlayersOfLocalMembers(MonitoredParty->GetPartyMembers())
```

<a id="sym-542661"></a>

## FPartyPlatformSessionMonitor::ShutdownInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 533 · function

```
void FPartyPlatformSessionMonitor::ShutdownInternal()
```

AST · строки 533–545

```
535 Вызывает UE_LOGF(LogParty, Log, "Finalizing shutdown of PartyPlatformSessionMonitor for party of type [%d]", PartyTypeId.GetValue())
537 Если (RetryTickerHandle.IsValid())
539   Вызывает FTSTicker::RemoveTicker(RetryTickerHandle)
540   Вызывает RetryTickerHandle.Reset()
543 Записывает в ShutdownState значение EMonitorShutdownState::Complete
544 Вызывает OnShutdownComplete.ExecuteIfBound(AsShared())
```

<a id="sym-542662"></a>

## FPartyPlatformSessionMonitor::CreateSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 547 · function

```
void FPartyPlatformSessionMonitor::CreateSession(const FUniqueNetIdRepl & LocalUserPlatformId)
```

AST · строки 547–594

```
549 Если (ShutdownState != EMonitorShutdownState::None || !ensure(MonitoredParty.IsValid()))
551   Завершает вызов без значения
554 Объявляет — FOnlineSessionSettings SessionSettings;
555 Если (ensure(LocalUserPlatformId.IsValid()) && ensure(ConfigurePlatformSessionSettings(SessionSettings)))
557   Вызывает SessionInitTracker.BeginStep(Step_CreateSession)
559   Объявляет — const IOnlineSessionPtr& SessionInterface = SessionManager->GetSessionInterface();
560   Вызывает SessionInterface->AddOnCreateSessionCompleteDelegate_Handle(FOnCreateSessionCompleteDelegate::CreateSP(this, &FPartyPlatformSessionMonitor::HandleCreateSessionComplete))
562   Ветка препроцессора — #if !UE_BUILD_SHIPPING
563     Объявляет — float DelaySeconds = FMath::Max(0.f, PlatformSessionCreationDelay);
564     Если (DelaySeconds > 0.f || ForcePlatformSessionCreationFailure != 0)
566       Вызывает UE_LOGF(LogParty, Warning, "PartyPlatformSessionMonitor adding artificial delay of %0.2fs to session creation attempt", DelaySeconds)
568       Объявляет — TWeakPtr<FPartyPlatformSessionMonitor> AsWeakPtr = SharedThis(this);
569       Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [AsWeakPtr, SessionSettings, LocalUserPlatformId, this] (float) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FPartyPlatformSessionManager_CreateSessionAttempt); if (AsWeakPtr.IsValid()) { if (ForcePlatformSessionCreationFailure != 0) { UE_LOGF(LogParty, Warning, "Forcing session creation failure"); HandleCreateSessionComplete(NAME_PartySession, false); } else { SessionManager->GetSessionInterface()->CreateSession(*LocalUserPlatformId, NAME_PartySession, SessionSettings); } } return false; // Don't retick }), DelaySeconds)
587       Завершает вызов без значения
590   Вызывает SessionInterface->CreateSession(*LocalUserPlatformId, NAME_PartySession, SessionSettings)
591   Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionMonitor creating session with the following parameters: ")
592   Вызывает DumpSessionSettings(&SessionSettings)
```

<a id="sym-542663"></a>

## FPartyPlatformSessionMonitor::CreateSession::__anon40a64e460302

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 571 · function

```
FPartyPlatformSessionMonitor::CreateSession::__anon40a64e460302(float)
```

Лямбда AST · строки 571–586

```
570 Захват лямбды — [AsWeakPtr, SessionSettings, LocalUserPlatformId, this]
572 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPartyPlatformSessionManager_CreateSessionAttempt)
573 Если (AsWeakPtr.IsValid())
575   Если (ForcePlatformSessionCreationFailure != 0)
577     Вызывает UE_LOGF(LogParty, Warning, "Forcing session creation failure")
578     Вызывает HandleCreateSessionComplete(NAME_PartySession, false)
580   Иначе
582     Вызывает SessionManager->GetSessionInterface()->CreateSession(*LocalUserPlatformId, NAME_PartySession, SessionSettings)
585 Возвращает false
```

<a id="sym-542664"></a>

## FPartyPlatformSessionMonitor::AddLocalPlayerToSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 596 · function

```
void FPartyPlatformSessionMonitor::AddLocalPlayerToSession(UPartyMember * PartyMember)
```

AST · строки 596–624

```
598 Если (ensure(MonitoredParty.IsValid()) && !MonitoredParty->IsMissingPlatformSession())
601   Объявляет — const IOnlineSessionPtr& SessionInterface = SessionManager->GetSessionInterface();
602   Объявляет — const FNamedOnlineSession* Session = SessionInterface->GetNamedSession(NAME_PartySession);
603   Если (ensure(Session && Session->SessionInfo.IsValid()))
605     Объявляет — const FSessionId SessionId = Session->GetSessionIdStr();
608     Вызывает PartyMember->GetMutableRepData().SetPlatformDataSessionId(SessionId)
610     Объявляет — const FUniqueNetIdRepl PartyMemberPlatformUniqueId = PartyMember->GetRepData().GetPlatformDataUniqueId();
611     Если (PartyMemberPlatformUniqueId.IsValid())
613       Вызывает UE_LOGF(LogParty, Verbose, "AddLocalPlayerToSession: Registering player, PartyMember=%ls PPUID=%ls", *PartyMember->ToDebugString(true), *PartyMemberPlatformUniqueId->ToDebugString())
614       Вызывает SessionInterface->RegisterPlayer(Session->SessionName, *PartyMemberPlatformUniqueId, false)
616       Вызывает SessionInterface->RegisterLocalPlayer(*PartyMemberPlatformUniqueId, Session->SessionName, FOnRegisterLocalPlayerCompleteDelegate::CreateLambda([](const FUniqueNetId& UserId, EOnJoinSessionCompleteResult::Type Result) { UE_LOGF(LogParty, Log, "AddLocalPlayerToSession: Complete User=%ls Result=%ls", *UserId.ToDebugString(), LexToString(Result)); }))
```

<a id="sym-542665"></a>

## FPartyPlatformSessionMonitor::AddLocalPlayerToSession::__anon40a64e460402

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 618 · function

```
FPartyPlatformSessionMonitor::AddLocalPlayerToSession::__anon40a64e460402(const FUniqueNetId& UserId, EOnJoinSessionCompleteResult::Type Result)
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — []
619 Вызывает UE_LOGF(LogParty, Log, "AddLocalPlayerToSession: Complete User=%ls Result=%ls", *UserId.ToDebugString(), LexToString(Result))
```

<a id="sym-542666"></a>

## FPartyPlatformSessionMonitor::RemoveLocalPlayerFromSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 626 · function

```
void FPartyPlatformSessionMonitor::RemoveLocalPlayerFromSession(UPartyMember * PartyMember)
```

AST · строки 626–650

```
628 Если (ensure(MonitoredParty.IsValid()) && !MonitoredParty->IsMissingPlatformSession())
631   Объявляет — const IOnlineSessionPtr& SessionInterface = SessionManager->GetSessionInterface();
632   Объявляет — const FNamedOnlineSession* Session = SessionInterface->GetNamedSession(NAME_PartySession);
634   Если (ensure(Session))
636     Объявляет — const FUniqueNetIdRepl PartyMemberPlatformUniqueId = PartyMember->GetRepData().GetPlatformDataUniqueId();
637     Если (PartyMemberPlatformUniqueId.IsValid())
639       Вызывает UE_LOGF(LogParty, Verbose, "RemoveLocalPlayerFromSession: Unregistering player, PartyMember=%ls PPUID=%ls", *PartyMember->ToDebugString(true), *PartyMemberPlatformUniqueId->ToDebugString())
640       Вызывает SessionInterface->UnregisterPlayer(Session->SessionName, *PartyMemberPlatformUniqueId)
642       Вызывает SessionInterface->UnregisterLocalPlayer(*PartyMemberPlatformUniqueId, Session->SessionName, FOnUnregisterLocalPlayerCompleteDelegate::CreateLambda([](const FUniqueNetId& UserId, const bool bWasSuccessful) { UE_LOGF(LogParty, Log, "RemoveLocalPlayerFromSession: Complete User=%ls bWasSuccessful=%ls", *UserId.ToDebugString(), *LexToString(bWasSuccessful)); }))
```

<a id="sym-542667"></a>

## FPartyPlatformSessionMonitor::RemoveLocalPlayerFromSession::__anon40a64e460502

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 644 · function

```
FPartyPlatformSessionMonitor::RemoveLocalPlayerFromSession::__anon40a64e460502(const FUniqueNetId& UserId, const bool bWasSuccessful)
```

Лямбда AST · строки 644–646

```
643 Захват лямбды — []
645 Вызывает UE_LOGF(LogParty, Log, "RemoveLocalPlayerFromSession: Complete User=%ls bWasSuccessful=%ls", *UserId.ToDebugString(), *LexToString(bWasSuccessful))
```

<a id="sym-542668"></a>

## FPartyPlatformSessionMonitor::FindSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 652 · function

```
void FPartyPlatformSessionMonitor::FindSession(const FPartyPlatformSessionInfo & SessionInfo)
```

AST · строки 652–666

```
654 Если (ShutdownState == EMonitorShutdownState::None)
656   Вызывает check(TargetSessionId.IsEmpty())
658   Вызывает SessionInitTracker.BeginStep(Step_FindSession)
659   Записывает в TargetSessionId значение SessionInfo.SessionId
662   Вызывает LastAttemptedFindSessionId.Emplace(SessionInfo.SessionId)
664   Вызывает SessionManager->FindSession(SessionInfo, FPartyPlatformSessionManager::FOnFindSessionAttemptComplete::CreateSP(this, &FPartyPlatformSessionMonitor::HandleFindSessionComplete))
```

<a id="sym-542669"></a>

## FPartyPlatformSessionMonitor::JoinSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 668 · function

```
void FPartyPlatformSessionMonitor::JoinSession(const FOnlineSessionSearchResult & SessionSearchResult)
```

AST · строки 668–724

```
670 Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionMonitor joining platform session [%ls]", *SessionSearchResult.GetSessionIdStr())
672 Объявляет — const IOnlineSessionPtr& SessionInterface = SessionManager->GetSessionInterface();
673 Объявляет — const FUniqueNetIdRepl LocalUserPlatformId = SessionManager->GetLocalUserPlatformId();
674 Вызывает check(LocalUserPlatformId.IsValid())
676 Вызывает SessionInitTracker.BeginStep(Step_JoinSession)
677 Вызывает SessionInterface->AddOnJoinSessionCompleteDelegate_Handle(FOnJoinSessionCompleteDelegate::CreateSP(this, &FPartyPlatformSessionMonitor::HandleJoinSessionComplete))
679 Объявляет — FOnlineSessionSearchResult SearchResultCopy = SessionSearchResult;
680 Ветка препроцессора — #if PARTY_PLATFORM_SESSIONS_XBL
682   Записывает в SearchResultCopy.Session.SessionSettings.bIsDedicated значение true
685 Ветка препроцессора — #if !UE_BUILD_SHIPPING
686   Объявляет — float DelaySeconds = FMath::Max(0.f, PlatformSessionJoinDelay);
687   Если (DelaySeconds > 0.f || ForcePlatformSessionJoinFailure != 0)
689     Вызывает UE_LOGF(LogParty, Warning, "Adding artificial delay of %0.2fs to session join attempt", DelaySeconds)
691     Объявляет — TWeakPtr<FPartyPlatformSessionMonitor> AsWeakPtr = SharedThis(this);
692     Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateLambda( [AsWeakPtr, SearchResultCopy, LocalUserPlatformId, this] (float) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FPartyPlatformSessionManager_JoinSessionAttempt); if (AsWeakPtr.IsValid()) { if (ForcePlatformSessionCreationFailure != 0) { UE_LOGF(LogParty, Warning, "Forcing session join failure"); HandleJoinSessionComplete(NAME_PartySession, EOnJoinSessionCompleteResult::UnknownError); } else { SessionManager->GetSessionInterface()->JoinSession(*LocalUserPlatformId, NAME_PartySession, SearchResultCopy); } } return false; // Don't retick }), DelaySeconds)
710     Завершает вызов без значения
714 Если (!SessionInterface->JoinSession(*LocalUserPlatformId, NAME_PartySession, SearchResultCopy))
716   Вызывает UE_LOGF(LogParty, Warning, "JoinSession call failed for session [%ls].", *SessionSearchResult.GetSessionIdStr())
717   Записывает в TargetSessionId значение FSessionId()
719   Если (ensure(MonitoredParty.IsValid()))
721     Вызывает MonitoredParty->SetIsMissingPlatformSession(true)
```

<a id="sym-542670"></a>

## FPartyPlatformSessionMonitor::JoinSession::__anon40a64e460602

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 694 · function

```
FPartyPlatformSessionMonitor::JoinSession::__anon40a64e460602(float)
```

Лямбда AST · строки 694–709

```
693 Захват лямбды — [AsWeakPtr, SearchResultCopy, LocalUserPlatformId, this]
695 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPartyPlatformSessionManager_JoinSessionAttempt)
696 Если (AsWeakPtr.IsValid())
698   Если (ForcePlatformSessionCreationFailure != 0)
700     Вызывает UE_LOGF(LogParty, Warning, "Forcing session join failure")
701     Вызывает HandleJoinSessionComplete(NAME_PartySession, EOnJoinSessionCompleteResult::UnknownError)
703   Иначе
705     Вызывает SessionManager->GetSessionInterface()->JoinSession(*LocalUserPlatformId, NAME_PartySession, SearchResultCopy)
708 Возвращает false
```

<a id="sym-542671"></a>

## FPartyPlatformSessionMonitor::LeaveSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 726 · function

```
void FPartyPlatformSessionMonitor::LeaveSession()
```

AST · строки 726–735

```
728 Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionMonitor destroying platform party session now.")
729 Записывает в ShutdownState значение EMonitorShutdownState::InProgress
731 Объявляет — const IOnlineSessionPtr& SessionInterface = SessionManager->GetSessionInterface();
733 Вызывает SessionInterface->ClearOnSessionFailureDelegates(this)
734 Вызывает SessionInterface->DestroySession(NAME_PartySession, FOnDestroySessionCompleteDelegate::CreateSP(this, &FPartyPlatformSessionMonitor::HandleDestroySessionComplete))
```

<a id="sym-542672"></a>

## FPartyPlatformSessionMonitor::QueuePlatformSessionUpdate

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 737 · function

```
void FPartyPlatformSessionMonitor::QueuePlatformSessionUpdate()
```

AST с фрагментами · строки 737–745

```
739 Если (DoesLocalUserOwnPlatformSession() && !bHasQueuedSessionUpdate && ShutdownState == EMonitorShutdownState::None)
741   Вызывает UE_LOGF(LogParty, Verbose, "PartyPlatformSessionMonitor queuing session update for party [%ls]", *MonitoredParty->ToDebugString())
742   Записывает в bHasQueuedSessionUpdate значение true
743   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &FPartyPlatformSessionMonitor::HandleQueuedSessionUpdate))
```

<a id="sym-542673"></a>

## FPartyPlatformSessionMonitor::FindLocalPlatformSessionInfo

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 747 · function

```
const FPartyPlatformSessionInfo * FPartyPlatformSessionMonitor::FindLocalPlatformSessionInfo() const
```

AST · строки 747–764

```
749 Если (MonitoredParty.IsValid())
751   Объявляет — TOptional<FString> SessionType = FPartyPlatformSessionManager::GetOssPartySessionType(USocialManager::GetSocialOssName(ESocialSubsystem::Platform));
752   Если (SessionType)
754     Перебор — for (const FPartyPlatformSessionInfo& SessionInfo : MonitoredParty->GetRepData().GetPlatformSessions())
756       Если (SessionType.GetValue() == SessionInfo.SessionType)
758         Возвращает &SessionInfo
763 Возвращает nullptr
```

<a id="sym-542674"></a>

## FPartyPlatformSessionMonitor::DoesLocalUserOwnPlatformSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 766 · function

```
bool FPartyPlatformSessionMonitor::DoesLocalUserOwnPlatformSession()
```

AST · строки 766–794

```
768 Если (MonitoredParty.IsValid())
770   Если (IsTencentPlatform())
773     Возвращает true
775   Иначе
777     Перебор — for (UPartyMember* Member : MonitoredParty->GetPartyMembers())
779       Если (Member->IsLocalPlayer())
781         Перебор — for (const FPartyPlatformSessionInfo& SessionInfo : MonitoredParty->GetRepData().GetPlatformSessions())
783           Если (SessionInfo.IsSessionOwner(*Member))
785             Возвращает true
793 Возвращает false
```

<a id="sym-542675"></a>

## FPartyPlatformSessionMonitor::HandlePlatformSessionsChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 796 · function

```
void FPartyPlatformSessionMonitor::HandlePlatformSessionsChanged()
```

AST · строки 796–809

```
798 Объявляет — const bool bWasSessionOwner = DoesLocalUserOwnPlatformSession();
800 Вызывает EvaluateCurrentSession()
802 Если (!bWasSessionOwner && DoesLocalUserOwnPlatformSession())
804   Вызывает UE_LOGF(LogParty, Log, "Local user just became owner of their party platform session within party [%ls]", *MonitoredParty->ToDebugString())
807   Вызывает QueuePlatformSessionUpdate()
```

<a id="sym-542676"></a>

## FPartyPlatformSessionMonitor::HandlePartyConfigurationChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 811 · function

```
void FPartyPlatformSessionMonitor::HandlePartyConfigurationChanged(const FPartyConfiguration & NewConfig)
```

Передаёт управление QueuePlatformSessionUpdate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 811–814

```
813 Вызывает QueuePlatformSessionUpdate()
```

<a id="sym-542677"></a>

## FPartyPlatformSessionMonitor::HandlePartyLeft

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 816 · function

```
void FPartyPlatformSessionMonitor::HandlePartyLeft(EMemberExitedReason Reason)
```

AST · строки 816–826

```
819 Если (ensure(MonitoredParty.IsValid()))
821   Вызывает UE_LOGF(LogParty, Log, "Party [%ls] left - shutting down PartyPlatformSessionMonitor", *MonitoredParty->GetPartyId().ToDebugString())
822   Вызывает MonitoredParty.Reset()
825 Вызывает ShutdownMonitor()
```

<a id="sym-542678"></a>

## FPartyPlatformSessionMonitor::HandlePartyMemberCreated

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 828 · function

```
void FPartyPlatformSessionMonitor::HandlePartyMemberCreated(UPartyMember & NewMember)
```

AST · строки 828–838

```
830 Если (NewMember.IsInitialized())
832   Вызывает HandlePartyMemberInitialized(&NewMember)
834 Иначе
836   Вызывает NewMember.OnInitializationComplete().AddSP(this, &FPartyPlatformSessionMonitor::HandlePartyMemberInitialized, &NewMember)
```

<a id="sym-542679"></a>

## FPartyPlatformSessionMonitor::ShouldAlwaysCreateLocalPlatformSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 840 · function

```
bool FPartyPlatformSessionMonitor::ShouldAlwaysCreateLocalPlatformSession() const
```

AST · строки 840–850

```
842 Ветка препроцессора — #if PARTY_PLATFORM_SESSIONS_XBL
843   Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
845     Возвращает true
849 Возвращает false
```

<a id="sym-542680"></a>

## FPartyPlatformSessionMonitor::ShouldRecordAsRecentPlayer

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 852 · function

```
bool FPartyPlatformSessionMonitor::ShouldRecordAsRecentPlayer(const FUniqueNetId & LocalUserId,const UPartyMember * PartyMember)
```

AST · строки 852–871

```
854 Если (PartyMember->GetPlatformOssName() != LocalUserId.GetType())
856   Возвращает false
859 Объявляет — const FUniqueNetIdRepl PartyMemberPlatformUniqueId = PartyMember->GetRepData().GetPlatformDataUniqueId();
860 Если (!PartyMemberPlatformUniqueId.IsValid())
862   Возвращает false
865 Если (*PartyMember->GetRepData().GetPlatformDataUniqueId() == LocalUserId)
867   Возвращает false
870 Возвращает true
```

<a id="sym-542681"></a>

## FPartyPlatformSessionMonitor::UpdateRecentPlayersOfLocalMembers

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 873 · function

```
void FPartyPlatformSessionMonitor::UpdateRecentPlayersOfLocalMembers(const TArray<UPartyMember * > & RecentPlayers)
```

AST · строки 873–886

```
875 Перебор — for (UPartyMember* Member : MonitoredParty->GetPartyMembers())
877   Если (Member->IsLocalPlayer())
879     Объявляет — const FUniqueNetIdRepl PartyMemberPlatformUniqueId = Member->GetRepData().GetPlatformDataUniqueId();
880     Если (PartyMemberPlatformUniqueId.IsValid())
882       Вызывает UpdateRecentPlayersOfLocalUser(*PartyMemberPlatformUniqueId, RecentPlayers)
```

<a id="sym-542682"></a>

## FPartyPlatformSessionMonitor::UpdateRecentPlayersOfLocalUser

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 888 · function

```
void FPartyPlatformSessionMonitor::UpdateRecentPlayersOfLocalUser(const FUniqueNetId & LocalUserId,const TArray<UPartyMember * > & Members)
```

AST · строки 888–903

```
890 Объявляет — TArray<FReportPlayedWithUser> RecentPlayers;
891 Перебор — for (UPartyMember* Member : Members)
893   Если (ShouldRecordAsRecentPlayer(LocalUserId, Member))
895     Вызывает RecentPlayers.Emplace(Member->GetRepData().GetPlatformDataUniqueId().GetUniqueNetId().ToSharedRef(), "", ERecentPlayerEncounterType::Teammate)
899 Если (!RecentPlayers.IsEmpty())
901   Вызывает SessionManager->GetFriendsInterface()->AddRecentPlayers(LocalUserId, RecentPlayers, TEXT(""), FOnAddRecentPlayersComplete())
```

<a id="sym-542683"></a>

## FPartyPlatformSessionMonitor::HandlePartyMemberInitialized

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 905 · function

```
void FPartyPlatformSessionMonitor::HandlePartyMemberInitialized(UPartyMember * InitializedMember)
```

AST · строки 905–934

```
907 Если (IsTencentPlatform() && InitializedMember->GetPlatformOssName() == TENCENT_SUBSYSTEM)
909   Вызывает SessionManager->GetSessionInterface()->RegisterPlayer(NAME_PartySession, *InitializedMember->GetRepData().GetPlatformDataUniqueId(), false)
913 Если (InitializedMember->IsLocalPlayer())
915   Вызывает AddLocalPlayerToSession(InitializedMember)
918 Ветка препроцессора — #if PARTY_PLATFORM_SESSIONS_XBL
919   Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
921     Объявляет — TArray<UPartyMember*> RecentPlayers{ InitializedMember };
922     Вызывает UpdateRecentPlayersOfLocalMembers(RecentPlayers)
924     Если (InitializedMember->IsLocalPlayer())
926       Объявляет — const FUniqueNetIdRepl PartyMemberPlatformUniqueId = InitializedMember->GetRepData().GetPlatformDataUniqueId();
927       Если (PartyMemberPlatformUniqueId.IsValid())
929         Вызывает UpdateRecentPlayersOfLocalUser(*PartyMemberPlatformUniqueId, MonitoredParty->GetPartyMembers())
```

<a id="sym-542684"></a>

## FPartyPlatformSessionMonitor::HandlePartyMemberLeft

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 936 · function

```
void FPartyPlatformSessionMonitor::HandlePartyMemberLeft(UPartyMember * OldMember,const EMemberExitedReason ExitReason)
```

AST · строки 936–960

```
938 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPartyPlatformSessionMonitor_HandlePartyMemberLeft)
939 Объявляет — const FUniqueNetIdRepl PartyMemberPlatformUniqueId = OldMember->GetRepData().GetPlatformDataUniqueId();
941 Если (PartyMemberPlatformUniqueId.IsValid())
943   Вызывает UE_LOGF(LogParty, Verbose, "HandlePartyMemberLeft: PartyMember=%ls User=%ls ExitReason=%ls", *OldMember->ToDebugString(true), *PartyMemberPlatformUniqueId.ToDebugString(), ToString(ExitReason))
946 Иначе
948   Вызывает UE_LOGF(LogParty, Warning, "HandlePartyMemberLeft: PartyMember=Unknown ExitReason=%ls", ToString(ExitReason))
951 Если (IsTencentPlatform() && OldMember->GetPlatformOssName() == TENCENT_SUBSYSTEM)
953   Вызывает SessionManager->GetSessionInterface()->UnregisterPlayer(NAME_PartySession, *OldMember->GetRepData().GetPlatformDataUniqueId())
956 Если (OldMember->IsLocalPlayer())
958   Вызывает RemoveLocalPlayerFromSession(OldMember)
```

<a id="sym-542685"></a>

## FPartyPlatformSessionMonitor::HandleCreateSessionComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 962 · function

```
void FPartyPlatformSessionMonitor::HandleCreateSessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 962–1022

```
964 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPartyPlatformSessionMonitor_HandleCreateSessionComplete)
965 Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionMonitor created platform session SessionName=[%ls], bWasSuccessful=[%d]", *SessionName.ToString(), bWasSuccessful)
967 Объявляет — const IOnlineSessionPtr& SessionInterface = SessionManager->GetSessionInterface();
968 Вызывает SessionInterface->ClearOnCreateSessionCompleteDelegates(this)
970 Если (bWasSuccessful)
972   Вызывает SessionInitTracker.CompleteStep(Step_CreateSession)
974   Вызывает SessionInterface->AddOnSessionFailureDelegate_Handle(FOnSessionFailureDelegate::CreateSP(this, &FPartyPlatformSessionMonitor::HandleSessionFailure))
976   Если (MonitoredParty.IsValid())
978     Вызывает MonitoredParty->SetIsMissingPlatformSession(false)
981     Перебор — for (UPartyMember* PartyMember : MonitoredParty->GetPartyMembers())
983       Если (PartyMember->IsLocalPlayer())
985         Вызывает AddLocalPlayerToSession(PartyMember)
989     Объявляет — bool bQueuePlatformSessionUpdate = bMissedSessionUpdateDuringCreate || PARTY_PLATFORM_SESSIONS_PSN;
990     Если (bQueuePlatformSessionUpdate)
992       Записывает в bMissedSessionUpdateDuringCreate значение false
993       Вызывает QueuePlatformSessionUpdate()
997   Вызывает OnSessionEstablished.ExecuteIfBound()
999   Если (ShutdownState == EMonitorShutdownState::Requested)
1002     Вызывает LeaveSession()
1005 Иначе
1005   Если (ShutdownState == EMonitorShutdownState::Requested)
1008     Вызывает ShutdownInternal()
1010   Иначе
1012     Если (ensure(MonitoredParty.IsValid()))
1014       Вызывает MonitoredParty->SetIsMissingPlatformSession(true)
1016     Если (AllowCreateSessionFailure == 0 && ensure(!RetryTickerHandle.IsValid()))
1019       Записывает в RetryTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &FPartyPlatformSessionMonitor::HandleRetryEstablishingSession), EstablishSessionRetryDelay)
```

<a id="sym-542686"></a>

## FPartyPlatformSessionMonitor::HandleFindSessionComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 1024 · function

```
void FPartyPlatformSessionMonitor::HandleFindSessionComplete(bool bWasSuccessful,const FOnlineSessionSearchResult & FoundSession)
```

AST · строки 1024–1046

```
1026 Вызывает check(!TargetSessionId.IsEmpty())
1029 Вызывает SessionInitTracker.CompleteStep(Step_FindSession)
1031 Если (ShutdownState == EMonitorShutdownState::Requested)
1034   Вызывает ShutdownInternal()
1036 Иначе
1036   Если (bWasSuccessful)
1038     Вызывает LastAttemptedFindSessionId.Reset()
1039     Вызывает JoinSession(FoundSession)
1041   Иначе
1043     Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionMonitor failed to find platform session [%ls]", *TargetSessionId)
1044     Вызывает ProcessJoinFailure()
```

<a id="sym-542687"></a>

## FPartyPlatformSessionMonitor::HandleJoinSessionComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 1048 · function

```
void FPartyPlatformSessionMonitor::HandleJoinSessionComplete(FName SessionName,EOnJoinSessionCompleteResult::Type JoinSessionResult)
```

AST · строки 1048–1112

```
1050 Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionMonitor attempt to join session [%ls] completed with result [%ls]", *TargetSessionId, LexToString(JoinSessionResult))
1052 Объявляет — const IOnlineSessionPtr& SessionInterface = SessionManager->GetSessionInterface();
1054 Вызывает SessionInitTracker.CompleteStep(Step_JoinSession)
1055 Вызывает SessionInterface->ClearOnJoinSessionCompleteDelegates(this)
1057 Объявляет — const bool bWasSuccessful = JoinSessionResult == EOnJoinSessionCompleteResult::Success || JoinSessionResult == EOnJoinSessionCompleteResult::AlreadyInSession;
1058 Если (ShutdownState == EMonitorShutdownState::Requested)
1060   Записывает в TargetSessionId значение FSessionId()
1061   Если (bWasSuccessful)
1063     Вызывает LeaveSession()
1065   Иначе
1067     Вызывает ShutdownInternal()
1070 Иначе
1070   Если (bWasSuccessful && ensure(MonitoredParty.IsValid()))
1072     Записывает в TargetSessionId значение FSessionId()
1073     Вызывает MonitoredParty->SetIsMissingPlatformSession(false)
1074     Вызывает SessionInterface->AddOnSessionFailureDelegate_Handle(FOnSessionFailureDelegate::CreateSP(this, &FPartyPlatformSessionMonitor::HandleSessionFailure))
1077     Перебор — for (UPartyMember* PartyMember : MonitoredParty->GetPartyMembers())
1079       Если (PartyMember->IsLocalPlayer())
1081         Вызывает AddLocalPlayerToSession(PartyMember)
1084     Если (DoesLocalUserOwnPlatformSession())
1086       Вызывает QueuePlatformSessionUpdate()
1090     Если (IsTencentPlatform())
1092       Объявляет — TArray<FUniqueNetIdRef> MemberIdsOnPlatform;
1093       Перебор — for (UPartyMember* PartyMember : MonitoredParty->GetPartyMembers())
1095         Если (PartyMember->GetPlatformOssName() == TENCENT_SUBSYSTEM)
1097           Вызывает MemberIdsOnPlatform.Add(PartyMember->GetRepData().GetPlatformDataUniqueId().GetUniqueNetId().ToSharedRef())
1100       Вызывает SessionInterface->RegisterPlayers(NAME_PartySession, MemberIdsOnPlatform)
1103   Иначе
1105     Вызывает ProcessJoinFailure()
1108 Если (MonitoredParty.IsValid())
1110   Вызывает MonitoredParty->JoinSessionCompleteAnalytics(*TargetSessionId, LexToString(JoinSessionResult))
```

<a id="sym-542688"></a>

## FPartyPlatformSessionMonitor::HandleDestroySessionComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 1114 · function

```
void FPartyPlatformSessionMonitor::HandleDestroySessionComplete(FName SessionName,bool bWasSuccessful)
```

AST · строки 1114–1120

```
1116 Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionMonitor finished destroying party session with result [%d].", (int32)bWasSuccessful)
1119 Вызывает ShutdownInternal()
```

<a id="sym-542689"></a>

## FPartyPlatformSessionMonitor::ConfigurePlatformSessionSettings

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 1122 · function

```
bool FPartyPlatformSessionMonitor::ConfigurePlatformSessionSettings(FOnlineSessionSettings & SessionSettings) const
```

AST с фрагментами · строки 1122–1241

```
1124 Объявляет — bool bEstablishedPartySettings = false;
1126 Объявляет — IOnlinePartyPtr PartyInterface = MonitoredParty.IsValid() ? Online::GetPartyInterface(MonitoredParty->GetWorld()) : nullptr;
1127 Если (PartyInterface.IsValid())
1129   Ветка препроцессора — #if PARTY_PLATFORM_SESSIONS_XBL
1130     Если (CVarXboxMpaEnabled.GetValueOnAnyThread())
1132       Если (IOnlinePartyJoinInfoConstPtr JoinInfo = PartyInterface->MakeJoinInfo(*MonitoredParty->GetOwningLocalUserId(), MonitoredParty->GetPartyId()))
1134         Вызывает SessionSettings.Set(SETTING_CUSTOM_JOIN_INFO, PartyInterface->MakeTokenFromJoinInfo(*JoinInfo), EOnlineDataAdvertisementType::ViaOnlineService)
1135         Записывает в bEstablishedPartySettings значение true
1138     Фрагмент с неоднозначным синтаксисом — else
1141   Объявляет — const FString JoinInfoJson = PartyInterface->MakeJoinInfoJson(*MonitoredParty->GetOwningLocalUserId(), MonitoredParty->GetPartyId());
1142   Если (ensure(!JoinInfoJson.IsEmpty()))
1144     Записывает в bEstablishedPartySettings значение true
1146     Ветка препроцессора — #if PARTY_PLATFORM_SESSIONS_PSN
1147       Вызывает SessionSettings.Set(SETTING_HOST_MIGRATION, true, EOnlineDataAdvertisementType::DontAdvertise)
1148       Вызывает SessionSettings.Set(SETTING_CUSTOM, JoinInfoJson, EOnlineDataAdvertisementType::ViaOnlineService)
1149       Ветка препроцессора — #elif PARTY_PLATFORM_SESSIONS_XBL
1151         Вызывает SessionSettings.Set(SETTING_SESSION_TEMPLATE_NAME, FString(TEXT("MultiplayerGameSession")), EOnlineDataAdvertisementType::DontAdvertise)
1157         Вызывает SessionSettings.Set(SETTING_CUSTOM_JOIN_INFO, FBase64::Encode(JoinInfoJson), EOnlineDataAdvertisementType::ViaOnlineService)
1158         Ветка препроцессора — #elif PLATFORM_DESKTOP
1160           Вызывает SessionSettings.Set(SETTING_CUSTOM, JoinInfoJson, EOnlineDataAdvertisementType::ViaOnlineService)
1166 Если (bEstablishedPartySettings)
1168   Объявляет — int32 NumMembersInSession = 0;
1169   Объявляет — int32 NumMembersOnPlatform = 0;
1171   Объявляет — const FString PlatformName = IOnlineSubsystem::GetLocalPlatformName();
1172   Перебор — for (const UPartyMember* PartyMember : MonitoredParty->GetPartyMembers())
1174     Объявляет — const FPartyMemberRepData& MemberData = PartyMember->GetRepData();
1175     Если (MemberData.GetPlatformDataPlatform() == PlatformName)
1178       Операция — ++NumMembersOnPlatform
1179       Если (!MemberData.GetPlatformDataSessionId().IsEmpty())
1181         Операция — ++NumMembersInSession
1184     Иначе
1184       Если (!MemberData.GetPlatformDataPlatform().IsValid())
1187         Операция — ++NumMembersOnPlatform
1191   Объявляет — const bool bAreAllMembersInLocalPlatformSession = (NumMembersInSession == NumMembersOnPlatform);
1192   Объявляет — const FPartyJoinDenialReason PublicJoinDenialReason = MonitoredParty->GetPublicJoinability();
1194   Объявляет — const EPartyType PartyType = (PublicJoinDenialReason.HasAnyReason() && bAreAllMembersInLocalPlatformSession) ? EPartyType::Private : MonitoredParty->GetRepData().GetPrivacySettings().PartyType;
1195   Выбор ветви — switch (PartyType)
1197     Ветка EPartyType::Private
1198     Ветка препроцессора — #if PARTY_PLATFORM_SESSIONS_XBL
1200       Записывает в SessionSettings.bUsesPresence значение false
1201       Ветка препроцессора — #else
1202         Записывает в SessionSettings.bUsesPresence значение true
1204     Записывает в SessionSettings.NumPublicConnections значение 0
1205     Записывает в SessionSettings.NumPrivateConnections значение MonitoredParty->GetPartyMaxSize()
1206     Записывает в SessionSettings.bShouldAdvertise значение false
1207     Записывает в SessionSettings.bAllowJoinViaPresence значение false
1208     Выходит из ближайшего цикла или switch — break;
1210     Ветка EPartyType::FriendsOnly
1211       Записывает в SessionSettings.bUsesPresence значение true
1212       Записывает в SessionSettings.NumPublicConnections значение 0
1213       Записывает в SessionSettings.NumPrivateConnections значение MonitoredParty->GetPartyMaxSize()
1214     Ветка препроцессора — #if PARTY_PLATFORM_SESSIONS_PSN
1215       Записывает в SessionSettings.bShouldAdvertise значение false
1216       Ветка препроцессора — #else
1217         Записывает в SessionSettings.bShouldAdvertise значение true
1219     Записывает в SessionSettings.bAllowJoinViaPresence значение true
1220     Выходит из ближайшего цикла или switch — break;
1222     Ветка EPartyType::Public
1223       Записывает в SessionSettings.bUsesPresence значение true
1224       Записывает в SessionSettings.NumPublicConnections значение MonitoredParty->GetPartyMaxSize()
1225       Записывает в SessionSettings.NumPrivateConnections значение 0
1226       Записывает в SessionSettings.bShouldAdvertise значение true
1227       Записывает в SessionSettings.bAllowJoinViaPresence значение true
1228       Выходит из ближайшего цикла или switch — break;
1231   Объявляет — const bool bIsAcceptingMembers = !PublicJoinDenialReason.HasAnyReason() || PublicJoinDenialReason.GetReason() == EPartyJoinDenialReason::PartyPrivate;
1232   Записывает в SessionSettings.bAllowInvites значение bIsAcceptingMembers
1233   Записывает в SessionSettings.bAllowJoinInProgress значение bIsAcceptingMembers
1235   Вызывает MonitoredParty->AugmentPlatformSessionSettings(SessionSettings)
1237   Возвращает true
1240 Возвращает false
```

<a id="sym-542690"></a>

## FPartyPlatformSessionMonitor::HandleRetryEstablishingSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 1243 · function

```
bool FPartyPlatformSessionMonitor::HandleRetryEstablishingSession(float)
```

AST · строки 1243–1252

```
1245 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPartyPlatformSessionMonitor_HandleRetryEstablishingSession)
1247 Вызывает RetryTickerHandle.Reset()
1250 Вызывает EvaluateCurrentSession()
1251 Возвращает false
```

<a id="sym-542691"></a>

## FPartyPlatformSessionMonitor::ProcessJoinFailure

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 1254 · function

```
void FPartyPlatformSessionMonitor::ProcessJoinFailure()
```

AST · строки 1254–1270

```
1256 Объявляет — const FPartyPlatformSessionInfo* ExistingSessionInfo = FindLocalPlatformSessionInfo();
1257 Если (ExistingSessionInfo && ExistingSessionInfo->SessionId != TargetSessionId)
1259   Вызывает UE_LOGF(LogParty, Log, "PartyPlatformSessionMonitor targeted platform session [%ls] out of date - retrying with updated id [%ls]", *TargetSessionId, *ExistingSessionInfo->SessionId)
1260   Записывает в TargetSessionId значение FSessionId()
1263   Вызывает FindSession(*ExistingSessionInfo)
1265 Иначе
1267   Записывает в TargetSessionId значение FSessionId()
1268   Записывает в RetryTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &FPartyPlatformSessionMonitor::HandleRetryEstablishingSession), EstablishSessionRetryDelay)
```

<a id="sym-542692"></a>

## FPartyPlatformSessionMonitor::HandleQueuedSessionUpdate

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 1272 · function

```
bool FPartyPlatformSessionMonitor::HandleQueuedSessionUpdate(float)
```

AST · строки 1272–1305

```
1274 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FPartyPlatformSessionMonitor_HandleQueuedSessionUpdate)
1275 Записывает в bHasQueuedSessionUpdate значение false
1277 Если (ShutdownState == EMonitorShutdownState::None && DoesLocalUserOwnPlatformSession())
1279   Объявляет — const IOnlineSessionPtr& SessionInterface = SessionManager->GetSessionInterface();
1282   Объявляет — FNamedOnlineSession* PlatformSession = SessionInterface->GetNamedSession(NAME_PartySession);
1283   Если (PlatformSession)
1285     Если (PlatformSession->SessionState >= EOnlineSessionState::Pending && PlatformSession->SessionState <= EOnlineSessionState::Ended)
1287       Если (ConfigurePlatformSessionSettings(PlatformSession->SessionSettings))
1289         Если (!SessionInterface->UpdateSession(NAME_PartySession, PlatformSession->SessionSettings, true))
1291           Вызывает UE_LOGF(LogParty, Warning, "PartyPlatformSessionMonitor call to UpdateSession failed")
1295     Иначе
1295       Если (PlatformSession->SessionState == EOnlineSessionState::Creating)
1298         Записывает в bMissedSessionUpdateDuringCreate значение true
1304 Возвращает false
```

<a id="sym-542693"></a>

## FPartyPlatformSessionMonitor::HandleSessionFailure

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.cpp, строка 1307 · function

```
void FPartyPlatformSessionMonitor::HandleSessionFailure(const FUniqueNetId & LocalUserId,ESessionFailure::Type FailureType)
```

AST · строки 1307–1317

```
1309 Вызывает UE_LOGF(LogParty, Warning, "PartyPlatformSessionMonitor HandleSessionFailure LocalUserId=%ls FailureType=%ls", *LocalUserId.ToDebugString(), LexToString(FailureType))
1311 Если (ensure(MonitoredParty.IsValid()))
1313   Вызывает MonitoredParty->SetIsMissingPlatformSession(true)
1315   Записывает в RetryTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &FPartyPlatformSessionMonitor::HandleRetryEstablishingSession), EstablishSessionRetryDelay)
```

<a id="sym-542694"></a>

## FPartyPlatformSessionManager::DoesOssNeedPartySession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 26 · prototype

```
bool FPartyPlatformSessionManager::DoesOssNeedPartySession(FName OssName)
```

[Разбор связанной реализации](symbols-0543.md#sym-542633)

<a id="sym-542695"></a>

## FPartyPlatformSessionManager::GetOssPartySessionType

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 27 · prototype

```
TOptional<FString> FPartyPlatformSessionManager::GetOssPartySessionType(FName OssName)
```

[Разбор связанной реализации](symbols-0543.md#sym-542634)

<a id="sym-542696"></a>

## FPartyPlatformSessionManager::Create

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 28 · prototype

```
TSharedRef<FPartyPlatformSessionManager> FPartyPlatformSessionManager::Create(USocialManager & InSocialManager)
```

[Разбор связанной реализации](symbols-0543.md#sym-542635)

<a id="sym-542697"></a>

## FPartyPlatformSessionManager::DECLARE_DELEGATE_TwoParams

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 30 · prototype

```
FPartyPlatformSessionManager::DECLARE_DELEGATE_TwoParams(FOnFindSessionAttemptComplete,bool,const FOnlineSessionSearchResult &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFindSessionAttemptComplete,bool,const FOnlineSessionSearchResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-542698"></a>

## FPartyPlatformSessionManager::FindSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 31 · prototype

```
bool FPartyPlatformSessionManager::FindSession(const USocialUser & User,const FOnFindSessionAttemptComplete & OnAttemptComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542639)

<a id="sym-542699"></a>

## FPartyPlatformSessionManager::FindSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 32 · prototype

```
bool FPartyPlatformSessionManager::FindSession(const FPartyPlatformSessionInfo & SessionInfo,const FOnFindSessionAttemptComplete & OnAttemptComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542640)

<a id="sym-542700"></a>

## FPartyPlatformSessionManager::GetSessionInterface

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 34 · prototype

```
IOnlineSessionPtr FPartyPlatformSessionManager::GetSessionInterface()
```

[Разбор связанной реализации](symbols-0543.md#sym-542641)

<a id="sym-542701"></a>

## FPartyPlatformSessionManager::GetFriendsInterface

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 35 · prototype

```
IOnlineFriendsPtr FPartyPlatformSessionManager::GetFriendsInterface()
```

[Разбор связанной реализации](symbols-0543.md#sym-542642)

<a id="sym-542702"></a>

## FPartyPlatformSessionManager::GetLocalUserPlatformId

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 36 · prototype

```
FUniqueNetIdRepl FPartyPlatformSessionManager::GetLocalUserPlatformId() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542643)

<a id="sym-542703"></a>

## FPartyPlatformSessionManager::FPartyPlatformSessionManager

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 39 · prototype

```
FPartyPlatformSessionManager::FPartyPlatformSessionManager(USocialManager & InSocialManager)
```

[Разбор связанной реализации](symbols-0543.md#sym-542636)

<a id="sym-542704"></a>

## FPartyPlatformSessionManager::InitSessionManager

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 40 · prototype

```
void FPartyPlatformSessionManager::InitSessionManager()
```

[Разбор связанной реализации](symbols-0543.md#sym-542637)

<a id="sym-542705"></a>

## FPartyPlatformSessionManager::CreateMonitor

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 41 · prototype

```
void FPartyPlatformSessionManager::CreateMonitor(USocialParty & Party)
```

[Разбор связанной реализации](symbols-0543.md#sym-542638)

<a id="sym-542706"></a>

## FPartyPlatformSessionManager::FindSessionInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 43 · prototype

```
bool FPartyPlatformSessionManager::FindSessionInternal(const FSessionId & SessionId,const FUniqueNetIdRepl & SessionOwnerId,const FOnFindSessionAttemptComplete & OnAttemptComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542644)

<a id="sym-542707"></a>

## FPartyPlatformSessionManager::ProcessCompletedSessionSearch

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 44 · prototype

```
void FPartyPlatformSessionManager::ProcessCompletedSessionSearch(int32 LocalUserNum,bool bWasSuccessful,const FOnlineSessionSearchResult & FoundSession,const FSessionId & SessionId,const FUniqueNetIdRepl & SessionOwnerId,const FOnFindSessionAttemptComplete & OnAttemptComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542647)

<a id="sym-542708"></a>

## FPartyPlatformSessionManager::HandleFindSessionByIdComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 46 · prototype

```
void FPartyPlatformSessionManager::HandleFindSessionByIdComplete(int32 LocalUserNum,bool bWasSuccessful,const FOnlineSessionSearchResult & FoundSession,FSessionId SessionId,FUniqueNetIdRepl SessionOwnerId,FOnFindSessionAttemptComplete OnAttemptComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542646)

<a id="sym-542709"></a>

## FPartyPlatformSessionManager::HandleFindFriendSessionsComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 47 · prototype

```
void FPartyPlatformSessionManager::HandleFindFriendSessionsComplete(int32 LocalUserNum,bool bWasSuccessful,const TArray<FOnlineSessionSearchResult> & FoundSessions,FSessionId SessionId,FUniqueNetIdRepl SessionOwnerId,FOnFindSessionAttemptComplete OnAttemptComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542649)

<a id="sym-542710"></a>

## FPartyPlatformSessionManager::HandlePartyJoined

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 49 · prototype

```
void FPartyPlatformSessionManager::HandlePartyJoined(USocialParty & NewParty)
```

[Разбор связанной реализации](symbols-0543.md#sym-542650)

<a id="sym-542711"></a>

## FPartyPlatformSessionManager::HandleMonitorShutdownComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 50 · prototype

```
void FPartyPlatformSessionManager::HandleMonitorShutdownComplete(TSharedRef<FPartyPlatformSessionMonitor> Monitor)
```

[Разбор связанной реализации](symbols-0543.md#sym-542651)

<a id="sym-542712"></a>

## FPartyPlatformSessionManager::HandleReadPSNFriendsListComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 54 · prototype

```
void FPartyPlatformSessionManager::HandleReadPSNFriendsListComplete(int32 LocalUserNum,bool bWasSuccessful,const FString & ListName,const FString & ErrorStr,FSessionId OriginalSessionId,FUniqueNetIdRepl SessionOwnerId,FOnFindSessionAttemptComplete OnAttemptComplete)
```

[Разбор связанной реализации](symbols-0543.md#sym-542648)

<a id="sym-542713"></a>

## FPartyPlatformSessionMonitor::Create

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 66 · prototype

```
TSharedRef<FPartyPlatformSessionMonitor> FPartyPlatformSessionMonitor::Create(const TSharedRef<FPartyPlatformSessionManager> & InSessionManager,USocialParty & PartyToMonitor)
```

[Разбор связанной реализации](symbols-0543.md#sym-542652)

<a id="sym-542714"></a>

## FPartyPlatformSessionMonitor::ShutdownMonitor

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 68 · prototype

```
void FPartyPlatformSessionMonitor::ShutdownMonitor()
```

[Разбор связанной реализации](symbols-0543.md#sym-542654)

<a id="sym-542715"></a>

## FPartyPlatformSessionMonitor::~FPartyPlatformSessionMonitor

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 69 · prototype

```
FPartyPlatformSessionMonitor::~FPartyPlatformSessionMonitor()
```

[Разбор связанной реализации](symbols-0543.md#sym-542655)

<a id="sym-542716"></a>

## FPartyPlatformSessionMonitor::GetMonitoredPartyTypeId

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 71 · prototype

```
const FOnlinePartyTypeId & FPartyPlatformSessionMonitor::GetMonitoredPartyTypeId() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542656)

<a id="sym-542717"></a>

## FPartyPlatformSessionMonitor::GetOssSessionState

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 72 · prototype

```
EOnlineSessionState::Type FPartyPlatformSessionMonitor::GetOssSessionState() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542657)

<a id="sym-542718"></a>

## FPartyPlatformSessionMonitor::DECLARE_DELEGATE_OneParam

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 75 · prototype

```
FPartyPlatformSessionMonitor::DECLARE_DELEGATE_OneParam(FOnShutdownComplete,TSharedRef<FPartyPlatformSessionMonitor>)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnShutdownComplete,TSharedRef<FPartyPlatformSessionMonitor>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-542719"></a>

## FPartyPlatformSessionMonitor::FPartyPlatformSessionMonitor

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 79 · prototype

```
FPartyPlatformSessionMonitor::FPartyPlatformSessionMonitor(const TSharedRef<FPartyPlatformSessionManager> & InSessionManager,USocialParty & PartyToMonitor)
```

[Разбор связанной реализации](symbols-0543.md#sym-542653)

<a id="sym-542720"></a>

## FPartyPlatformSessionMonitor::Initialize

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 80 · prototype

```
void FPartyPlatformSessionMonitor::Initialize()
```

[Разбор связанной реализации](symbols-0543.md#sym-542660)

<a id="sym-542721"></a>

## FPartyPlatformSessionMonitor::ShutdownInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 81 · prototype

```
void FPartyPlatformSessionMonitor::ShutdownInternal()
```

[Разбор связанной реализации](symbols-0543.md#sym-542661)

<a id="sym-542722"></a>

## FPartyPlatformSessionMonitor::CreateSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 83 · prototype

```
void FPartyPlatformSessionMonitor::CreateSession(const FUniqueNetIdRepl & LocalUserPlatformId)
```

[Разбор связанной реализации](symbols-0543.md#sym-542662)

<a id="sym-542723"></a>

## FPartyPlatformSessionMonitor::AddLocalPlayerToSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 84 · prototype

```
void FPartyPlatformSessionMonitor::AddLocalPlayerToSession(UPartyMember * InitializedMember)
```

[Разбор связанной реализации](symbols-0543.md#sym-542664)

<a id="sym-542724"></a>

## FPartyPlatformSessionMonitor::RemoveLocalPlayerFromSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 85 · prototype

```
void FPartyPlatformSessionMonitor::RemoveLocalPlayerFromSession(UPartyMember * PartyMember)
```

[Разбор связанной реализации](symbols-0543.md#sym-542666)

<a id="sym-542725"></a>

## FPartyPlatformSessionMonitor::FindSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 86 · prototype

```
void FPartyPlatformSessionMonitor::FindSession(const FPartyPlatformSessionInfo & SessionInfo)
```

[Разбор связанной реализации](symbols-0543.md#sym-542668)

<a id="sym-542726"></a>

## FPartyPlatformSessionMonitor::JoinSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 87 · prototype

```
void FPartyPlatformSessionMonitor::JoinSession(const FOnlineSessionSearchResult & SessionSearchResult)
```

[Разбор связанной реализации](symbols-0543.md#sym-542669)

<a id="sym-542727"></a>

## FPartyPlatformSessionMonitor::LeaveSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 88 · prototype

```
void FPartyPlatformSessionMonitor::LeaveSession()
```

[Разбор связанной реализации](symbols-0543.md#sym-542671)

<a id="sym-542728"></a>

## FPartyPlatformSessionMonitor::EvaluateCurrentSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 90 · prototype

```
void FPartyPlatformSessionMonitor::EvaluateCurrentSession()
```

[Разбор связанной реализации](symbols-0543.md#sym-542658)

<a id="sym-542729"></a>

## FPartyPlatformSessionMonitor::QueuePlatformSessionUpdate

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 91 · prototype

```
void FPartyPlatformSessionMonitor::QueuePlatformSessionUpdate()
```

[Разбор связанной реализации](symbols-0543.md#sym-542672)

<a id="sym-542730"></a>

## FPartyPlatformSessionMonitor::ConfigurePlatformSessionSettings

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 92 · prototype

```
bool FPartyPlatformSessionMonitor::ConfigurePlatformSessionSettings(FOnlineSessionSettings & SessionSettings) const
```

[Разбор связанной реализации](symbols-0543.md#sym-542689)

<a id="sym-542731"></a>

## FPartyPlatformSessionMonitor::FindLocalPlatformSessionInfo

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 94 · prototype

```
const FPartyPlatformSessionInfo * FPartyPlatformSessionMonitor::FindLocalPlatformSessionInfo() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542673)

<a id="sym-542732"></a>

## FPartyPlatformSessionMonitor::DoesLocalUserOwnPlatformSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 95 · prototype

```
bool FPartyPlatformSessionMonitor::DoesLocalUserOwnPlatformSession()
```

[Разбор связанной реализации](symbols-0543.md#sym-542674)

<a id="sym-542733"></a>

## FPartyPlatformSessionMonitor::SetIsSessionMissing

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 96 · prototype

```
void FPartyPlatformSessionMonitor::SetIsSessionMissing(bool bIsMissing)
```

Реализация для этой записи пока не установлена.

<a id="sym-542734"></a>

## FPartyPlatformSessionMonitor::ProcessJoinFailure

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 98 · prototype

```
void FPartyPlatformSessionMonitor::ProcessJoinFailure()
```

[Разбор связанной реализации](symbols-0543.md#sym-542691)

<a id="sym-542735"></a>

## FPartyPlatformSessionMonitor::ShouldAlwaysCreateLocalPlatformSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 100 · prototype

```
bool FPartyPlatformSessionMonitor::ShouldAlwaysCreateLocalPlatformSession() const
```

[Разбор связанной реализации](symbols-0543.md#sym-542679)

<a id="sym-542736"></a>

## FPartyPlatformSessionMonitor::ShouldRecordAsRecentPlayer

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 101 · prototype

```
bool FPartyPlatformSessionMonitor::ShouldRecordAsRecentPlayer(const FUniqueNetId & LocalUserId,const UPartyMember * PartyMember)
```

[Разбор связанной реализации](symbols-0543.md#sym-542680)

<a id="sym-542737"></a>

## FPartyPlatformSessionMonitor::UpdateRecentPlayersOfLocalMembers

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 102 · prototype

```
void FPartyPlatformSessionMonitor::UpdateRecentPlayersOfLocalMembers(const TArray<UPartyMember * > & RecentPlayers)
```

[Разбор связанной реализации](symbols-0543.md#sym-542681)

<a id="sym-542738"></a>

## FPartyPlatformSessionMonitor::UpdateRecentPlayersOfLocalUser

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 103 · prototype

```
void FPartyPlatformSessionMonitor::UpdateRecentPlayersOfLocalUser(const FUniqueNetId & LocalUserId,const TArray<UPartyMember * > & Members)
```

[Разбор связанной реализации](symbols-0543.md#sym-542682)

<a id="sym-542739"></a>

## FPartyPlatformSessionMonitor::HandlePlatformSessionsChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 106 · prototype

```
void FPartyPlatformSessionMonitor::HandlePlatformSessionsChanged()
```

[Разбор связанной реализации](symbols-0543.md#sym-542675)

<a id="sym-542740"></a>

## FPartyPlatformSessionMonitor::HandlePartyConfigurationChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 107 · prototype

```
void FPartyPlatformSessionMonitor::HandlePartyConfigurationChanged(const FPartyConfiguration & NewConfig)
```

[Разбор связанной реализации](symbols-0543.md#sym-542676)

<a id="sym-542741"></a>

## FPartyPlatformSessionMonitor::HandlePartyLeft

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 108 · prototype

```
void FPartyPlatformSessionMonitor::HandlePartyLeft(EMemberExitedReason Reason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542677)

<a id="sym-542742"></a>

## FPartyPlatformSessionMonitor::HandlePartyMemberCreated

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 109 · prototype

```
void FPartyPlatformSessionMonitor::HandlePartyMemberCreated(UPartyMember & NewMember)
```

[Разбор связанной реализации](symbols-0543.md#sym-542678)

<a id="sym-542743"></a>

## FPartyPlatformSessionMonitor::HandlePartyMemberInitialized

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 110 · prototype

```
void FPartyPlatformSessionMonitor::HandlePartyMemberInitialized(UPartyMember * InitializedMember)
```

[Разбор связанной реализации](symbols-0543.md#sym-542683)

<a id="sym-542744"></a>

## FPartyPlatformSessionMonitor::HandlePartyMemberLeft

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 111 · prototype

```
void FPartyPlatformSessionMonitor::HandlePartyMemberLeft(UPartyMember * OldMember,const EMemberExitedReason Reason)
```

[Разбор связанной реализации](symbols-0543.md#sym-542684)

<a id="sym-542745"></a>

## FPartyPlatformSessionMonitor::HandleCreateSessionComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 113 · prototype

```
void FPartyPlatformSessionMonitor::HandleCreateSessionComplete(const FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0543.md#sym-542685)

<a id="sym-542746"></a>

## FPartyPlatformSessionMonitor::HandleFindSessionComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 114 · prototype

```
void FPartyPlatformSessionMonitor::HandleFindSessionComplete(bool bWasSuccessful,const FOnlineSessionSearchResult & FoundSession)
```

[Разбор связанной реализации](symbols-0543.md#sym-542686)

<a id="sym-542747"></a>

## FPartyPlatformSessionMonitor::HandleJoinSessionComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 115 · prototype

```
void FPartyPlatformSessionMonitor::HandleJoinSessionComplete(FName SessionName,EOnJoinSessionCompleteResult::Type JoinSessionResult)
```

[Разбор связанной реализации](symbols-0543.md#sym-542687)

<a id="sym-542748"></a>

## FPartyPlatformSessionMonitor::HandleDestroySessionComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 116 · prototype

```
void FPartyPlatformSessionMonitor::HandleDestroySessionComplete(FName SessionName,bool bWasSuccessful)
```

[Разбор связанной реализации](symbols-0543.md#sym-542688)

<a id="sym-542749"></a>

## FPartyPlatformSessionMonitor::HandleRetryEstablishingSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 117 · prototype

```
bool FPartyPlatformSessionMonitor::HandleRetryEstablishingSession(float)
```

[Разбор связанной реализации](symbols-0543.md#sym-542690)

<a id="sym-542750"></a>

## FPartyPlatformSessionMonitor::HandleSessionFailure

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 118 · prototype

```
void FPartyPlatformSessionMonitor::HandleSessionFailure(const FUniqueNetId & LocalUserId,ESessionFailure::Type FailureType)
```

[Разбор связанной реализации](symbols-0543.md#sym-542693)

<a id="sym-542751"></a>

## FPartyPlatformSessionMonitor::HandleQueuedSessionUpdate

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyPlatformSessionMonitor.h, строка 120 · prototype

```
bool FPartyPlatformSessionMonitor::HandleQueuedSessionUpdate(float)
```

[Разбор связанной реализации](symbols-0543.md#sym-542692)

<a id="sym-542752"></a>

## FPartyPlatformSessionInfo::operator ==

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 13 · function

```
bool FPartyPlatformSessionInfo::operator ==(const FPartyPlatformSessionInfo & Other) const
```

AST · строки 13–18

```
15 Возвращает SessionType == Other.SessionType && SessionId == Other.SessionId && OwnerPrimaryId == Other.OwnerPrimaryId
```

<a id="sym-542753"></a>

## FPartyPlatformSessionInfo::operator ==

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 20 · function

```
bool FPartyPlatformSessionInfo::operator ==(const FString & InSessionType) const
```

Результат определяет оператор == для левого операнда SessionType и правого операнда InSessionType.

AST · строки 20–23

```
22 Возвращает SessionType == InSessionType
```

<a id="sym-542754"></a>

## FPartyPlatformSessionInfo::ToDebugString

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 25 · function

```
FString FPartyPlatformSessionInfo::ToDebugString() const
```

AST · строки 25–28

```
27 Возвращает FString::Printf(TEXT("SessionType=[%s], SessionId=[%s], OwnerPrimaryId=[%s]"), *SessionType, *SessionId, *OwnerPrimaryId.ToDebugString())
```

<a id="sym-542755"></a>

## FPartyPlatformSessionInfo::IsSessionOwner

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 30 · function

```
bool FPartyPlatformSessionInfo::IsSessionOwner(const UPartyMember & PartyMember) const
```

AST · строки 30–33

```
32 Возвращает PartyMember.GetPrimaryNetId() == OwnerPrimaryId
```

<a id="sym-542756"></a>

## FPartyPlatformSessionInfo::IsInSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 35 · function

```
bool FPartyPlatformSessionInfo::IsInSession(const UPartyMember & PartyMember) const
```

AST · строки 35–38

```
37 Возвращает PartyMember.GetRepData().GetPlatformDataSessionId() == SessionId
```

<a id="sym-542757"></a>

## FPartyPrivacySettings::operator ==

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 44 · function

```
bool FPartyPrivacySettings::operator ==(const FPartyPrivacySettings & Other) const
```

AST · строки 44–49

```
46 Возвращает PartyType == Other.PartyType && PartyInviteRestriction == Other.PartyInviteRestriction && bOnlyLeaderFriendsCanJoin == Other.bOnlyLeaderFriendsCanJoin
```

<a id="sym-542758"></a>

## FJoinPartyResult::FJoinPartyResult

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 55 · function

```
FJoinPartyResult::FJoinPartyResult()
```

AST · строки 55–58

```
56 Инициализирует — : Result(EJoinPartyCompletionResult::Succeeded)
57 Пустое тело функции.
```

<a id="sym-542759"></a>

## FJoinPartyResult::FJoinPartyResult

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 60 · function

```
FJoinPartyResult::FJoinPartyResult(FPartyJoinDenialReason InDenialReason)
```

Передаёт управление SetDenialReason с аргументами InDenialReason. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает SetDenialReason(InDenialReason)
```

<a id="sym-542760"></a>

## FJoinPartyResult::FJoinPartyResult

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 65 · function

```
FJoinPartyResult::FJoinPartyResult(EJoinPartyCompletionResult InResult)
```

AST · строки 65–68

```
66 Инициализирует — : Result(InResult)
67 Пустое тело функции.
```

<a id="sym-542761"></a>

## FJoinPartyResult::FJoinPartyResult

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 70 · function

```
FJoinPartyResult::FJoinPartyResult(EJoinPartyCompletionResult InResult,FPartyJoinDenialReason InDenialReason)
```

AST · строки 70–77

```
72 Вызывает SetResult(InResult)
73 Если (InResult == EJoinPartyCompletionResult::NotApproved)
75   Вызывает SetDenialReason(InDenialReason)
```

<a id="sym-542762"></a>

## FJoinPartyResult::FJoinPartyResult

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 79 · function

```
FJoinPartyResult::FJoinPartyResult(EJoinPartyCompletionResult InResult,int32 InResultSubCode)
```

AST · строки 79–90

```
81 Вызывает SetResult(InResult)
82 Если (InResult == EJoinPartyCompletionResult::NotApproved)
84   Вызывает SetDenialReason(InResultSubCode)
86 Иначе
88   Записывает в ResultSubCode значение InResultSubCode
```

<a id="sym-542763"></a>

## FJoinPartyResult::SetDenialReason

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 92 · function

```
void FJoinPartyResult::SetDenialReason(FPartyJoinDenialReason InDenialReason)
```

AST · строки 92–99

```
94 Записывает в DenialReason значение InDenialReason
95 Если (InDenialReason.HasAnyReason())
97   Записывает в Result значение EJoinPartyCompletionResult::NotApproved
```

<a id="sym-542764"></a>

## FJoinPartyResult::SetResult

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 101 · function

```
void FJoinPartyResult::SetResult(EJoinPartyCompletionResult InResult)
```

AST · строки 101–108

```
103 Записывает в Result значение InResult
104 Если (InResult != EJoinPartyCompletionResult::NotApproved)
106   Записывает в DenialReason значение EPartyJoinDenialReason::NoReason
```

<a id="sym-542765"></a>

## FJoinPartyResult::WasSuccessful

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 110 · function

```
bool FJoinPartyResult::WasSuccessful() const
```

Результат определяет оператор == для левого операнда Result и правого операнда EJoinPartyCompletionResult::Succeeded.

AST · строки 110–113

```
112 Возвращает Result == EJoinPartyCompletionResult::Succeeded
```

<a id="sym-542766"></a>

## FOnlinePartyRepDataBase::LogSetPropertyFailure

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 119 · function

```
void FOnlinePartyRepDataBase::LogSetPropertyFailure(const TCHAR * OwningStructTypeName,const TCHAR * PropertyName) const
```

AST · строки 119–127

```
121 Объявляет — const USocialParty* OwningParty = GetOwnerParty();
122 Вызывает UE_LOGF(LogParty, Warning, "Failed to modify RepData property [%ls::%ls] in party [%ls] - local member [%ls] does not have authority.", OwningStructTypeName, PropertyName, OwningParty ? *OwningParty->ToDebugString() : TEXT("unknown"), OwningParty ? *OwningParty->GetOwningLocalMember().ToDebugString(false) : TEXT("unknown"))
```

<a id="sym-542767"></a>

## FOnlinePartyRepDataBase::LogPropertyChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 129 · function

```
void FOnlinePartyRepDataBase::LogPropertyChanged(const TCHAR * OwningStructTypeName,const TCHAR * PropertyName,bool bFromReplication) const
```

AST · строки 129–139

```
131 Объявляет — const USocialParty* OwningParty = GetOwnerParty();
134 Вызывает UE_LOGF(LogParty, VeryVerbose, "RepData property [%ls::%ls] changed %ls in party [%ls]", OwningStructTypeName, PropertyName, bFromReplication ? TEXT("remotely") : TEXT("locally"), OwningParty ? *OwningParty->ToDebugString() : TEXT("unknown"))
```

<a id="sym-542768"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 141 · function

```
const TCHAR * ToString(EPartyJoinDenialReason Type)
```

AST · строки 141–200

```
143 Выбор ветви — switch (Type)
145   Ветка EPartyJoinDenialReason::NoReason
146     Возвращает TEXT("NoReason")
147   Ветка EPartyJoinDenialReason::JoinAttemptAborted
148     Возвращает TEXT("JoinAttemptAborted")
149   Ветка EPartyJoinDenialReason::Busy
150     Возвращает TEXT("Busy")
151   Ветка EPartyJoinDenialReason::OssUnavailable
152     Возвращает TEXT("OssUnavailable")
153   Ветка EPartyJoinDenialReason::PartyFull
154     Возвращает TEXT("PartyFull")
155   Ветка EPartyJoinDenialReason::GameFull
156     Возвращает TEXT("GameFull")
157   Ветка EPartyJoinDenialReason::NotPartyLeader
158     Возвращает TEXT("NotPartyLeader")
159   Ветка EPartyJoinDenialReason::PartyPrivate
160     Возвращает TEXT("PartyPrivate")
161   Ветка EPartyJoinDenialReason::JoinerCrossplayRestricted
162     Возвращает TEXT("JoinerCrossplayRestricted")
163   Ветка EPartyJoinDenialReason::MemberCrossplayRestricted
164     Возвращает TEXT("MemberCrossplayRestricted")
165   Ветка EPartyJoinDenialReason::GameModeRestricted
166     Возвращает TEXT("GameModeRestricted")
167   Ветка EPartyJoinDenialReason::Banned
168     Возвращает TEXT("Banned")
169   Ветка EPartyJoinDenialReason::NotLoggedIn
170     Возвращает TEXT("NotLoggedIn")
171   Ветка EPartyJoinDenialReason::CheckingForRejoin
172     Возвращает TEXT("CheckingForRejoin")
173   Ветка EPartyJoinDenialReason::TargetUserMissingPresence
174     Возвращает TEXT("TargetUserMissingPresence")
175   Ветка EPartyJoinDenialReason::TargetUserUnjoinable
176     Возвращает TEXT("TargetUserUnjoinable")
177   Ветка EPartyJoinDenialReason::TargetUserAway
178     Возвращает TEXT("TargetUserAway")
179   Ветка EPartyJoinDenialReason::AlreadyLeaderInPlatformSession
180     Возвращает TEXT("AlreadyLeaderInPlatformSession")
181   Ветка EPartyJoinDenialReason::TargetUserPlayingDifferentGame
182     Возвращает TEXT("TargetUserPlayingDifferentGame")
183   Ветка EPartyJoinDenialReason::TargetUserMissingPlatformSession
184     Возвращает TEXT("TargetUserMissingPlatformSession")
185   Ветка EPartyJoinDenialReason::PlatformSessionMissingJoinInfo
186     Возвращает TEXT("PlatformSessionMissingJoinInfo")
187   Ветка EPartyJoinDenialReason::FailedToStartFindConsoleSession
188     Возвращает TEXT("FailedToStartFindConsoleSession")
189   Ветка EPartyJoinDenialReason::MissingPartyClassForTypeId
190     Возвращает TEXT("MissingPartyClassForTypeId")
191   Ветка EPartyJoinDenialReason::TargetUserBlocked
192     Возвращает TEXT("TargetUserBlocked")
193   Ветка EPartyJoinDenialReason::InvalidJoinInfo
194     Возвращает TEXT("InvalidJoinInfo")
195   Ветка EPartyJoinDenialReason::NotFriends
196     Возвращает TEXT("NotFriends")
197   Ветка default
198     Возвращает TEXT("CustomReason")
```

<a id="sym-542769"></a>

## LexToString

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 202 · function

```
const TCHAR * LexToString(ESocialPartyInviteFailureReason Type)
```

AST · строки 202–219

```
204 Выбор ветви — switch (Type)
206   Ветка ESocialPartyInviteFailureReason::Success
206     Возвращает TEXT("Success")
207   Ветка ESocialPartyInviteFailureReason::NotOnline
207     Возвращает TEXT("NotOnline")
208   Ветка ESocialPartyInviteFailureReason::NotAcceptingMembers
208     Возвращает TEXT("NotAcceptingMembers")
209   Ветка ESocialPartyInviteFailureReason::NotFriends
209     Возвращает TEXT("NotFriends")
210   Ветка ESocialPartyInviteFailureReason::AlreadyInParty
210     Возвращает TEXT("AlreadyInParty")
211   Ветка ESocialPartyInviteFailureReason::OssValidationFailed
211     Возвращает TEXT("OssValidationFailed")
212   Ветка ESocialPartyInviteFailureReason::PlatformInviteFailed
212     Возвращает TEXT("PlatformInviteFailed")
213   Ветка ESocialPartyInviteFailureReason::PartyInviteFailed
213     Возвращает TEXT("PartyInviteFailed")
214   Ветка ESocialPartyInviteFailureReason::InviteRateLimitExceeded
214     Возвращает TEXT("InviteRateLimitExceeded")
215   Ветка default
216     Вызывает checkNoEntry()
217     Возвращает TEXT("Unknown")
```

<a id="sym-542770"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 221 · function

```
const TCHAR * ToString(EPartyType Type)
```

AST · строки 221–242

```
223 Выбор ветви — switch (Type)
225   Ветка EPartyType::Public
227     Возвращает TEXT("Public")
229   Ветка EPartyType::FriendsOnly
231     Возвращает TEXT("FriendsOnly")
233   Ветка EPartyType::Private
235     Возвращает TEXT("Private")
237   Ветка default
239     Возвращает TEXT("Unknown")
```

<a id="sym-542771"></a>

## ToString

Plugins/Online/OnlineFramework/Source/Party/Private/Party/PartyTypes.cpp, строка 244 · function

```
const TCHAR * ToString(EApprovalAction Type)
```

AST · строки 244–269

```
246 Выбор ветви — switch (Type)
248   Ветка EApprovalAction::Approve
250     Возвращает TEXT("Approve")
252   Ветка EApprovalAction::Enqueue
254     Возвращает TEXT("Enqueue")
256   Ветка EApprovalAction::EnqueueAndStartBeacon
258     Возвращает TEXT("EnqueueAndStartBeacon")
260   Ветка EApprovalAction::Deny
262     Возвращает TEXT("Deny")
264   Ветка default
266     Возвращает TEXT("Unknown")
```

<a id="sym-542772"></a>

## FPartyRepData::SetOwningParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 28 · function

```
void FPartyRepData::SetOwningParty(const USocialParty & InOwnerParty)
```

AST · строки 28–31

```
30 Записывает в OwnerParty значение &InOwnerParty
```

<a id="sym-542773"></a>

## FPartyRepData::FindSessionInfo

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 33 · function

```
const FPartyPlatformSessionInfo * FPartyRepData::FindSessionInfo(const FString & SessionType) const
```

Возвращает результат PlatformSessions.FindByKey с аргументами SessionType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает PlatformSessions.FindByKey(SessionType)
```

<a id="sym-542774"></a>

## FPartyRepData::UpdatePlatformSessionInfo

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 38 · function

```
void FPartyRepData::UpdatePlatformSessionInfo(FPartyPlatformSessionInfo && SessionInfo)
```

AST · строки 38–60

```
40 Объявляет — bool bDidModifyRepData = false;
41 Если (FPartyPlatformSessionInfo* ExistingInfo = PlatformSessions.FindByKey(SessionInfo.SessionType))
43   Если (*ExistingInfo != SessionInfo)
45     Записывает в *ExistingInfo значение MoveTemp(SessionInfo)
46     Записывает в bDidModifyRepData значение true
49 Иначе
51   Записывает в bDidModifyRepData значение true
52   Вызывает PlatformSessions.Emplace(MoveTemp(SessionInfo))
55 Если (bDidModifyRepData)
57   Вызывает OnDataChanged.ExecuteIfBound()
58   Вызывает OnPlatformSessionsChanged().Broadcast()
```

<a id="sym-542775"></a>

## FPartyRepData::ClearPlatformSessionInfo

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 62 · function

```
void FPartyRepData::ClearPlatformSessionInfo(const FString & SessionType)
```

AST · строки 62–70

```
64 Объявляет — const int32 NumRemoved = PlatformSessions.RemoveAll([&SessionType] (const FPartyPlatformSessionInfo& Info) { return Info.SessionType == SessionType; });
65 Если (NumRemoved > 0)
67   Вызывает OnDataChanged.ExecuteIfBound()
68   Вызывает OnPlatformSessionsChanged().Broadcast()
```

<a id="sym-542776"></a>

## FPartyRepData::ClearPlatformSessionInfo::__anon4ba953b00102

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 64 · function

```
FPartyRepData::ClearPlatformSessionInfo::__anon4ba953b00102(const FPartyPlatformSessionInfo& Info)
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — [&SessionType]
64 Возвращает Info.SessionType == SessionType
```

<a id="sym-542777"></a>

## FPartyRepData::CanEditData

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 72 · function

```
bool FPartyRepData::CanEditData() const
```

AST · строки 72–75

```
74 Возвращает bAllowOwnerless || (OwnerParty.IsValid() && OwnerParty->IsLocalPlayerPartyLeader())
```

<a id="sym-542778"></a>

## FPartyRepData::CompareAgainst

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 77 · function

```
void FPartyRepData::CompareAgainst(const FOnlinePartyRepDataBase & OldData) const
```

AST · строки 77–91

```
79 Объявляет — const FPartyRepData& TypedOldData = static_cast<const FPartyRepData&>(OldData);
85 Вызывает ComparePrivacySettings(TypedOldData)
87 Если (PlatformSessions != TypedOldData.PlatformSessions)
89   Вызывает OnPlatformSessionsChanged().Broadcast()
```

<a id="sym-542779"></a>

## FPartyRepData::GetOwnerParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 93 · function

```
const USocialParty * FPartyRepData::GetOwnerParty() const
```

Возвращает результат OwnerParty.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает OwnerParty.Get()
```

<a id="sym-542780"></a>

## FPartyRepData::PostReplication

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 98 · function

```
void FPartyRepData::PostReplication(const FOnlinePartyRepDataBase & OldData,TSharedPtr<FStreamableHandle> InResourceHandle)
```

Передаёт управление OnPostReplicationProcessedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает OnPostReplicationProcessedEvent.Broadcast()
```

<a id="sym-542781"></a>

## USocialParty::IsJoiningDuringLoadEnabled

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 149 · function

```
bool USocialParty::IsJoiningDuringLoadEnabled()
```

Результат определяет оператор != для левого операнда AllowPartyJoinsDuringLoad и правого операнда 0.

AST · строки 149–152

```
151 Возвращает AllowPartyJoinsDuringLoad != 0
```

<a id="sym-542782"></a>

## USocialParty::USocialParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 154 · function

```
USocialParty::USocialParty()
```

AST · строки 154–157

```
155 Инициализирует — : ReservationBeaconClientClass(APartyBeaconClient::StaticClass()), SpectatorBeaconClientClass(ASpectatorBeaconClient::StaticClass())
157 Пустое тело функции.
```

<a id="sym-542783"></a>

## GetCrossplayPreferenceFromJoinData

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 159 · function

```
ECrossplayPreference GetCrossplayPreferenceFromJoinData(const FOnlinePartyData & JoinData)
```

AST · строки 159–169

```
161 Объявляет — FVariantData CrossplayPreferenceVariant;
162 Если (JoinData.GetAttribute(TEXT("CrossplayPreference"), CrossplayPreferenceVariant))
164   Объявляет — int32 CrossplayPreferenceInt;
165   Вызывает CrossplayPreferenceVariant.GetValue(CrossplayPreferenceInt)
166   Возвращает (ECrossplayPreference)CrossplayPreferenceInt
168 Возвращает ECrossplayPreference::NoSelection
```

<a id="sym-542784"></a>

## USocialParty::ApplyCrossplayRestriction

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 171 · function

```
bool USocialParty::ApplyCrossplayRestriction(FPartyJoinApproval & JoinApproval,const FUserPlatform & Platform,const FOnlinePartyData & JoinData) const
```

AST · строки 171–203

```
173 Объявляет — const ECrossplayPreference SenderCrossplayPreference = GetCrossplayPreferenceFromJoinData(JoinData);
174 Объявляет — const bool bSenderAllowsCrossplay = !OptedOutOfCrossplay(SenderCrossplayPreference);
175 Объявляет — TArray<FString> MemberPlatforms;
176 Перебор — for (const UPartyMember* Member : GetPartyMembers())
178   Объявляет — const FUserPlatform& MemberPlatform = Member->GetRepData().GetPlatformDataPlatform();
179   Если (Platform.IsCrossplayWith(MemberPlatform))
181     Объявляет — const ECrossplayPreference MemberCrossplayPreference = Member->GetRepData().GetCrossplayPreference();
182     Объявляет — const bool bMemberAllowsCrossplay = !OptedOutOfCrossplay(MemberCrossplayPreference);
184     Если (!bSenderAllowsCrossplay || !bMemberAllowsCrossplay)
186       Если (SenderCrossplayPreference == ECrossplayPreference::OptedOut)
188         Вызывает JoinApproval.SetApprovalAction(EApprovalAction::Deny)
189         Вызывает JoinApproval.SetDenialReason(EPartyJoinDenialReason::JoinerCrossplayRestricted)
192       Иначе
192         Если (MemberCrossplayPreference == ECrossplayPreference::OptedOut)
194           Вызывает JoinApproval.SetApprovalAction(EApprovalAction::Deny)
195           Вызывает JoinApproval.SetDenialReason(EPartyJoinDenialReason::MemberCrossplayRestricted)
202 Возвращает !JoinApproval.GetDenialReason().HasAnyReason()
```

<a id="sym-542785"></a>

## USocialParty::EvaluateJoinRequest

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 205 · function

```
FPartyJoinApproval USocialParty::EvaluateJoinRequest(const TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> & Players,bool bFromJoinRequest) const
```

AST · строки 205–240

```
207 Объявляет — FPartyJoinApproval JoinApproval;
209 Если ((GetNumPartyMembers() + Players.Num()) > GetPartyMaxSize())
211   Вызывает JoinApproval.SetDenialReason(EPartyJoinDenialReason::PartyFull)
213 Иначе
213   Если (!EvaluateJoinRequestAwayCheck(Players, bFromJoinRequest))
215     Вызывает JoinApproval.SetDenialReason(EPartyJoinDenialReason::TargetUserAway)
217   Иначе
219     Объявляет — bool bAlwaysCheckCrossplatformOnPartyJoin = false;
220     Если (GConfig->GetBool(TEXT("Social"), TEXT("bAlwaysEnforceCrossplatformOnPartyJoin"), bAlwaysCheckCrossplatformOnPartyJoin, GGameIni))
222       Если (bAlwaysCheckCrossplatformOnPartyJoin)
224         Перебор — for (const IOnlinePartyUserPendingJoinRequestInfoConstRef& Player : Players)
226           Объявляет — FUserPlatform Platform(Player->GetPlatform());
227           Если (!ApplyCrossplayRestriction(JoinApproval, Platform, *Player->GetJoinData()))
229             Выходит из ближайшего цикла или switch — break;
239 Возвращает JoinApproval
```

<a id="sym-542786"></a>

## USocialParty::EvaluateJoinRequestAwayCheck

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 242 · function

```
bool USocialParty::EvaluateJoinRequestAwayCheck(const TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> & Players,bool bFromJoinRequest) const
```

AST · строки 242–263

```
244 Объявляет — auto CheckForSentInvitation = [this, &Players]() { for (const IOnlinePartyUserPendingJoinRequestInfoConstRef& JoiningPlayer : Players) { for (USocialToolkit* Toolkit : UE::OnlineFramework::GetLocalPartyMemberToolkits(*this)) { if (USocialUser* JoiningSocialUser = Toolkit->FindUser(JoiningPlayer->GetUserId()); JoiningSocialUser && JoiningSocialUser->HasBeenInvitedToParty(IOnlinePartySystem::GetPrimaryPartyTypeId())) { return true; } } } return false; };
260 Объявляет — USocialUser* SocialUser = GetOwningLocalMember().GetSocialUser(GetOwningLocalUserId());
261 Объявляет — const bool bIsAway = SocialUser && (USocialManager::ShouldReadPresenceFromOnlineServices() ? SocialUser->GetOnlineStatusV2() == UE::Online::EUserPresenceStatus::Away : SocialUser->GetOnlineStatus() == EOnlinePresenceState::Away);
262 Возвращает (!bIsAway) || (GetSocialManager().CanAcceptInvitationsFromAwayUsers() && CheckForSentInvitation())
```

<a id="sym-542787"></a>

## USocialParty::EvaluateJoinRequestAwayCheck::__anon4ba953b00202

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 245 · function

```
USocialParty::EvaluateJoinRequestAwayCheck::__anon4ba953b00202()
```

Лямбда AST · строки 245–258

```
244 Захват лямбды — [this, &Players]
246 Перебор — for (const IOnlinePartyUserPendingJoinRequestInfoConstRef& JoiningPlayer : Players)
248   Перебор — for (USocialToolkit* Toolkit : UE::OnlineFramework::GetLocalPartyMemberToolkits(*this))
250     Если (USocialUser* JoiningSocialUser = Toolkit->FindUser(JoiningPlayer->GetUserId()); JoiningSocialUser && JoiningSocialUser->HasBeenInvitedToParty(IOnlinePartySystem::GetPrimaryPartyTypeId()))
253       Возвращает true
257 Возвращает false
```

<a id="sym-542788"></a>

## USocialParty::IsCurrentlyLeaving

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 265 · function

```
bool USocialParty::IsCurrentlyLeaving() const
```

AST · строки 265–268

```
267 Возвращает bIsLeavingParty
```

<a id="sym-542789"></a>

## USocialParty::IsInitialized

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 270 · function

```
bool USocialParty::IsInitialized() const
```

AST · строки 270–273

```
272 Возвращает bIsInitialized
```

<a id="sym-542790"></a>

## USocialParty::HasUserBeenInvited

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 275 · function

```
bool USocialParty::HasUserBeenInvited(const USocialUser & User) const
```

AST · строки 275–296

```
277 Объявляет — const IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
279 Объявляет — const FUniqueNetIdRepl UserId = User.GetUserId(ESocialSubsystem::Primary);
280 Если (ensure(UserId.IsValid()))
283   Объявляет — TArray<FUniqueNetIdRef> InvitedUserIds;
284   Если (PartyInterface->GetPendingInvitedUsers(*OwningLocalUserId, GetPartyId(), InvitedUserIds))
286     Перебор — for (const FUniqueNetIdRef& InvitedUserId : InvitedUserIds)
288       Если (*InvitedUserId == *UserId)
290         Возвращает true
295 Возвращает false
```

<a id="sym-542791"></a>

## USocialParty::CanInviteUser

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 298 · function

```
bool USocialParty::CanInviteUser(const USocialUser & User,ESocialPartyInviteMethod InviteMethod) const
```

AST · строки 298–301

```
300 Возвращает CanInviteUserInternal(User, InviteMethod) == ESocialPartyInviteFailureReason::Success
```

<a id="sym-542792"></a>

## USocialParty::CanInviteUserInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 303 · function

```
ESocialPartyInviteFailureReason USocialParty::CanInviteUserInternal(const USocialUser & User,ESocialPartyInviteMethod InviteMethod) const
```

AST · строки 303–353

```
305 Объявляет — bool bCanOnlyInviteFriend = false;
306 Выбор ветви — switch (InviteMethod)
308   Ветка ESocialPartyInviteMethod::Notification
309   Ветка ESocialPartyInviteMethod::Other
310     Записывает в bCanOnlyInviteFriend значение true
311     Выходит из ближайшего цикла или switch — break;
312   Ветка ESocialPartyInviteMethod::AcceptRequestToJoin
313     Выходит из ближайшего цикла или switch — break;
314   Ветка default
316     Вызывает check(InviteMethod >= ESocialPartyInviteMethod::Custom0 && InviteMethod < ESocialPartyInviteMethod::MAX)
317     Выходит из ближайшего цикла или switch — break;
320 Если (bCanOnlyInviteFriend && !User.IsOnline() && !User.CanReceiveOfflineInvite())
322   Возвращает ESocialPartyInviteFailureReason::NotOnline
325 Если (!CurrentConfig.bIsAcceptingMembers && CurrentConfig.NotAcceptingMembersReason != (int32)EPartyJoinDenialReason::PartyPrivate)
328   Возвращает ESocialPartyInviteFailureReason::NotAcceptingMembers
333 Объявляет — const ULocalPlayer* PerformingPlayer = User.GetOwningToolkit().GetOwningLocalPlayerPtr();
334 Если (!PerformingPlayer || !OssParty->CanLocalUserInvite(*PerformingPlayer->GetPreferredUniqueNetId()))
336   Возвращает ESocialPartyInviteFailureReason::OssValidationFailed
339 Если (GetPartyMember(User.GetUserId(ESocialSubsystem::Primary)))
342   Возвращает ESocialPartyInviteFailureReason::AlreadyInParty
345 Объявляет — const bool bIsPrimaryRateLimited = IsInviteRateLimited(User, ESocialSubsystem::Primary);
346 Объявляет — const bool bIsPlatformMissingOrRateLimited = !User.GetUserId(ESocialSubsystem::Platform).IsValid() || IsInviteRateLimited(User, ESocialSubsystem::Platform);
347 Если (bIsPrimaryRateLimited && bIsPlatformMissingOrRateLimited)
349   Возвращает ESocialPartyInviteFailureReason::InviteRateLimitExceeded
352 Возвращает ESocialPartyInviteFailureReason::Success
```

<a id="sym-542793"></a>

## USocialParty::GetInviteMetadata

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 355 · function

```
FString USocialParty::GetInviteMetadata(const FString & ExistingMetadata)
```

AST · строки 355–358

```
357 Возвращает ExistingMetadata
```

<a id="sym-542794"></a>

## USocialParty::IsInviteRateLimited

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 360 · function

```
bool USocialParty::IsInviteRateLimited(const USocialUser & User,ESocialSubsystem SubsystemType) const
```

AST · строки 360–373

```
362 Объявляет — const FUniqueNetIdRepl UserId = User.GetUserId(SubsystemType);
364 Если (UserId.IsValid())
366   Объявляет — const double* LastInviteTimestamp = LastInviteSentById.Find(UserId);
367   Объявляет — const double UserInviteCooldown = SubsystemType == ESocialSubsystem::Primary ? PrimaryUserInviteCooldown : PlatformUserInviteCooldown;
369   Возвращает (LastInviteTimestamp != nullptr && FPlatformTime::Seconds() < *LastInviteTimestamp + UserInviteCooldown)
372 Возвращает false
```

<a id="sym-542795"></a>

## USocialParty::TryInviteUser

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 375 · function

```
bool USocialParty::TryInviteUser(const USocialUser & UserToInvite,const ESocialPartyInviteMethod InviteMethod,const FString & MetaData)
```

AST · строки 375–447

```
377 Объявляет — const FString InviteMetadata = GetInviteMetadata(MetaData);
378 Объявляет — bool bSentInvite = false;
379 Объявляет — ESocialPartyInviteFailureReason CanInviteResult = CanInviteUserInternal(UserToInvite, InviteMethod);
380 Если (CanInviteResult == ESocialPartyInviteFailureReason::Success)
382   Объявляет — const bool bPreferPlatformInvite = USocialSettings::ShouldPreferPlatformInvites();
383   Объявляет — const bool bMustSendPrimaryInvite = USocialSettings::MustSendPrimaryInvites();
385   Объявляет — const FUniqueNetIdRepl UserPrimaryId = UserToInvite.GetUserId(ESocialSubsystem::Primary);
386   Объявляет — const FUniqueNetIdRepl UserPlatformId = UserToInvite.GetUserId(ESocialSubsystem::Platform);
387   Объявляет — bool bIsOnlineOnPlatform = false;
388   Если (const FOnlineUserPresence* PlatformPresenceInfo = UserToInvite.GetFriendPresenceInfo(ESocialSubsystem::Platform))
390     Записывает в bIsOnlineOnPlatform значение PlatformPresenceInfo->bIsOnline
393   Объявляет — const ULocalPlayer* PerformingPlayer = UserToInvite.GetOwningToolkit().GetOwningLocalPlayerPtr();
394   Объявляет — bool bMustSendPlatformInvite = USocialSettings::MustAlwaysSendPlatformSessionInvites();
396   Если ((UserPlatformId.IsValid() && (bMustSendPlatformInvite || bIsOnlineOnPlatform)) && (!UserPrimaryId.IsValid() || bPreferPlatformInvite) && !IsInviteRateLimited(UserToInvite, ESocialSubsystem::Platform))
401     Объявляет — bool bSentPlatformInvite = false;
402     Объявляет — const FName SocialOssName = USocialManager::GetSocialOssName(ESocialSubsystem::Platform);
403     Объявляет — const IOnlineSessionPtr PlatformSessionInterface = Online::GetSessionInterface(GetWorld(), SocialOssName);
404     Если (PlatformSessionInterface && PerformingPlayer)
406       Объявляет — const UPartyMember* PerformingMember = GetPartyMember(PerformingPlayer->GetPreferredUniqueNetId());
407       Объявляет — FUniqueNetIdRepl LocalUserPlatformId = PerformingMember ? PerformingMember->GetRepData().GetPlatformDataUniqueId() : FUniqueNetIdRepl();
410       Если (!LocalUserPlatformId.IsValid())
412         Если (const IOnlineIdentityPtr PlatformIdentityInterface = Online::GetIdentityInterface(GetWorld(), SocialOssName))
414           Если (const ULocalPlayer* LocalPlayer = GetOwningLocalPlayerPtr())
416             Записывает в LocalUserPlatformId значение PlatformIdentityInterface->GetUniquePlayerId(LocalPlayer->GetControllerId())
421       Если (LocalUserPlatformId.IsValid())
424         Записывает в bSentPlatformInvite значение PlatformSessionInterface->SendSessionInviteToFriend(*LocalUserPlatformId, NAME_PartySession, *UserPlatformId)
427     Объявляет — ESocialPartyInviteFailureReason FailureReason = bSentPlatformInvite ? ESocialPartyInviteFailureReason::Success : ESocialPartyInviteFailureReason::PlatformInviteFailed;
428     Вызывает OnInviteSentInternal(ESocialSubsystem::Platform, UserToInvite, bSentPlatformInvite, FailureReason, InviteMethod, InviteMetadata)
429     Обновляет bSentInvite операцией |= с bSentPlatformInvite
431   Если ((!bSentInvite || bMustSendPrimaryInvite) && PerformingPlayer && UserPrimaryId.IsValid() && !IsInviteRateLimited(UserToInvite, ESocialSubsystem::Primary))
434     Объявляет — const FPartyInvitationRecipient Recipient(*UserPrimaryId, InviteMetadata);
435     Объявляет — const IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
436     Объявляет — const bool bSentPrimaryInvite = PartyInterface->SendInvitation(*PerformingPlayer->GetPreferredUniqueNetId(), GetPartyId(), Recipient);
437     Объявляет — ESocialPartyInviteFailureReason FailureReason = bSentPrimaryInvite ? ESocialPartyInviteFailureReason::Success : ESocialPartyInviteFailureReason::PartyInviteFailed;
438     Вызывает OnInviteSentInternal(ESocialSubsystem::Primary, UserToInvite, bSentPrimaryInvite, FailureReason, InviteMethod, InviteMetadata)
439     Обновляет bSentInvite операцией |= с bSentPrimaryInvite
442 Иначе
444   Вызывает OnInviteSentInternal(ESocialSubsystem::MAX, UserToInvite, false, CanInviteResult, InviteMethod, InviteMetadata)
446 Возвращает bSentInvite
```

<a id="sym-542796"></a>

## USocialParty::CanPromoteMember

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 449 · function

```
bool USocialParty::CanPromoteMember(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember) const
```

AST · строки 449–453

```
451 Вызывает check(PartyMembersById.Contains(PerformingPlayer.GetPreferredUniqueNetId()) && PartyMembersById.Contains(PartyMember.GetPrimaryNetId()))
452 Возвращает CanPromoteMemberInternal(PerformingPlayer, PartyMember)
```

<a id="sym-542797"></a>

## USocialParty::CanPromoteMemberInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 455 · function

```
bool USocialParty::CanPromoteMemberInternal(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember) const
```

AST · строки 455–458

```
457 Возвращает IsPartyLeader(PerformingPlayer) && bIsMemberPromotionPossible && !PartyMember.IsPartyLeader() && !PartyMember.IsLocalPlayer()
```

<a id="sym-542798"></a>

## USocialParty::TryPromoteMember

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 460 · function

```
bool USocialParty::TryPromoteMember(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember)
```

AST · строки 460–473

```
462 Если (CanPromoteMember(PerformingPlayer, PartyMember))
464   Вызывает UE_LOGF(LogParty, VeryVerbose, "Party [%ls] Attempting to promote member [%ls]", *ToDebugString(), *PartyMember.ToDebugString(false))
467   Вызывает PartyDataReplicator.Flush()
469   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
470   Возвращает PartyInterface->PromoteMember(*PerformingPlayer.GetPreferredUniqueNetId(), GetPartyId(), *PartyMember.GetPrimaryNetId())
472 Возвращает false
```

<a id="sym-542799"></a>

## USocialParty::CanKickMember

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 475 · function

```
bool USocialParty::CanKickMember(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember) const
```

AST · строки 475–479

```
477 Вызывает check(PartyMembersById.Contains(PerformingPlayer.GetPreferredUniqueNetId()) && PartyMembersById.Contains(PartyMember.GetPrimaryNetId()))
478 Возвращает CanKickMemberInternal(PerformingPlayer, PartyMember)
```

<a id="sym-542800"></a>

## USocialParty::CanKickMemberInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 481 · function

```
bool USocialParty::CanKickMemberInternal(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember) const
```

AST · строки 481–484

```
483 Возвращает IsPartyLeader(PerformingPlayer) && !PartyMember.IsLocalPlayer()
```

<a id="sym-542801"></a>

## USocialParty::TryKickMember

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 486 · function

```
bool USocialParty::TryKickMember(const ULocalPlayer & PerformingPlayer,const UPartyMember & PartyMember)
```

AST · строки 486–496

```
488 Если (CanKickMember(PerformingPlayer, PartyMember))
490   Вызывает UE_LOGF(LogParty, VeryVerbose, "Party [%ls] Attempting to kick member [%ls]", *ToDebugString(), *PartyMember.ToDebugString(false))
492   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
493   Возвращает PartyInterface->KickMember(*PerformingPlayer.GetPreferredUniqueNetId(), GetPartyId(), *PartyMember.GetPrimaryNetId())
495 Возвращает false
```

<a id="sym-542802"></a>

## USocialParty::ResetPrivacySettings

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 498 · function

```
void USocialParty::ResetPrivacySettings()
```

AST · строки 498–502

```
500 Вызывает check(PartyDataReplicator.IsValid())
501 Вызывает PartyDataReplicator->SetPrivacySettings(GetDesiredPrivacySettings())
```

<a id="sym-542803"></a>

## USocialParty::GetPrivacySettings

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 504 · function

```
const FPartyPrivacySettings & USocialParty::GetPrivacySettings() const
```

Границы Ctags · строки 504–508

```
506 Вызывает check(PartyDataReplicator.IsValid())
507 Возвращает PartyDataReplicator->GetPrivacySettings()
```

<a id="sym-542804"></a>

## USocialParty::InitializeParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 510 · function

```
void USocialParty::InitializeParty(const TSharedRef<const FOnlineParty> & InOssParty)
```

AST · строки 510–531

```
512 Вызывает checkf(PartyDataReplicator.IsValid(), TEXT("Child classes of UParty MUST call PartyRepData.EstablishRepDataInstance with a valid FPartyRepData struct instance in their constructor."))
514 Если (ensure(!OssParty.IsValid()))
516   Вызывает PartyDataReplicator->SetOwningParty(*this)
517   Вызывает PartyDataReplicator->OnPostReplicationProcessed().AddUObject(this, &USocialParty::NotifyRepDataProcessed)
519   Записывает в OssParty значение InOssParty
520   Записывает в CurrentConfig значение *InOssParty->GetConfiguration()
521   Записывает в CurrentLeaderId значение InOssParty->LeaderId
523   Записывает в OwningLocalUserId значение GetSocialManager().GetFirstLocalUserId(ESocialSubsystem::Primary)
524   Если (ensure(OwningLocalUserId.IsValid()))
526     Вызывает InitializePartyInternal()
529   Вызывает UE_LOGF(LogParty, VeryVerbose, "New party [%ls] created", *ToDebugString())
```

<a id="sym-542805"></a>

## USocialParty::AllowJoinInProgressToMember

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 533 · function

```
bool USocialParty::AllowJoinInProgressToMember()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 533–536

```
535 Возвращает false
```

<a id="sym-542806"></a>

## USocialParty::InitializePartyInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 538 · function

```
void USocialParty::InitializePartyInternal()
```

AST · строки 538–577

```
540 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SocialParty_InitializePartyInternal)
541 Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
542 Вызывает PartyInterface->AddOnPartyConfigChangedDelegate_Handle(FOnPartyConfigChangedDelegate::CreateUObject(this, &USocialParty::HandlePartyConfigChanged))
543 Вызывает PartyInterface->AddOnPartyDataReceivedDelegate_Handle(FOnPartyDataReceivedDelegate::CreateUObject(this, &USocialParty::HandlePartyDataReceived))
544 Вызывает PartyInterface->AddOnPartyJoinRequestReceivedDelegate_Handle(FOnPartyJoinRequestReceivedDelegate::CreateUObject(this, &USocialParty::HandlePartyJoinRequestReceived))
545 Вызывает PartyInterface->AddOnQueryPartyJoinabilityReceivedDelegate_Handle(FOnQueryPartyJoinabilityReceivedDelegate::CreateUObject(this, &USocialParty::HandleJoinabilityQueryReceived))
546 Вызывает PartyInterface->AddOnPartyExitedDelegate_Handle(FOnPartyExitedDelegate::CreateUObject(this, &USocialParty::HandlePartyLeft))
547 Вызывает PartyInterface->AddOnPartyStateChangedDelegate_Handle(FOnPartyStateChangedDelegate::CreateUObject(this, &USocialParty::HandlePartyStateChanged))
549 Вызывает PartyInterface->AddOnPartyMemberJoinedDelegate_Handle(FOnPartyMemberJoinedDelegate::CreateUObject(this, &USocialParty::HandlePartyMemberJoined))
550 Вызывает PartyInterface->AddOnPartyMemberDataReceivedDelegate_Handle(FOnPartyMemberDataReceivedDelegate::CreateUObject(this, &USocialParty::HandlePartyMemberDataReceived))
551 Вызывает PartyInterface->AddOnPartyMemberPromotedDelegate_Handle(FOnPartyMemberPromotedDelegate::CreateUObject(this, &USocialParty::HandlePartyMemberPromoted))
552 Вызывает PartyInterface->AddOnPartyMemberExitedDelegate_Handle(FOnPartyMemberExitedDelegate::CreateUObject(this, &USocialParty::HandlePartyMemberExited))
553 Вызывает PartyInterface->AddOnPartySystemStateChangeDelegate_Handle(FOnPartySystemStateChangeDelegate::CreateUObject(this, &USocialParty::HandlePartySystemStateChange))
556 Объявляет — TArray<FOnlinePartyMemberConstRef> OssPartyMembers;
557 Вызывает PartyInterface->GetPartyMembers(*OwningLocalUserId, GetPartyId(), OssPartyMembers)
559 Если (ensure(OssPartyMembers.RemoveAll([this](const FOnlinePartyMemberConstRef& Member) { return *Member->GetUserId() == *OwningLocalUserId; } ) > 0))
561   Вызывает GetOrCreatePartyMember(*OwningLocalUserId)
563 Перебор — for (FOnlinePartyMemberConstRef& OssMember : OssPartyMembers)
565   Вызывает GetOrCreatePartyMember(*OssMember->GetUserId())
567 Вызывает HandlePartyStateChanged(*OwningLocalUserId, GetPartyId(), OssParty->State, OssParty->PreviousState)
569 Если (IsLocalPlayerPartyLeader())
572   Вызывает InitializePartyRepData()
573   Вызывает OnLocalPlayerIsLeaderChanged(true)
576 Вызывает TryFinishInitialization()
```

<a id="sym-542807"></a>

## USocialParty::InitializePartyInternal::__anon4ba953b00302

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 559 · function

```
USocialParty::InitializePartyInternal::__anon4ba953b00302(const FOnlinePartyMemberConstRef& Member)
```

Лямбда AST · строки 559–559

```
559 Захват лямбды — [this]
559 Возвращает *Member->GetUserId() == *OwningLocalUserId
```

<a id="sym-542808"></a>

## USocialParty::TryFinishInitialization

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 579 · function

```
void USocialParty::TryFinishInitialization()
```

AST · строки 579–593

```
581 Если (!bIsInitialized)
583   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
584   Объявляет — uint32 OSSMemberCount = PartyInterface->GetPartyMemberCount(*OwningLocalUserId, GetPartyId());
586   Если (OSSMemberCount == PartyMembersById.Num() && bHasReceivedRepData)
588     Записывает в bIsInitialized значение true
589     Вызывает OnInitializationCompletePreNotify().Broadcast(*this)
590     Вызывает GetSocialManager().NotifyPartyInitialized(*this)
```

<a id="sym-542809"></a>

## USocialParty::NotifyRepDataProcessed

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 595 · function

```
void USocialParty::NotifyRepDataProcessed()
```

AST · строки 595–603

```
598 Если (!bHasReceivedRepData)
600   Записывает в bHasReceivedRepData значение true
601   Вызывает TryFinishInitialization()
```

<a id="sym-542810"></a>

## USocialParty::RefreshPublicJoinability

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 605 · function

```
void USocialParty::RefreshPublicJoinability()
```

AST · строки 605–626

```
607 Если (IsLocalPlayerPartyLeader())
609   Объявляет — FPartyJoinDenialReason DenialReason = DetermineCurrentJoinability();
610   Если (!DenialReason.HasAnyReason())
613     Если (GetRepData().GetPrivacySettings().PartyType == EPartyType::Private)
615       Записывает в DenialReason значение EPartyJoinDenialReason::PartyPrivate
619   Если (DenialReason != CurrentConfig.NotAcceptingMembersReason)
621     Записывает в CurrentConfig.bIsAcceptingMembers значение !DenialReason.HasAnyReason()
622     Записывает в CurrentConfig.NotAcceptingMembersReason значение DenialReason
623     Вызывает UpdatePartyConfig()
```

<a id="sym-542811"></a>

## USocialParty::InitializePartyRepData

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 628 · function

```
void USocialParty::InitializePartyRepData()
```

AST · строки 628–632

```
630 Вызывает UE_LOGF(LogParty, Verbose, "Initializing rep data for party [%ls]", *ToDebugString())
631 Записывает в bHasReceivedRepData значение true
```

<a id="sym-542812"></a>

## USocialParty::GetDesiredPrivacySettings

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 634 · function

```
FPartyPrivacySettings USocialParty::GetDesiredPrivacySettings() const
```

Возвращает результат FPartyPrivacySettings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает FPartyPrivacySettings()
```

<a id="sym-542813"></a>

## USocialParty::GetPrivacySettingsForConfig

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 639 · function

```
FPartyPrivacySettings USocialParty::GetPrivacySettingsForConfig(const FPartyConfiguration & PartyConfig)
```

AST · строки 639–676

```
641 Объявляет — FPartyPrivacySettings PrivacySettings;
645 Выбор ветви — switch (PartyConfig.PresencePermissions)
647   Ветка PartySystemPermissions::EPermissionType::Noone
648     Записывает в PrivacySettings.PartyType значение EPartyType::Private
649     Выходит из ближайшего цикла или switch — break;
650   Ветка PartySystemPermissions::EPermissionType::Leader
651   Ветка PartySystemPermissions::EPermissionType::Friends
652     Записывает в PrivacySettings.bOnlyLeaderFriendsCanJoin значение true
653     Записывает в PrivacySettings.PartyType значение EPartyType::Public
654     Выходит из ближайшего цикла или switch — break;
655   Ветка PartySystemPermissions::EPermissionType::Anyone
656     Записывает в PrivacySettings.bOnlyLeaderFriendsCanJoin значение false
657     Записывает в PrivacySettings.PartyType значение EPartyType::Public
658     Выходит из ближайшего цикла или switch — break;
661 Выбор ветви — switch (PartyConfig.InvitePermissions)
663   Ветка PartySystemPermissions::EPermissionType::Anyone
664     Записывает в PrivacySettings.PartyInviteRestriction значение EPartyInviteRestriction::AnyMember
665     Выходит из ближайшего цикла или switch — break;
666   Ветка PartySystemPermissions::EPermissionType::Leader
667   Ветка PartySystemPermissions::EPermissionType::Friends
668     Записывает в PrivacySettings.PartyInviteRestriction значение EPartyInviteRestriction::LeaderOnly
669     Выходит из ближайшего цикла или switch — break;
670   Ветка PartySystemPermissions::EPermissionType::Noone
671     Записывает в PrivacySettings.PartyInviteRestriction значение EPartyInviteRestriction::NoInvites
672     Выходит из ближайшего цикла или switch — break;
675 Возвращает PrivacySettings
```

<a id="sym-542814"></a>

## USocialParty::OnLocalPlayerIsLeaderChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 678 · function

```
void USocialParty::OnLocalPlayerIsLeaderChanged(bool bIsLeader)
```

AST · строки 678–732

```
680 Если (bIsLeader)
682   Вызывает GetRepData().OnPrivacySettingsChanged().AddUObject(this, &USocialParty::HandlePrivacySettingsChanged)
684   Если (USocialSettings::ShouldSetDesiredPrivacyOnLocalPlayerBecomesLeader())
687     Вызывает GetMutableRepData().SetPrivacySettings(GetDesiredPrivacySettings())
689   Иначе
691     Вызывает GetMutableRepData().SetPrivacySettings(GetPrivacySettingsForConfig(GetCurrentConfiguration()))
697   Объявляет — TArray<FString> SessionsToUpdate;
698   Объявляет — TArray<FString> SessionsToCreate;
699   Перебор — for (UPartyMember* Member : GetPartyMembers())
701     Объявляет — const FUserPlatform& MemberPlatform = Member->GetRepData().GetPlatformDataPlatform();
702     Объявляет — const FString& MemberSessionType = MemberPlatform.GetPlatformDescription().SessionType;
703     Если (!MemberSessionType.IsEmpty())
705       Если (GetRepData().FindSessionInfo(MemberSessionType))
707         Вызывает SessionsToUpdate.AddUnique(MemberSessionType)
709       Иначе
711         Вызывает SessionsToCreate.AddUnique(MemberSessionType)
715   Перебор — for (const FPartyPlatformSessionInfo& PlatformSessionInfo : GetRepData().GetPlatformSessions())
717     Вызывает SessionsToUpdate.AddUnique(PlatformSessionInfo.SessionType)
719   Перебор — for (const FString& SessionType : SessionsToUpdate)
721     Вызывает UpdatePlatformSessionLeader(SessionType)
723   Перебор — for (const FString& SessionType : SessionsToCreate)
725     Вызывает CreatePlatformSession(SessionType)
728 Иначе
730   Вызывает GetRepData().OnPrivacySettingsChanged().RemoveAll(this)
```

<a id="sym-542815"></a>

## USocialParty::OnLeftPartyInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 734 · function

```
void USocialParty::OnLeftPartyInternal(EMemberExitedReason Reason)
```

AST · строки 734–737

```
736 Вызывает OnPartyLeft().Broadcast(Reason)
```

<a id="sym-542816"></a>

## USocialParty::OnInviteSentInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 739 · function

```
void USocialParty::OnInviteSentInternal(ESocialSubsystem SubsystemType,const USocialUser & InvitedUser,bool bWasSuccessful,const ESocialPartyInviteFailureReason FailureReason,const ESocialPartyInviteMethod InviteMethod,const FString & MetaData)
```

AST с фрагментами · строки 739–760

```
743 Если (bWasSuccessful)
745   Объявляет — const FUniqueNetIdRepl UserId = InvitedUser.GetUserId(SubsystemType);
747   Если (UserId.IsValid())
749     Записывает в LastInviteSentById.FindOrAdd(UserId) значение FPlatformTime::Seconds()
753 Вызывает OnInviteSent().Broadcast(InvitedUser)
756 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS OnInviteSentInternal(SubsystemType, InvitedUser, bWasSuccessful, FailureReason, InviteMethod);
758 Вызывает OnInviteSentInternal(SubsystemType, InvitedUser, bWasSuccessful)
759 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-542817"></a>

## USocialParty::GetOrCreatePartyMember

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 762 · function

```
UPartyMember * USocialParty::GetOrCreatePartyMember(const FUniqueNetId & MemberId)
```

AST · строки 762–799

```
764 Объявляет — UPartyMember* PartyMember = nullptr;
766 Если (ensure(MemberId.IsValid()))
768   Объявляет — const FUniqueNetIdRepl MemberIdRepl(MemberId.AsShared());
769   Если (TObjectPtr<UPartyMember>* ExistingMember = PartyMembersById.Find(MemberIdRepl))
771     Записывает в PartyMember значение *ExistingMember
773   Иначе
775     Объявляет — const bool bIsLocalUser = GetSocialManager().IsLocalUser(MemberId.AsShared(), ESocialSubsystem::Primary);
776     Объявляет — TSubclassOf<UPartyMember> PartyMemberClass = GetDesiredMemberClass(bIsLocalUser);
777     Если (ensure(PartyMemberClass))
779       Объявляет — const FOnlinePartyId& PartyId = GetPartyId();
780       Объявляет — const IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
781       Объявляет — const FOnlinePartyMemberConstPtr OssPartyMember = PartyInterface->GetPartyMember(*OwningLocalUserId, PartyId, MemberId);
782       Если (OssPartyMember.IsValid())
784         Записывает в PartyMember значение NewObject<UPartyMember>(this, PartyMemberClass)
785         Вызывает PartyMembersById.Add(MemberIdRepl, PartyMember)
786         Вызывает PartyMember->InitializePartyMember(OssPartyMember.ToSharedRef(), FSimpleDelegate::CreateUObject(this, &USocialParty::HandleMemberInitialized, PartyMember))
788         Вызывает OnMemberCreatedInternal(*PartyMember)
790       Иначе
792         Вызывает UE_LOGF(LogParty, Warning, "Cannot create party member - user [%ls] is not in party [%ls]", *MemberId.ToDebugString(), *PartyId.ToDebugString())
798 Возвращает PartyMember
```

<a id="sym-542818"></a>

## USocialParty::HandlePartyJoinRequestReceived

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 801 · function

```
void USocialParty::HandlePartyJoinRequestReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const IOnlinePartyPendingJoinRequestInfo & JoinRequestInfo)
```

AST · строки 801–853

```
803 Если (!IsLocalPlayerPartyLeader() || PartyId != GetPartyId())
805   Завершает вызов без значения
808 Объявляет — TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> JoiningUsers;
809 Вызывает JoinRequestInfo.GetUsers(JoiningUsers)
810 Вызывает check(JoiningUsers.IsValidIndex(0))
812 Объявляет — const IOnlinePartyUserPendingJoinRequestInfoConstRef& PrimaryJoiningUser = JoiningUsers[0];
814 Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
815 Ветка препроцессора — #if !UE_BUILD_SHIPPING
816   Если (AutoApproveJoinRequests != 0)
818     Вызывает PartyInterface->ApproveJoinRequest(LocalUserId, PartyId, *PrimaryJoiningUser->GetUserId(), true)
819     Завершает вызов без значения
823 Объявляет — FPartyJoinApproval JoinApproval = EvaluateJoinRequest(JoiningUsers, true);
825 Если (JoinApproval.GetApprovalAction() == EApprovalAction::Enqueue || JoinApproval.GetApprovalAction() == EApprovalAction::EnqueueAndStartBeacon)
829   Вызывает UE_LOGF(LogParty, Verbose, "[%ls] Enqueuing approval request for %ls", *PartyId.ToString(), *PrimaryJoiningUser->GetUserId()->ToDebugString())
831   Объявляет — FPendingMemberApproval PendingApproval;
832   Вызывает PendingApproval.RecipientId.SetUniqueNetId(LocalUserId.AsShared())
833   Вызывает PendingApproval.Members.Reserve(JoiningUsers.Num())
834   Перебор — for (IOnlinePartyUserPendingJoinRequestInfoConstRef JoiningUser : JoiningUsers)
836     Вызывает PendingApproval.Members.Emplace(JoiningUser->GetUserId(), JoiningUser->GetPlatform(), JoiningUser->GetJoinData())
838   Записывает в PendingApproval.bIsJIPApproval значение false
839   Вызывает PendingApprovals.Enqueue(PendingApproval)
841   Если (!ReservationBeaconClient.Get() && JoinApproval.GetApprovalAction() == EApprovalAction::EnqueueAndStartBeacon)
843     Вызывает ConnectToReservationBeacon()
846 Иначе
848   Объявляет — const bool bIsApproved = JoinApproval.CanJoin();
849   Вызывает UE_LOGF(LogParty, Log, "[%ls] Responding to approval request for %ls with %ls", *PartyId.ToString(), *PrimaryJoiningUser->GetUserId()->ToDebugString(), bIsApproved ? TEXT("approved") : TEXT("denied"))
851   Вызывает PartyInterface->ApproveJoinRequest(LocalUserId, PartyId, *PrimaryJoiningUser->GetUserId(), bIsApproved, JoinApproval.GetDenialReason())
```

<a id="sym-542819"></a>

## USocialParty::RemovePlayerFromReservationBeacon

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 855 · function

```
void USocialParty::RemovePlayerFromReservationBeacon(const FUniqueNetId & LocalUserId,const FUniqueNetId & PlayerToRemove)
```

AST · строки 855–885

```
857 Если (!IsLocalPlayerPartyLeader())
859   Завершает вызов без значения
862 Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
864 Объявляет — FPartyJoinApproval JoinApproval;
865 Вызывает JoinApproval.SetApprovalAction(EApprovalAction::EnqueueAndStartBeacon)
866 Вызывает JoinApproval.SetDenialReason(EPartyJoinDenialReason::NoReason)
868 Объявляет — FUserPlatform MemberPlatform = FUserPlatform();
871 Вызывает UE_LOGF(LogParty, Verbose, "[%ls] Enqueuing ReservationBeacon update to remove player %ls", *GetPartyId().ToString(), *PlayerToRemove.ToDebugString())
873 Объявляет — FPendingMemberApproval PendingApproval;
874 Вызывает PendingApproval.RecipientId.SetUniqueNetId(LocalUserId.AsShared())
875 Вызывает PendingApproval.Members.Emplace(PlayerToRemove.AsShared(), MemberPlatform)
876 Записывает в PendingApproval.bIsJIPApproval значение true
877 Записывает в PendingApproval.bIsPlayerRemoval значение true
878 Вызывает PendingApprovals.Enqueue(PendingApproval)
881 Если (!ReservationBeaconClient.Get())
883   Вызывает ConnectToReservationBeacon()
```

<a id="sym-542820"></a>

## USocialParty::HandleJoinabilityQueryReceived

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 887 · function

```
void USocialParty::HandleJoinabilityQueryReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const IOnlinePartyPendingJoinRequestInfo & JoinRequestInfo)
```

AST · строки 887–903

```
889 Если (PartyId == GetPartyId())
891   Объявляет — TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> JoiningUsers;
892   Вызывает JoinRequestInfo.GetUsers(JoiningUsers)
893   Вызывает check(JoiningUsers.IsValidIndex(0))
895   Объявляет — const IOnlinePartyUserPendingJoinRequestInfoConstRef& PrimaryJoiningUser = JoiningUsers[0];
897   Объявляет — FPartyJoinApproval JoinabilityInfo = EvaluateJoinRequest(JoiningUsers, false);
898   Вызывает UE_LOGF(LogParty, VeryVerbose, "[%ls] Responding to approval request for %ls with %ls", *PartyId.ToString(), *PrimaryJoiningUser->GetUserId()->ToString(), JoinabilityInfo.CanJoin() ? TEXT("approved") : TEXT("denied"))
900   Объявляет — const IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
901   Вызывает PartyInterface->RespondToQueryJoinability(LocalUserId, PartyId, *PrimaryJoiningUser->GetUserId(), JoinabilityInfo.CanJoin(), JoinabilityInfo.GetDenialReason(), FOnlinePartyDataConstPtr())
```

<a id="sym-542821"></a>

## USocialParty::HandlePartyDataReceived

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 905 · function

```
void USocialParty::HandlePartyDataReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FName & Namespace,const FOnlinePartyData & PartyData)
```

AST · строки 905–925

```
907 Вызывает UE_LOGF(LogParty, Verbose, "USocialParty::HandlePartyDataReceived")
909 Если (Namespace != DefaultPartyDataNamespace)
911   Завершает вызов без значения
914 Если (PartyId == GetPartyId())
916   Вызывает check(PartyDataReplicator.IsValid())
917   Вызывает PartyDataReplicator.ProcessReceivedData(this, PartyData)
919   Если (GateInitOnRepDataProcessed == 0 && !bHasReceivedRepData)
921     Записывает в bHasReceivedRepData значение true
922     Вызывает TryFinishInitialization()
```

<a id="sym-542822"></a>

## USocialParty::HandlePartyMemberDataReceived

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 927 · function

```
void USocialParty::HandlePartyMemberDataReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & MemberId,const FName & Namespace,const FOnlinePartyData & PartyMemberData)
```

AST · строки 927–942

```
929 Если (Namespace != DefaultPartyDataNamespace)
931   Завершает вызов без значения
934 Если (PartyId == GetPartyId())
936   Объявляет — UPartyMember* UpdatedMember = GetOrCreatePartyMember(MemberId);
937   Если (ensure(UpdatedMember))
939     Вызывает UpdatedMember->NotifyMemberDataReceived(PartyMemberData)
```

<a id="sym-542823"></a>

## USocialParty::HandlePartyConfigChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 944 · function

```
void USocialParty::HandlePartyConfigChanged(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FPartyConfiguration & PartyConfig)
```

AST · строки 944–951

```
946 Если (PartyId == GetPartyId())
948   Записывает в CurrentConfig значение *OssParty->GetConfiguration()
949   Вызывает OnPartyConfigurationChanged().Broadcast(CurrentConfig)
```

<a id="sym-542824"></a>

## USocialParty::HandleUpdatePartyConfigComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 953 · function

```
void USocialParty::HandleUpdatePartyConfigComplete(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,EUpdateConfigCompletionResult Result)
```

AST · строки 953–983

```
955 Если (!OssParty.IsValid())
957   Вызывает UE_LOGF(LogParty, Error, "[%ls] Invalid OssParty value. Party %ls", ANSI_TO_TCHAR(__FUNCTION__), *PartyId.ToDebugString())
958   Завершает вызов без значения
961 Если (Result == EUpdateConfigCompletionResult::Succeeded)
963   Записывает в CurrentConfig значение *OssParty->GetConfiguration()
964   Вызывает UE_LOGF(LogParty, Verbose, "[%ls] Success updating Party Config for %ls - OssParty Configuration:%ls", ANSI_TO_TCHAR(__FUNCTION__), *PartyId.ToDebugString(), *::ToDebugString(CurrentConfig) )
970   Вызывает OnPartyConfigurationChanged().Broadcast(CurrentConfig)
972 Иначе
974   Объявляет — const FPartyConfiguration& OssConfig = *OssParty->GetConfiguration();
975   Вызывает UE_LOGF(LogParty, Error, "[%ls] Failed to update Party Config for %ls - Current Configuration:%ls Oss Configuration:%ls Result:%ls", ANSI_TO_TCHAR(__FUNCTION__), *PartyId.ToDebugString(), *::ToDebugString(CurrentConfig), *::ToDebugString(OssConfig), ToString(Result) )
```

<a id="sym-542825"></a>

## USocialParty::HandlePartyMemberJoined

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 985 · function

```
void USocialParty::HandlePartyMemberJoined(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & MemberId)
```

AST · строки 985–996

```
987 Если (PartyId == GetPartyId())
989   Вызывает GetOrCreatePartyMember(MemberId)
991   Если (!bIsInitialized)
993     Вызывает TryFinishInitialization()
```

<a id="sym-542826"></a>

## USocialParty::HandlePartyMemberPromoted

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 998 · function

```
void USocialParty::HandlePartyMemberPromoted(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & NewLeaderId)
```

AST · строки 998–1032

```
1000 Если (PartyId == GetPartyId())
1002   Вызывает UE_LOGF(LogParty, VeryVerbose, "Party member [%ls] in party [%ls] promoted", *NewLeaderId.ToDebugString(), *PartyId.ToDebugString())
1004   Объявляет — UPartyMember* PreviousLeader = GetPartyMember(CurrentLeaderId);
1006   Записывает в CurrentLeaderId значение NewLeaderId.AsShared()
1008   Если (PreviousLeader)
1010     Вызывает PreviousLeader->NotifyMemberDemoted()
1011     Если (PreviousLeader->IsLocalPlayer())
1013       Вызывает OnLocalPlayerIsLeaderChanged(false)
1017   Объявляет — UPartyMember* NewLeader = GetPartyMember(CurrentLeaderId);
1018   Если (ensure(NewLeader))
1020     Вызывает NewLeader->NotifyMemberPromoted()
1021     Если (NewLeader->IsLocalPlayer())
1023       Вызывает OnLocalPlayerIsLeaderChanged(true)
1028   Вызывает RefreshPublicJoinability()
1030   Вызывает OnPartyLeaderChangedEvent.Broadcast(NewLeader)
```

<a id="sym-542827"></a>

## USocialParty::HandlePartyPromotionLockoutChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1034 · function

```
void USocialParty::HandlePartyPromotionLockoutChanged(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,bool bArePromotionsLocked)
```

AST · строки 1034–1040

```
1036 Если (PartyId == GetPartyId())
1038   Записывает в bIsMemberPromotionPossible значение !bArePromotionsLocked
```

<a id="sym-542828"></a>

## USocialParty::HandleMemberInitialized

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1042 · function

```
void USocialParty::HandleMemberInitialized(UPartyMember * Member)
```

AST · строки 1042–1053

```
1044 Если (IsLocalPlayerPartyLeader())
1046   Вызывает Member->GetRepData().OnPlatformDataUniqueIdChanged().AddUObject(this, &USocialParty::HandleMemberPlatformUniqueIdChanged, Member)
1047   Вызывает Member->GetRepData().OnPlatformDataSessionIdChanged().AddUObject(this, &USocialParty::HandleMemberSessionIdChanged, Member)
1048   Вызывает HandleMemberPlatformUniqueIdChanged(Member->GetRepData().GetPlatformDataUniqueId(), Member)
1051 Вызывает Member->GetRepData().OnJoinInProgressDataRequestChanged().AddUObject(this, &USocialParty::HandleJoinInProgressDataRequestChanged, Member)
1052 Вызывает Member->GetRepData().OnJoinInProgressDataResponsesChanged().AddUObject(this, &USocialParty::HandleJoinInProgressDataResponsesChanged, Member)
```

<a id="sym-542829"></a>

## USocialParty::HandleMemberPlatformUniqueIdChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1055 · function

```
void USocialParty::HandleMemberPlatformUniqueIdChanged(const FUniqueNetIdRepl & NewPlatformUniqueId,UPartyMember * Member)
```

AST · строки 1055–1063

```
1057 Объявляет — const FName MemberPlatformOssName = NewPlatformUniqueId.GetType();
1058 Объявляет — TOptional<FString> SessionType = FPartyPlatformSessionManager::GetOssPartySessionType(MemberPlatformOssName);
1059 Если (SessionType && !GetRepData().FindSessionInfo(SessionType.GetValue()))
1061   Вызывает CreatePlatformSession(MoveTemp(SessionType.GetValue()))
```

<a id="sym-542830"></a>

## USocialParty::HandleMemberSessionIdChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1065 · function

```
void USocialParty::HandleMemberSessionIdChanged(const FSessionId & NewSessionId,UPartyMember * Member)
```

AST · строки 1065–1096

```
1067 Вызывает check(IsLocalPlayerPartyLeader())
1069 Объявляет — TOptional<FString> SessionType = FPartyPlatformSessionManager::GetOssPartySessionType(Member->GetPlatformOssName());
1070 Объявляет — const FPartyPlatformSessionInfo* PlatformSessionInfo = SessionType ? GetRepData().FindSessionInfo(SessionType.GetValue()) : nullptr;
1071 Если (ensure(PlatformSessionInfo))
1073   Если (PlatformSessionInfo->IsSessionOwner(*Member))
1075     Если (NewSessionId.IsEmpty() && !PlatformSessionInfo->SessionId.IsEmpty())
1078       Вызывает ensure(false)
1079       Вызывает UpdatePlatformSessionLeader(SessionType.GetValue())
1081     Иначе
1081       Если (PlatformSessionInfo->SessionId.IsEmpty() || PlatformSessionInfo->SessionId != NewSessionId)
1085         Объявляет — FPartyPlatformSessionInfo ModifiedSessionInfo = *PlatformSessionInfo;
1086         Записывает в ModifiedSessionInfo.SessionId значение NewSessionId
1087         Вызывает GetMutableRepData().UpdatePlatformSessionInfo(MoveTemp(ModifiedSessionInfo))
1091 Иначе
1091   Если (!ensure(NewSessionId.IsEmpty()))
1094     Вызывает UE_LOGF(LogParty, Error, "[%ls]: Member [%ls] claims to be in session [%ls], but we have no record of it.", *OwningLocalUserId.ToDebugString(), *Member->GetDisplayName(), *NewSessionId)
```

<a id="sym-542831"></a>

## USocialParty::HandleLeavePartyComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1098 · function

```
void USocialParty::HandleLeavePartyComplete(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,ELeavePartyCompletionResult LeaveResult,FOnLeavePartyAttemptComplete OnAttemptComplete)
```

AST · строки 1098–1103

```
1100 Вызывает FinalizePartyLeave(EMemberExitedReason::Left)
1102 Вызывает OnAttemptComplete.ExecuteIfBound(LeaveResult)
```

<a id="sym-542832"></a>

## USocialParty::HandleRemoveLocalPlayerComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1105 · function

```
void USocialParty::HandleRemoveLocalPlayerComplete(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,ELeavePartyCompletionResult LeaveResult,FOnLeavePartyAttemptComplete OnAttemptComplete)
```

AST · строки 1105–1122

```
1107 Вызывает UE_LOGF(LogParty, Verbose, "Removed Local player [%ls] is no longer in party [%ls].", *LocalUserId.ToDebugString(), *ToDebugString())
1110 Перебор — for (UPartyMember* PartyMember : GetPartyMembers())
1112   Если (LocalUserId == *PartyMember->GetPrimaryNetId())
1114     Вызывает PartyMember->NotifyRemovedFromParty(EMemberExitedReason::Unknown)
1115     Вызывает PartyMember->MarkAsGarbage()
1116     Вызывает PartyMembersById.Remove(PartyMember->GetPrimaryNetId())
1117     Выходит из ближайшего цикла или switch — break;
1121 Вызывает OnAttemptComplete.ExecuteIfBound(LeaveResult)
```

<a id="sym-542833"></a>

## USocialParty::HandlePrivacySettingsChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1124 · function

```
void USocialParty::HandlePrivacySettingsChanged(const FPartyPrivacySettings & NewPrivacySettings)
```

AST · строки 1124–1160

```
1126 Вызывает check(IsLocalPlayerPartyLeader())
1130 Объявляет — const bool bIsPrivate = NewPrivacySettings.PartyType == EPartyType::Private;
1132 Если (bIsPrivate)
1134   Записывает в CurrentConfig.PresencePermissions значение PartySystemPermissions::EPermissionType::Noone
1136 Иначе
1136   Если (NewPrivacySettings.bOnlyLeaderFriendsCanJoin)
1138     Записывает в CurrentConfig.PresencePermissions значение PartySystemPermissions::EPermissionType::Leader
1140   Иначе
1142     Записывает в CurrentConfig.PresencePermissions значение PartySystemPermissions::EPermissionType::Anyone
1145 Выбор ветви — switch (NewPrivacySettings.PartyInviteRestriction)
1147   Ветка EPartyInviteRestriction::AnyMember
1148     Записывает в CurrentConfig.InvitePermissions значение PartySystemPermissions::EPermissionType::Anyone
1149     Выходит из ближайшего цикла или switch — break;
1150   Ветка EPartyInviteRestriction::LeaderOnly
1151     Записывает в CurrentConfig.InvitePermissions значение PartySystemPermissions::EPermissionType::Leader
1152     Выходит из ближайшего цикла или switch — break;
1153   Ветка EPartyInviteRestriction::NoInvites
1154     Записывает в CurrentConfig.InvitePermissions значение PartySystemPermissions::EPermissionType::Noone
1155     Выходит из ближайшего цикла или switch — break;
1158 Вызывает UpdatePartyConfig(bIsPrivate)
1159 Вызывает RefreshPublicJoinability()
```

<a id="sym-542834"></a>

## USocialParty::OnMemberCreatedInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1162 · function

```
void USocialParty::OnMemberCreatedInternal(UPartyMember & NewMember)
```

AST · строки 1162–1166

```
1164 Вызывает RefreshPublicJoinability()
1165 Вызывает OnPartyMemberCreated().Broadcast(NewMember)
```

<a id="sym-542835"></a>

## USocialParty::HandlePartyLeft

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1168 · function

```
void USocialParty::HandlePartyLeft(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId)
```

AST · строки 1168–1185

```
1171 Если (PartyId == GetPartyId())
1173   Если (LocalUserId == *OwningLocalUserId)
1177     Вызывает LeaveParty()
1179   Иначе
1182     Вызывает RemoveLocalMember(FUniqueNetIdRepl(LocalUserId.AsShared()))
```

<a id="sym-542836"></a>

## USocialParty::HandlePartyMemberExited

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1187 · function

```
void USocialParty::HandlePartyMemberExited(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const FUniqueNetId & MemberId,EMemberExitedReason ExitReason)
```

AST · строки 1187–1234

```
1189 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USocialParty_HandlePartyMemberExited)
1190 Если (PartyId == GetPartyId())
1192   Если (TObjectPtr<UPartyMember>* FoundPartyMember = PartyMembersById.Find(MemberId.AsShared()))
1194     Если (LocalUserId == MemberId)
1197       Если (!bIsLeavingParty)
1199         Вызывает check(LocalUserId == *OwningLocalUserId)
1200         Вызывает FinalizePartyLeave(ExitReason)
1203     Иначе
1206       Объявляет — UPartyMember& LeftMember = **FoundPartyMember;
1207       Вызывает PartyMembersById.Remove(FUniqueNetIdRepl(MemberId.AsShared()))
1210       Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USocialParty_HandlePartyMemberExited_Delegates)
1211       Вызывает OnPartyMemberLeft().Broadcast(&LeftMember, ExitReason)
1214       Объявляет — TOptional<FString> SessionType = FPartyPlatformSessionManager::GetOssPartySessionType(LeftMember.GetPlatformOssName());
1215       Если (SessionType)
1217         Вызывает UpdatePlatformSessionLeader(SessionType.GetValue())
1219       Вызывает LeftMember.NotifyRemovedFromParty(ExitReason)
1220       Вызывает LeftMember.MarkAsGarbage()
1222       Вызывает RemovePlayerFromReservationBeacon(LocalUserId, MemberId)
1226       Вызывает RefreshPublicJoinability()
1229   Иначе
1231     Вызывает UE_LOGF(LogParty, Error, "Party [%ls] received notification that member ID [%ls] has exited, but cannot find them in the party", *ToDebugString(), *MemberId.ToDebugString())
```

<a id="sym-542837"></a>

## USocialParty::HandlePartySystemStateChange

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1236 · function

```
void USocialParty::HandlePartySystemStateChange(EPartySystemState NewState)
```

AST · строки 1236–1250

```
1238 Вызывает UE_LOGF(LogParty, VeryVerbose, "Party [%ls] received notification of a party system state change to [%d]", *ToDebugString(), (int32)NewState)
1239 Если (NewState == EPartySystemState::RequestingShutdown)
1242   Вызывает SetIsRequestingShutdown(true)
1245   Объявляет — FTimerHandle DummyHandle;
1246   Вызывает GetWorld()->GetTimerManager().SetTimer(DummyHandle, FTimerDelegate::CreateWeakLambda(this, [this]() { SetIsRequestingShutdown(false); }), 60.0f, false)
```

<a id="sym-542838"></a>

## USocialParty::HandlePartySystemStateChange::__anon4ba953b00402

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1246 · function

```
USocialParty::HandlePartySystemStateChange::__anon4ba953b00402()
```

Лямбда AST · строки 1246–1248

```
1246 Захват лямбды — [this]
1247 Вызывает SetIsRequestingShutdown(false)
```

<a id="sym-542839"></a>

## USocialParty::GetChatRoomId

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1252 · function

```
FChatRoomId USocialParty::GetChatRoomId() const
```

AST · строки 1252–1255

```
1254 Возвращает ensure(OssParty.IsValid()) ? OssParty->RoomId : FChatRoomId()
```

<a id="sym-542840"></a>

## USocialParty::IsPersistentParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1257 · function

```
bool USocialParty::IsPersistentParty() const
```

AST · строки 1257–1260

```
1259 Возвращает GetPartyTypeId() == IOnlinePartySystem::GetPrimaryPartyTypeId()
```

<a id="sym-542841"></a>

## USocialParty::GetPartyTypeId

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1262 · function

```
const FOnlinePartyTypeId & USocialParty::GetPartyTypeId() const
```

Границы Ctags · строки 1262–1266

```
1264 Вызывает check(OssParty.IsValid())
1265 Возвращает OssParty->PartyTypeId
```

<a id="sym-542842"></a>

## USocialParty::GetPartyId

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1268 · function

```
const FOnlinePartyId & USocialParty::GetPartyId() const
```

Границы Ctags · строки 1268–1272

```
1270 Вызывает check(OssParty.IsValid())
1271 Возвращает *OssParty->PartyId
```

<a id="sym-542843"></a>

## USocialParty::GetOssPartyState

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1274 · function

```
EPartyState USocialParty::GetOssPartyState() const
```

AST · строки 1274–1278

```
1276 Вызывает check(OssParty.IsValid())
1277 Возвращает OssParty->State
```

<a id="sym-542844"></a>

## USocialParty::GetOssPartyPreviousState

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1280 · function

```
EPartyState USocialParty::GetOssPartyPreviousState() const
```

AST · строки 1280–1284

```
1282 Вызывает check(OssParty.IsValid())
1283 Возвращает OssParty->PreviousState
```

<a id="sym-542845"></a>

## USocialParty::IsCurrentlyCrossplaying

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1286 · function

```
bool USocialParty::IsCurrentlyCrossplaying() const
```

AST · строки 1286–1305

```
1288 Объявляет — TArray<FUserPlatform> AllPlatformsPresent;
1289 Перебор — for (const UPartyMember* Member : GetPartyMembers())
1291   Объявляет — const FUserPlatform& MemberPlatform = Member->GetRepData().GetPlatformDataPlatform();
1292   Если (!AllPlatformsPresent.Contains(MemberPlatform))
1294     Перебор — for (const FUserPlatform& Platform : AllPlatformsPresent)
1296       Если (MemberPlatform.IsCrossplayWith(Platform))
1298         Возвращает true
1301     Вызывает AllPlatformsPresent.Add(MemberPlatform)
1304 Возвращает false
```

<a id="sym-542846"></a>

## USocialParty::IsPartyFunctionalityDegraded

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1307 · function

```
bool USocialParty::IsPartyFunctionalityDegraded() const
```

AST · строки 1307–1310

```
1309 Возвращает bIsMissingXmppConnection.Get(false) || bIsMissingPlatformSession || bIsRequestingShutdown.Get(false)
```

<a id="sym-542847"></a>

## USocialParty::GetNumPartyMembers

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1312 · function

```
int32 USocialParty::GetNumPartyMembers() const
```

Возвращает результат PartyMembersById.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1312–1315

```
1314 Возвращает PartyMembersById.Num()
```

<a id="sym-542848"></a>

## USocialParty::SetPartyMaxSize

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1317 · function

```
void USocialParty::SetPartyMaxSize(int32 NewSize)
```

AST · строки 1317–1327

```
1319 Если (IsLocalPlayerPartyLeader())
1321   Если (CurrentConfig.MaxMembers != NewSize)
1323     Записывает в CurrentConfig.MaxMembers значение FMath::Clamp(NewSize, 1, USocialSettings::GetDefaultMaxPartySize())
1324     Вызывает UpdatePartyConfig()
```

<a id="sym-542849"></a>

## USocialParty::GetPartyMaxSize

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1329 · function

```
int32 USocialParty::GetPartyMaxSize() const
```

AST · строки 1329–1333

```
1331 Вызывает check(OssParty.IsValid())
1332 Возвращает OssParty->GetConfiguration()->MaxMembers
```

<a id="sym-542850"></a>

## USocialParty::GetPublicJoinability

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1335 · function

```
FPartyJoinDenialReason USocialParty::GetPublicJoinability() const
```

Возвращает результат FPartyJoinDenialReason с аргументами CurrentConfig.NotAcceptingMembersReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1335–1338

```
1337 Возвращает FPartyJoinDenialReason(CurrentConfig.NotAcceptingMembersReason)
```

<a id="sym-542851"></a>

## USocialParty::IsPartyFull

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1340 · function

```
bool USocialParty::IsPartyFull() const
```

AST · строки 1340–1343

```
1342 Возвращает GetNumPartyMembers() >= GetPartyMaxSize()
```

<a id="sym-542852"></a>

## USocialParty::IsInRestrictedGameSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1345 · function

```
bool USocialParty::IsInRestrictedGameSession() const
```

AST · строки 1345–1372

```
1347 Объявляет — bool bInGame = false;
1348 Объявляет — bool bGameJoinable = false;
1350 Объявляет — UWorld* World = GetWorld();
1351 Объявляет — IOnlineSessionPtr SessionInt = Online::GetSessionInterface(World);
1352 Если (ensure(SessionInt.IsValid()))
1354   Объявляет — bool bGamePublicJoinable = false;
1355   Объявляет — bool bGameFriendJoinable = false;
1356   Объявляет — bool bGameInviteOnly = false;
1357   Объявляет — bool bGameAllowInvites = false;
1359   Объявляет — FNamedOnlineSession* GameSession = SessionInt->GetNamedSession(GetGameSessionName());
1360   Если (GameSession && GameSession->GetJoinability(bGamePublicJoinable, bGameFriendJoinable, bGameInviteOnly, bGameAllowInvites))
1362     Записывает в bInGame значение true
1363     Если (GameSession->SessionInfo.IsValid())
1366       Записывает в bGameJoinable значение bGamePublicJoinable || bGameFriendJoinable || bGameInviteOnly
1371 Возвращает bInGame && !bGameJoinable
```

<a id="sym-542853"></a>

## USocialParty::HandlePreClientTravel

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1374 · function

```
void USocialParty::HandlePreClientTravel(const FString & PendingURL,ETravelType TravelType,bool bIsSeamlessTravel)
```

AST · строки 1374–1382

```
1376 Если (!IsJoiningDuringLoadEnabled())
1379   Вызывает RejectAllPendingJoinRequests()
1381 Вызывает CleanupReservationBeacon()
```

<a id="sym-542854"></a>

## USocialParty::UpdatePartyConfig

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1384 · function

```
void USocialParty::UpdatePartyConfig(bool bResetAccessKey)
```

AST · строки 1384–1392

```
1386 Вызывает check(IsLocalPlayerPartyLeader())
1388 Вызывает UE_LOGF(LogParty, Log, "Party [%ls] attempting to update party config", *ToDebugString())
1390 Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1391 Вызывает PartyInterface->UpdateParty(*OwningLocalUserId, GetPartyId(), CurrentConfig, bResetAccessKey, FOnUpdatePartyComplete::CreateUObject(this, &USocialParty::HandleUpdatePartyConfigComplete))
```

<a id="sym-542855"></a>

## USocialParty::GetMemberInternal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1394 · function

```
UPartyMember * USocialParty::GetMemberInternal(const FUniqueNetIdRepl & MemberId) const
```

AST · строки 1394–1398

```
1396 Объявляет — TObjectPtr<UPartyMember> const* Member = PartyMembersById.Find(MemberId);
1397 Возвращает Member ? *Member : nullptr
```

<a id="sym-542856"></a>

## USocialParty::LeaveParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1400 · function

```
void USocialParty::LeaveParty(const FOnLeavePartyAttemptComplete & OnLeaveAttemptComplete)
```

AST · строки 1400–1426

```
1402 Если (bIsLeavingParty)
1405   Вызывает OnLeaveAttemptComplete.ExecuteIfBound(ELeavePartyCompletionResult::LeavePending)
1407 Иначе
1409   Вызывает UE_LOGF(LogParty, Log, "Attempting to leave party [%ls]", *ToDebugString())
1411   Вызывает BeginLeavingParty(EMemberExitedReason::Left)
1413   Объявляет — const FOnlinePartyId& PartyId = GetPartyId();
1414   Если (OwningLocalUserId.IsValid() && PartyId.IsValid())
1417     Объявляет — const IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1418     Объявляет — FOnLeavePartyComplete OnLeaveComplete = FOnLeavePartyComplete::CreateUObject(this, &USocialParty::HandleLeavePartyComplete, OnLeaveAttemptComplete);
1419     Вызывает PartyInterface->LeaveParty(*OwningLocalUserId, PartyId, true, OnLeaveComplete)
1421   Иначе
1423     Вызывает OnLeaveAttemptComplete.ExecuteIfBound(ELeavePartyCompletionResult::UnknownClientFailure)
```

<a id="sym-542857"></a>

## USocialParty::RemoveLocalMember

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1428 · function

```
void USocialParty::RemoveLocalMember(const FUniqueNetIdRepl & LocalUserId,const FOnLeavePartyAttemptComplete & OnLeaveAttemptComplete)
```

AST · строки 1428–1451

```
1430 Если (bIsLeavingParty)
1433   Вызывает OnLeaveAttemptComplete.ExecuteIfBound(ELeavePartyCompletionResult::LeavePending)
1435 Иначе
1437   Вызывает UE_LOGF(LogParty, Log, "Attempting to leave party LocalUserId=[%ls] [%ls] ", *LocalUserId.ToDebugString(), *ToDebugString())
1439   Объявляет — const FOnlinePartyId& PartyId = GetPartyId();
1440   Если (LocalUserId.IsValid() && PartyId.IsValid())
1442     Объявляет — const IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1443     Объявляет — FOnLeavePartyComplete OnLeaveComplete = FOnLeavePartyComplete::CreateUObject(this, &USocialParty::HandleRemoveLocalPlayerComplete, OnLeaveAttemptComplete);
1444     Вызывает PartyInterface->LeaveParty(*LocalUserId, PartyId, true, OnLeaveComplete)
1446   Иначе
1448     Вызывает OnLeaveAttemptComplete.ExecuteIfBound(ELeavePartyCompletionResult::UnknownClientFailure)
```

<a id="sym-542858"></a>

## USocialParty::ContainsUser

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1453 · function

```
bool USocialParty::ContainsUser(const USocialUser & User) const
```

AST · строки 1453–1464

```
1455 Перебор — for(const UPartyMember* PartyMember : GetPartyMembers())
1457   Если (PartyMember->GetPrimaryNetId() == User.GetUserId(ESocialSubsystem::Primary))
1459     Возвращает true
1463 Возвращает false
```

<a id="sym-542859"></a>

## USocialParty::GetOwningLocalPlayerPtr

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1466 · function

```
ULocalPlayer * USocialParty::GetOwningLocalPlayerPtr() const
```

AST · строки 1466–1470

```
1469 Возвращает GetOwningLocalMember().GetSocialUser().GetOwningToolkit().GetOwningLocalPlayerPtr()
```

<a id="sym-542860"></a>

## USocialParty::IsLocalPlayerPartyLeader

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1472 · function

```
bool USocialParty::IsLocalPlayerPartyLeader() const
```

Результат определяет оператор == для левого операнда OwningLocalUserId и правого операнда CurrentLeaderId.

AST · строки 1472–1475

```
1474 Возвращает OwningLocalUserId == CurrentLeaderId
```

<a id="sym-542861"></a>

## USocialParty::IsPartyLeader

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1477 · function

```
bool USocialParty::IsPartyLeader(const ULocalPlayer & LocalPlayer) const
```

AST · строки 1477–1480

```
1479 Возвращает LocalPlayer.GetPreferredUniqueNetId() == CurrentLeaderId
```

<a id="sym-542862"></a>

## USocialParty::IsPartyLeaderLocal

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1482 · function

```
bool USocialParty::IsPartyLeaderLocal() const
```

AST · строки 1482–1485

```
1484 Возвращает GetSocialManager().IsLocalUser(CurrentLeaderId, ESocialSubsystem::Primary)
```

<a id="sym-542863"></a>

## USocialParty::IsNetDriverFromReservationBeacon

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1487 · function

```
bool USocialParty::IsNetDriverFromReservationBeacon(const UNetDriver * const InNetDriver) const
```

AST · строки 1487–1492

```
1489 Объявляет — const FName NetDriverName = InNetDriver->NetDriverName;
1490 Объявляет — APartyBeaconClient* LocalReservationBeaconClient = ReservationBeaconClient.Get();
1491 Возвращает (LocalReservationBeaconClient && NetDriverName == LocalReservationBeaconClient->GetNetDriverName()) || (NetDriverName == LastReservationBeaconClientNetDriverName)
```

<a id="sym-542864"></a>

## USocialParty::ToDebugString

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1494 · function

```
FString USocialParty::ToDebugString() const
```

AST · строки 1494–1499

```
1496 Объявляет — const FString LeaderStr = GetPartyLeader() ? GetPartyLeader()->ToDebugString(false) : CurrentLeaderId.ToDebugString();
1497 Объявляет — const FString LocalOwnerStr = IsCurrentlyLeaving() ? OwningLocalUserId.ToDebugString() : GetOwningLocalMember().ToDebugString(false);
1498 Возвращает *FString::Printf(TEXT("%s, LocalOwner (%s), Leader (%s)"), *GetPartyId().ToDebugString(), *LocalOwnerStr, *LeaderStr)
```

<a id="sym-542865"></a>

## USocialParty::DetermineCurrentJoinability

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1501 · function

```
FPartyJoinDenialReason USocialParty::DetermineCurrentJoinability() const
```

AST · строки 1501–1513

```
1503 Если (IsInRestrictedGameSession())
1505   Возвращает EPartyJoinDenialReason::GameFull
1507 Иначе
1507   Если (IsPartyFull())
1509     Возвращает EPartyJoinDenialReason::PartyFull
1512 Возвращает EPartyJoinDenialReason::NoReason
```

<a id="sym-542866"></a>

## USocialParty::GetDesiredMemberClass

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1515 · function

```
TSubclassOf<UPartyMember> USocialParty::GetDesiredMemberClass(bool bLocalPlayer) const
```

Возвращает результат UPartyMember::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1515–1518

```
1517 Возвращает UPartyMember::StaticClass()
```

<a id="sym-542867"></a>

## USocialParty::InitializeBeaconEncryptionData

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1520 · function

```
bool USocialParty::InitializeBeaconEncryptionData(AOnlineBeaconClient & BeaconClient,const FString & SessionId)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1520–1523

```
1522 Возвращает true
```

<a id="sym-542868"></a>

## USocialParty::GetLocalPartyMembersForJoinInProgress

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1525 · function

```
TArray<UPartyMember * > USocialParty::GetLocalPartyMembersForJoinInProgress() const
```

AST · строки 1525–1528

```
1527 Возвращает { &GetOwningLocalMember() }
```

<a id="sym-542869"></a>

## USocialParty::HandlePartyStateChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1530 · function

```
void USocialParty::HandlePartyStateChanged(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,EPartyState PartyState,EPartyState PreviousPartyState)
```

AST · строки 1530–1544

```
1532 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SocialParty_HandlePartyStateChanged)
1533 Если (PartyState == EPartyState::Disconnected)
1536   Вызывает SetIsMissingXmppConnection(true)
1538 Иначе
1538   Если (PartyState == EPartyState::Active)
1541     Вызывает SetIsMissingXmppConnection(false)
1543 Вызывает OnPartyStateChanged().Broadcast(PartyState, PreviousPartyState)
```

<a id="sym-542870"></a>

## USocialParty::ConnectToReservationBeacon

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1546 · function

```
void USocialParty::ConnectToReservationBeacon()
```

AST · строки 1546–1621

```
1548 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_SocialParty_ConnectToReservationBeacon)
1550 Объявляет — const bool bJIPRequiresLeaderApproval = !AllowJoinInProgressToMember();
1552 Объявляет — APartyBeaconClient* LocalReservationBeaconClient = ReservationBeaconClient.Get();
1553 Если ((IsLocalPlayerPartyLeader() || !bJIPRequiresLeaderApproval) && !LocalReservationBeaconClient)
1555   Объявляет — FPendingMemberApproval NextApproval;
1556   Если (PendingApprovals.Peek(NextApproval))
1558     Объявляет — bool bStartedConnection = false;
1561     Записывает в LastReservationBeaconClientNetDriverName значение NAME_None
1563     Объявляет — UWorld* World = GetWorld();
1564     Вызывает check(World)
1565     Объявляет — IOnlineSessionPtr SessionInterface = Online::GetSessionInterface(World);
1566     Если (SessionInterface.IsValid())
1568       Объявляет — const FName PartyGameSessionName = GetGameSessionName();
1569       Если (FNamedOnlineSession* Session = SessionInterface->GetNamedSession(PartyGameSessionName))
1571         Объявляет — FString URL;
1572         Если (ensure(SessionInterface->GetResolvedConnectString(PartyGameSessionName, URL, NAME_BeaconPort)))
1575           Записывает в LocalReservationBeaconClient значение World->SpawnActor<APartyBeaconClient>(ReservationBeaconClientClass)
1576           Если (LocalReservationBeaconClient)
1579             Записывает в ReservationBeaconClient значение LocalReservationBeaconClient
1581             Вызывает UE_LOGF(LogParty, Verbose, "Party [%ls] created reservation beacon [%ls].", *ToDebugString(), *LocalReservationBeaconClient->GetName())
1583             Если (InitializeBeaconEncryptionData(*ReservationBeaconClient, Session->GetSessionIdStr()))
1585               Вызывает LocalReservationBeaconClient->OnHostConnectionFailure().BindUObject(this, &USocialParty::HandleBeaconHostConnectionFailed)
1586               Вызывает LocalReservationBeaconClient->OnReservationRequestComplete().BindUObject(this, &USocialParty::HandleReservationRequestComplete)
1588               Объявляет — TArray<FPlayerReservation> ReservationAsArray;
1589               Вызывает ReservationAsArray.Reserve(NextApproval.Members.Num())
1590               Перебор — for (const FPendingMemberApproval::FMemberInfo& MemberInfo : NextApproval.Members)
1592                 Объявляет — FPlayerReservation& Reservation = ReservationAsArray.Emplace_GetRef();
1593                 Записывает в Reservation.UniqueId значение MemberInfo.MemberId
1594                 Записывает в Reservation.Platform значение MemberInfo.Platform
1596                 Если (!NextApproval.bIsJIPApproval && MemberInfo.JoinData.IsValid())
1598                   Объявляет — const ECrossplayPreference CrossplayPreference = GetCrossplayPreferenceFromJoinData(*MemberInfo.JoinData);
1599                   Записывает в Reservation.bAllowCrossplay значение (CrossplayPreference == ECrossplayPreference::OptedIn)
1601                 Иначе
1603                   Записывает в Reservation.bAllowCrossplay значение true
1607               Объявляет — const FUniqueNetIdRepl ReservationLeaderId = AllowJoinInProgressToMember() ? OwningLocalUserId : GetPartyLeader()->GetPrimaryNetId();
1608               Записывает в bStartedConnection значение ReservationBeaconClient->RequestReservationUpdate(URL, Session->GetSessionIdStr(), ReservationLeaderId, ReservationAsArray, NextApproval.bIsPlayerRemoval)
1615     Если (!bStartedConnection)
1617       Вызывает HandleBeaconHostConnectionFailed()
```

<a id="sym-542871"></a>

## USocialParty::RejectAllPendingJoinRequests

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1623 · function

```
void USocialParty::RejectAllPendingJoinRequests()
```

AST · строки 1623–1643

```
1625 Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1627 Объявляет — const FOnlinePartyId& PartyId = GetPartyId();
1628 Объявляет — FPendingMemberApproval PendingApproval;
1629 Цикл с условием — while (!PendingApprovals.IsEmpty())
1631   Вызывает PendingApprovals.Dequeue(PendingApproval)
1632   Объявляет — const FUniqueNetId& PrimaryJoiningUserId = *PendingApproval.Members[0].MemberId.GetUniqueNetId();
1633   Вызывает UE_LOGF(LogParty, Log, "[%ls] Responding to approval request for %ls with %ls", *PartyId.ToString(), *PrimaryJoiningUserId.ToDebugString(), ToString(EPartyJoinDenialReason::Busy))
1634   Если (PendingApproval.bIsJIPApproval)
1636     Вызывает RespondToJoinInProgressRequest(PendingApproval, EPartyJoinDenialReason::Busy)
1638   Иначе
1640     Вызывает PartyInterface->ApproveJoinRequest(*PendingApproval.RecipientId, PartyId, PrimaryJoiningUserId, false, (int32)EPartyJoinDenialReason::Busy)
```

<a id="sym-542872"></a>

## USocialParty::HandleBeaconHostConnectionFailed

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1645 · function

```
void USocialParty::HandleBeaconHostConnectionFailed()
```

AST · строки 1645–1653

```
1647 Объявляет — APartyBeaconClient* LocalReservationBeaconClient = ReservationBeaconClient.Get();
1648 Вызывает UE_LOGF(LogParty, Verbose, "Host connection failed for reservation beacon [%ls]", LocalReservationBeaconClient ? *LocalReservationBeaconClient->GetName() : TEXT(""))
1651 Вызывает RejectAllPendingJoinRequests()
1652 Вызывает CleanupReservationBeacon()
```

<a id="sym-542873"></a>

## USocialParty::CreateReservationBeaconClient

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1655 · function

```
APartyBeaconClient * USocialParty::CreateReservationBeaconClient()
```

AST · строки 1655–1665

```
1657 Объявляет — UWorld* World = GetWorld();
1658 Вызывает check(World)
1661 Записывает в LastReservationBeaconClientNetDriverName значение NAME_None
1662 Записывает в ReservationBeaconClient значение World->SpawnActor<APartyBeaconClient>(ReservationBeaconClientClass)
1664 Возвращает ReservationBeaconClient.Get()
```

<a id="sym-542874"></a>

## USocialParty::CreateSpectatorBeaconClient

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1667 · function

```
ASpectatorBeaconClient * USocialParty::CreateSpectatorBeaconClient()
```

AST · строки 1667–1677

```
1669 Объявляет — UWorld* World = GetWorld();
1670 Вызывает check(World)
1673 Записывает в LastSpectatorBeaconClientNetDriverName значение NAME_None
1674 Записывает в SpectatorBeaconClient значение World->SpawnActor<ASpectatorBeaconClient>(SpectatorBeaconClientClass)
1676 Возвращает SpectatorBeaconClient.Get()
```

<a id="sym-542875"></a>

## USocialParty::PumpApprovalQueue

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1679 · function

```
void USocialParty::PumpApprovalQueue()
```

AST · строки 1679–1723

```
1682 Объявляет — FPendingMemberApproval NextApproval;
1683 Если (PendingApprovals.Peek(NextApproval))
1685   Объявляет — APartyBeaconClient* LocalReservationBeaconClient = ReservationBeaconClient.Get();
1686   Если (ensure(LocalReservationBeaconClient))
1688     Объявляет — TArray<FPlayerReservation> PlayersToAdd;
1689     Вызывает PlayersToAdd.Reserve(NextApproval.Members.Num())
1690     Перебор — for (const FPendingMemberApproval::FMemberInfo& MemberInfo : NextApproval.Members)
1692       Объявляет — FPlayerReservation& NewPlayerRes = PlayersToAdd.Emplace_GetRef();
1693       Записывает в NewPlayerRes.UniqueId значение MemberInfo.MemberId
1694       Записывает в NewPlayerRes.Platform значение MemberInfo.Platform
1696       Если (NextApproval.bIsJIPApproval == false && MemberInfo.JoinData.IsValid())
1699         Объявляет — ECrossplayPreference CrossplayPreference = GetCrossplayPreferenceFromJoinData(*MemberInfo.JoinData);
1700         Записывает в NewPlayerRes.bAllowCrossplay значение (CrossplayPreference == ECrossplayPreference::OptedIn)
1702       Иначе
1706         Записывает в NewPlayerRes.bAllowCrossplay значение true
1710     Объявляет — const FUniqueNetIdRepl ReservationLeaderId = AllowJoinInProgressToMember() ? OwningLocalUserId : GetPartyLeader()->GetPrimaryNetId();
1711     Вызывает LocalReservationBeaconClient->RequestReservationUpdate(ReservationLeaderId, PlayersToAdd)
1713   Иначе
1715     Вызывает UE_LOGF(LogParty, Warning, "ReservationBeaconClient is null while trying to process more requests")
1716     Вызывает RejectAllPendingJoinRequests()
1719 Иначе
1721   Вызывает CleanupReservationBeacon()
```

<a id="sym-542876"></a>

## __anon4ba953b00511::ReservationResponseToJoinDenialReason

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1727 · function

```
FPartyJoinDenialReason __anon4ba953b00511::ReservationResponseToJoinDenialReason(const EPartyReservationResult::Type ReservationResponse)
```

AST · строки 1727–1739

```
1729 Выбор ветви — switch (ReservationResponse)
1731   Ветка EPartyReservationResult::PartyLimitReached
1732     Возвращает EPartyJoinDenialReason::PartyFull
1733   Ветка EPartyReservationResult::ReservationDenied
1734     Возвращает EPartyJoinDenialReason::GameFull
1735   Ветка EPartyReservationResult::ReservationDenied_CrossPlayRestriction
1736     Возвращает EPartyJoinDenialReason::JoinerCrossplayRestricted
1738 Возвращает EPartyJoinDenialReason::NoReason
```

<a id="sym-542877"></a>

## USocialParty::HandleReservationRequestComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1742 · function

```
void USocialParty::HandleReservationRequestComplete(EPartyReservationResult::Type ReservationResponse)
```

AST · строки 1742–1779

```
1744 Вызывает UE_LOGF(LogParty, Verbose, "Reservation request complete with response: %ls", EPartyReservationResult::ToString(ReservationResponse))
1746 Объявляет — const bool bReservationApproved = ReservationResponse == EPartyReservationResult::ReservationAccepted || ReservationResponse == EPartyReservationResult::ReservationDuplicate;
1747 Объявляет — const FPartyJoinDenialReason DenialReason = ReservationResponseToJoinDenialReason(ReservationResponse);
1749 Если (bReservationApproved || DenialReason.HasAnyReason())
1752   Объявляет — FPendingMemberApproval PendingApproval;
1753   Если (ensure(PendingApprovals.Dequeue(PendingApproval)))
1755     Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterfaceChecked(GetWorld());
1756     Если (PendingApproval.bIsJIPApproval)
1759       Вызывает RespondToJoinInProgressRequest(PendingApproval, DenialReason.GetReason())
1761     Иначе
1761       Если (PendingApproval.bIsPlayerRemoval)
1765       Иначе
1767         Вызывает PartyInterface->ApproveJoinRequest(*PendingApproval.RecipientId, GetPartyId(), *PendingApproval.Members[0].MemberId, bReservationApproved, DenialReason)
1770   Вызывает PumpApprovalQueue()
1772 Иначе
1776   Вызывает RejectAllPendingJoinRequests()
1777   Вызывает CleanupReservationBeacon()
```

<a id="sym-542878"></a>

## USocialParty::CleanupReservationBeacon

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1781 · function

```
void USocialParty::CleanupReservationBeacon()
```

AST · строки 1781–1793

```
1783 Если (APartyBeaconClient* LocalReservationBeaconClient = ReservationBeaconClient.Get())
1785   Вызывает UE_LOGF(LogParty, Verbose, "Party reservation beacon cleanup while in state %ls, pending approvals: %ls", ToString(LocalReservationBeaconClient->GetConnectionState()), !PendingApprovals.IsEmpty() ? TEXT("true") : TEXT("false"))
1787   Записывает в LastReservationBeaconClientNetDriverName значение LocalReservationBeaconClient->GetNetDriverName()
1788   Вызывает LocalReservationBeaconClient->OnHostConnectionFailure().Unbind()
1789   Вызывает LocalReservationBeaconClient->OnReservationRequestComplete().Unbind()
1790   Вызывает LocalReservationBeaconClient->DestroyBeacon()
1791   Записывает в ReservationBeaconClient значение nullptr
```

<a id="sym-542879"></a>

## USocialParty::CleanupSpectatorBeacon

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1795 · function

```
void USocialParty::CleanupSpectatorBeacon()
```

AST · строки 1795–1807

```
1797 Если (ASpectatorBeaconClient* LocalSpectatorBeaconClient = SpectatorBeaconClient.Get())
1799   Вызывает UE_LOGF(LogParty, Verbose, "Spectator reservation beacon cleanup while in state %ls, pending approvals: %ls", ToString(SpectatorBeaconClient->GetConnectionState()), !PendingApprovals.IsEmpty() ? TEXT("true") : TEXT("false"))
1801   Записывает в LastReservationBeaconClientNetDriverName значение LocalSpectatorBeaconClient->GetNetDriverName()
1802   Вызывает LocalSpectatorBeaconClient->OnHostConnectionFailure().Unbind()
1803   Вызывает LocalSpectatorBeaconClient->OnReservationRequestComplete().Unbind()
1804   Вызывает LocalSpectatorBeaconClient->DestroyBeacon()
1805   Записывает в SpectatorBeaconClient значение nullptr
```

<a id="sym-542880"></a>

## USocialParty::GetGameSessionName

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1809 · function

```
FName USocialParty::GetGameSessionName() const
```

AST · строки 1809–1818

```
1811 Объявляет — const ULocalPlayer* LocalPlayer = GetOwningLocalPlayerPtr();
1812 Объявляет — const APlayerController* OwnerPC = LocalPlayer ? LocalPlayer->GetPlayerController(GetWorld()) : nullptr;
1813 Если (OwnerPC && OwnerPC->PlayerState)
1815   Возвращает OwnerPC->PlayerState->SessionName
1817 Возвращает NAME_GameSession
```

<a id="sym-542881"></a>

## USocialParty::SetIsMissingPlatformSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1820 · function

```
void USocialParty::SetIsMissingPlatformSession(bool bInIsMissingPlatformSession)
```

AST · строки 1820–1834

```
1822 Если (bInIsMissingPlatformSession != bIsMissingPlatformSession)
1824   Вызывает UE_LOGF(LogParty, VeryVerbose, "Party [%ls] is %ls missing platform session", *ToDebugString(), bInIsMissingPlatformSession ? TEXT("now") : TEXT("no longer"))
1826   Объявляет — const bool bWasPartyFunctionalityDegraded = IsPartyFunctionalityDegraded();
1827   Записывает в bIsMissingPlatformSession значение bInIsMissingPlatformSession
1828   Объявляет — const bool bIsPartyFunctionalityDegraded = IsPartyFunctionalityDegraded();
1829   Если (bWasPartyFunctionalityDegraded != bIsPartyFunctionalityDegraded)
1831     Вызывает OnPartyFunctionalityDegradedChanged().Broadcast(bIsPartyFunctionalityDegraded)
```

<a id="sym-542882"></a>

## USocialParty::SetIsMissingXmppConnection

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1836 · function

```
void USocialParty::SetIsMissingXmppConnection(bool bInMissingXmppConnection)
```

AST · строки 1836–1851

```
1838 Если (!bIsMissingXmppConnection.IsSet() || bInMissingXmppConnection != bIsMissingXmppConnection)
1841   Вызывает UE_CLOGF(bIsMissingXmppConnection.IsSet(), LogParty, VeryVerbose, "Party [%ls] is %ls missing XMPP connection", *ToDebugString(), bInMissingXmppConnection ? TEXT("now") : TEXT("no longer"))
1843   Объявляет — const bool bWasPartyFunctionalityDegraded = IsPartyFunctionalityDegraded();
1844   Записывает в bIsMissingXmppConnection значение bInMissingXmppConnection
1845   Объявляет — const bool bIsPartyFunctionalityDegraded = IsPartyFunctionalityDegraded();
1846   Если (bWasPartyFunctionalityDegraded != bIsPartyFunctionalityDegraded)
1848     Вызывает OnPartyFunctionalityDegradedChanged().Broadcast(bIsPartyFunctionalityDegraded)
```

<a id="sym-542883"></a>

## USocialParty::SetIsRequestingShutdown

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1853 · function

```
void USocialParty::SetIsRequestingShutdown(bool bInRequestingShutdown)
```

AST · строки 1853–1868

```
1855 Если (!bIsRequestingShutdown.IsSet() || bIsRequestingShutdown != bInRequestingShutdown)
1858   Вызывает UE_CLOGF(bIsRequestingShutdown.IsSet(), LogParty, VeryVerbose, "Party [%ls] is %ls in a version transition", *ToDebugString(), bInRequestingShutdown ? TEXT("now") : TEXT("no longer"))
1860   Объявляет — const bool bWasPartyFunctionalityDegraded = IsPartyFunctionalityDegraded();
1861   Записывает в bIsRequestingShutdown значение bInRequestingShutdown
1862   Объявляет — const bool bIsPartyFunctionalityDegraded = IsPartyFunctionalityDegraded();
1863   Если (bWasPartyFunctionalityDegraded != bIsPartyFunctionalityDegraded)
1865     Вызывает OnPartyFunctionalityDegradedChanged().Broadcast(bIsPartyFunctionalityDegraded)
```

<a id="sym-542884"></a>

## USocialParty::BeginLeavingParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1870 · function

```
void USocialParty::BeginLeavingParty(EMemberExitedReason Reason)
```

AST · строки 1870–1878

```
1872 Если (!bIsLeavingParty)
1874   Записывает в bIsLeavingParty значение true
1875   Вызывает CleanupReservationBeacon()
1876   Вызывает OnPartyLeaveBegin().Broadcast(Reason)
```

<a id="sym-542885"></a>

## USocialParty::DisconnectParty

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1880 · function

```
void USocialParty::DisconnectParty()
```

AST · строки 1880–1883

```
1882 Вызывает OnPartyDisconnected().Broadcast()
```

<a id="sym-542886"></a>

## USocialParty::FinalizePartyLeave

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1885 · function

```
void USocialParty::FinalizePartyLeave(EMemberExitedReason Reason)
```

AST · строки 1885–1906

```
1887 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_USocialParty_FinalizePartyLeave)
1888 Вызывает UE_LOGF(LogParty, Log, "Local player [%ls] is no longer in party [%ls]. Reason [%ls].", *GetOwningLocalMember().ToDebugString(false), *ToDebugString(), ToString(Reason))
1890 Если (!bIsLeavingParty)
1893   Вызывает BeginLeavingParty(Reason)
1896 Перебор — for (UPartyMember* PartyMember : GetPartyMembers())
1898   Вызывает PartyMember->NotifyRemovedFromParty(EMemberExitedReason::Unknown)
1899   Вызывает PartyMember->MarkAsGarbage()
1902 Вызывает OnLeftPartyInternal(Reason)
1905 Вызывает PartyMembersById.Reset()
```

<a id="sym-542887"></a>

## USocialParty::CreatePlatformSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1908 · function

```
void USocialParty::CreatePlatformSession(const FString & SessionType)
```

AST · строки 1908–1934

```
1910 Если (ensure(!SessionType.IsEmpty() && !GetRepData().FindSessionInfo(SessionType)))
1913   Объявляет — FUniqueNetIdRepl OwnerPrimaryId;
1914   Перебор — for (UPartyMember* Member : GetPartyMembers())
1916     Если (SessionType == Member->GetRepData().GetPlatformDataPlatform().GetPlatformDescription().SessionType)
1918       Записывает в OwnerPrimaryId значение Member->GetPrimaryNetId()
1919       Если (Member->IsLocalPlayer())
1921         Выходит из ближайшего цикла или switch — break;
1926   Если (ensure(OwnerPrimaryId.IsValid()))
1928     Объявляет — FPartyPlatformSessionInfo NewSessionInfo;
1929     Записывает в NewSessionInfo.SessionType значение SessionType
1930     Записывает в NewSessionInfo.OwnerPrimaryId значение OwnerPrimaryId
1931     Вызывает GetMutableRepData().UpdatePlatformSessionInfo(MoveTemp(NewSessionInfo))
```

<a id="sym-542888"></a>

## USocialParty::UpdatePlatformSessionLeader

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1936 · function

```
void USocialParty::UpdatePlatformSessionLeader(const FString & SessionType)
```

AST · строки 1936–1980

```
1938 Если (!IsLocalPlayerPartyLeader())
1940   Завершает вызов без значения
1943 Если (const FPartyPlatformSessionInfo* PlatformSessionInfo = GetRepData().FindSessionInfo(SessionType))
1945   Объявляет — UPartyMember* NewSessionOwner = nullptr;
1946   Перебор — for (UPartyMember* PartyMember : GetPartyMembers())
1948     Если (PlatformSessionInfo->IsInSession(*PartyMember))
1950       Записывает в NewSessionOwner значение PartyMember
1951       Если (PlatformSessionInfo->IsSessionOwner(*PartyMember))
1954         Завершает вызов без значения
1956       Иначе
1956         Если (PartyMember->IsLocalPlayer())
1959           Выходит из ближайшего цикла или switch — break;
1964   Если (NewSessionOwner)
1966     Вызывает UE_LOGF(LogParty, Verbose, "Party [%ls] updating session owner on platform [%ls] to [%ls]", *ToDebugString(), *SessionType, *NewSessionOwner->ToDebugString(false))
1968     Объявляет — FPartyPlatformSessionInfo ModifiedSessionInfo = *PlatformSessionInfo;
1969     Записывает в ModifiedSessionInfo.OwnerPrimaryId значение NewSessionOwner->GetPrimaryNetId()
1970     Вызывает GetMutableRepData().UpdatePlatformSessionInfo(MoveTemp(ModifiedSessionInfo))
1972   Иначе
1974     Вызывает UE_LOGF(LogParty, Verbose, "Party [%ls] no longer has any members on platform [%ls], clearing session info entry.", *ToDebugString(), *SessionType)
1976     Записывает в PlatformSessionInfo значение nullptr
1977     Вызывает GetMutableRepData().ClearPlatformSessionInfo(SessionType)
```

<a id="sym-542889"></a>

## USocialParty::ShouldAlwaysJoinPlatformSession

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1982 · function

```
bool USocialParty::ShouldAlwaysJoinPlatformSession(const FSessionId & SessionId) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1982–1986

```
1985 Возвращает true
```

<a id="sym-542890"></a>

## USocialParty::AugmentPlatformSessionSettings

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1988 · function

```
void USocialParty::AugmentPlatformSessionSettings(FOnlineSessionSettings & SessionSettings) const
```

AST · строки 1988–1991

```
1989 Пустое тело функции.
```

<a id="sym-542891"></a>

## USocialParty::JoinSessionCompleteAnalytics

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1993 · function

```
void USocialParty::JoinSessionCompleteAnalytics(const FSessionId & SessionId,const FString & JoinBootableGroupSessionResult)
```

AST · строки 1993–1996

```
1994 Пустое тело функции.
```

<a id="sym-542892"></a>

## USocialParty::RequestJoinInProgress

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 1998 · function

```
void USocialParty::RequestJoinInProgress(const UPartyMember & TargetMember,const FOnRequestJoinInProgressComplete & CompletionDelegate)
```

AST · строки 1998–2033

```
2001 Объявляет — const FUniqueNetIdRepl& TargetId = TargetMember.GetPrimaryNetId();
2002 Объявляет — const bool bTargetIsSelf = Algo::AnyOf(GetLocalPartyMembersForJoinInProgress(), [&TargetId](const UPartyMember* Member) { return Member && Member->GetPrimaryNetId() == TargetId; });
2006 Если (RejectSelfJoinInProgress != 0 && bTargetIsSelf)
2008   Вызывает UE_LOGF(LogParty, Warning, "RequestJoinInProgress: Target %ls is the same as the requesting local player -- ignoring.", *TargetId.ToDebugString())
2009   Вызывает CompletionDelegate.ExecuteIfBound(EPartyJoinDenialReason::JoinAttemptAborted)
2010   Завершает вызов без значения
2014 Если (IsJoinInProgeressRequestActive())
2016   Вызывает CancelJoinInProgressRequest()
2019 Записывает в RequestJoinInProgressComplete значение CompletionDelegate
2020 Объявляет — FPartyMemberJoinInProgressRequest Request;
2021 Записывает в Request.Target значение TargetMember.GetPrimaryNetId()
2022 Записывает в Request.Time значение FDateTime::UtcNow().ToUnixTimestamp()
2024 Вызывает UE_LOGF(LogParty, Log, "RequestJoinInProgress: Sending request Target=%ls Time=%lld", *Request.Target.ToDebugString(), Request.Time)
2025 Перебор — for (UPartyMember* RequestingMember : GetLocalPartyMembersForJoinInProgress())
2027   Если (RequestingMember && ensure(RequestingMember->IsLocalPlayer()))
2029     Вызывает RequestingMember->GetMutableRepData().SetJoinInProgressDataRequest(Request)
2032 Вызывает RunJoinInProgressTimer()
```

<a id="sym-542893"></a>

## USocialParty::RequestJoinInProgress::__anon4ba953b00602

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2003 · function

```
USocialParty::RequestJoinInProgress::__anon4ba953b00602(const UPartyMember* Member)
```

Лямбда AST · строки 2003–2005

```
2002 Захват лямбды — [&TargetId]
2004 Возвращает Member && Member->GetPrimaryNetId() == TargetId
```

<a id="sym-542894"></a>

## USocialParty::CancelJoinInProgressRequest

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2035 · function

```
void USocialParty::CancelJoinInProgressRequest()
```

AST · строки 2035–2052

```
2037 Если (IsJoinInProgeressRequestActive())
2039   Вызывает UE_LOGF(LogParty, Log, "RequestJoinInProgress: Canceling join-in-progress request.")
2041   Объявляет — FPartyMemberJoinInProgressRequest EmptyRequest;
2042   Перебор — for (UPartyMember* RequestingMember : GetLocalPartyMembersForJoinInProgress())
2044     Если (RequestingMember && ensure(RequestingMember->IsLocalPlayer()))
2046       Вызывает RequestingMember->GetMutableRepData().SetJoinInProgressDataRequest(EmptyRequest)
2050   Вызывает CallJoinInProgressComplete(EPartyJoinDenialReason::JoinAttemptAborted)
```

<a id="sym-542895"></a>

## USocialParty::IsJoinInProgeressRequestActive

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2054 · function

```
bool USocialParty::IsJoinInProgeressRequestActive() const
```

Возвращает результат RequestJoinInProgressComplete.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2054–2057

```
2056 Возвращает RequestJoinInProgressComplete.IsSet()
```

<a id="sym-542896"></a>

## USocialParty::HandleJoinInProgressDataRequestChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2059 · function

```
void USocialParty::HandleJoinInProgressDataRequestChanged(const FPartyMemberJoinInProgressRequest & Request,UPartyMember * Member)
```

AST · строки 2059–2091

```
2061 Если (Request.Time == 0 || !(AllowJoinInProgressToMember() || IsLocalPlayerPartyLeader()))
2064   Завершает вызов без значения
2067 Объявляет — const UPartyMember* TargetPartyMember = GetPartyMember(Request.Target);
2068 Если (!TargetPartyMember)
2070   Вызывает UE_LOGF(LogParty, Warning, "HandleJoinInProgressDataRequestChanged: Could not find member for request Target=%ls Time=%lld", *Request.Target.ToDebugString(), Request.Time)
2071   Завершает вызов без значения
2074 Если (!TargetPartyMember->IsLocalPlayer())
2077   Завершает вызов без значения
2080 Вызывает UE_LOGF(LogParty, Log, "HandleJoinInProgressDataRequestChanged: Received request Requester=%ls Time=%lld", *Member->GetPrimaryNetId().ToDebugString(), Request.Time)
2081 Объявляет — FPendingMemberApproval PendingApproval;
2082 Записывает в PendingApproval.RecipientId значение OwningLocalUserId
2083 Вызывает PendingApproval.Members.Emplace(Member->GetPrimaryNetId(), Member->GetRepData().GetPlatformDataPlatform())
2084 Записывает в PendingApproval.bIsJIPApproval значение true
2085 Записывает в PendingApproval.JoinInProgressRequestTime значение Request.Time
2086 Вызывает PendingApprovals.Enqueue(MoveTemp(PendingApproval))
2087 Если (!ReservationBeaconClient.Get())
2089   Вызывает ConnectToReservationBeacon()
```

<a id="sym-542897"></a>

## USocialParty::RespondToJoinInProgressRequest

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2093 · function

```
void USocialParty::RespondToJoinInProgressRequest(const FPendingMemberApproval & PendingApproval,const EPartyJoinDenialReason DenialReason)
```

AST · строки 2093–2142

```
2095 Если (PendingApproval.Members.IsEmpty() || PendingApproval.JoinInProgressRequestTime == 0)
2097   Завершает вызов без значения
2100 Объявляет — const UPartyMember* RequestingMember = GetPartyMember(PendingApproval.Members[0].MemberId);
2101 Если (!RequestingMember)
2103   Вызывает UE_LOGF(LogParty, Warning, "RespondToJoinInProgressRequest: Could not find member for approval MemberId=%ls", *PendingApproval.Members[0].MemberId.ToDebugString())
2104   Завершает вызов без значения
2107 Объявляет — FPartyMemberJoinInProgressResponse Response;
2108 Записывает в Response.Requester значение RequestingMember->GetPrimaryNetId()
2109 Записывает в Response.RequestTime значение PendingApproval.JoinInProgressRequestTime
2110 Записывает в Response.ResponseTime значение FDateTime::UtcNow().ToUnixTimestamp()
2111 Записывает в Response.DenialReason значение static_cast<uint8>(DenialReason)
2113 Вызывает UE_LOGF(LogParty, Log, "RespondToJoinInProgressRequest: Sending response Requester=%ls RequestTime=%lld ResponseTime=%lld DenialReason=%ls", *Response.Requester.ToDebugString(), Response.RequestTime, Response.ResponseTime, ToString(DenialReason))
2115 Объявляет — TArray<FPartyMemberJoinInProgressResponse> Responses = GetOwningLocalMember().GetRepData().GetJoinInProgressDataResponses();
2116 Вызывает Responses.Add(Response)
2118 Если (LimitJoinInProgressResponses != 0)
2121   Вызывает Algo::SortBy(Responses, &FPartyMemberJoinInProgressResponse::ResponseTime, TGreater<int64>())
2125   Объявляет — TMap<FUniqueNetIdRepl, int32> ResponseCountPerRequester;
2126   Вызывает Responses.SetNum(Algo::StableRemoveIf(Responses, [&ResponseCountPerRequester, this](const FPartyMemberJoinInProgressResponse& Response) { int32& Count = ResponseCountPerRequester.FindOrAdd(Response.Requester); return ++Count > MaxJoinInProgressResponsesPerMember; }))
2134   Если (Responses.Num() > MaxJoinInProgressResponses)
2136     Вызывает Responses.SetNum(MaxJoinInProgressResponses)
2140 Вызывает GetOwningLocalMember().GetMutableRepData().SetJoinInProgressDataResponses(Responses)
2141 Вызывает RunJoinInProgressTimer()
```

<a id="sym-542898"></a>

## USocialParty::RespondToJoinInProgressRequest::__anon4ba953b00702

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2127 · function

```
USocialParty::RespondToJoinInProgressRequest::__anon4ba953b00702(const FPartyMemberJoinInProgressResponse& Response)
```

Лямбда AST · строки 2127–2130

```
2126 Захват лямбды — [&ResponseCountPerRequester, this]
2128 Объявляет — int32& Count = ResponseCountPerRequester.FindOrAdd(Response.Requester);
2129 Возвращает ++Count > MaxJoinInProgressResponsesPerMember
```

<a id="sym-542899"></a>

## USocialParty::HandleJoinInProgressDataResponsesChanged

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2144 · function

```
void USocialParty::HandleJoinInProgressDataResponsesChanged(const TArray<FPartyMemberJoinInProgressResponse> & Responses,UPartyMember * Member)
```

AST · строки 2144–2185

```
2146 Если (!RequestJoinInProgressComplete.IsSet())
2149   Завершает вызов без значения
2152 Объявляет — const FPartyMemberJoinInProgressRequest Request = GetOwningLocalMember().GetRepData().GetJoinInProgressDataRequest();
2154 Перебор — for (const FPartyMemberJoinInProgressResponse& Response : Responses)
2156   Если (Response.RequestTime != Request.Time)
2159     Переходит к следующей итерации — continue;
2162   Объявляет — const UPartyMember* RequestingMember = GetPartyMember(Response.Requester);
2163   Объявляет — const EPartyJoinDenialReason DenialReason = static_cast<EPartyJoinDenialReason>(Response.DenialReason);
2165   Если (!RequestingMember)
2167     Вызывает UE_LOGF(LogParty, Warning, "HandleJoinInProgressDataResponsesChanged: Could not find member for response Requester=%ls RequestTime=%lld ResponseTime=%lld DenialReason=%ls", *Response.Requester.ToDebugString(), Response.RequestTime, Response.ResponseTime, ToString(DenialReason))
2169     Переходит к следующей итерации — continue;
2172   Если (!RequestingMember->IsLocalPlayer())
2175     Переходит к следующей итерации — continue;
2179   Объявляет — const int64 Now = FDateTime::UtcNow().ToUnixTimestamp();
2180   Вызывает UE_LOGF(LogParty, Log, "HandleJoinInProgressDataResponsesChanged: Received response Requester=%ls RequestTime=%lld ResponseTime=%lld DenialReason=%ls RTT=%lld", *Response.Requester.ToDebugString(), Response.RequestTime, Response.ResponseTime, ToString(DenialReason), Now - Response.RequestTime)
2182   Вызывает CallJoinInProgressComplete(DenialReason)
2183   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-542900"></a>

## USocialParty::CallJoinInProgressComplete

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2187 · function

```
void USocialParty::CallJoinInProgressComplete(const EPartyJoinDenialReason DenialReason)
```

AST · строки 2187–2195

```
2189 Если (RequestJoinInProgressComplete.IsSet())
2191   Объявляет — FOnRequestJoinInProgressComplete CompletionDelegate = MoveTemp(RequestJoinInProgressComplete.GetValue());
2192   Вызывает RequestJoinInProgressComplete.Reset()
2193   Вызывает CompletionDelegate.ExecuteIfBound(DenialReason)
```

<a id="sym-542901"></a>

## USocialParty::RunJoinInProgressTimer

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2197 · function

```
void USocialParty::RunJoinInProgressTimer()
```

AST · строки 2197–2251

```
2199 Вызывает UE_LOGF(LogParty, VeryVerbose, "RunJoinInProgressTimer: Checking for stale data")
2201 Объявляет — const int64 Now = FDateTime::UtcNow().ToUnixTimestamp();
2202 Объявляет — int64 NextTimer = 0;
2204 Перебор — for (UPartyMember* RequestingMember : GetLocalPartyMembersForJoinInProgress())
2206   Если (RequestingMember && ensure(RequestingMember->IsLocalPlayer()))
2208     Объявляет — FPartyMemberJoinInProgressRequest Request = RequestingMember->GetRepData().GetJoinInProgressDataRequest();
2209     Если (Request.Time > 0)
2211       Объявляет — const int64 Expires = Request.Time + JoinInProgressRequestTimeout;
2212       Если (Expires <= Now)
2214         Вызывает UE_LOGF(LogParty, Verbose, "RunJoinInProgressTimer: Removing request data")
2215         Вызывает CallJoinInProgressComplete(EPartyJoinDenialReason::JoinAttemptAborted)
2216         Записывает в Request.Target значение FUniqueNetIdRepl::Invalid()
2217         Записывает в Request.Time значение 0
2218         Вызывает RequestingMember->GetMutableRepData().SetJoinInProgressDataRequest(Request)
2220       Иначе
2222         Записывает в NextTimer значение Expires - Now
2226     Объявляет — const TArray<FPartyMemberJoinInProgressResponse>& Responses = RequestingMember->GetRepData().GetJoinInProgressDataResponses();
2227     Объявляет — TArray<FPartyMemberJoinInProgressResponse> ResponsesToKeep;
2228     Перебор — for (const FPartyMemberJoinInProgressResponse& Response : Responses)
2230       Объявляет — const int64 Expires = Response.ResponseTime + JoinInProgressResponseTimeout;
2231       Если (Expires > Now)
2233         Вызывает ResponsesToKeep.Add(Response)
2234         Записывает в NextTimer значение NextTimer ? FMath::Min(NextTimer, Expires - Now) : Expires - Now
2238     Если (Responses.Num() != ResponsesToKeep.Num())
2240       Вызывает UE_LOGF(LogParty, Verbose, "RunJoinInProgressTimer: Removing response data, %d remaining", ResponsesToKeep.Num())
2241       Вызывает RequestingMember->GetMutableRepData().SetJoinInProgressDataResponses(ResponsesToKeep)
2246 Если (NextTimer > 0)
2248   Вызывает UE_LOGF(LogParty, Verbose, "RunJoinInProgressTimer: Running again in %lld seconds", NextTimer)
2249   Вызывает GetWorld()->GetTimerManager().SetTimer(JoinInProgressTimerHandle, this, &USocialParty::RunJoinInProgressTimer, static_cast<float>(NextTimer))
```

<a id="sym-542902"></a>

## UE::OnlineFramework::GetPartyMemberIds

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2255 · function

```
TArray<FUniqueNetIdRepl> UE::OnlineFramework::GetPartyMemberIds(const USocialParty & SocialParty)
```

AST · строки 2255–2270

```
2257 Объявляет — TArray<FUniqueNetIdRepl> PartyMemberIds;
2258 Объявляет — auto IsPartyMemberValid = [](const UPartyMember* PartyMember) { CA_ASSUME(PartyMember); // GetPartyMembers filters null members return PartyMember->GetPrimaryNetId().IsValid(); };
2263 Объявляет — auto GetPartyMemberId = [](const UPartyMember* PartyMember) { CA_ASSUME(PartyMember); // GetPartyMembers filters null members return PartyMember->GetPrimaryNetId(); };
2268 Вызывает Algo::TransformIf(SocialParty.GetPartyMembers(), PartyMemberIds, IsPartyMemberValid, GetPartyMemberId)
2269 Возвращает PartyMemberIds
```

<a id="sym-542903"></a>

## UE::OnlineFramework::GetPartyMemberIds::__anon4ba953b00802

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2259 · function

```
UE::OnlineFramework::GetPartyMemberIds::__anon4ba953b00802(const UPartyMember* PartyMember)
```

Лямбда AST · строки 2259–2262

```
2258 Захват лямбды — []
2260 Вызывает CA_ASSUME(PartyMember)
2261 Возвращает PartyMember->GetPrimaryNetId().IsValid()
```

<a id="sym-542904"></a>

## UE::OnlineFramework::GetPartyMemberIds::__anon4ba953b00902

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2264 · function

```
UE::OnlineFramework::GetPartyMemberIds::__anon4ba953b00902(const UPartyMember* PartyMember)
```

Лямбда AST · строки 2264–2267

```
2263 Захват лямбды — []
2265 Вызывает CA_ASSUME(PartyMember)
2266 Возвращает PartyMember->GetPrimaryNetId()
```

<a id="sym-542905"></a>

## UE::OnlineFramework::GetLocalPartyMemberToolkits

Plugins/Online/OnlineFramework/Source/Party/Private/Party/SocialParty.cpp, строка 2272 · function

```
TArray<USocialToolkit * > UE::OnlineFramework::GetLocalPartyMemberToolkits(const USocialParty & SocialParty)
```

AST · строки 2272–2288

```
2274 Объявляет — TArray<USocialToolkit*> SocialToolkits;
2275 Объявляет — TArray<UPartyMember*> PartyMembers = SocialParty.GetPartyMembers<UPartyMember>();
2276 Перебор — for (const UPartyMember* PartyMember : PartyMembers)
2278   Вызывает CA_ASSUME(PartyMember)
2279   Если (PartyMember->IsLocalPlayer())
2281     Если (USocialToolkit* SocialToolkit = SocialParty.GetSocialManager().GetSocialToolkit(PartyMember->GetPrimaryNetId()))
2283       Вызывает SocialToolkits.Add(SocialToolkit)
2287 Возвращает SocialToolkits
```

<a id="sym-542906"></a>

## IMPLEMENT_MODULE

Plugins/Online/OnlineFramework/Source/Party/Private/PartyModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FPartyModule,Party)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-542907"></a>

## DEFINE_LOG_CATEGORY

Plugins/Online/OnlineFramework/Source/Party/Private/PartyModule.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogParty)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-542908"></a>

## DEFINE_STAT

Plugins/Online/OnlineFramework/Source/Party/Private/PartyModule.cpp, строка 12 · prototype

```
DEFINE_STAT(STAT_PartyStat1)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-542909"></a>

## FPartyModule::StartupModule

Plugins/Online/OnlineFramework/Source/Party/Private/PartyModule.cpp, строка 15 · function

```
void FPartyModule::StartupModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-542910"></a>

## FPartyModule::ShutdownModule

Plugins/Online/OnlineFramework/Source/Party/Private/PartyModule.cpp, строка 19 · function

```
void FPartyModule::ShutdownModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-542911"></a>

## USocialDebugTools::USocialDebugTools

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 19 · function

```
USocialDebugTools::USocialDebugTools()
```

AST · строки 19–24

```
20 Инициализирует — : bAutoAcceptFriendInvites(true) , bAutoAcceptPartyInvites(true)
22 Пустое тело функции.
```

<a id="sym-542912"></a>

## USocialDebugTools::Shutdown

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 26 · function

```
void USocialDebugTools::Shutdown()
```

AST · строки 26–35

```
29 Перебор — for (auto& Entry : Contexts)
31   Объявляет — FInstanceContext& Context = Entry.Value;
32   Вызывает GetContext(Context.Name).Shutdown()
34 Вызывает Contexts.Empty()
```

<a id="sym-542913"></a>

## USocialDebugTools::PrintExecUsage

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 37 · function

```
void USocialDebugTools::PrintExecUsage() const
```

Передаёт управление UE_LOGF с аргументами LogParty, Log, "Usage SOCIAL DEBUG CONTEXT=<Name> <COMMAND> <PARAMS>". Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает UE_LOGF(LogParty, Log, "Usage SOCIAL DEBUG CONTEXT=<Name> <COMMAND> <PARAMS>")
```

<a id="sym-542914"></a>

## USocialDebugTools::PrintExecCommands

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 42 · function

```
void USocialDebugTools::PrintExecCommands() const
```

AST · строки 42–52

```
44 Вызывает UE_LOGF(LogParty, Log, "LOGIN <Id> <Auth> <optional CONTEXT=<Name2> <Id2> <Auth2> CONTEXT=<Name3> <Id3> <Auth3> ...>")
45 Вызывает UE_LOGF(LogParty, Log, "LOGOUT")
46 Вызывает UE_LOGF(LogParty, Log, "JOINPARTY <Id> <Auth> <optional FriendName>")
47 Вызывает UE_LOGF(LogParty, Log, "LEAVEPARTY")
48 Вызывает UE_LOGF(LogParty, Log, "AUTOACCEPTFRIENDINVITES")
49 Вызывает UE_LOGF(LogParty, Log, "AUTOACCEPTPARTYINVITES")
50 Вызывает UE_LOGF(LogParty, Log, "JIP")
51 Вызывает UE_LOGF(LogParty, Log, "HELP")
```

<a id="sym-542915"></a>

## USocialDebugTools::Exec

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 55 · function

```
bool USocialDebugTools::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Out)
```

AST · строки 55–99

```
57 Если (FParse::Command(&Cmd, TEXT("DEBUG")))
59   Объявляет — FString Instance;
60   Вызывает FParse::Value(Cmd, TEXT("CONTEXT="), Instance)
61   Если (FParse::Command(&Cmd, TEXT("HELP")))
63     Вызывает PrintExecUsage()
64     Вызывает PrintExecCommands()
66   Иначе
66     Если (Instance.IsEmpty())
68       Вызывает PrintExecUsage()
70     Иначе
72       Объявляет — bool bAllInstancesRequested = false;
73       Объявляет — TArray<FString> TargetInstances;
76       Вызывает FParse::Command(&Cmd, *FString(TEXT("CONTEXT=") + Instance))
78       Если (Instance.Equals(TEXT("all")))
80         Записывает в bAllInstancesRequested значение true
81         Вызывает GetContextNames(TargetInstances)
82         Если (TargetInstances.Num() == 0)
84           Вызывает UE_LOGF(LogParty, Log, "CONTEXT=ALL used, but no OSS contexts found!")
87       Иначе
89         Вызывает TargetInstances.Add(Instance)
92       Возвращает RunCommand(Cmd, TargetInstances)
95   Возвращает true
98 Возвращает false
```

<a id="sym-542916"></a>

## USocialDebugTools::Login

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 102 · function

```
void USocialDebugTools::Login(const FString & Instance,const FOnlineAccountCredentials & Credentials,const FLoginComplete & OnComplete)
```

AST · строки 102–242

```
104 Объявляет — bool bResult = false;
105 Объявляет — FInstanceContext& Context = GetContext(Instance);
106 Объявляет — IOnlineSubsystem* OnlineSub = Context.GetOSS();
107 Если (OnlineSub)
109   Объявляет — IOnlineIdentityPtr OnlineIdentity = OnlineSub->GetIdentityInterface();
110   Если (OnlineIdentity.IsValid())
112     Если (OnlineIdentity->GetLoginStatus(LocalUserNum) == ELoginStatus::LoggedIn)
114       Записывает в bResult значение true
116     Иначе
118       Если (!Context.LoginCompleteDelegateHandle.IsValid())
120         Объявляет — auto PresenceDelegateV2 = [this, Instance, OnComplete](const UE::Online::FPresenceUpdated& Event) { FInstanceContext& ContextTmp = GetContext(Instance); OnComplete.ExecuteIfBound(true); ContextTmp.OnPresenceUpdatedHandle.Unbind(); };
128         Объявляет — auto PresenceDelegate = FOnPresenceReceivedDelegate::CreateLambda([this, Instance, OnComplete](const class FUniqueNetId& LocalUserId, const TSharedRef<FOnlineUserPresence>& Presence) { FInstanceContext& ContextTmp = GetContext(Instance); OnComplete.ExecuteIfBound(true); if (ContextTmp.PresenceReceivedDelegateHandle.IsValid()) { ContextTmp.GetOSS()->GetPresenceInterface()->ClearOnPresenceReceivedDelegate_Handle(ContextTmp.PresenceReceivedDelegateHandle); ContextTmp.PresenceReceivedDelegateHandle.Reset(); } });
140         Объявляет — auto LoginDelegate = FOnLoginCompleteDelegate::CreateLambda([this, Instance, PresenceDelegate, PresenceDelegateV2, OnComplete](int32 InLocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& Error) { FInstanceContext& ContextTmp = GetContext(Instance); if (bWasSuccessful) { if (USocialManager::ShouldReadPresenceFromOnlineServices()) { using namespace UE::Online; using namespace UE::OnlineFramework; const FName& PresenceFrameworkInstance = USocialManager::GetPresenceFrameworkInstance(); FCommonConfig CommonConfig(this); FAccountId LocalUserAccountId, PresenceUserAccountId; if (IOnlineIdentityPtr OnlineIdentity = ContextTmp.GetOSS()->GetIdentityInterface()) { if (FUniqueNetIdPtr LocalUserNetIdPtr = OnlineIdentity->GetUniquePlayerId(InLocalUserNum)) { if (const FCommonAccountPtr LocalUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, LocalUserNetIdPtr, GetFirstFrameworkInstanceName(LocalUserNetIdPtr))) { LocalUserAccountId = LocalUserCommonAccountPtr->GetId(PresenceFrameworkInstance); } } } if (const FCommonAccountPtr PresenceUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, UserId.AsShared(), GetFirstFrameworkInstanceName(UserId))) { PresenceUserAccountId = PresenceUserCommonAccountPtr->GetId(PresenceFrameworkInstance); } if (LocalUserAccountId.IsValid() && PresenceUserAccountId.IsValid()) { if (IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(PresenceFrameworkInstance)) { if (IPresencePtr Presence = OnlineServices->GetPresenceInterface()) { ContextTmp.OnPresenceUpdatedHandle = Presence->OnPresenceUpdated().Add(this, PresenceDelegateV2); TSharedRef<FUserPresence> UpdatedPresence = MakeShared<FUserPresence>(); UpdatedPresence->AccountId = PresenceUserAccountId; UpdatedPresence->Status = EUserPresenceStatus::Online; UpdatedPresence->StatusString = FString(TEXT("Golem:")) + Instance; FUpdatePresence::Params Params = { LocalUserAccountId, UpdatedPresence }; Presence->UpdatePresence(MoveTemp(Params)); } else { OnComplete.ExecuteIfBound(false); } } else { OnComplete.ExecuteIfBound(false); } } else { OnComplete.ExecuteIfBound(false); } } else { IOnlinePresencePtr OnlinePresence = ContextTmp.GetOSS()->GetPresenceInterface(); if (OnlinePresence.IsValid()) { ContextTmp.PresenceReceivedDelegateHandle = OnlinePresence->AddOnPresenceReceivedDelegate_Handle(PresenceDelegate); FOnlinePresenceSetPresenceParameters Status; Status.State = EOnlinePresenceState::Online; Status.StatusStr = FString(TEXT("Golem:")) + Instance; Status.Properties.Emplace(); // Intentionally empty to clear out existing fields OnlinePresence->SetPresence(UserId, MoveTemp(Status)); } else { OnComplete.ExecuteIfBound(false); } } } else { OnComplete.ExecuteIfBound(false); } if (ContextTmp.LoginCompleteDelegateHandle.IsValid()) { ContextTmp.GetOSS()->GetIdentityInterface()->ClearOnLoginCompleteDelegate_Handle(InLocalUserNum, ContextTmp.LoginCompleteDelegateHandle); ContextTmp.LoginCompleteDelegateHandle.Reset(); } });
234         Записывает в Context.LoginCompleteDelegateHandle значение OnlineIdentity->AddOnLoginCompleteDelegate_Handle(LocalUserNum, LoginDelegate)
235         Вызывает OnlineIdentity->Login(LocalUserNum, Credentials)
236         Завершает вызов без значения
241 Вызывает OnComplete.ExecuteIfBound(bResult)
```

<a id="sym-542917"></a>

## USocialDebugTools::Login::__anon83e2f2f90102

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 121 · function

```
USocialDebugTools::Login::__anon83e2f2f90102(const UE::Online::FPresenceUpdated& Event)
```

Лямбда AST · строки 121–126

```
120 Захват лямбды — [this, Instance, OnComplete]
122 Объявляет — FInstanceContext& ContextTmp = GetContext(Instance);
123 Вызывает OnComplete.ExecuteIfBound(true)
125 Вызывает ContextTmp.OnPresenceUpdatedHandle.Unbind()
```

<a id="sym-542918"></a>

## USocialDebugTools::Login::__anon83e2f2f90202

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 129 · function

```
USocialDebugTools::Login::__anon83e2f2f90202(const class FUniqueNetId& LocalUserId, const TSharedRef<FOnlineUserPresence>& Presence)
```

Лямбда AST · строки 129–138

```
128 Захват лямбды — [this, Instance, OnComplete]
130 Объявляет — FInstanceContext& ContextTmp = GetContext(Instance);
131 Вызывает OnComplete.ExecuteIfBound(true)
133 Если (ContextTmp.PresenceReceivedDelegateHandle.IsValid())
135   Вызывает ContextTmp.GetOSS()->GetPresenceInterface()->ClearOnPresenceReceivedDelegate_Handle(ContextTmp.PresenceReceivedDelegateHandle)
136   Вызывает ContextTmp.PresenceReceivedDelegateHandle.Reset()
```

<a id="sym-542919"></a>

## USocialDebugTools::Login::__anon83e2f2f90302

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 141 · function

```
USocialDebugTools::Login::__anon83e2f2f90302(int32 InLocalUserNum, bool bWasSuccessful, const FUniqueNetId& UserId, const FString& Error)
```

Лямбда AST · строки 141–232

```
140 Захват лямбды — [this, Instance, PresenceDelegate, PresenceDelegateV2, OnComplete]
142 Объявляет — FInstanceContext& ContextTmp = GetContext(Instance);
143 Если (bWasSuccessful)
145   Если (USocialManager::ShouldReadPresenceFromOnlineServices())
147     Объявляет — using namespace UE::Online;
148     Объявляет — using namespace UE::OnlineFramework;
150     Объявляет — const FName& PresenceFrameworkInstance = USocialManager::GetPresenceFrameworkInstance();
152     Объявляет — FCommonConfig CommonConfig(this);
154     Объявляет — FAccountId LocalUserAccountId, PresenceUserAccountId;
156     Если (IOnlineIdentityPtr OnlineIdentity = ContextTmp.GetOSS()->GetIdentityInterface())
158       Если (FUniqueNetIdPtr LocalUserNetIdPtr = OnlineIdentity->GetUniquePlayerId(InLocalUserNum))
160         Если (const FCommonAccountPtr LocalUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, LocalUserNetIdPtr, GetFirstFrameworkInstanceName(LocalUserNetIdPtr)))
162           Записывает в LocalUserAccountId значение LocalUserCommonAccountPtr->GetId(PresenceFrameworkInstance)
167     Если (const FCommonAccountPtr PresenceUserCommonAccountPtr = GetCommonAccountFromV1(CommonConfig, UserId.AsShared(), GetFirstFrameworkInstanceName(UserId)))
169       Записывает в PresenceUserAccountId значение PresenceUserCommonAccountPtr->GetId(PresenceFrameworkInstance)
172     Если (LocalUserAccountId.IsValid() && PresenceUserAccountId.IsValid())
174       Если (IOnlineServicesPtr OnlineServices = CommonConfig.GetServices(PresenceFrameworkInstance))
176         Если (IPresencePtr Presence = OnlineServices->GetPresenceInterface())
178           Записывает в ContextTmp.OnPresenceUpdatedHandle значение Presence->OnPresenceUpdated().Add(this, PresenceDelegateV2)
180           Объявляет — TSharedRef<FUserPresence> UpdatedPresence = MakeShared<FUserPresence>();
181           Записывает в UpdatedPresence->AccountId значение PresenceUserAccountId
182           Записывает в UpdatedPresence->Status значение EUserPresenceStatus::Online
183           Записывает в UpdatedPresence->StatusString значение FString(TEXT("Golem:")) + Instance
185           Объявляет — FUpdatePresence::Params Params = { LocalUserAccountId, UpdatedPresence };
186           Вызывает Presence->UpdatePresence(MoveTemp(Params))
188         Иначе
190           Вызывает OnComplete.ExecuteIfBound(false)
193       Иначе
195         Вызывает OnComplete.ExecuteIfBound(false)
198     Иначе
200       Вызывает OnComplete.ExecuteIfBound(false)
203   Иначе
205     Объявляет — IOnlinePresencePtr OnlinePresence = ContextTmp.GetOSS()->GetPresenceInterface();
206     Если (OnlinePresence.IsValid())
208       Записывает в ContextTmp.PresenceReceivedDelegateHandle значение OnlinePresence->AddOnPresenceReceivedDelegate_Handle(PresenceDelegate)
210       Объявляет — FOnlinePresenceSetPresenceParameters Status;
211       Записывает в Status.State значение EOnlinePresenceState::Online
212       Записывает в Status.StatusStr значение FString(TEXT("Golem:")) + Instance
213       Вызывает Status.Properties.Emplace()
214       Вызывает OnlinePresence->SetPresence(UserId, MoveTemp(Status))
216     Иначе
218       Вызывает OnComplete.ExecuteIfBound(false)
222 Иначе
224   Вызывает OnComplete.ExecuteIfBound(false)
227 Если (ContextTmp.LoginCompleteDelegateHandle.IsValid())
229   Вызывает ContextTmp.GetOSS()->GetIdentityInterface()->ClearOnLoginCompleteDelegate_Handle(InLocalUserNum, ContextTmp.LoginCompleteDelegateHandle)
230   Вызывает ContextTmp.LoginCompleteDelegateHandle.Reset()
```

<a id="sym-542920"></a>

## USocialDebugTools::Logout

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 244 · function

```
void USocialDebugTools::Logout(const FString & Instance,const FLogoutComplete & OnComplete)
```

AST · строки 244–282

```
246 Объявляет — bool bResult = false;
247 Объявляет — FInstanceContext& Context = GetContext(Instance);
248 Объявляет — IOnlineSubsystem* OnlineSub = Context.GetOSS();
249 Если (OnlineSub)
251   Объявляет — IOnlineIdentityPtr OnlineIdentity = OnlineSub->GetIdentityInterface();
252   Если (OnlineIdentity.IsValid())
254     Если (OnlineIdentity->GetLoginStatus(LocalUserNum) == ELoginStatus::NotLoggedIn)
256       Записывает в bResult значение true
258     Иначе
260       Если (!Context.LogoutCompleteDelegateHandle.IsValid())
262         Объявляет — auto Delegate = FOnLogoutCompleteDelegate::CreateLambda([this, Instance, OnComplete](int32 InLocalUserNum, bool bWasSuccessful) { OnComplete.ExecuteIfBound(bWasSuccessful); FInstanceContext& ContextTmp = GetContext(Instance); if (ContextTmp.LogoutCompleteDelegateHandle.IsValid()) { GetContext(Instance).GetOSS()->GetIdentityInterface()->ClearOnLogoutCompleteDelegate_Handle(InLocalUserNum, ContextTmp.LogoutCompleteDelegateHandle); ContextTmp.LogoutCompleteDelegateHandle.Reset(); } });
274         Записывает в Context.LogoutCompleteDelegateHandle значение OnlineIdentity->AddOnLogoutCompleteDelegate_Handle(LocalUserNum, Delegate)
275         Вызывает OnlineIdentity->Logout(LocalUserNum)
276         Завершает вызов без значения
281 Вызывает OnComplete.ExecuteIfBound(bResult)
```

<a id="sym-542921"></a>

## USocialDebugTools::Logout::__anon83e2f2f90402

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 263 · function

```
USocialDebugTools::Logout::__anon83e2f2f90402(int32 InLocalUserNum, bool bWasSuccessful)
```

Лямбда AST · строки 263–272

```
262 Захват лямбды — [this, Instance, OnComplete]
264 Вызывает OnComplete.ExecuteIfBound(bWasSuccessful)
266 Объявляет — FInstanceContext& ContextTmp = GetContext(Instance);
267 Если (ContextTmp.LogoutCompleteDelegateHandle.IsValid())
269   Вызывает GetContext(Instance).GetOSS()->GetIdentityInterface()->ClearOnLogoutCompleteDelegate_Handle(InLocalUserNum, ContextTmp.LogoutCompleteDelegateHandle)
270   Вызывает ContextTmp.LogoutCompleteDelegateHandle.Reset()
```

<a id="sym-542922"></a>

## USocialDebugTools::JoinInProgress

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 284 · function

```
void USocialDebugTools::JoinInProgress(const FString & Instance,const FJoinInProgressComplete & OnComplete)
```

AST с фрагментами · строки 284–395

```
287 Объявляет — TOptional<FJoinInProgressComplete> OnError = OnComplete;
288 Операция — ON_SCOPE_EXIT { // Execute error if (OnError) { // Error reason doesn't matter, but we're very unlikely to receive this from the JIP target OnError->ExecuteIfBound(EPartyJoinDenialReason::OssUnavailable); } }
298 Объявляет — FInstanceContext& Context = GetContext(Instance);
299 Объявляет — IOnlineSubsystem* OnlineSub = Context.GetOSS();
300 Если (!OnlineSub)
302   Завершает вызов без значения
304 Объявляет — FUniqueNetIdPtr LocalUserId = Context.GetLocalUserId();
305 Если (!LocalUserId)
307   Завершает вызов без значения
311 Объявляет — IOnlinePartyPtr PartySystem = OnlineSub->GetPartyInterface();
312 Если (!PartySystem)
314   Завершает вызов без значения
316 Объявляет — FOnlinePartyConstPtr Party = PartySystem->GetParty(*LocalUserId, IOnlinePartySystem::GetPrimaryPartyTypeId());
317 Если (!Party)
319   Завершает вызов без значения
323 Объявляет — FUniqueNetIdPtr JipTargetId = Party->LeaderId;
325 Если (!JipTargetId.IsValid())
327   Завершает вызов без значения
330 Объявляет — FPartyMemberJoinInProgressRequest Request;
331 Записывает в Request.Target значение JipTargetId
332 Записывает в Request.Time значение FDateTime::UtcNow().ToUnixTimestamp()
334 Если (Context.SetJIPRequest(Request))
336   Вызывает OnError.Reset()
339   Объявляет — TSharedRef<FDelegateHandle> DelegateHandleRef = MakeShared<FDelegateHandle>();
340   Объявляет — TSharedRef<FTimerHandle> TimerHandleRef = MakeShared<FTimerHandle>();
342   Объявляет — auto CleanupJipRequest = [this, Instance, PartySystem = PartySystem.ToWeakPtr(), OnComplete, DelegateHandleRef, TimerHandleRef](EPartyJoinDenialReason Result) { // Clear our JIP request FInstanceContext& LocalContext = GetContext(Instance); LocalContext.SetJIPRequest(FPartyMemberJoinInProgressRequest()); OnComplete.ExecuteIfBound(Result); // Copy lambda captures as they will be deleted through the unbinds here TSharedRef<FDelegateHandle> DelegateHandleCopy = DelegateHandleRef; TSharedRef<FTimerHandle> TimerHandleCopy = TimerHandleRef; IOnlinePartyPtr StrongPartySystem = PartySystem.Pin(); UWorld* World = GetWorld(); if (StrongPartySystem) { StrongPartySystem->ClearOnPartyMemberDataReceivedDelegate_Handle(*DelegateHandleCopy); } if (World) { World->GetTimerManager().ClearTimer(*TimerHandleCopy); } };
365   Объявляет — auto OnPartyMemberDataReceivedLambda = [this, LocalUserId, JipTargetId, Request, CleanupJipRequest](const FUniqueNetId& InLocalUserId, const FOnlinePartyId& InPartyId, const FUniqueNetId& InMemberId, const FName& InNamespace, const FOnlinePartyData& InPartyMemberData) { if (InMemberId == *JipTargetId) { FPartyMemberRepData ReceivedPartyMemberRepData; if (FVariantDataConverter::VariantMapToUStruct(InPartyMemberData.GetKeyValAttrs(), FPartyMemberRepData::StaticStruct(), &ReceivedPartyMemberRepData, 0, CPF_Transient | CPF_RepSkip)) { for (const FPartyMemberJoinInProgressResponse& Response : ReceivedPartyMemberRepData.GetJoinInProgressDataResponses()) { if (Response.RequestTime != Request.Time || Response.Requester != LocalUserId) { // Response was not for us. continue; } CleanupJipRequest(static_cast<EPartyJoinDenialReason>(Response.DenialReason)); return; } } } };
388   Записывает в *DelegateHandleRef значение PartySystem->AddOnPartyMemberDataReceivedDelegate_Handle(FOnPartyMemberDataReceivedDelegate::CreateWeakLambda(this, OnPartyMemberDataReceivedLambda))
390   Если (UWorld* World = GetWorld())
392     Вызывает World->GetTimerManager().SetTimer(*TimerHandleRef, FTimerDelegate::CreateWeakLambda(this, CleanupJipRequest, static_cast<EPartyJoinDenialReason>(EPartyJoinDenialReason::OssUnavailable)), 60, false)
```

<a id="sym-542923"></a>

## USocialDebugTools::JoinInProgress::__anon83e2f2f90502

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 343 · function

```
USocialDebugTools::JoinInProgress::__anon83e2f2f90502(EPartyJoinDenialReason Result)
```

Лямбда AST · строки 343–363

```
342 Захват лямбды — [this, Instance, PartySystem = PartySystem.ToWeakPtr(), OnComplete, DelegateHandleRef, TimerHandleRef]
345 Объявляет — FInstanceContext& LocalContext = GetContext(Instance);
346 Вызывает LocalContext.SetJIPRequest(FPartyMemberJoinInProgressRequest())
348 Вызывает OnComplete.ExecuteIfBound(Result)
351 Объявляет — TSharedRef<FDelegateHandle> DelegateHandleCopy = DelegateHandleRef;
352 Объявляет — TSharedRef<FTimerHandle> TimerHandleCopy = TimerHandleRef;
353 Объявляет — IOnlinePartyPtr StrongPartySystem = PartySystem.Pin();
354 Объявляет — UWorld* World = GetWorld();
355 Если (StrongPartySystem)
357   Вызывает StrongPartySystem->ClearOnPartyMemberDataReceivedDelegate_Handle(*DelegateHandleCopy)
359 Если (World)
361   Вызывает World->GetTimerManager().ClearTimer(*TimerHandleCopy)
```

<a id="sym-542924"></a>

## USocialDebugTools::JoinInProgress::__anon83e2f2f90602

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 366 · function

```
USocialDebugTools::JoinInProgress::__anon83e2f2f90602(const FUniqueNetId& InLocalUserId, const FOnlinePartyId& InPartyId, const FUniqueNetId& InMemberId, const FName& InNamespace, const FOnlinePartyData& InPartyMemberData)
```

Лямбда AST · строки 366–386

```
365 Захват лямбды — [this, LocalUserId, JipTargetId, Request, CleanupJipRequest]
367 Если (InMemberId == *JipTargetId)
369   Объявляет — FPartyMemberRepData ReceivedPartyMemberRepData;
370   Если (FVariantDataConverter::VariantMapToUStruct(InPartyMemberData.GetKeyValAttrs(), FPartyMemberRepData::StaticStruct(), &ReceivedPartyMemberRepData, 0, CPF_Transient | CPF_RepSkip))
372     Перебор — for (const FPartyMemberJoinInProgressResponse& Response : ReceivedPartyMemberRepData.GetJoinInProgressDataResponses())
374       Если (Response.RequestTime != Request.Time || Response.Requester != LocalUserId)
378         Переходит к следующей итерации — continue;
381       Вызывает CleanupJipRequest(static_cast<EPartyJoinDenialReason>(Response.DenialReason))
382       Завершает вызов без значения
```

<a id="sym-542925"></a>

## USocialDebugTools::JoinParty

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 397 · function

```
void USocialDebugTools::JoinParty(const FString & Instance,const FString & FriendName,const FJoinPartyComplete & OnComplete)
```

AST · строки 397–475

```
399 Объявляет — FInstanceContext& Context = GetContext(Instance);
400 Объявляет — IOnlineSubsystem* OnlineSub = Context.GetOSS();
401 Если (OnlineSub)
403   Если (FUniqueNetIdPtr LocalUserId = Context.GetLocalUserId())
405     Объявляет — IOnlinePartyPtr OnlineParty = OnlineSub->GetPartyInterface();
406     Если (OnlineParty.IsValid())
409       Если (!FriendName.IsEmpty())
411         Объявляет — IOnlineUserPtr OnlineUser = OnlineSub->GetUserInterface();
412         Если (OnlineUser.IsValid())
414           Вызывает OnlineUser->QueryUserIdMapping(*LocalUserId, FriendName, IOnlineUser::FOnQueryUserMappingComplete::CreateLambda([this, Instance, OnlineParty, OnComplete](bool bWasSuccessful, const FUniqueNetId& UserId, const FString& DisplayNameOrEmail, const FUniqueNetId& FoundUserId, const FString& Error) { if (bWasSuccessful) { IOnlinePartyJoinInfoConstPtr JoinInfo = OnlineParty->GetAdvertisedParty(UserId, FoundUserId, IOnlinePartySystem::GetPrimaryPartyTypeId()); if (JoinInfo.IsValid()) { OnlineParty->JoinParty(UserId, *JoinInfo, FOnJoinPartyComplete::CreateLambda([this, Instance, OnlineParty, OnComplete](const FUniqueNetId& UserIdTmp, const FOnlinePartyId& PartyId, const EJoinPartyCompletionResult Result, const int32 NotApprovedReason) { bool bSuccess = Result == EJoinPartyCompletionResult::Succeeded; if (bSuccess) { FOnlinePartyDataConstPtr PartyMemberData = GetContext(Instance).GetPartyMemberData(); if (PartyMemberData.IsValid()) { OnlineParty->UpdatePartyMemberData(UserIdTmp, PartyId, DefaultPartyDataNamespace, *PartyMemberData); } } else { UE_LOGF(LogParty, Warning, "Party context[%ls] join attempt denied for reason [%d]", *Instance, (int32)Result); } OnComplete.ExecuteIfBound(bSuccess); })); return; } } OnComplete.ExecuteIfBound(false); }))
443           Завершает вызов без значения
446       Иначе
448         Объявляет — IOnlinePartyJoinInfoConstPtr JoinInfo = GetDefaultPartyJoinInfo();
449         Если (JoinInfo.IsValid())
451           Вызывает OnlineParty->JoinParty(*LocalUserId, *JoinInfo, FOnJoinPartyComplete::CreateLambda([this, Instance, OnlineParty, OnComplete](const FUniqueNetId& UserId, const FOnlinePartyId& PartyId, const EJoinPartyCompletionResult Result, const int32 NotApprovedReason) { bool bSuccess = Result == EJoinPartyCompletionResult::Succeeded; if (bSuccess) { FOnlinePartyDataConstPtr PartyMemberData = GetContext(Instance).GetPartyMemberData(); if (PartyMemberData.IsValid()) { OnlineParty->UpdatePartyMemberData(UserId, PartyId, DefaultPartyDataNamespace, *PartyMemberData); } } else { UE_LOGF(LogParty, Warning, "Party context[%ls] join attempt denied for reason [%d]", *Instance, (int32)Result); } OnComplete.ExecuteIfBound(bSuccess); }))
468           Завершает вызов без значения
474 Вызывает OnComplete.ExecuteIfBound(false)
```

<a id="sym-542926"></a>

## USocialDebugTools::JoinParty::__anon83e2f2f90702

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 415 · function

```
USocialDebugTools::JoinParty::__anon83e2f2f90702(bool bWasSuccessful, const FUniqueNetId& UserId, const FString& DisplayNameOrEmail, const FUniqueNetId& FoundUserId, const FString& Error)
```

Лямбда AST · строки 415–442

```
414 Захват лямбды — [this, Instance, OnlineParty, OnComplete]
416 Если (bWasSuccessful)
418   Объявляет — IOnlinePartyJoinInfoConstPtr JoinInfo = OnlineParty->GetAdvertisedParty(UserId, FoundUserId, IOnlinePartySystem::GetPrimaryPartyTypeId());
419   Если (JoinInfo.IsValid())
421     Вызывает OnlineParty->JoinParty(UserId, *JoinInfo, FOnJoinPartyComplete::CreateLambda([this, Instance, OnlineParty, OnComplete](const FUniqueNetId& UserIdTmp, const FOnlinePartyId& PartyId, const EJoinPartyCompletionResult Result, const int32 NotApprovedReason) { bool bSuccess = Result == EJoinPartyCompletionResult::Succeeded; if (bSuccess) { FOnlinePartyDataConstPtr PartyMemberData = GetContext(Instance).GetPartyMemberData(); if (PartyMemberData.IsValid()) { OnlineParty->UpdatePartyMemberData(UserIdTmp, PartyId, DefaultPartyDataNamespace, *PartyMemberData); } } else { UE_LOGF(LogParty, Warning, "Party context[%ls] join attempt denied for reason [%d]", *Instance, (int32)Result); } OnComplete.ExecuteIfBound(bSuccess); }))
438     Завершает вызов без значения
441 Вызывает OnComplete.ExecuteIfBound(false)
```

<a id="sym-542927"></a>

## USocialDebugTools::JoinParty::__anon83e2f2f90702::__anon83e2f2f90802

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 422 · function

```
USocialDebugTools::JoinParty::__anon83e2f2f90702::__anon83e2f2f90802(const FUniqueNetId& UserIdTmp, const FOnlinePartyId& PartyId, const EJoinPartyCompletionResult Result, const int32 NotApprovedReason)
```

Лямбда AST · строки 422–437

```
421 Захват лямбды — [this, Instance, OnlineParty, OnComplete]
423 Объявляет — bool bSuccess = Result == EJoinPartyCompletionResult::Succeeded;
424 Если (bSuccess)
426   Объявляет — FOnlinePartyDataConstPtr PartyMemberData = GetContext(Instance).GetPartyMemberData();
427   Если (PartyMemberData.IsValid())
429     Вызывает OnlineParty->UpdatePartyMemberData(UserIdTmp, PartyId, DefaultPartyDataNamespace, *PartyMemberData)
432 Иначе
434   Вызывает UE_LOGF(LogParty, Warning, "Party context[%ls] join attempt denied for reason [%d]", *Instance, (int32)Result)
436 Вызывает OnComplete.ExecuteIfBound(bSuccess)
```

<a id="sym-542928"></a>

## USocialDebugTools::JoinParty::__anon83e2f2f90902

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 452 · function

```
USocialDebugTools::JoinParty::__anon83e2f2f90902(const FUniqueNetId& UserId, const FOnlinePartyId& PartyId, const EJoinPartyCompletionResult Result, const int32 NotApprovedReason)
```

Лямбда AST · строки 452–467

```
451 Захват лямбды — [this, Instance, OnlineParty, OnComplete]
453 Объявляет — bool bSuccess = Result == EJoinPartyCompletionResult::Succeeded;
454 Если (bSuccess)
456   Объявляет — FOnlinePartyDataConstPtr PartyMemberData = GetContext(Instance).GetPartyMemberData();
457   Если (PartyMemberData.IsValid())
459     Вызывает OnlineParty->UpdatePartyMemberData(UserId, PartyId, DefaultPartyDataNamespace, *PartyMemberData)
462 Иначе
464   Вызывает UE_LOGF(LogParty, Warning, "Party context[%ls] join attempt denied for reason [%d]", *Instance, (int32)Result)
466 Вызывает OnComplete.ExecuteIfBound(bSuccess)
```

<a id="sym-542929"></a>

## USocialDebugTools::LeaveParty

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 477 · function

```
void USocialDebugTools::LeaveParty(const FString & Instance,const FLeavePartyComplete & OnComplete)
```

AST · строки 477–501

```
479 Объявляет — FInstanceContext& Context = GetContext(Instance);
480 Объявляет — IOnlineSubsystem* OnlineSub = GetContext(Instance).GetOSS();
481 Если (OnlineSub)
483   Если (FUniqueNetIdPtr UserId = Context.GetLocalUserId())
485     Объявляет — IOnlinePartyPtr OnlineParty = OnlineSub->GetPartyInterface();
486     Если (OnlineParty.IsValid())
488       Объявляет — TSharedPtr<const FOnlineParty> ExistingParty = OnlineParty->GetParty(*UserId, IOnlinePartySystem::GetPrimaryPartyTypeId());
489       Если (ExistingParty.IsValid())
491         Вызывает OnlineParty->LeaveParty(*UserId, *ExistingParty->PartyId, true, FOnLeavePartyComplete::CreateLambda([this, Instance, OnComplete](const FUniqueNetId& LocalUserId, const FOnlinePartyId& PartyId, const ELeavePartyCompletionResult Result) { OnComplete.ExecuteIfBound(Result == ELeavePartyCompletionResult::Succeeded); }))
495         Завершает вызов без значения
500 Вызывает OnComplete.ExecuteIfBound(false)
```

<a id="sym-542930"></a>

## USocialDebugTools::LeaveParty::__anon83e2f2f90a02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 492 · function

```
USocialDebugTools::LeaveParty::__anon83e2f2f90a02(const FUniqueNetId& LocalUserId, const FOnlinePartyId& PartyId, const ELeavePartyCompletionResult Result)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — [this, Instance, OnComplete]
493 Вызывает OnComplete.ExecuteIfBound(Result == ELeavePartyCompletionResult::Succeeded)
```

<a id="sym-542931"></a>

## USocialDebugTools::CleanupParties

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 503 · function

```
void USocialDebugTools::CleanupParties(const FString & Instance,const FCleanupPartiesComplete & OnComplete)
```

AST · строки 503–523

```
505 Объявляет — FInstanceContext& Context = GetContext(Instance);
506 Объявляет — IOnlineSubsystem* OnlineSub = Context.GetOSS();
507 Если (OnlineSub)
509   Если (FUniqueNetIdPtr UserId = Context.GetLocalUserId())
511     Объявляет — IOnlinePartyPtr OnlineParty = OnlineSub->GetPartyInterface();
512     Если (OnlineParty.IsValid())
514       Вызывает OnlineParty->CleanupParties(*UserId, FOnCleanupPartiesComplete::CreateLambda([this, Instance, OnComplete](const FUniqueNetId& LocalUserId, const FOnlineError& Result) { OnComplete.ExecuteIfBound(Result.WasSuccessful()); }))
518       Завершает вызов без значения
522 Вызывает OnComplete.ExecuteIfBound(false)
```

<a id="sym-542932"></a>

## USocialDebugTools::CleanupParties::__anon83e2f2f90b02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 515 · function

```
USocialDebugTools::CleanupParties::__anon83e2f2f90b02(const FUniqueNetId& LocalUserId, const FOnlineError& Result)
```

Лямбда AST · строки 515–517

```
514 Захват лямбды — [this, Instance, OnComplete]
516 Вызывает OnComplete.ExecuteIfBound(Result.WasSuccessful())
```

<a id="sym-542933"></a>

## USocialDebugTools::SetPartyMemberData

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 525 · function

```
void USocialDebugTools::SetPartyMemberData(const FString & Instance,const UStruct * StructType,const void * StructData,const FSetPartyMemberDataComplete & OnComplete)
```

AST · строки 525–566

```
527 Вызывает check(StructType)
528 Вызывает check(StructData)
530 Объявляет — bool bResult = false;
531 Объявляет — FInstanceContext& Context = GetContext(Instance);
533 Объявляет — FOnlinePartyData OnlinePartyData;
534 Если (FVariantDataConverter::UStructToVariantMap(StructType, StructData, OnlinePartyData.GetKeyValAttrs(), 0, CPF_Transient | CPF_RepSkip))
536   Если (!Context.PartyMemberData.IsValid())
538     Записывает в Context.PartyMemberData значение MakeShared<FOnlinePartyData>()
541   Записывает в *Context.PartyMemberData значение OnlinePartyData
543   Объявляет — IOnlineSubsystem* OnlineSub = Context.GetOSS();
544   Если (OnlineSub)
546     Если (FUniqueNetIdPtr UserId = Context.GetLocalUserId())
548       Объявляет — IOnlinePartyPtr OnlineParty = OnlineSub->GetPartyInterface();
549       Если (OnlineParty.IsValid())
551         Объявляет — TSharedPtr<const FOnlineParty> ExistingParty = OnlineParty->GetParty(*UserId, IOnlinePartySystem::GetPrimaryPartyTypeId());
552         Если (ExistingParty.IsValid())
554           Объявляет — const FOnlinePartyId& PartyId = *ExistingParty->PartyId;
555           Если (StructType->IsChildOf(FPartyMemberRepData::StaticStruct()))
557             Вызывает UE_LOGF(LogParty, Display, "Sending rep data update for member within party [%ls].", *PartyId.ToDebugString())
558             Записывает в bResult значение OnlineParty->UpdatePartyMemberData(*UserId, PartyId, DefaultPartyDataNamespace, *Context.PartyMemberData)
565 Вызывает OnComplete.ExecuteIfBound(bResult)
```

<a id="sym-542934"></a>

## USocialDebugTools::SetPartyMemberDataJson

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 568 · function

```
void USocialDebugTools::SetPartyMemberDataJson(const FString & Instance,const FString & JsonStr,const FSetPartyMemberDataComplete & OnComplete)
```

AST · строки 568–608

```
570 Объявляет — bool bResult = false;
571 Объявляет — FInstanceContext& Context = GetContext(Instance);
573 Объявляет — FOnlinePartyData OnlinePartyData;
574 Вызывает OnlinePartyData.FromJson(JsonStr)
575 Если (OnlinePartyData.GetKeyValAttrs().Num() > 0)
577   Если (!Context.PartyMemberData.IsValid())
579     Записывает в Context.PartyMemberData значение MakeShared<FOnlinePartyData>()
582   Записывает в *Context.PartyMemberData значение OnlinePartyData
584   Объявляет — IOnlineSubsystem* OnlineSub = Context.GetOSS();
585   Если (OnlineSub)
587     Если (FUniqueNetIdPtr UserId = Context.GetLocalUserId())
589       Объявляет — IOnlinePartyPtr OnlineParty = OnlineSub->GetPartyInterface();
590       Если (OnlineParty.IsValid())
592         Объявляет — TSharedPtr<const FOnlineParty> ExistingParty = OnlineParty->GetParty(*UserId, IOnlinePartySystem::GetPrimaryPartyTypeId());
593         Если (ExistingParty.IsValid())
595           Объявляет — const FOnlinePartyId& PartyId = *ExistingParty->PartyId;
596           Вызывает UE_LOGF(LogParty, Display, "Sending rep data update for member within party [%ls].", *PartyId.ToDebugString())
597           Записывает в bResult значение OnlineParty->UpdatePartyMemberData(*UserId, PartyId, DefaultPartyDataNamespace, *Context.PartyMemberData)
603 Иначе
605   Вызывает UE_LOGF(LogParty, Warning, "SetPartyMemberDataJson didnt parse data from JsonStr=[%ls].", *JsonStr)
607 Вызывает OnComplete.ExecuteIfBound(bResult)
```

<a id="sym-542935"></a>

## USocialDebugTools::GetDefaultOSS

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 610 · function

```
IOnlineSubsystem * USocialDebugTools::GetDefaultOSS() const
```

AST · строки 610–620

```
612 Если (UWorld* World = GetWorld())
614   Возвращает Online::GetSubsystem(World, MCP_SUBSYSTEM)
616 Иначе
618   Возвращает IOnlineSubsystem::Get(MCP_SUBSYSTEM)
```

<a id="sym-542936"></a>

## USocialDebugTools::GetSocialManager

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 622 · function

```
USocialManager & USocialDebugTools::GetSocialManager() const
```

Границы Ctags · строки 622–627

```
624 Объявляет — USocialManager* OuterSocialManager = GetTypedOuter<USocialManager>();
625 Вызывает check(OuterSocialManager)
626 Возвращает *OuterSocialManager
```

<a id="sym-542937"></a>

## USocialDebugTools::GetDefaultPartyJoinInfo

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 629 · function

```
IOnlinePartyJoinInfoConstPtr USocialDebugTools::GetDefaultPartyJoinInfo() const
```

AST · строки 629–659

```
631 Объявляет — IOnlinePartyJoinInfoConstPtr Result;
632 Объявляет — IOnlineSubsystem* OnlineSub = GetDefaultOSS();
633 Если (OnlineSub)
635   Объявляет — IOnlineIdentityPtr OnlineIdentity = OnlineSub->GetIdentityInterface();
636   Если (OnlineIdentity.IsValid())
638     Объявляет — FUniqueNetIdPtr UserId = OnlineIdentity->GetUniquePlayerId(LocalUserNum);
639     Если (UserId.IsValid())
641       Объявляет — IOnlinePartyPtr OnlineParty = OnlineSub->GetPartyInterface();
642       Если (OnlineParty.IsValid())
644         Записывает в Result значение OnlineParty->GetAdvertisedParty(*UserId, *UserId, IOnlinePartySystem::GetPrimaryPartyTypeId())
645         Если (!Result.IsValid())
647           Объявляет — TSharedPtr<const FOnlineParty> ExistingParty = OnlineParty->GetParty(*UserId, IOnlinePartySystem::GetPrimaryPartyTypeId());
648           Если (ExistingParty.IsValid())
650             Объявляет — FString JsonJoinInfo = OnlineParty->MakeJoinInfoJson(*UserId, *ExistingParty->PartyId);
651             Записывает в Result значение OnlineParty->MakeJoinInfoFromJson(JsonJoinInfo)
658 Возвращает Result
```

<a id="sym-542938"></a>

## USocialDebugTools::GetContext

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 661 · function

```
USocialDebugTools::FInstanceContext & USocialDebugTools::GetContext(const FString & Instance)
```

Границы Ctags · строки 661–671

```
663 Объявляет — FInstanceContext* Context = Contexts.Find(Instance);
664 Если (!Context)
666   Записывает в Context значение &Contexts.Add(Instance, FInstanceContext(Instance, *this))
667   Вызывает Context->Init()
668   Вызывает NotifyContextInitialized(*Context)
670 Возвращает *Context
```

<a id="sym-542939"></a>

## USocialDebugTools::GetContextForUser

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 673 · function

```
USocialDebugTools::FInstanceContext * USocialDebugTools::GetContextForUser(const FUniqueNetId & UserId)
```

AST · строки 673–692

```
675 Объявляет — FInstanceContext* Result = nullptr;
676 Перебор — for (TPair<FString, FInstanceContext>& Entry : Contexts)
678   Объявляет — FInstanceContext& Context = Entry.Value;
679   Если (Context.GetOSS())
681     Если (FUniqueNetIdPtr LocalUserId = Context.GetLocalUserId())
683       Если (*LocalUserId == UserId)
685         Записывает в Result значение &Context
686         Выходит из ближайшего цикла или switch — break;
691 Возвращает Result
```

<a id="sym-542940"></a>

## USocialDebugTools::RunCommand

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 694 · function

```
bool USocialDebugTools::RunCommand(const TCHAR * Cmd,const TArray<FString> & TargetInstances)
```

AST · строки 694–839

```
696 Если (FParse::Command(&Cmd, TEXT("LOGIN")))
698   Если (TargetInstances.Num() > 1)
700     Вызывает UE_LOGF(LogParty, Log, "CONTEXT=ALL cannot be used for the LOGIN command!")
702   Иначе
704     Объявляет — FString InstanceName = TargetInstances[0];
705     Объявляет — FString Id = FParse::Token(Cmd, false);
706     Объявляет — FString Auth = FParse::Token(Cmd, false);
708     Объявляет — int MaxConcurrentLogins = 512;
709     Цикл с условием — while (!Id.IsEmpty() && !Auth.IsEmpty() && MaxConcurrentLogins >= 0)
711       Вызывает Login(InstanceName, FOnlineAccountCredentials(TEXT("epic"), Id, Auth), FLoginComplete::CreateLambda([this, InstanceName](bool bSuccess) { UE_LOGF(LogParty, Display, "Login OSS context[%ls] %ls", *InstanceName, *LexToString(bSuccess)); }))
717       Если (FParse::Value(Cmd, TEXT("CONTEXT="), InstanceName))
720         Вызывает FParse::Command(&Cmd, *FString(TEXT("CONTEXT=") + InstanceName))
721         Записывает в Id значение FParse::Token(Cmd, false)
722         Записывает в Auth значение FParse::Token(Cmd, false)
723         Операция — --MaxConcurrentLogins
725       Иначе
727         Выходит из ближайшего цикла или switch — break;
731   Возвращает true
733 Иначе
733   Если (FParse::Command(&Cmd, TEXT("LOGOUT")))
735     Перебор — for (const FString& TargetInstance : TargetInstances)
737       Вызывает Logout(TargetInstance, FLogoutComplete::CreateLambda([this, TargetInstance](bool bSuccess) { UE_LOGF(LogParty, Display, "Logout OSS context[%ls] %ls", *TargetInstance, *LexToString(bSuccess)); }))
742     Возвращает true
744   Иначе
744     Если (FParse::Command(&Cmd, TEXT("JOINPARTY")))
746       Объявляет — const FString Id = FParse::Token(Cmd, false);
747       Объявляет — const FString Auth = FParse::Token(Cmd, false);
748       Объявляет — const FString FriendName = FParse::Token(Cmd, false);
750       Перебор — for (const FString& TargetInstance : TargetInstances)
752         Вызывает Login(TargetInstance, FOnlineAccountCredentials(TEXT("epic"), Id, Auth), FLoginComplete::CreateLambda([this, TargetInstance, FriendName](bool bSuccess) { UE_LOGF(LogParty, Display, "Login OSS context[%ls] %ls", *TargetInstance, *LexToString(bSuccess)); if (bSuccess) { CleanupParties(TargetInstance, FCleanupPartiesComplete::CreateLambda([this, TargetInstance, FriendName](bool bCleanupPartiesSuccess) { LeaveParty(TargetInstance, FLeavePartyComplete::CreateLambda([this, TargetInstance, FriendName](bool bLeavePartySuccess) { UE_LOGF(LogParty, Display, "Leave party OSS context[%ls] %ls", *TargetInstance, *LexToString(bLeavePartySuccess)); JoinParty(TargetInstance, FriendName, FJoinPartyComplete::CreateLambda([this, TargetInstance](bool bJoinPartySuccess) { UE_LOGF(LogParty, Display, "Join party OSS context[%ls] %ls", *TargetInstance, *LexToString(bJoinPartySuccess)); })); })); })); } }))
773       Возвращает true
775     Иначе
775       Если (FParse::Command(&Cmd, TEXT("JIP")))
777         Перебор — for (const FString& TargetInstance : TargetInstances)
779           Вызывает JoinInProgress(TargetInstance, FJoinInProgressComplete::CreateLambda([this, TargetInstance](EPartyJoinDenialReason Result) { UE_LOGF(LogParty, Display, "JIP OSS context[%ls] %ls", *TargetInstance, ToString(Result)); }))
784         Возвращает true
786       Иначе
786         Если (FParse::Command(&Cmd, TEXT("LEAVEPARTY")))
788           Перебор — for (const FString& TargetInstance : TargetInstances)
790             Вызывает LeaveParty(TargetInstance, FLeavePartyComplete::CreateLambda([this, TargetInstance](bool bSuccess) { UE_LOGF(LogParty, Display, "Leave party OSS context[%ls] %ls", *TargetInstance, *LexToString(bSuccess)); }))
795           Возвращает true
797         Иначе
797           Если (FParse::Command(&Cmd, TEXT("AUTOACCEPTFRIENDINVITES")))
799             Объявляет — const FString Enabled = FParse::Token(Cmd, false);
800             Если (Enabled == TEXT("true") || Enabled == TEXT("1"))
802               Записывает в bAutoAcceptFriendInvites значение true
804             Иначе
804               Если (Enabled == TEXT("false") || Enabled == TEXT("0"))
806                 Записывает в bAutoAcceptFriendInvites значение false
808             Возвращает true
810           Иначе
810             Если (FParse::Command(&Cmd, TEXT("AUTOACCEPTPARTYINVITES")))
812               Объявляет — const FString Enabled = FParse::Token(Cmd, false);
813               Если (Enabled == TEXT("true") || Enabled == TEXT("1"))
815                 Записывает в bAutoAcceptPartyInvites значение true
817               Иначе
817                 Если (Enabled == TEXT("false") || Enabled == TEXT("0"))
819                   Записывает в bAutoAcceptPartyInvites значение false
821               Возвращает true
823             Иначе
823               Если (FParse::Command(&Cmd, TEXT("DUMPPARTY")))
825                 Перебор — for (const FString& TargetInstance : TargetInstances)
827                   Вызывает UE_LOGF(LogParty, Display, "---DUMPPARTY - party OSS context[%ls]", *TargetInstance)
828                   Объявляет — IOnlineSubsystem* OnlineSub = GetContext(TargetInstance).GetOSS();
829                   Если (OnlineSub && OnlineSub->GetPartyInterface().IsValid())
832                     Вызывает OnlineSub->GetPartyInterface()->DumpPartyState()
835                 Возвращает true
838 Возвращает false
```

<a id="sym-542941"></a>

## USocialDebugTools::RunCommand::__anon83e2f2f90c02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 712 · function

```
USocialDebugTools::RunCommand::__anon83e2f2f90c02(bool bSuccess)
```

Лямбда AST · строки 712–714

```
711 Захват лямбды — [this, InstanceName]
713 Вызывает UE_LOGF(LogParty, Display, "Login OSS context[%ls] %ls", *InstanceName, *LexToString(bSuccess))
```

<a id="sym-542942"></a>

## USocialDebugTools::RunCommand::__anon83e2f2f90d02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 738 · function

```
USocialDebugTools::RunCommand::__anon83e2f2f90d02(bool bSuccess)
```

Лямбда AST · строки 738–740

```
737 Захват лямбды — [this, TargetInstance]
739 Вызывает UE_LOGF(LogParty, Display, "Logout OSS context[%ls] %ls", *TargetInstance, *LexToString(bSuccess))
```

<a id="sym-542943"></a>

## USocialDebugTools::RunCommand::__anon83e2f2f90e02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 753 · function

```
USocialDebugTools::RunCommand::__anon83e2f2f90e02(bool bSuccess)
```

Лямбда AST · строки 753–771

```
752 Захват лямбды — [this, TargetInstance, FriendName]
754 Вызывает UE_LOGF(LogParty, Display, "Login OSS context[%ls] %ls", *TargetInstance, *LexToString(bSuccess))
756 Если (bSuccess)
758   Вызывает CleanupParties(TargetInstance, FCleanupPartiesComplete::CreateLambda([this, TargetInstance, FriendName](bool bCleanupPartiesSuccess) { LeaveParty(TargetInstance, FLeavePartyComplete::CreateLambda([this, TargetInstance, FriendName](bool bLeavePartySuccess) { UE_LOGF(LogParty, Display, "Leave party OSS context[%ls] %ls", *TargetInstance, *LexToString(bLeavePartySuccess)); JoinParty(TargetInstance, FriendName, FJoinPartyComplete::CreateLambda([this, TargetInstance](bool bJoinPartySuccess) { UE_LOGF(LogParty, Display, "Join party OSS context[%ls] %ls", *TargetInstance, *LexToString(bJoinPartySuccess)); })); })); }))
```

<a id="sym-542944"></a>

## USocialDebugTools::RunCommand::__anon83e2f2f90e02::__anon83e2f2f90f02

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 759 · function

```
USocialDebugTools::RunCommand::__anon83e2f2f90e02::__anon83e2f2f90f02(bool bCleanupPartiesSuccess)
```

Лямбда AST · строки 759–769

```
758 Захват лямбды — [this, TargetInstance, FriendName]
760 Вызывает LeaveParty(TargetInstance, FLeavePartyComplete::CreateLambda([this, TargetInstance, FriendName](bool bLeavePartySuccess) { UE_LOGF(LogParty, Display, "Leave party OSS context[%ls] %ls", *TargetInstance, *LexToString(bLeavePartySuccess)); JoinParty(TargetInstance, FriendName, FJoinPartyComplete::CreateLambda([this, TargetInstance](bool bJoinPartySuccess) { UE_LOGF(LogParty, Display, "Join party OSS context[%ls] %ls", *TargetInstance, *LexToString(bJoinPartySuccess)); })); }))
```

<a id="sym-542945"></a>

## USocialDebugTools::RunCommand::__anon83e2f2f90e02::__anon83e2f2f90f02::__anon83e2f2f91002

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 761 · function

```
USocialDebugTools::RunCommand::__anon83e2f2f90e02::__anon83e2f2f90f02::__anon83e2f2f91002(bool bLeavePartySuccess)
```

Лямбда AST · строки 761–768

```
760 Захват лямбды — [this, TargetInstance, FriendName]
762 Вызывает UE_LOGF(LogParty, Display, "Leave party OSS context[%ls] %ls", *TargetInstance, *LexToString(bLeavePartySuccess))
764 Вызывает JoinParty(TargetInstance, FriendName, FJoinPartyComplete::CreateLambda([this, TargetInstance](bool bJoinPartySuccess) { UE_LOGF(LogParty, Display, "Join party OSS context[%ls] %ls", *TargetInstance, *LexToString(bJoinPartySuccess)); }))
```

<a id="sym-542946"></a>

## USocialDebugTools::RunCommand::__anon83e2f2f90e02::__anon83e2f2f90f02::__anon83e2f2f91002::__anon83e2f2f91102

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 765 · function

```
USocialDebugTools::RunCommand::__anon83e2f2f90e02::__anon83e2f2f90f02::__anon83e2f2f91002::__anon83e2f2f91102(bool bJoinPartySuccess)
```

Лямбда AST · строки 765–767

```
764 Захват лямбды — [this, TargetInstance]
766 Вызывает UE_LOGF(LogParty, Display, "Join party OSS context[%ls] %ls", *TargetInstance, *LexToString(bJoinPartySuccess))
```

<a id="sym-542947"></a>

## USocialDebugTools::RunCommand::__anon83e2f2f91202

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 780 · function

```
USocialDebugTools::RunCommand::__anon83e2f2f91202(EPartyJoinDenialReason Result)
```

Лямбда AST · строки 780–782

```
779 Захват лямбды — [this, TargetInstance]
781 Вызывает UE_LOGF(LogParty, Display, "JIP OSS context[%ls] %ls", *TargetInstance, ToString(Result))
```

<a id="sym-542948"></a>

## USocialDebugTools::RunCommand::__anon83e2f2f91302

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 791 · function

```
USocialDebugTools::RunCommand::__anon83e2f2f91302(bool bSuccess)
```

Лямбда AST · строки 791–793

```
790 Захват лямбды — [this, TargetInstance]
792 Вызывает UE_LOGF(LogParty, Display, "Leave party OSS context[%ls] %ls", *TargetInstance, *LexToString(bSuccess))
```

<a id="sym-542949"></a>

## USocialDebugTools::FInstanceContext::Init

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 841 · function

```
void USocialDebugTools::FInstanceContext::Init()
```

Границы Ctags · строки 841–860

```
843 Объявляет — const FString OSSName = FName(MCP_SUBSYSTEM).ToString() + TEXT(":") + Name;
844 Записывает в OnlineSub значение IOnlineSubsystem::Get(*OSSName)
845 Если (OnlineSub)
848   Объявляет — IOnlineFriendsPtr OnlineFriends = OnlineSub->GetFriendsInterface();
849   Если (OnlineFriends.IsValid())
851     Записывает в FriendInviteReceivedDelegateHandle значение OnlineFriends->AddOnInviteReceivedDelegate_Handle(FOnInviteReceivedDelegate::CreateUObject(&Owner, &USocialDebugTools::HandleFriendInviteReceived))
853   Объявляет — IOnlinePartyPtr OnlineParty = OnlineSub->GetPartyInterface();
854   Если (OnlineParty.IsValid())
856     Записывает в PartyInviteReceivedDelegateHandle значение OnlineParty->AddOnPartyInviteReceivedExDelegate_Handle(FOnPartyInviteReceivedExDelegate::CreateUObject(&Owner, &USocialDebugTools::HandlePartyInviteReceived))
857     Записывает в PartyJoinRequestReceivedDelegateHandle значение OnlineParty->AddOnPartyJoinRequestReceivedDelegate_Handle(FOnPartyJoinRequestReceivedDelegate::CreateUObject(&Owner, &USocialDebugTools::HandlePartyJoinRequestReceived))
```

<a id="sym-542950"></a>

## USocialDebugTools::FInstanceContext::Shutdown

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 862 · function

```
void USocialDebugTools::FInstanceContext::Shutdown()
```

Границы Ctags · строки 862–885

```
864 Если (OnlineSub)
867   Объявляет — IOnlineFriendsPtr OnlineFriends = OnlineSub->GetFriendsInterface();
868   Если (OnlineFriends.IsValid())
870     Вызывает OnlineFriends->ClearOnInviteReceivedDelegate_Handle(FriendInviteReceivedDelegateHandle)
871     Вызывает OnlineFriends.Reset()
873   Объявляет — IOnlinePartyPtr OnlineParty = OnlineSub->GetPartyInterface();
874   Если (OnlineParty.IsValid())
876     Вызывает OnlineParty->ClearOnPartyInviteReceivedExDelegate_Handle(PartyInviteReceivedDelegateHandle)
877     Вызывает OnlineParty->ClearOnPartyJoinRequestReceivedDelegate_Handle(PartyJoinRequestReceivedDelegateHandle)
878     Вызывает OnlineParty.Reset()
880   Вызывает OnlineSub->Shutdown()
882   Объявляет — const FString OSSName = FName(MCP_SUBSYSTEM).ToString() + TEXT(":") + Name;
883   Вызывает IOnlineSubsystem::Destroy(*OSSName)
```

<a id="sym-542951"></a>

## USocialDebugTools::FInstanceContext::GetLocalUserId

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 887 · function

```
FUniqueNetIdPtr USocialDebugTools::FInstanceContext::GetLocalUserId() const
```

Границы Ctags · строки 887–899

```
889 Объявляет — FUniqueNetIdPtr LocalUserId;
890 Если (OnlineSub)
892   Объявляет — IOnlineIdentityPtr OnlineIdentity = OnlineSub->GetIdentityInterface();
893   Если (OnlineIdentity.IsValid())
895     Записывает в LocalUserId значение OnlineIdentity->GetUniquePlayerId(LocalUserNum)
898 Возвращает LocalUserId
```

<a id="sym-542952"></a>

## USocialDebugTools::FInstanceContext::ModifyPartyField

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 901 · function

```
void USocialDebugTools::FInstanceContext::ModifyPartyField(const FString & FieldName,const FVariantData & FieldValue)
```

Границы Ctags · строки 901–937

```
903 Если (!OnlineSub)
905   Завершает вызов без значения
907 Объявляет — IOnlinePartyPtr PartySystem = OnlineSub->GetPartyInterface();
908 Если (!PartySystem)
910   Завершает вызов без значения
912 Объявляет — FUniqueNetIdPtr LocalUserId = GetLocalUserId();
913 Если (!LocalUserId)
915   Завершает вызов без значения
917 Объявляет — TSharedPtr<const FOnlineParty> Party = PartySystem->GetParty(*LocalUserId, IOnlinePartySystem::GetPrimaryPartyTypeId());
918 Если (!Party)
920   Завершает вызов без значения
924 Если (!PartyMemberData)
926   Если (FOnlinePartyDataConstPtr ExistingPartyMemberData = PartySystem->GetPartyMemberData(*LocalUserId, *Party->PartyId, *LocalUserId, DefaultPartyDataNamespace))
928     Записывает в PartyMemberData значение MakeShared<FOnlinePartyData>(*ExistingPartyMemberData)
931 Если (!PartyMemberData)
933   Записывает в PartyMemberData значение MakeShared<FOnlinePartyData>()
935 Вызывает PartyMemberData->SetAttribute(FieldName, FieldValue)
936 Вызывает PartySystem->UpdatePartyMemberData(*LocalUserId, *Party->PartyId, DefaultPartyDataNamespace , *PartyMemberData)
```

<a id="sym-542953"></a>

## USocialDebugTools::FInstanceContext::SetJIPRequest

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 939 · function

```
bool USocialDebugTools::FInstanceContext::SetJIPRequest(const FPartyMemberJoinInProgressRequest & InRequest)
```

Границы Ctags · строки 939–954

```
941 Объявляет — FPartyMemberRepData PartyMemberRepData;
942 Вызывает PartyMemberRepData.MarkOwnerless()
943 Вызывает PartyMemberRepData.SetJoinInProgressDataRequest(InRequest)
945 Объявляет — FOnlinePartyData OnlinePartyData;
946 Объявляет — const FString JipFieldName(TEXT("JoinInProgressData"));
947 Если (FVariantDataConverter::UStructToVariantMap(FPartyMemberRepData::StaticStruct(), &PartyMemberRepData, OnlinePartyData.GetKeyValAttrs(), 0, CPF_Transient | CPF_RepSkip) && ensure(OnlinePartyData.GetKeyValAttrs().Contains(JipFieldName)))
950   Вызывает ModifyPartyField(JipFieldName, OnlinePartyData.GetKeyValAttrs().FindChecked(JipFieldName))
951   Возвращает true
953 Возвращает false
```

<a id="sym-542954"></a>

## USocialDebugTools::HandleFriendInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 956 · function

```
void USocialDebugTools::HandleFriendInviteReceived(const FUniqueNetId & LocalUserId,const FUniqueNetId & FriendId)
```

AST · строки 956–970

```
958 Если (bAutoAcceptFriendInvites)
960   Объявляет — FInstanceContext* Context = GetContextForUser(LocalUserId);
961   Если (Context)
963     Объявляет — IOnlineFriendsPtr OnlineFriends = Context->GetOSS()->GetFriendsInterface();
964     Если (OnlineFriends.IsValid())
966       Вызывает OnlineFriends->AcceptInvite(LocalUserNum, FriendId, EFriendsLists::ToString(EFriendsLists::Default))
```

<a id="sym-542955"></a>

## USocialDebugTools::HandlePartyInviteReceived

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 972 · function

```
void USocialDebugTools::HandlePartyInviteReceived(const FUniqueNetId & LocalUserId,const IOnlinePartyJoinInfo & Invitation)
```

AST · строки 972–1002

```
974 Если (bAutoAcceptPartyInvites)
976   Объявляет — FInstanceContext* Context = GetContextForUser(LocalUserId);
977   Если (Context)
979     Объявляет — IOnlinePartyPtr OnlineParty = Context->GetOSS()->GetPartyInterface();
980     Если (OnlineParty.IsValid())
982       Объявляет — const FString Instance = Context->Name;
983       Вызывает OnlineParty->JoinParty(LocalUserId, Invitation, FOnJoinPartyComplete::CreateLambda([this, Instance, OnlineParty](const FUniqueNetId& UserId, const FOnlinePartyId& PartyIdTmp, const EJoinPartyCompletionResult Result, const int32 NotApprovedReason) { bool bSuccess = Result == EJoinPartyCompletionResult::Succeeded; if (bSuccess) { FOnlinePartyDataConstPtr PartyMemberData = GetContext(Instance).GetPartyMemberData(); if (PartyMemberData.IsValid()) { OnlineParty->UpdatePartyMemberData(UserId, PartyIdTmp, DefaultPartyDataNamespace, *PartyMemberData); } } else { UE_LOGF(LogParty, Warning, "Party context[%ls] invite join attempt denied for reason [%d]", *Instance, (int32)Result); } }))
```

<a id="sym-542956"></a>

## USocialDebugTools::HandlePartyInviteReceived::__anon83e2f2f91402

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 984 · function

```
USocialDebugTools::HandlePartyInviteReceived::__anon83e2f2f91402(const FUniqueNetId& UserId, const FOnlinePartyId& PartyIdTmp, const EJoinPartyCompletionResult Result, const int32 NotApprovedReason)
```

Лямбда AST · строки 984–998

```
983 Захват лямбды — [this, Instance, OnlineParty]
985 Объявляет — bool bSuccess = Result == EJoinPartyCompletionResult::Succeeded;
986 Если (bSuccess)
988   Объявляет — FOnlinePartyDataConstPtr PartyMemberData = GetContext(Instance).GetPartyMemberData();
989   Если (PartyMemberData.IsValid())
991     Вызывает OnlineParty->UpdatePartyMemberData(UserId, PartyIdTmp, DefaultPartyDataNamespace, *PartyMemberData)
994 Иначе
996   Вызывает UE_LOGF(LogParty, Warning, "Party context[%ls] invite join attempt denied for reason [%d]", *Instance, (int32)Result)
```

<a id="sym-542957"></a>

## USocialDebugTools::HandlePartyJoinRequestReceived

Plugins/Online/OnlineFramework/Source/Party/Private/SocialDebugTools.cpp, строка 1004 · function

```
void USocialDebugTools::HandlePartyJoinRequestReceived(const FUniqueNetId & LocalUserId,const FOnlinePartyId & PartyId,const IOnlinePartyPendingJoinRequestInfo & JoinRequestInfo)
```

AST · строки 1004–1019

```
1006 Объявляет — FInstanceContext* Context = GetContextForUser(LocalUserId);
1007 Если (Context)
1009   Объявляет — IOnlinePartyPtr OnlineParty = Context->GetOSS()->GetPartyInterface();
1010   Если (OnlineParty.IsValid())
1012     Объявляет — TArray<IOnlinePartyUserPendingJoinRequestInfoConstRef> JoiningUsers;
1013     Вызывает JoinRequestInfo.GetUsers(JoiningUsers)
1014     Вызывает check(JoiningUsers.IsValidIndex(0))
1015     Вызывает OnlineParty->ApproveJoinRequest(LocalUserId, PartyId, *JoiningUsers[0]->GetUserId(), true)
1016     Завершает вызов без значения
```

<a id="sym-542958"></a>

## USocialManager::FJoinPartyAttempt::FJoinPartyAttempt

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 52 · function

```
USocialManager::FJoinPartyAttempt::FJoinPartyAttempt(const USocialUser * InTargetUser,const FOnlinePartyTypeId & InPartyTypeId,const FName & InJoinMethod,const FOnJoinPartyAttemptComplete & InOnJoinComplete)
```

Границы Ctags · строки 52–57

```
57 Пустое тело функции.
```

<a id="sym-542959"></a>

## USocialManager::FJoinPartyAttempt::ToDebugString

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 59 · function

```
FString USocialManager::FJoinPartyAttempt::ToDebugString() const
```

Границы Ctags · строки 59–67

```
61 Возвращает FString::Printf(TEXT("TargetUser(%s), PartyId(%s), TypeId(%d), TargetUserPlatformId(%s), JoinMethod(%s)"), TargetUser.IsValid() ? *TargetUser->ToDebugString() : TEXT("invalid"), JoinInfo.IsValid() ? *JoinInfo->GetPartyId()->ToDebugString() : TEXT("unknown"), PartyTypeId.GetValue(), *TargetUserPlatformId.ToDebugString(), *JoinMethod.ToString())
```

<a id="sym-542960"></a>

## USocialManager::IsSocialSubsystemEnabled

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 83 · function

```
bool USocialManager::IsSocialSubsystemEnabled(ESocialSubsystem SubsystemType)
```

AST · строки 83–86

```
85 Возвращает GetSocialOss(nullptr, SubsystemType) != nullptr
```

<a id="sym-542961"></a>

## USocialManager::GetSocialOssName

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 88 · function

```
FName USocialManager::GetSocialOssName(ESocialSubsystem SubsystemType)
```

AST · строки 88–95

```
90 Если (IOnlineSubsystem* SocialOSS = GetSocialOss(nullptr, SubsystemType))
92   Возвращает SocialOSS->GetSubsystemName()
94 Возвращает NAME_None
```

<a id="sym-542962"></a>

## USocialManager::GetSocialOssPlatformName

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 97 · function

```
FText USocialManager::GetSocialOssPlatformName(ESocialSubsystem SubsystemType)
```

AST · строки 97–104

```
99 Если (IOnlineSubsystem* SocialOSS = GetSocialOss(nullptr, SubsystemType))
101   Возвращает SocialOSS->GetSocialPlatformName()
103 Возвращает FText::GetEmpty()
```

<a id="sym-542963"></a>

## USocialManager::GetSocialOss

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 106 · function

```
IOnlineSubsystem * USocialManager::GetSocialOss(UWorld * World,ESocialSubsystem SubsystemType)
```

AST · строки 106–132

```
108 Если (SubsystemType == ESocialSubsystem::Primary)
110   Объявляет — IOnlineSubsystem* PrimaryOss = Online::GetSubsystem(World);
111   Если (PrimaryOss && !PrimaryOss->GetSubsystemName().IsEqual(NULL_SUBSYSTEM))
113     Возвращает PrimaryOss
116 Иначе
116   Если (SubsystemType == ESocialSubsystem::Platform)
118     Если (IOnlineSubsystem::IsEnabled(TENCENT_SUBSYSTEM))
120       Возвращает Online::GetSubsystem(World, TENCENT_SUBSYSTEM)
126     Иначе
128       Возвращает IOnlineSubsystem::GetByPlatform()
131 Возвращает nullptr
```

<a id="sym-542964"></a>

## USocialManager::GetLocalUserPlatform

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 134 · function

```
FUserPlatform USocialManager::GetLocalUserPlatform()
```

Возвращает результат IOnlineSubsystem::GetLocalPlatformName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает IOnlineSubsystem::GetLocalPlatformName()
```

<a id="sym-542965"></a>

## USocialManager::USocialManager

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 139 · function

```
USocialManager::USocialManager()
```

AST · строки 139–158

```
140 Инициализирует — : ToolkitClass(USocialToolkit::StaticClass())
142 Если (!IsTemplate())
144   Если (DefaultSubsystems.Num() == 0)
147     Если (IsSocialSubsystemEnabled(ESocialSubsystem::Primary))
149       Вызывает DefaultSubsystems.Add(ESocialSubsystem::Primary)
151       Если (IsSocialSubsystemEnabled(ESocialSubsystem::Platform))
153         Вызывает DefaultSubsystems.Add(ESocialSubsystem::Platform)
```

<a id="sym-542966"></a>

## USocialManager::AddReferencedObjects

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 160 · function

```
void USocialManager::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 160–167

```
162 Вызывает Super::AddReferencedObjects(InThis, Collector)
164 Объявляет — USocialManager& This = *CastChecked<USocialManager>(InThis);
165 Вызывает Collector.AddReferencedObjects(This.JoinedPartiesByTypeId)
166 Вызывает Collector.AddReferencedObjects(This.LeavingPartiesByTypeId)
```

<a id="sym-542967"></a>

## USocialManager::InitSocialManager

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 169 · function

```
void USocialManager::InitSocialManager()
```

AST · строки 169–213

```
171 Если (RegisteredInteractions.Num() == 0)
173   Вызывает RegisterSocialInteractions()
176 Если (FPartyPlatformSessionManager::DoesOssNeedPartySession(GetSocialOssName(ESocialSubsystem::Platform)))
179   Записывает в PartySessionManager значение FPartyPlatformSessionManager::Create(*this)
182 Объявляет — UGameInstance& GameInstance = GetGameInstance();
183 Вызывает GameInstance.OnNotifyPreClientTravel().AddUObject(this, &USocialManager::HandlePreClientTravel)
184 Если (GameInstance.GetGameViewportClient())
186   Вызывает HandleGameViewportInitialized()
188 Иначе
190   Вызывает UGameViewportClient::OnViewportCreated().AddUObject(this, &USocialManager::HandleGameViewportInitialized)
202 Вызывает FCoreUObjectDelegates::PostLoadMapWithWorld.AddUObject(this, &USocialManager::HandleWorldEstablished)
203 Если (UWorld* World = GetWorld())
205   Вызывает HandleWorldEstablished(World)
208 Ветка препроцессора — #if !UE_SERVER && !UE_BUILD_SHIPPING
209   Записывает в SocialDebugTools значение NewObject<USocialDebugTools>(this, GetSocialDebugToolsClass())
210   Вызывает check(SocialDebugTools)
```

<a id="sym-542968"></a>

## USocialManager::ShutdownSocialManager

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 215 · function

```
void USocialManager::ShutdownSocialManager()
```

AST · строки 215–246

```
217 Записывает в bCanCreatePartyObjects значение false
218 Вызывает JoinAttemptsByTypeId.Reset()
221 Объявляет — const auto ShutdownPartiesFunc = [this] (TMap<FOnlinePartyTypeId, TObjectPtr<USocialParty>>& PartiesByTypeId) { for (auto& TypeIdPartyPair : PartiesByTypeId) { for (UPartyMember* PartyMember : TypeIdPartyPair.Value->GetPartyMembers()) { PartyMember->MarkAsGarbage(); } TypeIdPartyPair.Value->MarkAsGarbage(); } PartiesByTypeId.Reset(); };
235 Вызывает ShutdownPartiesFunc(JoinedPartiesByTypeId)
236 Вызывает ShutdownPartiesFunc(LeavingPartiesByTypeId)
238 Если (SocialDebugTools)
240   Вызывает SocialDebugTools->Shutdown()
241   Записывает в SocialDebugTools значение nullptr
245 Записывает в bShutdownPending значение true
```

<a id="sym-542969"></a>

## USocialManager::ShutdownSocialManager::__anon65a5a91c0102

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 223 · function

```
USocialManager::ShutdownSocialManager::__anon65a5a91c0102(TMap<FOnlinePartyTypeId, TObjectPtr<USocialParty>>& PartiesByTypeId)
```

Лямбда AST · строки 223–233

```
222 Захват лямбды — [this]
224 Перебор — for (auto& TypeIdPartyPair : PartiesByTypeId)
226   Перебор — for (UPartyMember* PartyMember : TypeIdPartyPair.Value->GetPartyMembers())
228     Вызывает PartyMember->MarkAsGarbage()
230   Вызывает TypeIdPartyPair.Value->MarkAsGarbage()
232 Вызывает PartiesByTypeId.Reset()
```

<a id="sym-542970"></a>

## USocialManager::GetSocialToolkit

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 248 · function

```
USocialToolkit & USocialManager::GetSocialToolkit(const ULocalPlayer & LocalPlayer) const
```

Границы Ctags · строки 248–262

```
250 Объявляет — USocialToolkit* FoundToolkit = nullptr;
251 Перебор — for (USocialToolkit* Toolkit : SocialToolkits)
253   Если (&LocalPlayer == Toolkit->GetOwningLocalPlayerPtr())
255     Записывает в FoundToolkit значение Toolkit
256     Выходит из ближайшего цикла или switch — break;
260 Вызывает checkf(FoundToolkit, TEXT("No SocialToolkit exists for LocalPlayer [%s]. Should be impossible. Was the LocalPlayer created correctly via UGameInstance::CreateLocalPlayer?"), *LocalPlayer.GetName())
261 Возвращает *FoundToolkit
```

<a id="sym-542971"></a>

## USocialManager::GetSocialToolkit

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 264 · function

```
USocialToolkit * USocialManager::GetSocialToolkit(int32 LocalPlayerNum) const
```

AST · строки 264–274

```
266 Перебор — for (USocialToolkit* Toolkit : SocialToolkits)
268   Если (Toolkit->GetLocalUserNum() == LocalPlayerNum)
270     Возвращает Toolkit
273 Возвращает nullptr
```

<a id="sym-542972"></a>

## USocialManager::GetSocialToolkit

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 276 · function

```
USocialToolkit * USocialManager::GetSocialToolkit(FUniqueNetIdRepl LocalUserId) const
```

AST · строки 276–287

```
278 Перебор — for (USocialToolkit* Toolkit : SocialToolkits)
280   Объявляет — const ULocalPlayer* LocalPlayer = Toolkit->GetOwningLocalPlayerPtr();
281   Если (LocalPlayer && LocalPlayer->GetPreferredUniqueNetId() == LocalUserId)
283     Возвращает Toolkit
286 Возвращает nullptr
```

<a id="sym-542973"></a>

## USocialManager::GetSocialDebugToolsClass

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 289 · function

```
TSubclassOf<USocialDebugTools> USocialManager::GetSocialDebugToolsClass() const
```

Возвращает результат USocialDebugTools::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает USocialDebugTools::StaticClass()
```

<a id="sym-542974"></a>

## USocialManager::GetFirstLocalUserToolkit

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 294 · function

```
USocialToolkit * USocialManager::GetFirstLocalUserToolkit() const
```

AST · строки 294–301

```
296 Если (SocialToolkits.Num() > 0)
298   Возвращает SocialToolkits[0]
300 Возвращает nullptr
```

<a id="sym-542975"></a>

## USocialManager::GetFirstLocalUserId

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 303 · function

```
FUniqueNetIdRepl USocialManager::GetFirstLocalUserId(ESocialSubsystem SubsystemType) const
```

AST · строки 303–310

```
305 Если (SocialToolkits.Num() > 0)
307   Возвращает SocialToolkits[0]->GetLocalUserNetId(SubsystemType)
309 Возвращает FUniqueNetIdRepl()
```

<a id="sym-542976"></a>

## USocialManager::IsLocalUser

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 313 · function

```
bool USocialManager::IsLocalUser(const FUniqueNetIdRepl & LocalUserId,ESocialSubsystem SubsystemType) const
```

AST · строки 313–324

```
315 Перебор — for(USocialToolkit* SocialToolkit : SocialToolkits)
317   Если (SocialToolkit->GetLocalUserNetId(SubsystemType) == LocalUserId)
319     Возвращает true
323 Возвращает false
```

<a id="sym-542977"></a>

## USocialManager::GetFirstLocalUserNum

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 326 · function

```
int32 USocialManager::GetFirstLocalUserNum() const
```

AST · строки 326–333

```
328 Если (SocialToolkits.Num() > 0)
330   Возвращает SocialToolkits[0]->GetLocalUserNum()
332 Возвращает 0
```

<a id="sym-542978"></a>

## USocialManager::CreateParty

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 335 · function

```
void USocialManager::CreateParty(const FOnlinePartyTypeId & PartyTypeId,const FPartyConfiguration & PartyConfig,const FOnCreatePartyAttemptComplete & OnCreatePartyComplete)
```

AST · строки 335–357

```
337 Если (const USocialParty* ExistingParty = GetPartyInternal(PartyTypeId, true))
339   Вызывает UE_LOGF(LogParty, Warning, "Existing party [%ls] of type [%d] found when trying to create a new one. Cannot create new one until the existing one has been left.", *ExistingParty->GetPartyId().ToDebugString(), PartyTypeId.GetValue())
340   Вызывает OnCreatePartyComplete.ExecuteIfBound(ECreatePartyCompletionResult::AlreadyInPartyOfSpecifiedType)
342 Иначе
345   Объявляет — FUniqueNetIdRepl PrimaryLocalUserId = GetFirstLocalUserId(ESocialSubsystem::Primary);
346   Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterface(GetWorld());
347   Если (PartyInterface.IsValid() && PrimaryLocalUserId.IsValid())
349     Вызывает PartyInterface->CreateParty(*PrimaryLocalUserId, PartyTypeId, PartyConfig, FOnCreatePartyComplete::CreateUObject(this, &USocialManager::HandleCreatePartyComplete, PartyTypeId, OnCreatePartyComplete))
351   Иначе
353     Вызывает UE_LOGF(LogParty, Warning, "Cannot create party of type [%d] - PartyInterface.IsValid=%ls PrimaryLocalUserId.IsValid=%ls primary OSS [%ls]", PartyTypeId.GetValue(), *LexToString(PartyInterface.IsValid()), *LexToString(PrimaryLocalUserId.IsValid()), *GetSocialOssName(ESocialSubsystem::Primary).ToString())
354     Вызывает OnCreatePartyComplete.ExecuteIfBound(ECreatePartyCompletionResult::UnknownClientFailure)
```

<a id="sym-542979"></a>

## USocialManager::CreatePersistentParty

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 359 · function

```
void USocialManager::CreatePersistentParty(const FOnCreatePartyAttemptComplete & OnCreatePartyComplete)
```

AST · строки 359–377

```
361 Вызывает UE_LOGF(LogParty, Log, "Attempting to create new persistent party")
365 Записывает в bCreatingPersistentParty значение true
368 Объявляет — FPartyConfiguration InitialPersistentPartyConfig;
369 Записывает в InitialPersistentPartyConfig.JoinRequestAction значение EJoinRequestAction::Manual
370 Записывает в InitialPersistentPartyConfig.bIsAcceptingMembers значение false
371 Записывает в InitialPersistentPartyConfig.bShouldRemoveOnDisconnection значение true
372 Записывает в InitialPersistentPartyConfig.PresencePermissions значение PartySystemPermissions::EPermissionType::Noone
373 Записывает в InitialPersistentPartyConfig.InvitePermissions значение PartySystemPermissions::EPermissionType::Noone
374 Записывает в InitialPersistentPartyConfig.MaxMembers значение USocialSettings::GetDefaultMaxPartySize()
376 Вызывает CreateParty(IOnlinePartySystem::GetPrimaryPartyTypeId(), InitialPersistentPartyConfig, FOnCreatePartyAttemptComplete::CreateUObject(this, &USocialManager::OnCreatePersistentPartyCompleteInternal, OnCreatePartyComplete))
```

<a id="sym-542980"></a>

## USocialManager::OnCreatePersistentPartyCompleteInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 379 · function

```
void USocialManager::OnCreatePersistentPartyCompleteInternal(ECreatePartyCompletionResult Result,FOnCreatePartyAttemptComplete OnCreatePartyComplete)
```

AST · строки 379–418

```
381 Вызывает ABORT_DURING_SHUTDOWN()
383 Записывает в bCreatingPersistentParty значение false
386 Вызывает OnCreatePartyComplete.ExecuteIfBound(Result)
390 Если (FJoinPartyAttempt* JoinAttempt = JoinAttemptsByTypeId.Find(IOnlinePartySystem::GetPrimaryPartyTypeId()))
392   Вызывает JoinAttempt->ActionTimeTracker.CompleteStep(FJoinPartyAttempt::Step_WaitForPersistentPartyCreation)
394   Если (Result == ECreatePartyCompletionResult::Succeeded)
396     Если (USocialParty* ExistingParty = GetPartyInternal(IOnlinePartySystem::GetPrimaryPartyTypeId(), true))
399       Вызывает JoinAttempt->ActionTimeTracker.BeginStep(FJoinPartyAttempt::Step_LeaveCurrentParty)
401       Если (!ExistingParty->IsCurrentlyLeaving())
403         Вызывает ExistingParty->LeaveParty(USocialParty::FOnLeavePartyAttemptComplete::CreateUObject(this, &USocialManager::HandleLeavePartyForJoinComplete, ExistingParty))
406     Иначе
409       Вызывает JoinPartyInternal(*JoinAttempt)
412   Иначе
415     Вызывает JoinPartyInternal(*JoinAttempt)
```

<a id="sym-542981"></a>

## USocialManager::RegisterSocialInteractions

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 420 · function

```
void USocialManager::RegisterSocialInteractions()
```

AST · строки 420–444

```
423 Вызывает RegisterInteraction<FSocialInteraction_JoinParty>()
424 Вызывает RegisterInteraction<FSocialInteraction_RequestToJoinParty>()
425 Вызывает RegisterInteraction<FSocialInteraction_AcceptJoinRequest>()
426 Вызывает RegisterInteraction<FSocialInteraction_DismissJoinRequest>()
427 Вызывает RegisterInteraction<FSocialInteraction_InviteToParty>()
428 Вызывает RegisterInteraction<FSocialInteraction_AcceptPartyInvite>()
429 Вызывает RegisterInteraction<FSocialInteraction_RejectPartyInvite>()
430 Вызывает RegisterInteraction<FSocialInteraction_PromoteToPartyLeader>()
431 Вызывает RegisterInteraction<FSocialInteraction_KickPartyMember>()
432 Вызывает RegisterInteraction<FSocialInteraction_LeaveParty>()
435 Вызывает RegisterInteraction<FSocialInteraction_AddFriend>()
436 Вызывает RegisterInteraction<FSocialInteraction_AddPlatformFriend>()
437 Вызывает RegisterInteraction<FSocialInteraction_AcceptFriendInvite>()
438 Вызывает RegisterInteraction<FSocialInteraction_RejectFriendInvite>()
439 Вызывает RegisterInteraction<FSocialInteraction_PrivateMessage>()
440 Вызывает RegisterInteraction<FSocialInteraction_RemoveFriend>()
441 Вызывает RegisterInteraction<FSocialInteraction_Block>()
442 Вызывает RegisterInteraction<FSocialInteraction_Unblock>()
443 Вызывает RegisterInteraction<FSocialInteraction_ShowPlatformProfile>()
```

<a id="sym-542982"></a>

## USocialManager::ValidateJoinAttempt

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 446 · function

```
FJoinPartyResult USocialManager::ValidateJoinAttempt(const FOnlinePartyTypeId & PartyTypeId) const
```

AST · строки 446–469

```
448 Вызывает UE_LOGF(LogParty, VeryVerbose, "Validating join attempt of party of type [%d]", PartyTypeId.GetValue())
450 Объявляет — FJoinPartyResult ValidationResult;
452 Объявляет — IOnlinePartyPtr PartyInterface = Online::GetPartyInterface(GetWorld());
453 Если (!PartyInterface.IsValid())
455   Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::OssUnavailable)
457 Иначе
457   Если (JoinAttemptsByTypeId.Contains(PartyTypeId))
461     Возвращает EJoinPartyCompletionResult::AlreadyJoiningParty
463   Иначе
463     Если (!GetPartyClassForType(PartyTypeId))
465       Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::MissingPartyClassForTypeId)
468 Возвращает ValidationResult
```

<a id="sym-542983"></a>

## USocialManager::ValidateJoinTarget

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 471 · function

```
FJoinPartyResult USocialManager::ValidateJoinTarget(const USocialUser & UserToJoin,const FOnlinePartyTypeId & PartyTypeId) const
```

Возвращает результат ValidateJoinTarget с аргументами UserToJoin, PartyTypeId, FValidateJoinTargetOptions{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 471–474

```
473 Возвращает ValidateJoinTarget(UserToJoin, PartyTypeId, FValidateJoinTargetOptions{})
```

<a id="sym-542984"></a>

## USocialManager::ShouldReadPresenceFromOnlineServices

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 476 · function

```
bool USocialManager::ShouldReadPresenceFromOnlineServices()
```

AST · строки 476–485

```
478 Объявляет — static const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("onlineframework.party.shouldreadpresencefromonlineservices"));
479 Если (CVar)
481   Возвращает CVar->GetBool()
484 Возвращает false
```

<a id="sym-542985"></a>

## USocialManager::GetPresenceFrameworkInstance

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 487 · function

```
FName USocialManager::GetPresenceFrameworkInstance()
```

AST · строки 487–490

```
489 Возвращает GetDefault<USocialManager>()->PresenceFrameworkInstance
```

<a id="sym-542986"></a>

## USocialManager::GetPresenceFrameworkAdapterInstance

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 492 · function

```
FName USocialManager::GetPresenceFrameworkAdapterInstance()
```

AST · строки 492–495

```
494 Возвращает GetDefault<USocialManager>()->PresenceFrameworkAdapterInstance
```

<a id="sym-542987"></a>

## USocialManager::ValidateJoinTarget

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 497 · function

```
FJoinPartyResult USocialManager::ValidateJoinTarget(const USocialUser & UserToJoin,const FOnlinePartyTypeId & PartyTypeId,bool bCheckPlatformSession) const
```

Возвращает результат ValidateJoinTarget с аргументами UserToJoin, PartyTypeId, FValidateJoinTargetOptions{ .bCheckPlatformSession = bCheckPlatformSession }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает ValidateJoinTarget(UserToJoin, PartyTypeId, FValidateJoinTargetOptions{ .bCheckPlatformSession = bCheckPlatformSession })
```

<a id="sym-542988"></a>

## USocialManager::ValidateJoinTarget

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 502 · function

```
FJoinPartyResult USocialManager::ValidateJoinTarget(const USocialUser & UserToJoin,const FOnlinePartyTypeId & PartyTypeId,const FValidateJoinTargetOptions & ValidateOptions) const
```

AST · строки 502–596

```
504 Вызывает UE_LOGF(LogParty, VeryVerbose, "Validating user [%ls] as join target of party type [%d]", *UserToJoin.ToDebugString(), PartyTypeId.GetValue())
506 Объявляет — FJoinPartyResult PartyTypeValidation = ValidateJoinAttempt(PartyTypeId);
507 Если (!PartyTypeValidation.WasSuccessful())
510   Возвращает PartyTypeValidation
512 Иначе
512   Если (!UserToJoin.GetOwningToolkit().IsOwnerLoggedIn())
514     Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::NotLoggedIn)
516   Иначе
516     Если ((ShouldReadPresenceFromOnlineServices() ? UserToJoin.GetOnlineStatusV2() == UE::Online::EUserPresenceStatus::Away : UserToJoin.GetOnlineStatus() == EOnlinePresenceState::Away) && // Away indicates they do not want to be joined (!CanAcceptInvitationsFromAwayUsers() || !UserToJoin.HasSentPartyInvite(PartyTypeId)))
519       Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::TargetUserAway)
521     Иначе
521       Если (UserToJoin.GetPartyMember(PartyTypeId))
523         Возвращает EJoinPartyCompletionResult::AlreadyInParty
525       Иначе
525         Если (UserToJoin.IsBlocked())
527           Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::TargetUserBlocked)
529         Иначе
531           Объявляет — TSharedPtr<const IOnlinePartyJoinInfo> JoinInfo = UserToJoin.GetPartyJoinInfo(PartyTypeId);
532           Если (JoinInfo.IsValid())
534             Если (!JoinInfo->IsValid())
536               Возвращает EJoinPartyCompletionResult::JoinInfoInvalid
538             Иначе
538               Если (!JoinInfo->IsAcceptingMembers())
540                 Объявляет — FPartyJoinDenialReason DenialReason = JoinInfo->GetNotAcceptingReason();
541                 Если (DenialReason.GetReason() != EPartyJoinDenialReason::PartyPrivate || !UserToJoin.HasSentPartyInvite(PartyTypeId))
543                   Возвращает DenialReason
547           Иначе
547             Если (UserToJoin.IsFriend(ESocialSubsystem::Platform))
549               Объявляет — ECrossplayPreference Preference = GetCrossplayPreference();
550               Если (UserToJoin.GetCurrentPlatform().IsCrossplayWithLocalPlatform() && OptedOutOfCrossplay(Preference))
552                 Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::JoinerCrossplayRestricted)
554               Если (const FOnlineUserPresence* PlatformPresence = UserToJoin.GetFriendPresenceInfo(ESocialSubsystem::Platform))
556                 Если (!PlatformPresence->bIsPlayingThisGame)
558                   Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::TargetUserPlayingDifferentGame)
560                 Иначе
560                   Если (!UserToJoin.HasSentPartyInvite(PartyTypeId))
562                     Если (!PlatformPresence->bIsJoinable)
564                       Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::TargetUserUnjoinable)
566                     Иначе
566                       Если (!PlatformPresence->SessionId.IsValid() || !PlatformPresence->SessionId->IsValid())
568                         Если (ValidateOptions.bCheckPlatformSession)
570                           Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::TargetUserMissingPlatformSession)
572                         Иначе
574                           Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::PartyPrivate)
579               Иначе
581                 Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::TargetUserMissingPresence)
584             Иначе
584               Если (!UserToJoin.IsPlayingThisGame())
586                 Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::TargetUserPlayingDifferentGame)
588               Иначе
591                 Возвращает FPartyJoinDenialReason(EPartyJoinDenialReason::PartyPrivate)
595 Возвращает FJoinPartyResult()
```

<a id="sym-542989"></a>

## USocialManager::CanAcceptInvitationsFromAwayUsers

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 598 · function

```
bool USocialManager::CanAcceptInvitationsFromAwayUsers() const
```

AST · строки 598–601

```
600 Возвращает bAcceptInvitationsFromAwayUsers
```

<a id="sym-542990"></a>

## USocialManager::JoinParty

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 603 · function

```
void USocialManager::JoinParty(const USocialUser & UserToJoin,const FOnlinePartyTypeId & PartyTypeId,const FOnJoinPartyAttemptComplete & OnJoinPartyComplete,const FName & JoinMethod)
```

AST · строки 603–647

```
605 Вызывает UE_LOGF(LogParty, Log, "Attempting to join user [%ls]'s party of type [%d] by [%ls]", *UserToJoin.ToDebugString(), PartyTypeId.GetValue(), *JoinMethod.ToString())
607 Объявляет — FJoinPartyAttempt NewAttempt(&UserToJoin, PartyTypeId, JoinMethod, OnJoinPartyComplete);
608 Записывает в NewAttempt.AnalyticsContext значение UserToJoin.GetAnalyticsContext()
609 Объявляет — FJoinPartyResult ValidationResult = ValidateJoinTarget(UserToJoin, PartyTypeId, FValidateJoinTargetOptions{});
610 Объявляет — bool bFailed = false;
611 Если (ValidationResult.WasSuccessful())
613   Объявляет — FJoinPartyAttempt& JoinAttempt = JoinAttemptsByTypeId.Add(PartyTypeId, NewAttempt);
615   Записывает в JoinAttempt.JoinInfo значение UserToJoin.GetPartyJoinInfo(PartyTypeId)
616   Если (JoinAttempt.JoinInfo.IsValid())
618     Вызывает QueryPartyJoinabilityInternal(JoinAttempt)
620   Иначе
620     Если (PartySessionManager)
622       Вызывает JoinAttempt.ActionTimeTracker.BeginStep(FJoinPartyAttempt::Step_FindPlatformSession)
623       Вызывает PartySessionManager->FindSession(UserToJoin, FPartyPlatformSessionManager::FOnFindSessionAttemptComplete::CreateUObject(this, &USocialManager::HandleFindSessionForJoinComplete, PartyTypeId))
625     Иначе
627       Записывает в bFailed значение true
628       Записывает в ValidationResult значение FJoinPartyResult(EJoinPartyCompletionResult::UnknownClientFailure)
629       Вызывает JoinAttemptsByTypeId.Remove(PartyTypeId)
632 Иначе
634   Записывает в bFailed значение true
636 Если (bFailed)
638   Если (UE::OnlineFramework::CVars::bAssignPartyJoinInfoOnPartyJoinFailure)
640     Записывает в NewAttempt.JoinInfo значение UserToJoin.GetPartyJoinInfo(PartyTypeId)
644   Вызывает OnJoinPartyAttemptCompleteInternal(NewAttempt, ValidationResult)
645   Вызывает NewAttempt.OnJoinComplete.ExecuteIfBound(ValidationResult)
```

<a id="sym-542991"></a>

## USocialManager::NotifyPartyInitialized

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 649 · function

```
void USocialManager::NotifyPartyInitialized(USocialParty & Party)
```

AST · строки 649–653

```
652 Вызывает OnPartyJoined().Broadcast(Party)
```

<a id="sym-542992"></a>

## USocialManager::IsPartyJoinInProgress

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 655 · function

```
bool USocialManager::IsPartyJoinInProgress(const FOnlinePartyTypeId & TypeId) const
```

Возвращает результат JoinAttemptsByTypeId.Contains с аргументами TypeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает JoinAttemptsByTypeId.Contains(TypeId)
```

<a id="sym-542993"></a>

## USocialManager::IsPersistentPartyJoinInProgress

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 660 · function

```
bool USocialManager::IsPersistentPartyJoinInProgress() const
```

AST · строки 660–663

```
662 Возвращает IsPartyJoinInProgress(IOnlinePartySystem::GetPrimaryPartyTypeId())
```

<a id="sym-542994"></a>

## USocialManager::FillOutJoinRequestData

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 665 · function

```
void USocialManager::FillOutJoinRequestData(const FOnlinePartyId & TargetParty,FOnlinePartyData & OutJoinRequestData) const
```

AST · строки 665–674

```
667 Объявляет — ECrossplayPreference Preference = GetCrossplayPreference();
668 Если (Preference != ECrossplayPreference::NoSelection)
670   Объявляет — FVariantData CrossplayPreferenceVal;
671   Вызывает CrossplayPreferenceVal.SetValue((int32)Preference)
672   Вызывает OutJoinRequestData.SetAttribute(TEXT("CrossplayPreference"), CrossplayPreferenceVal)
```

<a id="sym-542995"></a>

## USocialManager::GetPartyClassForType

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 676 · function

```
TSubclassOf<USocialParty> USocialManager::GetPartyClassForType(const FOnlinePartyTypeId & PartyTypeId) const
```

Возвращает результат USocialParty::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 676–679

```
678 Возвращает USocialParty::StaticClass()
```

<a id="sym-542996"></a>

## USocialManager::OnJoinPartyAttemptCompleteInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 681 · function

```
void USocialManager::OnJoinPartyAttemptCompleteInternal(const FJoinPartyAttempt & JoinAttemptInfo,const FJoinPartyResult & Result)
```

AST · строки 681–684

```
683 Вызывает UE_LOGF(LogParty, Log, "JoinPartyAttempt [%ls] completed with result [%ls] and reason [%ls]", *JoinAttemptInfo.ToDebugString(), ToString(Result.GetResult()), ToString(Result.GetDenialReason().GetReason()))
```

<a id="sym-542997"></a>

## USocialManager::OnToolkitCreatedInternal

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 686 · function

```
void USocialManager::OnToolkitCreatedInternal(USocialToolkit & NewToolkit)
```

AST · строки 686–689

```
688 Вызывает OnSocialToolkitCreated().Broadcast(NewToolkit)
```

<a id="sym-542998"></a>

## USocialManager::CanCreateNewPartyObjects

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 691 · function

```
bool USocialManager::CanCreateNewPartyObjects() const
```

AST · строки 691–695

```
694 Возвращает GetWorld() != nullptr
```

<a id="sym-542999"></a>

## USocialManager::GetCrossplayPreference

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 697 · function

```
ECrossplayPreference USocialManager::GetCrossplayPreference() const
```

AST · строки 697–700

```
699 Возвращает ECrossplayPreference::NoSelection
```

<a id="sym-543000"></a>

## USocialManager::RefreshCanCreatePartyObjects

Plugins/Online/OnlineFramework/Source/Party/Private/SocialManager.cpp, строка 702 · function

```
void USocialManager::RefreshCanCreatePartyObjects()
```

AST · строки 702–728

```
704 Объявляет — const bool bCanNowCreate = CanCreateNewPartyObjects();
705 Если (bCanNowCreate != bCanCreatePartyObjects)
707   Записывает в bCanCreatePartyObjects значение bCanNowCreate
708   Если (bCanNowCreate && JoinAttemptsByTypeId.Num() > 0)
711     Объявляет — auto JoinAttemptsCopy = JoinAttemptsByTypeId;
712     Перебор — for (auto& TypeIdJoinAttemptPair : JoinAttemptsCopy)
714       Объявляет — FJoinPartyAttempt& JoinAttempt = TypeIdJoinAttemptPair.Value;
715       Если (JoinAttempt.ActionTimeTracker.GetCurrentStepName() == FJoinPartyAttempt::Step_DeferredPartyCreation && ensure(JoinAttempt.JoinInfo.IsValid()))
717         Вызывает JoinAttempt.ActionTimeTracker.CompleteStep(FJoinPartyAttempt::Step_DeferredPartyCreation)
718         Объявляет — FJoinPartyResult JoinResult = EJoinPartyCompletionResult::Succeeded;
719         Если (!EstablishNewParty(*GetFirstLocalUserId(ESocialSubsystem::Primary), *JoinAttempt.JoinInfo->GetPartyId(), JoinAttempt.JoinInfo->GetPartyTypeId()))
721           Записывает в JoinResult значение EJoinPartyCompletionResult::UnknownClientFailure
723         Вызывает FinishJoinPartyAttempt(JoinAttempt, JoinResult)
```

