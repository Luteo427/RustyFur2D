# Записи 611001–612000

[По модулям](README.md) · [Предыдущий том](symbols-0611.md) · [Следующий том](symbols-0613.md)

<a id="sym-611001"></a>

## FGameFeaturePluginState_Mounting::TransitionOut

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2980 · function

```
void FGameFeaturePluginState_Mounting::TransitionOut(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 2980–2992

```
2982 Если (Result.HasError())
2984   Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorMounting, Result)
2986 Иначе
2988   Операция — static_assert(UE::GameFeatures::NextStateTowardsTerminal[EGameFeaturePluginState::Mounting] == EGameFeaturePluginState::WaitingForDependencies);
2989   Операция — static_assert(UE::GameFeatures::NextStateTowardsActive[EGameFeaturePluginState::Mounting] == EGameFeaturePluginState::WaitingForDependencies);
2990   Вызывает StateStatus.SetTransition(EGameFeaturePluginState::WaitingForDependencies)
```

<a id="sym-611002"></a>

## FGameFeaturePluginState_Mounting::EndState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 2994 · function

```
void FGameFeaturePluginState_Mounting::EndState()
```

AST · строки 2994–3003

```
2996 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Mounting_EndState)
2997 Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.RemoveAll(this)
2998 Если (PakFileMountedDelegateHandle.IsValid())
3000   Вызывает FCoreDelegates::GetOnPakFileMounted2().RemoveAll(this)
3001   Вызывает PakFileMountedDelegateHandle.Reset()
```

<a id="sym-611003"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3005 · prototype

```
ENUM_CLASS_FLAGS(FGameFeaturePluginState_Mounting::ESubState)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-611004"></a>

## FWaitingForDependenciesTransitionPolicy::GetPluginDependencyStateMachines

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3010 · function

```
bool FWaitingForDependenciesTransitionPolicy::GetPluginDependencyStateMachines(const FGameFeaturePluginStateMachineProperties & InStateProperties,TArray<UGameFeaturePluginStateMachine * > & OutDependencyMachines)
```

AST · строки 3010–3016

```
3012 Объявляет — UGameFeaturesSubsystem& GameFeaturesSubsystem = UGameFeaturesSubsystem::Get();
3014 Возвращает GameFeaturesSubsystem.FindOrCreatePluginDependencyStateMachines( InStateProperties.PluginIdentifier.GetFullPluginURL(), InStateProperties, OutDependencyMachines)
```

<a id="sym-611005"></a>

## FWaitingForDependenciesTransitionPolicy::GetDependencyStateRange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3018 · function

```
FGameFeaturePluginStateRange FWaitingForDependenciesTransitionPolicy::GetDependencyStateRange()
```

Возвращает результат FGameFeaturePluginStateRange с аргументами EGameFeaturePluginState::Registered, EGameFeaturePluginState::Active. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3018–3021

```
3020 Возвращает FGameFeaturePluginStateRange(EGameFeaturePluginState::Registered, EGameFeaturePluginState::Active)
```

<a id="sym-611006"></a>

## FWaitingForDependenciesTransitionPolicy::GetTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3023 · function

```
EGameFeaturePluginState FWaitingForDependenciesTransitionPolicy::GetTransitionState()
```

AST · строки 3023–3026

```
3025 Возвращает UE::GameFeatures::CVarEnableAssetStreaming.GetValueOnGameThread() ? EGameFeaturePluginState::AssetDependencyStreaming : EGameFeaturePluginState::Registering
```

<a id="sym-611007"></a>

## FWaitingForDependenciesTransitionPolicy::GetErrorState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3028 · function

```
EGameFeaturePluginState FWaitingForDependenciesTransitionPolicy::GetErrorState()
```

AST · строки 3028–3031

```
3030 Возвращает EGameFeaturePluginState::ErrorWaitingForDependencies
```

<a id="sym-611008"></a>

## FWaitingForDependenciesTransitionPolicy::ExcludeDepedenciesFromBatchProcessing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3033 · function

```
bool FWaitingForDependenciesTransitionPolicy::ExcludeDepedenciesFromBatchProcessing()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3033–3036

```
3035 Возвращает false
```

<a id="sym-611009"></a>

## FWaitingForDependenciesTransitionPolicy::ShouldWaitForDependencies

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3038 · function

```
bool FWaitingForDependenciesTransitionPolicy::ShouldWaitForDependencies()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3038–3041

```
3040 Возвращает true
```

<a id="sym-611010"></a>

## FGameFeaturePluginState_AssetDependencyStreamOut::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3054 · function

```
void FGameFeaturePluginState_AssetDependencyStreamOut::BeginState()
```

AST · строки 3054–3065

```
3056 Если (StateProperties.GetPluginProtocol() != EGameFeaturePluginProtocol::InstallBundle)
3058   Завершает вызов без значения
3061 Объявляет — const FInstallBundlePluginProtocolMetaData& MetaData = StateProperties.ProtocolMetadata.GetSubtype<FInstallBundlePluginProtocolMetaData>();
3063 Вызывает UE::GameFeatures::GFPSharedInstallTracker.Release( StateProperties.PluginName, UE::GameFeatures::EGFPInstallLevel::AssetStream, MetaData.InstallBundlesWithAssetDependencies)
```

<a id="sym-611011"></a>

## FGameFeaturePluginState_AssetDependencyStreamOut::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3067 · function

```
void FGameFeaturePluginState_AssetDependencyStreamOut::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 3067–3072

```
3069 Операция — static_assert(UE::GameFeatures::NextStateTowardsActive[EGameFeaturePluginState::AssetDependencyStreamOut] == EGameFeaturePluginState::Unmounting);
3070 Операция — static_assert(UE::GameFeatures::NextStateTowardsTerminal[EGameFeaturePluginState::AssetDependencyStreamOut] == EGameFeaturePluginState::Unmounting);
3071 Вызывает StateStatus.SetTransition(EGameFeaturePluginState::Unmounting)
```

<a id="sym-611012"></a>

## FGameFeaturePluginState_AssetDependencyStreaming::~FGameFeaturePluginState_AssetDependencyStreaming

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3087 · function

```
FGameFeaturePluginState_AssetDependencyStreaming::~FGameFeaturePluginState_AssetDependencyStreaming()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3087–3090

```
3089 Вызывает Cleanup()
```

<a id="sym-611013"></a>

## FGameFeaturePluginState_AssetDependencyStreaming::Cleanup

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3112 · function

```
void FGameFeaturePluginState_AssetDependencyStreaming::Cleanup()
```

AST · строки 3112–3126

```
3114 Записывает в Result значение MakeValue()
3115 Записывает в bComplete значение false
3117 Если (IoStoreOnDemandContext)
3119   Перебор — for (UE::IoStore::FOnDemandInstallRequest& Request : IoStoreOnDemandContext->InstallRequests)
3121     Вызывает Request.Cancel()
3123   Записывает в IoStoreOnDemandContext->bStateValid значение false
3124   Записывает в IoStoreOnDemandContext значение nullptr
```

<a id="sym-611014"></a>

## FGameFeaturePluginState_AssetDependencyStreaming::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3128 · function

```
void FGameFeaturePluginState_AssetDependencyStreaming::BeginState()
```

AST · строки 3128–3263

```
3130 Вызывает Cleanup()
3131 Ветка препроцессора — #if !UE_BUILD_SHIPPING
3132   Если (UE::GameFeatures::ShouldDebugGFP(StateProperties.PluginName))
3134     Объявляет — static int32 I = 0;
3135     Операция — ++I
3138 Если (StateProperties.GetPluginProtocol() != EGameFeaturePluginProtocol::InstallBundle)
3140   Записывает в bComplete значение true
3141   Завершает вызов без значения
3144 Объявляет — const FInstallBundlePluginProtocolMetaData& MetaData = StateProperties.ProtocolMetadata.GetSubtype<FInstallBundlePluginProtocolMetaData>();
3146 Если (MetaData.InstallBundlesWithAssetDependencies.IsEmpty())
3148   Записывает в bComplete значение true
3149   Завершает вызов без значения
3152 Объявляет — UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore();
3153 Если (!IoStore)
3155   Записывает в Result значение GetErrorResult(TEXT("IoStoreOnDemand.ModuleNotFound"))
3156   Завершает вызов без значения
3159 Объявляет — TValueOrError<TArray<EStreamingAssetInstallMode>, FString> MaybeInstallModes = UGameFeaturesSubsystem::Get().GetPolicy().GetStreamingAssetInstallModes( StateProperties.PluginIdentifier.GetFullPluginURL(), MetaData.InstallBundlesWithAssetDependencies);
3163 Если (MaybeInstallModes.HasError())
3165   Записывает в Result значение GetErrorResult(TEXT("IoStoreOnDemand.InstallMode"), MaybeInstallModes.GetError())
3166   Завершает вызов без значения
3169 Объявляет — const FInstallBundlePluginProtocolOptions& Options = StateProperties.ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>();
3171 Вызывает UE::GameFeatures::GFPSharedInstallTracker.AddBundleRefs( StateProperties.PluginName, UE::GameFeatures::EGFPInstallLevel::AssetStream, MetaData.InstallBundlesWithAssetDependencies)
3174 Записывает в IoStoreOnDemandContext значение MakeShared<FIoStoreOnDemandContext>()
3175 Записывает в IoStoreOnDemandContext->PendingInstalls значение MetaData.InstallBundlesWithAssetDependencies.Num()
3176 Вызывает IoStoreOnDemandContext->Progress.Reserve(MetaData.InstallBundlesWithAssetDependencies.Num())
3178 Объявляет — const TArray<EStreamingAssetInstallMode>& InstallModes = MaybeInstallModes.GetValue();
3179 Перебор — for (int i = 0; const FName InstallBundle : MetaData.InstallBundlesWithAssetDependencies)
3181   Вызывает IoStoreOnDemandContext->Progress.Emplace(FIoStoreOnDemandProgress{InstallBundle})
3183   Объявляет — const EStreamingAssetInstallMode InstallMode = InstallModes[i++];
3185   Объявляет — UE::IoStore::FOnDemandInstallArgs InstallArgs;
3186   Записывает в InstallArgs.MountId значение InstallBundle.ToString()
3187   Если (InstallMode == EStreamingAssetInstallMode::GfpRequiredOnly)
3189     Вызывает InstallArgs.TagSets.Emplace(TEXTVIEW("required"))
3190     Вызывает InstallArgs.TagSets.Emplace(StateProperties.PluginName)
3192   Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::InstallSoftReferences
3193   Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::CallbackOnGameThread
3194   Если (Options.bDoNotDownload && !UE::GameFeatures::CVarForceGFPIADDownload.GetValueOnGameThread())
3196     Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::DoNotDownload
3198   Если (UE::GameFeatures::CVarAllowMissingOnDemandDependencies.GetValueOnGameThread())
3200     Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::AllowMissingDependencies
3203   Записывает в InstallArgs.DebugName значение StateProperties.PluginName
3205   Записывает в InstallArgs.ContentHandle значение UE::GameFeatures::GFPSharedInstallTracker.AddOnDemandContentHandle( InstallBundle, UE::GameFeatures::EGFPInstallLevel::AssetStream)
3208   Вызывает IoStoreOnDemandContext->InstallRequests.Add(IoStore->Install(MoveTemp(InstallArgs), // On Complete [this, LambdaOnDemandContext = IoStoreOnDemandContext, DebugName = InstallArgs.DebugName](const UE::IoStore::FOnDemandInstallResult& OnDemandInstallResult) { if (!LambdaOnDemandContext->bStateValid) { // Owning state got cleaned up, bail return; } if (!OnDemandInstallResult.IsOk() && !Result.HasError()) { const FText ErrorMessage = OnDemandInstallResult.Error.GetValue().GetErrorMessage(); FString ErrorCode = FString(OnDemandInstallResult.Error.GetValue().GetModuleIdAndErrorCodeString()); ErrorCode.ReplaceCharInline(TEXT(' '), TEXT('_'), ESearchCase::CaseSensitive); Result = GetErrorResult(TEXT("IoStoreOnDemand.OnComplete."), ErrorCode, ErrorMessage); UE_LOGFMT(LogGameFeatures, Error, "Failed to install request {DebugName} due to error {Error}", ("DebugName", DebugName), ("Error", Result.GetError())); TryCancelState(); } --IoStoreOnDemandContext->PendingInstalls; if (IoStoreOnDemandContext->PendingInstalls == 0) { bComplete = true; UpdateStateMachineImmediate(); } }, // On Progress [this, LambdaOnDemandContext = IoStoreOnDemandContext, InstallBundle](const UE::IoStore::FOnDemandInstallProgress& Progress) { if (!LambdaOnDemandContext->bStateValid) { // Owning state got cleaned up, bail return; } FIoStoreOnDemandProgress* MyProgress = Algo::FindBy( LambdaOnDemandContext->Progress, InstallBundle, &FIoStoreOnDemandProgress::InstallBundle); check(MyProgress); MyProgress->Progress = Progress; const UE::IoStore::FOnDemandInstallProgress SumProgress = Algo::TransformAccumulate( LambdaOnDemandContext->Progress, &FIoStoreOnDemandProgress::Progress, UE::IoStore::FOnDemandInstallProgress(), &UE::IoStore::FOnDemandInstallProgress::Combine); const float OverallProgress = SumProgress.GetRelativeProgress(); StateProperties.StateProgress = OverallProgress; }))
```

<a id="sym-611015"></a>

## FGameFeaturePluginState_AssetDependencyStreaming::BeginState::__anon821baa5f1402

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3211 · function

```
FGameFeaturePluginState_AssetDependencyStreaming::BeginState::__anon821baa5f1402(const UE::IoStore::FOnDemandInstallResult& OnDemandInstallResult)
```

Лямбда AST · строки 3211–3238

```
3210 Захват лямбды — [this, LambdaOnDemandContext = IoStoreOnDemandContext, DebugName = InstallArgs.DebugName]
3212 Если (!LambdaOnDemandContext->bStateValid)
3215   Завершает вызов без значения
3218 Если (!OnDemandInstallResult.IsOk() && !Result.HasError())
3220   Объявляет — const FText ErrorMessage = OnDemandInstallResult.Error.GetValue().GetErrorMessage();
3221   Объявляет — FString ErrorCode = FString(OnDemandInstallResult.Error.GetValue().GetModuleIdAndErrorCodeString());
3223   Вызывает ErrorCode.ReplaceCharInline(TEXT(' '), TEXT('_'), ESearchCase::CaseSensitive)
3224   Записывает в Result значение GetErrorResult(TEXT("IoStoreOnDemand.OnComplete."), ErrorCode, ErrorMessage)
3225   Вызывает UE_LOGFMT(LogGameFeatures, Error, "Failed to install request {DebugName} due to error {Error}", ("DebugName", DebugName), ("Error", Result.GetError()))
3228   Вызывает TryCancelState()
3231 Операция — --IoStoreOnDemandContext->PendingInstalls
3232 Если (IoStoreOnDemandContext->PendingInstalls == 0)
3234   Записывает в bComplete значение true
3235   Вызывает UpdateStateMachineImmediate()
```

<a id="sym-611016"></a>

## FGameFeaturePluginState_AssetDependencyStreaming::BeginState::__anon821baa5f1502

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3241 · function

```
FGameFeaturePluginState_AssetDependencyStreaming::BeginState::__anon821baa5f1502(const UE::IoStore::FOnDemandInstallProgress& Progress)
```

Лямбда AST · строки 3241–3261

```
3240 Захват лямбды — [this, LambdaOnDemandContext = IoStoreOnDemandContext, InstallBundle]
3242 Если (!LambdaOnDemandContext->bStateValid)
3245   Завершает вызов без значения
3248 Объявляет — FIoStoreOnDemandProgress* MyProgress = Algo::FindBy( LambdaOnDemandContext->Progress, InstallBundle, &FIoStoreOnDemandProgress::InstallBundle);
3250 Вызывает check(MyProgress)
3251 Записывает в MyProgress->Progress значение Progress
3253 Объявляет — const UE::IoStore::FOnDemandInstallProgress SumProgress = Algo::TransformAccumulate( LambdaOnDemandContext->Progress, &FIoStoreOnDemandProgress::Progress, UE::IoStore::FOnDemandInstallProgress(), &UE::IoStore::FOnDemandInstallProgress::Combine);
3258 Объявляет — const float OverallProgress = SumProgress.GetRelativeProgress();
3260 Записывает в StateProperties.StateProgress значение OverallProgress
```

<a id="sym-611017"></a>

## FGameFeaturePluginState_AssetDependencyStreaming::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3265 · function

```
void FGameFeaturePluginState_AssetDependencyStreaming::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 3265–3281

```
3267 Если (!Result.HasValue())
3269   Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorAssetDependencyStreaming, Result)
3270   Завершает вызов без значения
3273 Если (!bComplete)
3275   Завершает вызов без значения
3278 Операция — static_assert(UE::GameFeatures::NextStateTowardsActive[EGameFeaturePluginState::AssetDependencyStreaming] == EGameFeaturePluginState::Registering);
3279 Операция — static_assert(UE::GameFeatures::NextStateTowardsTerminal[EGameFeaturePluginState::AssetDependencyStreaming] == EGameFeaturePluginState::Registering);
3280 Вызывает StateStatus.SetTransition(EGameFeaturePluginState::Registering)
```

<a id="sym-611018"></a>

## FGameFeaturePluginState_AssetDependencyStreaming::EndState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3283 · function

```
void FGameFeaturePluginState_AssetDependencyStreaming::EndState()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3283–3286

```
3285 Вызывает Cleanup()
```

<a id="sym-611019"></a>

## FGameFeaturePluginState_AssetDependencyStreaming::TryCancelState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3288 · function

```
void FGameFeaturePluginState_AssetDependencyStreaming::TryCancelState()
```

AST · строки 3288–3297

```
3290 Если (IoStoreOnDemandContext)
3292   Перебор — for (UE::IoStore::FOnDemandInstallRequest& InstallRequest : IoStoreOnDemandContext->InstallRequests)
3294     Вызывает InstallRequest.Cancel()
```

<a id="sym-611020"></a>

## FGameFeaturePluginState_Unregistering::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3309 · function

```
void FGameFeaturePluginState_Unregistering::BeginState()
```

AST · строки 3309–3315

```
3311 Записывает в bHasUnloaded значение false
3312 Ветка препроцессора — #if WITH_EDITOR
3313   Записывает в bRequestedUnloadPluginAssets значение false
```

<a id="sym-611021"></a>

## FGameFeaturePluginState_Unregistering::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3317 · function

```
void FGameFeaturePluginState_Unregistering::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 3317–3371

```
3319 Если (bHasUnloaded)
3321   Операция — static_assert(UE::GameFeatures::NextStateTowardsActive[EGameFeaturePluginState::Unregistering] == EGameFeaturePluginState::AssetDependencyStreamOut);
3322   Операция — static_assert(UE::GameFeatures::NextStateTowardsTerminal[EGameFeaturePluginState::Unregistering] == EGameFeaturePluginState::AssetDependencyStreamOut);
3323   Вызывает StateStatus.SetTransition(EGameFeaturePluginState::AssetDependencyStreamOut)
3324   Завершает вызов без значения
3327 Ветка препроцессора — #if WITH_EDITOR
3328   Если (bRequestedUnloadPluginAssets)
3330     Записывает в bHasUnloaded значение true
3331     Вызывает UpdateStateMachineDeferred()
3332     Завершает вызов без значения
3336 Если (StateProperties.GameFeatureData)
3338   Вызывает UStringTable::OnPluginUnloaded(StateProperties.PluginName)
3339   Вызывает UGameFeaturesSubsystem::Get().OnGameFeatureUnregistering(StateProperties.GameFeatureData, StateProperties.PluginName, StateProperties.PluginIdentifier)
3341   Вызывает UGameFeaturesSubsystem::RemoveGameFeatureFromAssetManager(StateProperties.GameFeatureData, StateProperties.PluginName, StateProperties.AddedPrimaryAssetTypes)
3342   Вызывает StateProperties.AddedPrimaryAssetTypes.Empty()
3344   Вызывает UGameFeaturesSubsystem::UnloadGameFeatureData(StateProperties.GameFeatureData)
3346 Записывает в StateProperties.GameFeatureData значение nullptr
3349 Объявляет — const FString PluginFolder = FPaths::GetPath(StateProperties.PluginInstalledFilename);
3350 Вызывает UGameplayTagsManager::Get().RemoveTagIniSearchPath(PluginFolder / TEXT("Config") / TEXT("Tags"))
3352 Ветка препроцессора — #if WITH_EDITOR
3355   Если (FApp::IsGame())
3357     Вызывает verify(FPluginUtils::UnloadPluginAssets(StateProperties.PluginName))
3359     Записывает в bHasUnloaded значение true
3360     Вызывает UpdateStateMachineDeferred()
3362   Иначе
3364     Записывает в bRequestedUnloadPluginAssets значение true
3365     Вызывает UE::GameFeatures::ScheduleUnloadPluginAssets(StateProperties.PluginName, StateProperties)
3367   Ветка препроцессора — #else
3368     Записывает в bHasUnloaded значение true
3369     Вызывает UpdateStateMachineDeferred()
```

<a id="sym-611022"></a>

## FGameFeaturePluginState_Registering::TryAsyncLoadGameFeatureData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3391 · function

```
void FGameFeaturePluginState_Registering::TryAsyncLoadGameFeatureData(int32 Attempt=0)
```

AST · строки 3391–3467

```
3393 Вызывает check(LoadGFDState == ELoadGFDState::Pending)
3395 Если (!GameFeatureDataPaths.IsValidIndex(Attempt))
3397   Вызывает GFP_STATE_LOG(VeryVerbose, "Ran out of game feature paths to try")
3398   Записывает в LoadGFDState значение ELoadGFDState::Failed
3399   Вызывает UpdateStateMachineDeferred()
3400   Завершает вызов без значения
3403 Объявляет — bool bIsLoading = false;
3405 Вызывает GFP_STATE_LOG(VeryVerbose, "Trying to load game feature data {GameFeatureData}", GameFeatureDataPaths[Attempt])
3406 Записывает в GameFeatureDataHandle значение UGameFeaturesSubsystem::LoadGameFeatureData(GameFeatureDataPaths[Attempt], true /*bStartStalled*/)
3407 Если (GameFeatureDataHandle && GameFeatureDataHandle->IsLoadingInProgress())
3409   Вызывает GFP_STATE_LOG(VeryVerbose, "Waiting for load of game feature data {GameFeatureData}", GameFeatureDataPaths[Attempt])
3411   Объявляет — UGameFeaturePluginStateMachine* CurrentMachine = UGameFeaturesSubsystem::Get().FindGameFeaturePluginStateMachine(StateProperties.PluginIdentifier);
3413   Вызывает GameFeatureDataHandle->BindCancelDelegate(FStreamableDelegateWithHandle::CreateWeakLambda(CurrentMachine, [this](const TSharedPtr<FStreamableHandle>& Handle) { if (GameFeatureDataHandle != Handle) { GFP_STATE_LOG(VeryVerbose, "Ignoring cancel of game feature data load as we are no longer in a relevant state"); // We're no longer in a state where we want to process this callback (maybe we already went through EndState) return; } const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString(); GFP_STATE_LOG(Error, "Game Feature Data loading was cancelled for URL {ShortURL}", ShortUrl); LoadGFDState = ELoadGFDState::Cancelled; UpdateStateMachineDeferred(); }))
3429   Вызывает GameFeatureDataHandle->BindCompleteDelegate(FStreamableDelegateWithHandle::CreateWeakLambda(CurrentMachine, [this, Attempt](const TSharedPtr<FStreamableHandle>& Handle) { if (GameFeatureDataHandle != Handle) { GFP_STATE_LOG(VeryVerbose, "Ignoring completion of game feature data load as we are no longer in a relevant state"); // We're no longer in a state where we want to process this callback (maybe we already went through EndState) return; } StateProperties.GameFeatureData = Cast<UGameFeatureData>(GameFeatureDataHandle->GetLoadedAsset()); if (!StateProperties.GameFeatureData && GameFeatureDataPaths.IsValidIndex(Attempt + 1)) { TryAsyncLoadGameFeatureData(Attempt + 1); return; } if (StateProperties.GameFeatureData) { GFP_STATE_LOG(VeryVerbose, "Loaded GameFeatureData {GameFeatureData}", FSoftObjectPath(StateProperties.GameFeatureData)); LoadGFDState = ELoadGFDState::Success; } else { // This will set LoadGFDState HandleMissingGameFeatureData(); } UpdateStateMachineDeferred(); }))
3459   Записывает в bIsLoading значение true
3460   Вызывает GameFeatureDataHandle->StartStalledHandle()
3463 Если (!bIsLoading)
3465   Вызывает TryAsyncLoadGameFeatureData(Attempt + 1)
```

<a id="sym-611023"></a>

## FGameFeaturePluginState_Registering::TryAsyncLoadGameFeatureData::__anon821baa5f1602

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3414 · function

```
FGameFeaturePluginState_Registering::TryAsyncLoadGameFeatureData::__anon821baa5f1602(const TSharedPtr<FStreamableHandle>& Handle)
```

Лямбда AST · строки 3414–3427

```
3413 Захват лямбды — [this]
3415 Если (GameFeatureDataHandle != Handle)
3417   Вызывает GFP_STATE_LOG(VeryVerbose, "Ignoring cancel of game feature data load as we are no longer in a relevant state")
3419   Завершает вызов без значения
3422 Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
3423 Вызывает GFP_STATE_LOG(Error, "Game Feature Data loading was cancelled for URL {ShortURL}", ShortUrl)
3425 Записывает в LoadGFDState значение ELoadGFDState::Cancelled
3426 Вызывает UpdateStateMachineDeferred()
```

<a id="sym-611024"></a>

## FGameFeaturePluginState_Registering::TryAsyncLoadGameFeatureData::__anon821baa5f1702

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3430 · function

```
FGameFeaturePluginState_Registering::TryAsyncLoadGameFeatureData::__anon821baa5f1702(const TSharedPtr<FStreamableHandle>& Handle)
```

Лямбда AST · строки 3430–3457

```
3429 Захват лямбды — [this, Attempt]
3431 Если (GameFeatureDataHandle != Handle)
3433   Вызывает GFP_STATE_LOG(VeryVerbose, "Ignoring completion of game feature data load as we are no longer in a relevant state")
3435   Завершает вызов без значения
3438 Записывает в StateProperties.GameFeatureData значение Cast<UGameFeatureData>(GameFeatureDataHandle->GetLoadedAsset())
3439 Если (!StateProperties.GameFeatureData && GameFeatureDataPaths.IsValidIndex(Attempt + 1))
3441   Вызывает TryAsyncLoadGameFeatureData(Attempt + 1)
3442   Завершает вызов без значения
3445 Если (StateProperties.GameFeatureData)
3447   Вызывает GFP_STATE_LOG(VeryVerbose, "Loaded GameFeatureData {GameFeatureData}", FSoftObjectPath(StateProperties.GameFeatureData))
3448   Записывает в LoadGFDState значение ELoadGFDState::Success
3450 Иначе
3453   Вызывает HandleMissingGameFeatureData()
3456 Вызывает UpdateStateMachineDeferred()
```

<a id="sym-611025"></a>

## FGameFeaturePluginState_Registering::UseAsyncLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3469 · function

```
bool FGameFeaturePluginState_Registering::UseAsyncLoading() const
```

AST · строки 3469–3479

```
3471 Если (UE::GameFeatures::CVarForceSyncRegisterStartupPlugins.GetValueOnGameThread())
3473   Если (UGameFeaturesSubsystem::Get().GetPolicy().IsLoadingStartupPlugins())
3475     Возвращает false
3478 Возвращает FGameFeaturePluginState::UseAsyncLoading()
```

<a id="sym-611026"></a>

## FGameFeaturePluginState_Registering::CreateTransientGameFeatureData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3481 · function

```
UGameFeatureData * FGameFeaturePluginState_Registering::CreateTransientGameFeatureData()
```

AST · строки 3481–3484

```
3483 Возвращает NewObject<UGameFeatureData>(GetTransientPackage(), FName(*StateProperties.PluginName), RF_Transient)
```

<a id="sym-611027"></a>

## FGameFeaturePluginState_Registering::HandleMissingGameFeatureData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3486 · function

```
void FGameFeaturePluginState_Registering::HandleMissingGameFeatureData()
```

AST · строки 3486–3517

```
3488 Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
3489 Если (UGameFeaturesSubsystem::Get().GetPolicy().ShouldAllowMissingGameFeatureData(StateProperties.PluginName))
3491   Вызывает UE_LOGF(LogGameFeatures, Log, "Game Feature Data package not found for URL %.*ls. Creating a transient GameFeatureData as a placeholder.", ShortUrl.Len(), ShortUrl.GetData())
3492   Записывает в StateProperties.GameFeatureData значение CreateTransientGameFeatureData()
3494   Записывает в LoadGFDState значение ELoadGFDState::Success
3496 Иначе
3498   Если (GameFeatureDataHandle.IsValid())
3500     Если (GameFeatureDataHandle->HasError())
3502       Объявляет — const TOptional<UE::UnifiedError::FError>& Error = GameFeatureDataHandle->GetError();
3503       Вызывает UE_LOGF(LogGameFeatures, Error, "Game Feature Data loading failed with error [%ls] for URL %.*ls", *LexToString(*Error), ShortUrl.Len(), ShortUrl.GetData())
3505     Иначе
3507       Вызывает UE_LOGF(LogGameFeatures, Error, "Game Feature Data loading failed without an error for URL %.*ls", ShortUrl.Len(), ShortUrl.GetData())
3510   Иначе
3512     Вызывает UE_LOGF(LogGameFeatures, Error, "Game Feature Data package not found for URL %.*ls", ShortUrl.Len(), ShortUrl.GetData())
3515   Записывает в LoadGFDState значение ELoadGFDState::Failed
```

<a id="sym-611028"></a>

## FGameFeaturePluginState_Registering::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3519 · function

```
void FGameFeaturePluginState_Registering::BeginState()
```

AST · строки 3519–3635

```
3521 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Registering_Begin)
3523 Записывает в bCheckedRealtimeMode значение false
3525 Объявляет — const FString PluginFolder = FPaths::GetPath(StateProperties.PluginInstalledFilename);
3527 Если (AllowIniLoading())
3529   Вызывает UGameplayTagsManager::Get().AddTagIniSearchPath(PluginFolder / TEXT("Config") / TEXT("Tags"), GConfig->GetStagedPluginConfigCache(FName(*StateProperties.PluginName)))
3532 Записывает в LoadGFDState значение ELoadGFDState::Pending
3534 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(StateProperties.PluginName);
3535 Вызывает ensure(Plugin.IsValid())
3538 Если (!Plugin->GetDescriptor().bCanContainContent)
3540   Вызывает GFP_STATE_LOG(VeryVerbose, "Creating transient GameFeatureData for non-content plugin")
3541   Записывает в StateProperties.GameFeatureData значение CreateTransientGameFeatureData()
3542   Записывает в LoadGFDState значение ELoadGFDState::Success
3543   Завершает вызов без значения
3546 Объявляет — FString BackupGameFeatureDataPath = FString::Printf(TEXT("/%s/%s.%s"), *StateProperties.PluginName, *StateProperties.PluginName, *StateProperties.PluginName);
3548 Объявляет — FString PreferredGameFeatureDataPath = TEXT("/") + StateProperties.PluginName + TEXT("/GameFeatureData.GameFeatureData");
3550 Если (AllowIniLoading())
3553   Объявляет — FString OverrideIniPathName = StateProperties.PluginName + TEXT("_Override");
3554   Объявляет — FString OverridePath = GConfig->GetStr(TEXT("GameFeatureData"), *OverrideIniPathName, GGameIni);
3555   Если (OverridePath.IsEmpty())
3557     Объявляет — const FString SettingsOverride = PluginFolder / TEXT("Config") / TEXT("Settings.ini");
3558     Если (FPaths::FileExists(SettingsOverride))
3560       Вызывает GConfig->LoadFile(SettingsOverride)
3561       Записывает в OverridePath значение GConfig->GetStr(TEXT("GameFeatureData"), TEXT("Override"), SettingsOverride)
3562       Вызывает GConfig->UnloadFile(SettingsOverride)
3565   Если (!OverridePath.IsEmpty())
3567     Записывает в PreferredGameFeatureDataPath значение MoveTemp(OverridePath)
3574 Если (IsRunningCookOnTheFly())
3576   Вызывает GameFeatureDataPaths.Emplace(MoveTemp(PreferredGameFeatureDataPath))
3577   Вызывает GameFeatureDataPaths.Emplace(MoveTemp(BackupGameFeatureDataPath))
3579 Иначе
3581   Если (FPackageName::DoesPackageExist(PreferredGameFeatureDataPath))
3583     Вызывает GameFeatureDataPaths.Emplace(MoveTemp(PreferredGameFeatureDataPath))
3585   Иначе
3585     Если (FPackageName::DoesPackageExist(BackupGameFeatureDataPath))
3587       Вызывает GameFeatureDataPaths.Emplace(MoveTemp(BackupGameFeatureDataPath))
3589     Иначе
3592       Вызывает HandleMissingGameFeatureData()
3593       Завершает вызов без значения
3597 Если (UseAsyncLoading())
3599   Вызывает TryAsyncLoadGameFeatureData()
3601 Иначе
3603   Объявляет — FScopedSlowTask LoadingGameFeatureData(1.0f, FText::Format( LOCTEXT("LoadingGameFeatureData", "Loading Game Feature Data for Plugin: {0}"), FText::FromString(StateProperties.PluginName)));
3607   Записывает в LoadingGameFeatureData.Visibility значение ESlowTaskVisibility::Important
3609   Перебор — for (const FString& Path : GameFeatureDataPaths)
3611     Вызывает GFP_STATE_LOG(VeryVerbose, "Synchronously loading GameFeatureData {Path}", Path)
3612     Записывает в GameFeatureDataHandle значение UGameFeaturesSubsystem::LoadGameFeatureData(Path)
3613     Если (GameFeatureDataHandle)
3615       Вызывает GameFeatureDataHandle->WaitUntilComplete(0.0f, false)
3616       Записывает в StateProperties.GameFeatureData значение Cast<UGameFeatureData>(GameFeatureDataHandle->GetLoadedAsset())
3618     Если (StateProperties.GameFeatureData)
3620       Выходит из ближайшего цикла или switch — break;
3624   Если (StateProperties.GameFeatureData)
3626     Записывает в LoadGFDState значение ELoadGFDState::Success
3628   Иначе
3630     Вызывает GFP_STATE_LOG(VeryVerbose, "Failed to synchronously load GameFeatureData")
3632     Вызывает HandleMissingGameFeatureData()
```

<a id="sym-611029"></a>

## FGameFeaturePluginState_Registering::EndState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3637 · function

```
void FGameFeaturePluginState_Registering::EndState()
```

AST · строки 3637–3641

```
3639 Записывает в GameFeatureDataHandle значение nullptr
3640 Вызывает GameFeatureDataPaths.Empty()
```

<a id="sym-611030"></a>

## FGameFeaturePluginState_Registering::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3643 · function

```
void FGameFeaturePluginState_Registering::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 3643–3700

```
3645 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Registering_Update)
3646 Объявляет — UGameFeaturesSubsystem& GameFeaturesSubsystem = UGameFeaturesSubsystem::Get();
3648 Если (!bCheckedRealtimeMode)
3650   Записывает в bCheckedRealtimeMode значение true
3651   Если (UE::GameFeatures::RealtimeMode)
3653     Вызывает UE::GameFeatures::RealtimeMode->AddUpdateRequest(StateProperties)
3654     Завершает вызов без значения
3658 Если (!StateProperties.GameFeatureData)
3660   Вызывает check(LoadGFDState != ELoadGFDState::Success)
3662   Если (LoadGFDState == ELoadGFDState::Pending)
3664     Завершает вызов без значения
3667   Если (LoadGFDState == ELoadGFDState::Cancelled)
3669     Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorRegistering, GetErrorResult(TEXT("Load_Cancelled_GameFeatureData")))
3670     Завершает вызов без значения
3674 Если (StateProperties.GameFeatureData)
3676   Вызывает check(LoadGFDState == ELoadGFDState::Success)
3678   Операция — static_assert(UE::GameFeatures::NextStateTowardsActive[EGameFeaturePluginState::Registering] == EGameFeaturePluginState::Registered);
3679   Операция — static_assert(UE::GameFeatures::NextStateTowardsTerminal[EGameFeaturePluginState::Registering] == EGameFeaturePluginState::Registered);
3680   Вызывает StateStatus.SetTransition(EGameFeaturePluginState::Registered)
3682   Вызывает check(StateProperties.AddedPrimaryAssetTypes.Num() == 0)
3683   Вызывает GameFeaturesSubsystem.AddGameFeatureToAssetManager(StateProperties.GameFeatureData, StateProperties.PluginName, StateProperties.AddedPrimaryAssetTypes)
3685   Вызывает GameFeaturesSubsystem.OnGameFeatureRegistering(StateProperties.GameFeatureData, StateProperties.PluginName, StateProperties.PluginIdentifier)
3687 Иначе
3689   Вызывает check(LoadGFDState == ELoadGFDState::Failed)
3692   Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorRegistering, GetErrorResult(TEXT("Plugin_Missing_GameFeatureData")))
3693   Если (UGameFeaturePluginStateMachine* CurrentMachine = UGameFeaturesSubsystem::Get().FindGameFeaturePluginStateMachine(StateProperties.PluginIdentifier))
3695     Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
3696     Вызывает UE_LOGF(LogGameFeatures, Error, "Setting %.*ls to be in unrecoverable error as GameFeatureData is missing", ShortUrl.Len(), ShortUrl.GetData())
3697     Вызывает GameFeaturesSubsystem.SetUnrecoverableError(CurrentMachine)
```

<a id="sym-611031"></a>

## FGameFeaturePluginState_Unloading::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3723 · function

```
void FGameFeaturePluginState_Unloading::BeginState()
```

AST · строки 3723–3729

```
3725 Если (UE::GameFeatures::ShouldDeferLocalizationDataLoad())
3727   Вызывает IPluginManager::Get().UnmountExplicitlyLoadedPluginLocalizationData(StateProperties.PluginName)
```

<a id="sym-611032"></a>

## FGameFeaturePluginState_Unloading::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3731 · function

```
void FGameFeaturePluginState_Unloading::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 3731–3739

```
3733 Вызывает UnloadGameFeatureBundles(StateProperties.GameFeatureData)
3734 Вызывает UGameFeaturesSubsystem::Get().OnGameFeatureUnloading(StateProperties.GameFeatureData, StateProperties.PluginIdentifier)
3736 Операция — static_assert(UE::GameFeatures::NextStateTowardsActive[EGameFeaturePluginState::Unloading] == EGameFeaturePluginState::Registered);
3737 Операция — static_assert(UE::GameFeatures::NextStateTowardsTerminal[EGameFeaturePluginState::Unloading] == EGameFeaturePluginState::Registered);
3738 Вызывает StateStatus.SetTransition(EGameFeaturePluginState::Registered)
```

<a id="sym-611033"></a>

## FGameFeaturePluginState_Unloading::UnloadGameFeatureBundles

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3742 · function

```
void FGameFeaturePluginState_Unloading::UnloadGameFeatureBundles(const UGameFeatureData * GameFeatureToLoad)
```

AST · строки 3742–3765

```
3744 Если (GameFeatureToLoad == nullptr)
3746   Завершает вызов без значения
3749 Объявляет — const UGameFeaturesProjectPolicies& Policy = UGameFeaturesSubsystem::Get().GetPolicy();
3752 Объявляет — FPrimaryAssetId GameFeatureAssetId = GameFeatureToLoad->GetPrimaryAssetId();
3753 Объявляет — TSharedPtr<FStreamableHandle> Handle = UAssetManager::Get().ChangeBundleStateForPrimaryAssets({ GameFeatureAssetId }, {}, {}, /*bRemoveAllBundles=*/ true);
3754 Вызывает ensureAlways(Handle == nullptr || Handle->HasLoadCompleted())
3756 Объявляет — TArray<FPrimaryAssetId> AssetIds = Policy.GetPreloadAssetListForGameFeature(GameFeatureToLoad, /*bIncludeLoadedAssets=*/true);
3759 Вызывает ensureAlways(AssetIds.RemoveSwap(GameFeatureAssetId, EAllowShrinking::No) == 0)
3761 Если (AssetIds.Num() > 0)
3763   Вызывает UAssetManager::Get().UnloadPrimaryAssets(AssetIds)
```

<a id="sym-611034"></a>

## FGameFeaturePluginState_Loading::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3774 · function

```
void FGameFeaturePluginState_Loading::BeginState()
```

AST · строки 3774–3786

```
3776 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Loading_Begin)
3777 Вызывает check(StateProperties.GameFeatureData)
3779 Если (UE::GameFeatures::ShouldDeferLocalizationDataLoad())
3781   Объявляет — UGameFeaturePluginStateMachine* CurrentMachine = UGameFeaturesSubsystem::Get().FindGameFeaturePluginStateMachine(StateProperties.PluginIdentifier);
3782   Вызывает UE::GameFeatures::MountLocalizationData(CurrentMachine, StateProperties)
3785 Вызывает LoadGameFeatureBundles(StateProperties.GameFeatureData)
```

<a id="sym-611035"></a>

## FGameFeaturePluginState_Loading::EndState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3788 · function

```
void FGameFeaturePluginState_Loading::EndState()
```

Выполняет присваивание BundleHandle из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3788–3791

```
3790 Записывает в BundleHandle значение nullptr
```

<a id="sym-611036"></a>

## FGameFeaturePluginState_Loading::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3793 · function

```
void FGameFeaturePluginState_Loading::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 3793–3823

```
3795 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Loading_Update)
3796 Вызывает check(StateProperties.GameFeatureData)
3798 Если (BundleHandle)
3800   Если (!UseAsyncLoading())
3802     Вызывает BundleHandle->WaitUntilComplete(0.0f, false)
3805   Если (BundleHandle->IsLoadingInProgress())
3807     Завершает вызов без значения
3810   Если (BundleHandle->WasCanceled())
3812     Вызывает BundleHandle.Reset()
3813     Вызывает StateStatus.SetTransitionError(EGameFeaturePluginState::ErrorLoading, GetErrorResult(TEXT("Load_Cancelled_Preload")))
3814     Завершает вызов без значения
3818 Вызывает UGameFeaturesSubsystem::Get().OnGameFeatureLoading(StateProperties.GameFeatureData, StateProperties.PluginIdentifier)
3820 Операция — static_assert(UE::GameFeatures::NextStateTowardsTerminal[EGameFeaturePluginState::Loading] == EGameFeaturePluginState::Loaded);
3821 Операция — static_assert(UE::GameFeatures::NextStateTowardsActive[EGameFeaturePluginState::Loading] == EGameFeaturePluginState::Loaded);
3822 Вызывает StateStatus.SetTransition(EGameFeaturePluginState::Loaded)
```

<a id="sym-611037"></a>

## FGameFeaturePluginState_Loading::LoadGameFeatureBundles

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3826 · function

```
void FGameFeaturePluginState_Loading::LoadGameFeatureBundles(const UGameFeatureData * GameFeatureToLoad)
```

AST · строки 3826–3879

```
3828 Вызывает check(GameFeatureToLoad)
3830 Объявляет — const UGameFeaturesProjectPolicies& Policy = UGameFeaturesSubsystem::Get().GetPolicy<UGameFeaturesProjectPolicies>();
3832 Объявляет — TArray<FPrimaryAssetId> AssetIdsToLoad = Policy.GetPreloadAssetListForGameFeature(GameFeatureToLoad);
3834 Объявляет — FPrimaryAssetId GameFeatureAssetId = GameFeatureToLoad->GetPrimaryAssetId();
3835 Если (GameFeatureAssetId.IsValid())
3837   Вызывает AssetIdsToLoad.Add(GameFeatureAssetId)
3840 Если (AssetIdsToLoad.Num() > 0)
3843   Объявляет — UGameFeaturePluginStateMachine* CurrentMachine = UGameFeaturesSubsystem::Get().FindGameFeaturePluginStateMachine(StateProperties.PluginIdentifier);
3845   Объявляет — FAssetManagerLoadParams LoadParams;
3846   Записывает в LoadParams.OnCancel значение FStreamableDelegateWithHandle::CreateWeakLambda(CurrentMachine, [this](const TSharedPtr<FStreamableHandle>& Handle) { if (BundleHandle != Handle) { // We're no longer in a state where we want to process this callback (maybe we already went through EndState) return; } const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString(); UE_LOGF(LogGameFeatures, Error, "Game Feature preloading was cancelled for URL %.*ls", ShortUrl.Len(), ShortUrl.GetData()); UpdateStateMachineDeferred(); })
3860   Записывает в LoadParams.OnComplete значение FStreamableDelegateWithHandle::CreateWeakLambda(CurrentMachine, [this](const TSharedPtr<FStreamableHandle>& Handle) { if (BundleHandle != Handle) { // We're no longer in a state where we want to process this callback (maybe we already went through EndState) return; } UpdateStateMachineDeferred(); })
3871   Объявляет — FString PluginName;
3872   Вызывает GameFeatureToLoad->GetPluginName(PluginName)
3873   Записывает в BundleHandle значение UAssetManager::Get().LoadPrimaryAssets(AssetIdsToLoad, Policy.GetPreloadBundleStateForPlugin(PluginName), MoveTemp(LoadParams))
3875 Иначе
3877   Вызывает BundleHandle.Reset()
```

<a id="sym-611038"></a>

## FGameFeaturePluginState_Loading::LoadGameFeatureBundles::__anon821baa5f1802

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3847 · function

```
FGameFeaturePluginState_Loading::LoadGameFeatureBundles::__anon821baa5f1802(const TSharedPtr<FStreamableHandle>& Handle)
```

Лямбда AST · строки 3847–3857

```
3846 Захват лямбды — [this]
3848 Если (BundleHandle != Handle)
3851   Завершает вызов без значения
3854 Объявляет — const FStringView ShortUrl = StateProperties.PluginIdentifier.GetIdentifyingString();
3855 Вызывает UE_LOGF(LogGameFeatures, Error, "Game Feature preloading was cancelled for URL %.*ls", ShortUrl.Len(), ShortUrl.GetData())
3856 Вызывает UpdateStateMachineDeferred()
```

<a id="sym-611039"></a>

## FGameFeaturePluginState_Loading::LoadGameFeatureBundles::__anon821baa5f1902

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3861 · function

```
FGameFeaturePluginState_Loading::LoadGameFeatureBundles::__anon821baa5f1902(const TSharedPtr<FStreamableHandle>& Handle)
```

Лямбда AST · строки 3861–3869

```
3860 Захват лямбды — [this]
3862 Если (BundleHandle != Handle)
3865   Завершает вызов без значения
3868 Вызывает UpdateStateMachineDeferred()
```

<a id="sym-611040"></a>

## FDeactivatingDependenciesTransitionPolicy::GetPluginDependencyStateMachines

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3900 · function

```
bool FDeactivatingDependenciesTransitionPolicy::GetPluginDependencyStateMachines(const FGameFeaturePluginStateMachineProperties & InStateProperties,TArray<UGameFeaturePluginStateMachine * > & OutDependencyMachines)
```

AST · строки 3900–3906

```
3902 Объявляет — UGameFeaturesSubsystem& GameFeaturesSubsystem = UGameFeaturesSubsystem::Get();
3904 Возвращает GameFeaturesSubsystem.FindPluginDependencyStateMachinesToDeactivate( InStateProperties.PluginIdentifier.GetFullPluginURL(), InStateProperties.PluginInstalledFilename, OutDependencyMachines)
```

<a id="sym-611041"></a>

## FDeactivatingDependenciesTransitionPolicy::GetDependencyStateRange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3908 · function

```
FGameFeaturePluginStateRange FDeactivatingDependenciesTransitionPolicy::GetDependencyStateRange()
```

Возвращает результат FGameFeaturePluginStateRange с аргументами EGameFeaturePluginState::Terminal, EGameFeaturePluginState::Loaded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3908–3911

```
3910 Возвращает FGameFeaturePluginStateRange(EGameFeaturePluginState::Terminal, EGameFeaturePluginState::Loaded)
```

<a id="sym-611042"></a>

## FDeactivatingDependenciesTransitionPolicy::GetTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3913 · function

```
EGameFeaturePluginState FDeactivatingDependenciesTransitionPolicy::GetTransitionState()
```

AST · строки 3913–3916

```
3915 Возвращает EGameFeaturePluginState::Deactivating
```

<a id="sym-611043"></a>

## FDeactivatingDependenciesTransitionPolicy::GetErrorState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3918 · function

```
EGameFeaturePluginState FDeactivatingDependenciesTransitionPolicy::GetErrorState()
```

AST · строки 3918–3921

```
3920 Возвращает EGameFeaturePluginState::ErrorDeactivatingDependencies
```

<a id="sym-611044"></a>

## FDeactivatingDependenciesTransitionPolicy::ExcludeDepedenciesFromBatchProcessing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3923 · function

```
bool FDeactivatingDependenciesTransitionPolicy::ExcludeDepedenciesFromBatchProcessing()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3923–3926

```
3925 Возвращает false
```

<a id="sym-611045"></a>

## FDeactivatingDependenciesTransitionPolicy::ShouldWaitForDependencies

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3928 · function

```
bool FDeactivatingDependenciesTransitionPolicy::ShouldWaitForDependencies()
```

Возвращает результат UE::GameFeatures::CVarWaitForDependencyDeactivation.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3928–3931

```
3930 Возвращает UE::GameFeatures::CVarWaitForDependencyDeactivation.GetValueOnGameThread()
```

<a id="sym-611046"></a>

## FGameFeaturePluginState_Deactivating::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3949 · function

```
void FGameFeaturePluginState_Deactivating::BeginState()
```

AST · строки 3949–3969

```
3951 Записывает в NumObservedPausers значение 0
3952 Записывает в NumExpectedPausers значение 0
3953 Записывает в bInProcessOfDeactivating значение false
3954 Записывает в bHasUnloaded значение false
3956 Объявляет — static bool bUseNewDynamicLayers = IConsoleManager::Get().FindConsoleVariable(TEXT("ini.UseNewDynamicLayers"))->GetInt() != 0;
3957 Если (bUseNewDynamicLayers)
3959   Объявляет — FName Tag = *StateProperties.PluginName;
3960   Вызывает UE::DynamicConfig::PerformDynamicConfig(Tag, [Tag](FConfigModificationTracker* ChangeTracker) { // note that we are unloading the GFP so we don't call LoadObject iuuselessly ChangeTracker->bIsUnloadingPlugin = true; FConfigCacheIni::RemoveTagFromAllBranches(Tag, ChangeTracker); IConsoleManager::Get().UnsetAllConsoleVariablesWithTag(Tag); UE::DynamicConfig::RemovePluginHotfixesFromDynamicBranch.Broadcast(Tag); })
```

<a id="sym-611047"></a>

## FGameFeaturePluginState_Deactivating::BeginState::__anon821baa5f1a02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3961 · function

```
FGameFeaturePluginState_Deactivating::BeginState::__anon821baa5f1a02(FConfigModificationTracker* ChangeTracker)
```

Лямбда AST · строки 3961–3967

```
3960 Захват лямбды — [Tag]
3963 Записывает в ChangeTracker->bIsUnloadingPlugin значение true
3964 Вызывает FConfigCacheIni::RemoveTagFromAllBranches(Tag, ChangeTracker)
3965 Вызывает IConsoleManager::Get().UnsetAllConsoleVariablesWithTag(Tag)
3966 Вызывает UE::DynamicConfig::RemovePluginHotfixesFromDynamicBranch.Broadcast(Tag)
```

<a id="sym-611048"></a>

## FGameFeaturePluginState_Deactivating::OnPauserCompleted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3971 · function

```
void FGameFeaturePluginState_Deactivating::OnPauserCompleted(FStringView InPauserTag)
```

AST · строки 3971–3983

```
3973 Вызывает check(IsInGameThread())
3974 Вызывает ensure(NumExpectedPausers != INDEX_NONE)
3975 Операция — ++NumObservedPausers
3977 Вызывает UE_LOGF(LogGameFeatures, Display, "Deactivation of %ls resumed by %.*ls", *StateProperties.PluginName, InPauserTag.Len(), InPauserTag.GetData())
3979 Если (NumObservedPausers == NumExpectedPausers)
3981   Вызывает UpdateStateMachineImmediate()
```

<a id="sym-611049"></a>

## FGameFeaturePluginState_Deactivating::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 3985 · function

```
void FGameFeaturePluginState_Deactivating::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 3985–4041

```
3987 Если (bHasUnloaded)
3989   Вызывает check(NumExpectedPausers == NumObservedPausers)
3990   Операция — static_assert(UE::GameFeatures::NextStateTowardsTerminal[EGameFeaturePluginState::Deactivating] == EGameFeaturePluginState::Loaded);
3991   Операция — static_assert(UE::GameFeatures::NextStateTowardsActive[EGameFeaturePluginState::Deactivating] == EGameFeaturePluginState::Loaded);
3992   Вызывает StateStatus.SetTransition(EGameFeaturePluginState::Loaded)
3993   Завершает вызов без значения
3996 Если (!bInProcessOfDeactivating)
3999   Записывает в bInProcessOfDeactivating значение true
4000   Записывает в NumExpectedPausers значение INDEX_NONE
4001   Записывает в NumObservedPausers значение 0
4004   Объявляет — FGameFeatureDeactivatingContext Context(StateProperties.PluginName, [this](FStringView InPauserTag) { OnPauserCompleted(InPauserTag); });
4005   Вызывает UGameFeaturesSubsystem::Get().OnGameFeatureDeactivating(StateProperties.GameFeatureData, StateProperties.PluginName, Context, StateProperties.PluginIdentifier)
4006   Записывает в NumExpectedPausers значение Context.NumPausers
4009   Если (NumExpectedPausers > 0)
4011     Объявляет — FGameFeaturePauseStateChangeContext PauseContext(UE::GameFeatures::ToString(EGameFeaturePluginState::Deactivating), TEXT("PendingDeactivationCallbacks"), true);
4012     Вызывает UGameFeaturesSubsystem::Get().OnGameFeaturePauseChange(StateProperties.PluginIdentifier, StateProperties.PluginName, PauseContext)
4016 Если (NumExpectedPausers == NumObservedPausers)
4019   Если (NumExpectedPausers > 0)
4021     Объявляет — FGameFeaturePauseStateChangeContext PauseContext(UE::GameFeatures::ToString(EGameFeaturePluginState::Deactivating), TEXT(""), false);
4022     Вызывает UGameFeaturesSubsystem::Get().OnGameFeaturePauseChange(StateProperties.PluginIdentifier, StateProperties.PluginName, PauseContext)
4025   Если (!bHasUnloaded && StateProperties.Destination.MaxState == EGameFeaturePluginState::Loaded)
4029     Записывает в bHasUnloaded значение true
4030     Вызывает UpdateStateMachineDeferred()
4032   Иначе
4034     Вызывает StateStatus.SetTransition(EGameFeaturePluginState::Loaded)
4037 Иначе
4039   Вызывает UE_LOGF(LogGameFeatures, Log, "Game feature %ls deactivation paused until %d observer tasks complete their deactivation", *GetPathNameSafe(StateProperties.GameFeatureData), NumExpectedPausers - NumObservedPausers)
```

<a id="sym-611050"></a>

## FGameFeaturePluginState_Deactivating::UpdateState::__anon821baa5f1b02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4004 · function

```
FGameFeaturePluginState_Deactivating::UpdateState::__anon821baa5f1b02(FStringView InPauserTag)
```

Лямбда AST · строки 4004–4004

```
4004 Захват лямбды — [this]
4004 Вызывает OnPauserCompleted(InPauserTag)
```

<a id="sym-611051"></a>

## FActivatingDependenciesTransitionPolicy::GetPluginDependencyStateMachines

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4054 · function

```
bool FActivatingDependenciesTransitionPolicy::GetPluginDependencyStateMachines(const FGameFeaturePluginStateMachineProperties & InStateProperties,TArray<UGameFeaturePluginStateMachine * > & OutDependencyMachines)
```

AST · строки 4054–4060

```
4056 Объявляет — UGameFeaturesSubsystem& GameFeaturesSubsystem = UGameFeaturesSubsystem::Get();
4058 Возвращает GameFeaturesSubsystem.FindPluginDependencyStateMachinesToActivate( InStateProperties.PluginIdentifier.GetFullPluginURL(), InStateProperties.PluginInstalledFilename, OutDependencyMachines)
```

<a id="sym-611052"></a>

## FActivatingDependenciesTransitionPolicy::GetDependencyStateRange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4062 · function

```
FGameFeaturePluginStateRange FActivatingDependenciesTransitionPolicy::GetDependencyStateRange()
```

Возвращает результат FGameFeaturePluginStateRange с аргументами EGameFeaturePluginState::Active, EGameFeaturePluginState::Active. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4062–4065

```
4064 Возвращает FGameFeaturePluginStateRange(EGameFeaturePluginState::Active, EGameFeaturePluginState::Active)
```

<a id="sym-611053"></a>

## FActivatingDependenciesTransitionPolicy::GetTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4067 · function

```
EGameFeaturePluginState FActivatingDependenciesTransitionPolicy::GetTransitionState()
```

AST · строки 4067–4070

```
4069 Возвращает EGameFeaturePluginState::Activating
```

<a id="sym-611054"></a>

## FActivatingDependenciesTransitionPolicy::GetErrorState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4072 · function

```
EGameFeaturePluginState FActivatingDependenciesTransitionPolicy::GetErrorState()
```

AST · строки 4072–4075

```
4074 Возвращает EGameFeaturePluginState::ErrorActivatingDependencies
```

<a id="sym-611055"></a>

## FActivatingDependenciesTransitionPolicy::ExcludeDepedenciesFromBatchProcessing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4077 · function

```
bool FActivatingDependenciesTransitionPolicy::ExcludeDepedenciesFromBatchProcessing()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4077–4080

```
4079 Возвращает true
```

<a id="sym-611056"></a>

## FActivatingDependenciesTransitionPolicy::ShouldWaitForDependencies

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4082 · function

```
bool FActivatingDependenciesTransitionPolicy::ShouldWaitForDependencies()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4082–4085

```
4084 Возвращает true
```

<a id="sym-611057"></a>

## FGameFeaturePluginState_Activating::CanBatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4098 · function

```
bool FGameFeaturePluginState_Activating::CanBatchProcess() const
```

AST · строки 4098–4101

```
4100 Возвращает FGameFeaturePluginState::CanBatchProcess() && AllowIniLoading()
```

<a id="sym-611058"></a>

## FGameFeaturePluginState_Activating::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4103 · function

```
void FGameFeaturePluginState_Activating::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 4103–4144

```
4105 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Activating)
4106 Вызывает check(GEngine)
4107 Вызывает check(StateProperties.GameFeatureData)
4110 Если (StateProperties.bIsLoadingLocalizationData)
4112   Если (AllowAsyncLoading())
4114     Завершает вызов без значения
4117   Вызывает FTextLocalizationManager::Get().WaitForAsyncTasks()
4118   Записывает в StateProperties.bIsLoadingLocalizationData значение false
4121 Если (IsWaitingForBatchProcessing())
4123   Завершает вызов без значения
4126 Если (!WasBatchProcessed())
4128   Если (AllowIniLoading())
4130     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Activating_InitIni)
4131     Вызывает StateProperties.GameFeatureData->InitializeHierarchicalPluginIniFiles(StateProperties.PluginInstalledFilename)
4136 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Activating_SendEvents)
4137 Объявляет — FGameFeatureActivatingContext Context;
4138 Вызывает UGameFeaturesSubsystem::Get().OnGameFeatureActivating(StateProperties.GameFeatureData, StateProperties.PluginName, Context, StateProperties.PluginIdentifier)
4141 Операция — static_assert(UE::GameFeatures::NextStateTowardsTerminal[EGameFeaturePluginState::Activating] == EGameFeaturePluginState::Active);
4142 Операция — static_assert(UE::GameFeatures::NextStateTowardsActive[EGameFeaturePluginState::Activating] == EGameFeaturePluginState::Active);
4143 Вызывает StateStatus.SetTransition(EGameFeaturePluginState::Active)
```

<a id="sym-611059"></a>

## FGameFeaturePluginState_Activating::BatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4146 · function

```
void FGameFeaturePluginState_Activating::BatchProcess(TConstArrayView<UGameFeaturePluginStateMachine * > GFPs)
```

AST · строки 4146–4163

```
4148 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_BatchProcess_OnFenceCompleteActivating)
4149 Объявляет — UGameFeaturesSubsystem& GFPSubSys = UGameFeaturesSubsystem::Get();
4151 Объявляет — TArray<FString> PluginInstalledFilenames;
4152 Вызывает PluginInstalledFilenames.Reserve(GFPs.Num())
4154 Перебор — for (const UGameFeaturePluginStateMachine* GFPSM : GFPs)
4156   Вызывает PluginInstalledFilenames.Emplace(GFPSubSys.GetProperties(GFPSM).PluginInstalledFilename)
4160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_BatchActivating_InitIni)
4161 Вызывает UGameFeatureData::InitializeHierarchicalPluginIniFiles(PluginInstalledFilenames)
```

<a id="sym-611060"></a>

## FGameFeaturePluginState_Active::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4170 · function

```
void FGameFeaturePluginState_Active::BeginState()
```

AST · строки 4170–4179

```
4172 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Active)
4173 Вызывает check(GEngine)
4176 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_Active_SendEvents)
4177 Вызывает UGameFeaturesSubsystem::Get().OnGameFeatureActivated(StateProperties.GameFeatureData, StateProperties.PluginName, StateProperties.PluginIdentifier)
```

<a id="sym-611061"></a>

## UE::GameFeatures::TBatchProcessHelperWrapper::ImplementsBatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4196 · function

```
bool UE::GameFeatures::TBatchProcessHelperWrapper::ImplementsBatchProcess()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4196–4199

```
4198 Возвращает false
```

<a id="sym-611062"></a>

## UE::GameFeatures::TBatchProcessHelperWrapper::BatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4200 · function

```
void UE::GameFeatures::TBatchProcessHelperWrapper::BatchProcess(TConstArrayView<UGameFeaturePluginStateMachine * >)
```

Передаёт управление check с аргументами !"Not implemented". Сам вызов записан как отдельная инструкция.

AST · строки 4200–4203

```
4202 Вызывает check(!"Not implemented")
```

<a id="sym-611063"></a>

## UE::GameFeatures::TBatchProcessHelperWrapper::ImplementsBatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4209 · function

```
bool UE::GameFeatures::TBatchProcessHelperWrapper::ImplementsBatchProcess()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4209–4212

```
4211 Возвращает true
```

<a id="sym-611064"></a>

## UE::GameFeatures::TBatchProcessHelperWrapper::BatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4214 · function

```
void UE::GameFeatures::TBatchProcessHelperWrapper::BatchProcess(TConstArrayView<UGameFeaturePluginStateMachine * > GFPSMs)
```

Передаёт управление T::BatchProcess с аргументами GFPSMs. Сам вызов записан как отдельная инструкция.

AST · строки 4214–4217

```
4216 Вызывает T::BatchProcess(GFPSMs)
```

<a id="sym-611065"></a>

## UE::GameFeatures::FBatchProcessHelperFunctors::FBatchProcessHelperFunctors

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4225 · prototype

```
UE::GameFeatures::FBatchProcessHelperFunctors::FBatchProcessHelperFunctors()
```

Явное объявление · строки 4225–4225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-611066"></a>

## UE::GameFeatures::FBatchProcessHelperFunctors::FBatchProcessHelperFunctors

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4227 · function

```
UE::GameFeatures::FBatchProcessHelperFunctors::FBatchProcessHelperFunctors(FImplementsBatchProcessPtr InImplementsBatchProcessPtr,FBatchProcessPtr InBatchProcessPtr)
```

AST · строки 4227–4232

```
4228 Инициализирует — : ImplementsBatchProcess(InImplementsBatchProcessPtr) , BatchProcess(InBatchProcessPtr)
4230 Пустое тело функции.
```

<a id="sym-611067"></a>

## UGameFeaturePluginStateMachine::UGameFeaturePluginStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4245 · function

```
UGameFeaturePluginStateMachine::UGameFeaturePluginStateMachine(const FObjectInitializer & ObjectInitializer)
```

AST · строки 4245–4251

```
4246 Инициализирует — : Super(ObjectInitializer) , bInUpdateStateMachine(false) , bRegisteredAsTransitioningGFPSM(false)
4249 Пустое тело функции.
```

<a id="sym-611068"></a>

## AsDestinationState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4253 · function

```
FDestinationGameFeaturePluginState * AsDestinationState(FGameFeaturePluginState * InState)
```

AST · строки 4253–4260

```
4255 Если (InState)
4257   Возвращает InState->AsDestinationState()
4259 Возвращает nullptr
```

<a id="sym-611069"></a>

## UE::GameFeatures::FScopedPauseStateMachineExecution::FScopedPauseStateMachineExecution

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4262 · function

```
UE::GameFeatures::FScopedPauseStateMachineExecution::FScopedPauseStateMachineExecution(UE::GameFeatures::FStateMachineExecutor * InExecutor)
```

Границы Ctags · строки 4262–4269

```
4265 Если (Executor)
4267   Записывает в bOldPaused значение Executor->PauseExecution()
```

<a id="sym-611070"></a>

## UE::GameFeatures::FScopedPauseStateMachineExecution::~FScopedPauseStateMachineExecution

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4271 · function

```
UE::GameFeatures::FScopedPauseStateMachineExecution::~FScopedPauseStateMachineExecution()
```

Границы Ctags · строки 4271–4277

```
4273 Если (Executor)
4275   Вызывает Executor->TryResumeExecution(bOldPaused)
```

<a id="sym-611071"></a>

## UE::GameFeatures::FStateMachineExecutor::FStateMachineExecutor

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4279 · function

```
UE::GameFeatures::FStateMachineExecutor::FStateMachineExecutor(UGameFeaturesSubsystem * InOwningSubsystem)
```

Границы Ctags · строки 4279–4282

```
4281 Пустое тело функции.
```

<a id="sym-611072"></a>

## UE::GameFeatures::FStateMachineExecutor::~FStateMachineExecutor

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4283 · function

```
UE::GameFeatures::FStateMachineExecutor::~FStateMachineExecutor()
```

Границы Ctags · строки 4283–4285

```
4284 Пустое тело функции.
```

<a id="sym-611073"></a>

## UE::GameFeatures::FStateMachineExecutor::PauseExecution

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4287 · function

```
bool UE::GameFeatures::FStateMachineExecutor::PauseExecution()
```

Границы Ctags · строки 4287–4292

```
4289 Объявляет — bool OldValue = bPauseImmediateExecution;
4290 Записывает в bPauseImmediateExecution значение true
4291 Возвращает OldValue
```

<a id="sym-611074"></a>

## UE::GameFeatures::FStateMachineExecutor::TryResumeExecution

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4294 · function

```
void UE::GameFeatures::FStateMachineExecutor::TryResumeExecution(bool bStayPaused)
```

Границы Ctags с фрагментами · строки 4294–4303

```
4296 Записывает в bPauseImmediateExecution значение bStayPaused
4297 Если (!bPauseImmediateExecution)
4299   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FStateMachineExecutor::TryResumeExecution")
4301   Вызывает UpdateStateMachines(0.0f)
```

<a id="sym-611075"></a>

## UE::GameFeatures::FStateMachineExecutor::UpdateStateMachines

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4305 · function

```
bool UE::GameFeatures::FStateMachineExecutor::UpdateStateMachines(float DeltaTime,int32 MaxIterations)
```

Границы Ctags с фрагментами · строки 4305–4411

```
4307 Объявляет — const double StartTime = UE::GameFeatures::bRealtimeMode ? FPlatformTime::Seconds() : 0.0;
4308 Объявляет — UAssetManager& LocalAssetManager = UAssetManager::Get();
4309 Вызывает LocalAssetManager.PushBulkScanning()
4310 Операция — ON_SCOPE_EXIT { LocalAssetManager.PopBulkScanning(); }
4315 Если (UE::GameFeatures::ExecutionOptions.bGrouped)
4319   Объявляет — TGuardValue<bool> GuardPause(bPauseImmediateExecution, true);
4321   Объявляет — TArray<UGameFeaturePluginStateMachine*> Queues[EGameFeaturePluginState::MAX];
4322   Цикл — for (int32 Iteration = 0; Iteration < MaxIterations; ++Iteration)
4324     Если (UE::GameFeatures::ExecutionOptions.bShuffle)
4326       Вызывает Algo::RandomShuffle(OrderedUpdateQueue)
4328     Иначе
4328       Если (UE::GameFeatures::ExecutionOptions.bReverse)
4330         Вызывает Algo::Reverse(OrderedUpdateQueue)
4334     Перебор — for (FStateMachineId Id : OrderedUpdateQueue)
4336       Объявляет — UGameFeaturePluginStateMachine* StateMachine = OwningSubsystem->GameFeaturePluginStateMachines.FindRef(Id);
4337       Если (ensureMsgf(StateMachine, TEXT("State machine %lld wasn't present in subsystem when trying to update it"), Id))
4339         Записывает в StateMachine->StateProperties.bQueuedForUpdate значение false
4340         Вызывает Queues[StateMachine->StateProperties.CurrentState].Add(StateMachine)
4343     Вызывает OrderedUpdateQueue.Reset()
4346     Объявляет — EGameFeaturePluginState State = EGameFeaturePluginState::UnknownStatus;
4347     Перебор — for (EGameFeaturePluginState It : TEnumRange<EGameFeaturePluginState>())
4349       Если (Queues[It].Num() > 0)
4351         Записывает в State значение It
4352         Выходит из ближайшего цикла или switch — break;
4356     Если (Queues[State].IsEmpty())
4359       Выходит из ближайшего цикла или switch — break;
4362     Объявляет — bool bTimeLimitReached = UpdateStateMachinesGrouped(StartTime, DeltaTime, State, MakeArrayView(Queues[State]));
4363     Вызывает Queues[State].Reset()
4364     Если (bTimeLimitReached)
4366       Вызывает OrderedUpdateQueue.Reserve(OrderedUpdateQueue.Num() + Algo::TransformAccumulate(Queues, UE_PROJECTION(GetNum), 0))
4369       Перебор — for (EGameFeaturePluginState It : TEnumRange<EGameFeaturePluginState>())
4371         Вызывает Algo::Transform(Queues[It], OrderedUpdateQueue, [](UGameFeaturePluginStateMachine* StateMachine) { StateMachine->StateProperties.bQueuedForUpdate = true; return StateMachine->StateProperties.Id; })
4377       Выходит из ближайшего цикла или switch — break;
4381 Иначе
4383   Если (UE::GameFeatures::ExecutionOptions.bShuffle)
4385     Вызывает Algo::RandomShuffle(OrderedUpdateQueue)
4387   Иначе
4387     Если (UE::GameFeatures::ExecutionOptions.bReverse)
4389       Вызывает Algo::Reverse(OrderedUpdateQueue)
4393   Объявляет — TArray<UGameFeaturePluginStateMachine*> LocalUpdateQueue;
4394   Вызывает LocalUpdateQueue.Reserve(OrderedUpdateQueue.Num())
4395   Перебор — for (const FStateMachineId& Id : OrderedUpdateQueue)
4397     Объявляет — UGameFeaturePluginStateMachine* StateMachine = OwningSubsystem->GameFeaturePluginStateMachines.FindRef(Id);
4398     Если (ensureMsgf(StateMachine, TEXT("State machine %lld wasn't present in subsystem when trying to update it"), Id))
4400       Вызывает LocalUpdateQueue.Add(StateMachine)
4401       Записывает в StateMachine->StateProperties.bQueuedForUpdate значение false
4404   Вызывает OrderedUpdateQueue.Reset()
4406   Вызывает UpdateStateMachinesRealtime(StartTime, DeltaTime, LocalUpdateQueue)
4410 Возвращает OrderedUpdateQueue.Num() > 0
```

<a id="sym-611076"></a>

## UE::GameFeatures::FStateMachineExecutor::UpdateStateMachines::__anon821baa5f1c02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4372 · function

```
UE::GameFeatures::FStateMachineExecutor::UpdateStateMachines::__anon821baa5f1c02(UGameFeaturePluginStateMachine* StateMachine)
```

Лямбда AST · строки 4372–4375

```
4371 Захват лямбды — []
4373 Записывает в StateMachine->StateProperties.bQueuedForUpdate значение true
4374 Возвращает StateMachine->StateProperties.Id
```

<a id="sym-611077"></a>

## UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesRealtime

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4413 · function

```
bool UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesRealtime(double StartTime,float DeltaTime,TConstArrayView<UGameFeaturePluginStateMachine * > LocalUpdateQueue)
```

Границы Ctags · строки 4413–4448

```
4415 Если (bRealtimeMode)
4417   Цикл — for (int32 i=0; i < LocalUpdateQueue.Num(); ++i)
4419     Объявляет — UGameFeaturePluginStateMachine* StateMachine = LocalUpdateQueue[i];
4420     Вызывает OwningSubsystem->UpdateStateMachine(StateMachine, {})
4422     Объявляет — const double ElapsedTime = FPlatformTime::Seconds() - StartTime;
4423     Если ((ElapsedTime > RealtimeAllottedTime) || ((DeltaTime + ElapsedTime) > RealtimeMaxFrameTime))
4427       Объявляет — TConstArrayView<UGameFeaturePluginStateMachine*> Remaining = LocalUpdateQueue.RightChop(i+1);
4428       Вызывает OrderedUpdateQueue.InsertZeroed(0, Remaining.Num())
4429       Цикл — for (int32 j=0; j < Remaining.Num(); ++j)
4431         Объявляет — UGameFeaturePluginStateMachine* StateMachineToRequeue = Remaining[j];
4432         Записывает в StateMachineToRequeue->StateProperties.bQueuedForUpdate значение true
4433         Записывает в OrderedUpdateQueue[j] значение StateMachineToRequeue->StateProperties.Id
4436       Возвращает true
4440 Иначе
4442   Перебор — for (UGameFeaturePluginStateMachine* StateMachine : LocalUpdateQueue)
4444     Вызывает OwningSubsystem->UpdateStateMachine(StateMachine, {})
4447 Возвращает false
```

<a id="sym-611078"></a>

## UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesGrouped

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4450 · function

```
bool UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesGrouped(double StartTime,float DeltaTime,EGameFeaturePluginState State,TConstArrayView<UGameFeaturePluginStateMachine * > StateMachines)
```

Границы Ctags с фрагментами · строки 4450–4465

```
4452 Выбор ветви — switch (State)
4454   Операция — #define GFP_STATE_OP(STATE_NAME, TXT) \ case EGameFeaturePluginState::STATE_NAME: \ { \ TRACE_CPUPROFILER_EVENT_SCOPE_STR("UpdateStateMachinesGrouped<" #STATE_NAME ">"); \ return UpdateStateMachinesGrouped<EGameFeaturePluginState::STATE_NAME>(StartTime, DeltaTime, StateMachines);\ } \ break;
4461   Вызывает GAME_FEATURE_PLUGIN_STATE_LIST(GFP_STATE_OP)
4462   Операция — #undef GFP_STATE_OP
4464 Возвращает false
```

<a id="sym-611079"></a>

## UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesGrouped

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4468 · function

```
bool UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesGrouped(double StartTime,float DeltaTime,TConstArrayView<UGameFeaturePluginStateMachine * > StateMachines)
```

Возвращает результат UpdateStateMachinesRealtime с аргументами StartTime, DeltaTime, StateMachines. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4468–4471

```
4470 Возвращает UpdateStateMachinesRealtime(StartTime, DeltaTime, StateMachines)
```

<a id="sym-611080"></a>

## UE::GameFeatures::FStateMachineExecutor::QueueUpdateStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4473 · function

```
void UE::GameFeatures::FStateMachineExecutor::QueueUpdateStateMachine(FGameFeaturePluginStateMachineProperties & InProperties)
```

Границы Ctags · строки 4473–4483

```
4475 Если (!InProperties.bQueuedForUpdate)
4477   Вызывает ensureMsgf(OwningSubsystem->GameFeaturePluginStateMachines.FindRef(InProperties.Id), TEXT("State machine %lld wasn't present in subsystem when trying to update it"), InProperties.Id)
4479   Вызывает OwningSubsystem->EnableTick()
4480   Вызывает OrderedUpdateQueue.Add(InProperties.Id)
4481   Записывает в InProperties.bQueuedForUpdate значение true
```

<a id="sym-611081"></a>

## UE::GameFeatures::FStateMachineExecutor::TryUpdateStateMachineImmediate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4485 · function

```
void UE::GameFeatures::FStateMachineExecutor::TryUpdateStateMachineImmediate(int64 Id)
```

Границы Ctags · строки 4485–4504

```
4487 Объявляет — UGameFeaturePluginStateMachine* StateMachine = OwningSubsystem->GameFeaturePluginStateMachines.FindRef(Id);
4488 Если (ensureMsgf(StateMachine, TEXT("State machine %lld wasn't present in subsystem when trying to update it immediately"), Id))
4490   Если (StateMachine->StateProperties.bQueuedForUpdate)
4492     Завершает вызов без значения
4494   Иначе
4494     Если (bPauseImmediateExecution)
4496       Вызывает QueueUpdateStateMachine(StateMachine->StateProperties)
4498     Иначе
4500       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FStateMachineExecutor Exectuting State Machine Immediately")
4501       Вызывает OwningSubsystem->UpdateStateMachine(StateMachine)
```

<a id="sym-611082"></a>

## UE::GameFeatures::FStateMachineExecutor::TryUpdateStateMachineImmediate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4506 · function

```
void UE::GameFeatures::FStateMachineExecutor::TryUpdateStateMachineImmediate(FGameFeaturePluginStateMachineProperties & InProperties)
```

Границы Ctags · строки 4506–4524

```
4508 Если (InProperties.bQueuedForUpdate)
4510   Завершает вызов без значения
4512 Иначе
4512   Если (bPauseImmediateExecution)
4514     Вызывает QueueUpdateStateMachine(InProperties)
4516   Иначе
4518     Объявляет — UGameFeaturePluginStateMachine* StateMachine = OwningSubsystem->GameFeaturePluginStateMachines.FindRef(InProperties.Id);
4519     Если (ensureMsgf(StateMachine, TEXT("State machine %lld wasn't present in subsystem when trying to update it immediately"), InProperties.Id))
4521       Вызывает OwningSubsystem->UpdateStateMachine(StateMachine)
```

<a id="sym-611083"></a>

## UGameFeaturesSubsystem::InitStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4526 · function

```
void UGameFeaturesSubsystem::InitStateMachine(UGameFeaturePluginStateMachine * This,int64 InId,FGameFeaturePluginIdentifier InPluginIdentifier,const FGameFeatureProtocolOptions & InProtocolOptions)
```

AST с фрагментами · строки 4526–4571

```
4532 Вызывает LLM_SCOPE_BYTAG(GFP)
4534 Вызывает check(GetCurrentState(This) == EGameFeaturePluginState::Uninitialized)
4535 Объявляет — FString PluginName{InPluginIdentifier.GetPluginName()};
4537 Объявляет — FGameFeaturePluginRequestUpdateStateMachine UpdateCallback;
4538 Если (!StateMachineExecutor)
4540   Вызывает UpdateCallback.BindWeakLambda(this, [this, PluginName, WeakThis=MakeWeakObjectPtr(This)]() { if (UGameFeaturePluginStateMachine* This = WeakThis.Get()) { UpdateStateMachine(This); } else { UE_LOGFMT(LogGameFeatures, Warning, "State machine pointer for {Plugin} became unexpectedly null.", PluginName); } })
4554 Объявляет — constexpr EGameFeaturePluginState InitialState = EGameFeaturePluginState::UnknownStatus;
4555 Записывает в This->StateProperties значение FGameFeaturePluginStateMachineProperties( InId, MoveTemp(InPluginIdentifier), InitialState, StateMachineExecutor.Get(), UpdateCallback)
4562 Записывает в This->StateProperties.ProtocolOptions значение InProtocolOptions
4563 Записывает в This->Executor значение StateMachineExecutor.Get()
4565 Операция — #define GAME_FEATURE_PLUGIN_STATE_MAKE_STATE(inEnum, inText) This->AllStates[EGameFeaturePluginState::inEnum] = MakeUnique<FGameFeaturePluginState_##inEnum>(EGameFeaturePluginState::inEnum, This->StateProperties);
4566 Вызывает GAME_FEATURE_PLUGIN_STATE_LIST(GAME_FEATURE_PLUGIN_STATE_MAKE_STATE)
4567 Операция — #undef GAME_FEATURE_PLUGIN_STATE_MAKE_STATE
4569 Вызывает CheckAddBatchingRequestForCurrentState(This)
4570 Вызывает This->AllStates[This->StateProperties.CurrentState]->BeginState()
```

<a id="sym-611084"></a>

## UGameFeaturesSubsystem::InitStateMachine::__anon821baa5f1d02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4542 · function

```
UGameFeaturesSubsystem::InitStateMachine::__anon821baa5f1d02()
```

Лямбда AST · строки 4542–4551

```
4541 Захват лямбды — [this, PluginName, WeakThis=MakeWeakObjectPtr(This)]
4543 Если (UGameFeaturePluginStateMachine* This = WeakThis.Get())
4545   Вызывает UpdateStateMachine(This)
4547 Иначе
4549   Вызывает UE_LOGFMT(LogGameFeatures, Warning, "State machine pointer for {Plugin} became unexpectedly null.", PluginName)
```

<a id="sym-611085"></a>

## UGameFeaturesSubsystem::SetDestination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4573 · function

```
bool UGameFeaturesSubsystem::SetDestination(UGameFeaturePluginStateMachine * This,FGameFeaturePluginStateRange InDestination,FGameFeatureStateTransitionComplete OnFeatureStateTransitionComplete,FDelegateHandle * OutCallbackHandle)
```

AST с фрагментами · строки 4573–4725

```
4575 Вызывает LLM_SCOPE_BYTAG(GFP)
4577 Вызывает check(IsValidDestinationState(This, InDestination.MinState))
4578 Вызывает check(IsValidDestinationState(This, InDestination.MaxState))
4580 Объявляет — bool bDestinationSet = false;
4581 Объявляет — bool bDestinationChanged = false;
4583 Ветка препроцессора — #if !UE_BUILD_SHIPPING
4584   Операция — ON_SCOPE_EXIT { if (bDestinationChanged && GetPluginDebugStateEnabled(GetPluginURL(This))) { PLATFORM_BREAK(); } }
4594 Если (!InDestination.IsValid())
4597   Возвращает false
4599 Иначе
4599   Если (This->StateProperties.CurrentState == EGameFeaturePluginState::Terminal && !InDestination.Contains(EGameFeaturePluginState::Terminal))
4602     Возвращает false
4606 Если (InDestination.MinState > This->StateProperties.MaximumState)
4608   Вызывает UE_LOGFMT(LogGameFeatures, Warning, "Ignoring request to change game feature destination to {DestinationRange} because maximum state is {MaximumState}", InDestination, This->StateProperties.MaximumState)
4610   Возвращает false
4613 Если (InDestination.MaxState > This->StateProperties.MaximumState)
4615   Записывает в InDestination.MaxState значение This->StateProperties.MaximumState
4616   Вызывает UE_LOGFMT(LogGameFeatures, Log, "Limited state transition for GFP {Name} to maximum state {MaximumState}", GetGameFeatureName(This), This->StateProperties.MaximumState)
4619 Если (!IsRunning(This))
4623   Если (OutCallbackHandle)
4625     Вызывает OutCallbackHandle->Reset()
4628   Объявляет — FDestinationGameFeaturePluginState* CurrState = This->AllStates[This->StateProperties.CurrentState]->AsDestinationState();
4630   Если (InDestination.Contains(This->StateProperties.CurrentState))
4632     Вызывает OnFeatureStateTransitionComplete.ExecuteIfBound(This, MakeValue())
4634   Иначе
4636     Если (This->StateProperties.CurrentState < InDestination)
4638       Объявляет — FDestinationGameFeaturePluginState* MinDestState = This->AllStates[InDestination.MinState]->AsDestinationState();
4639       Объявляет — FDelegateHandle CallbackHandle = MinDestState->OnDestinationStateReached.Add(MoveTemp(OnFeatureStateTransitionComplete));
4640       Если (OutCallbackHandle)
4642         Записывает в *OutCallbackHandle значение CallbackHandle
4645     Иначе
4645       Если (This->StateProperties.CurrentState > InDestination)
4647         Объявляет — FDestinationGameFeaturePluginState* MaxDestState = This->AllStates[InDestination.MaxState]->AsDestinationState();
4648         Объявляет — FDelegateHandle CallbackHandle = MaxDestState->OnDestinationStateReached.Add(MoveTemp(OnFeatureStateTransitionComplete));
4649         Если (OutCallbackHandle)
4651           Записывает в *OutCallbackHandle значение CallbackHandle
4655     Записывает в This->StateProperties.Destination значение InDestination
4656     Вызывает This->StateProperties.UpdateStateMachineImmediate()
4657     Записывает в bDestinationChanged значение true
4660   Записывает в bDestinationSet значение true
4662 Иначе
4662   Если (TOptional<FGameFeaturePluginStateRange> NewDestination = This->StateProperties.Destination.Intersect(InDestination))
4667     Если (OutCallbackHandle)
4669       Вызывает OutCallbackHandle->Reset()
4672     Если (This->StateProperties.CurrentState < This->StateProperties.Destination)
4674       Записывает в This->StateProperties.Destination значение *NewDestination
4676       Если (InDestination.Contains(This->StateProperties.CurrentState))
4679         Вызывает OnFeatureStateTransitionComplete.ExecuteIfBound(This, MakeValue())
4681       Иначе
4683         Объявляет — FDestinationGameFeaturePluginState* MinDestState = This->AllStates[InDestination.MinState]->AsDestinationState();
4684         Объявляет — FDelegateHandle CallbackHandle = MinDestState->OnDestinationStateReached.Add(MoveTemp(OnFeatureStateTransitionComplete));
4685         Если (OutCallbackHandle)
4687           Записывает в *OutCallbackHandle значение CallbackHandle
4689         Записывает в bDestinationChanged значение true
4692     Иначе
4692       Если (This->StateProperties.CurrentState > This->StateProperties.Destination)
4694         Записывает в This->StateProperties.Destination значение *NewDestination
4696         Если (InDestination.Contains(This->StateProperties.CurrentState))
4699           Вызывает OnFeatureStateTransitionComplete.ExecuteIfBound(This, MakeValue())
4701         Иначе
4703           Объявляет — FDestinationGameFeaturePluginState* MaxDestState = This->AllStates[InDestination.MaxState]->AsDestinationState();
4704           Объявляет — FDelegateHandle CallbackHandle = MaxDestState->OnDestinationStateReached.Add(MoveTemp(OnFeatureStateTransitionComplete));
4705           Если (OutCallbackHandle)
4707             Записывает в *OutCallbackHandle значение CallbackHandle
4709           Записывает в bDestinationChanged значение true
4712       Иначе
4714         Вызывает checkf(false, TEXT("IsRunning() returned true but state machine has reached destination!"))
4717     Записывает в bDestinationSet значение true
4719   Иначе
4724 Возвращает bDestinationSet
```

<a id="sym-611086"></a>

## UGameFeaturesSubsystem::TryCancel

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4727 · function

```
bool UGameFeaturesSubsystem::TryCancel(UGameFeaturePluginStateMachine * This,FGameFeatureStateTransitionCanceled OnFeatureStateTransitionCanceled,FDelegateHandle * OutCallbackHandle) const
```

AST · строки 4727–4747

```
4729 Если (!IsRunning(This))
4731   Возвращает false
4734 Вызывает LLM_SCOPE_BYTAG(GFP)
4736 Записывает в This->StateProperties.bTryCancel значение true
4737 Объявляет — FDelegateHandle CallbackHandle = This->StateProperties.OnTransitionCanceled.Add(MoveTemp(OnFeatureStateTransitionCanceled));
4738 Если (OutCallbackHandle)
4740   Записывает в *OutCallbackHandle значение CallbackHandle
4743 Объявляет — const EGameFeaturePluginState CurrentState = GetCurrentState(This);
4744 Вызывает This->AllStates[CurrentState]->TryCancelState()
4746 Возвращает true
```

<a id="sym-611087"></a>

## UGameFeaturesSubsystem::TryUpdatePluginProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4749 · function

```
UE::GameFeatures::FResult UGameFeaturesSubsystem::TryUpdatePluginProtocolOptions(UGameFeaturePluginStateMachine * This,const FGameFeatureProtocolOptions & InOptions,bool & bOutDidUpdate) const
```

AST · строки 4749–4765

```
4751 Записывает в bOutDidUpdate значение false
4753 Если (This->StateProperties.ProtocolOptions == InOptions)
4755   Возвращает MakeValue()
4758 Вызывает LLM_SCOPE_BYTAG(GFP)
4760 Объявляет — const EGameFeaturePluginState CurrentState = GetCurrentState(This);
4761 Объявляет — UE::GameFeatures::FResult Result = This->AllStates[CurrentState]->TryUpdateProtocolOptions(InOptions);
4762 Записывает в bOutDidUpdate значение Result.HasValue()
4764 Возвращает Result
```

<a id="sym-611088"></a>

## UGameFeaturesSubsystem::RemovePendingTransitionCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4767 · function

```
void UGameFeaturesSubsystem::RemovePendingTransitionCallback(UGameFeaturePluginStateMachine * This,FDelegateHandle InHandle) const
```

AST · строки 4767–4781

```
4769 Цикл — for (std::underlying_type<EGameFeaturePluginState>::type iState = 0; iState < EGameFeaturePluginState::MAX; ++iState)
4773   Если (FDestinationGameFeaturePluginState* DestState = AsDestinationState(This->AllStates[iState].Get()))
4775     Если (DestState->OnDestinationStateReached.Remove(InHandle))
4777       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-611089"></a>

## UGameFeaturesSubsystem::RemovePendingTransitionCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4783 · function

```
void UGameFeaturesSubsystem::RemovePendingTransitionCallback(UGameFeaturePluginStateMachine * This,FDelegateUserObject DelegateObject) const
```

AST · строки 4783–4797

```
4785 Цикл — for (std::underlying_type<EGameFeaturePluginState>::type iState = 0; iState < EGameFeaturePluginState::MAX; ++iState)
4789   Если (FDestinationGameFeaturePluginState* DestState = AsDestinationState(This->AllStates[iState].Get()))
4791     Если (DestState->OnDestinationStateReached.RemoveAll(DelegateObject))
4793       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-611090"></a>

## UGameFeaturesSubsystem::RemovePendingCancelCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4799 · function

```
void UGameFeaturesSubsystem::RemovePendingCancelCallback(UGameFeaturePluginStateMachine * This,FDelegateHandle InHandle) const
```

Передаёт управление This->StateProperties.OnTransitionCanceled.Remove с аргументами InHandle. Сам вызов записан как отдельная инструкция.

AST · строки 4799–4802

```
4801 Вызывает This->StateProperties.OnTransitionCanceled.Remove(InHandle)
```

<a id="sym-611091"></a>

## UGameFeaturesSubsystem::RemovePendingCancelCallback

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4804 · function

```
void UGameFeaturesSubsystem::RemovePendingCancelCallback(UGameFeaturePluginStateMachine * This,FDelegateUserObject DelegateObject) const
```

Передаёт управление This->StateProperties.OnTransitionCanceled.RemoveAll с аргументами DelegateObject. Сам вызов записан как отдельная инструкция.

AST · строки 4804–4807

```
4806 Вызывает This->StateProperties.OnTransitionCanceled.RemoveAll(DelegateObject)
```

<a id="sym-611092"></a>

## UGameFeaturesSubsystem::GetGameFeatureName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4809 · function

```
const FString & UGameFeaturesSubsystem::GetGameFeatureName(const UGameFeaturePluginStateMachine * This) const
```

Границы Ctags · строки 4809–4820

```
4811 Объявляет — FString PluginFilename;
4812 Если (!This->StateProperties.PluginName.IsEmpty())
4814   Возвращает This->StateProperties.PluginName
4816 Иначе
4818   Возвращает This->StateProperties.PluginIdentifier.GetFullPluginURL()
```

<a id="sym-611093"></a>

## UGameFeaturesSubsystem::GetPluginIdentifier

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4822 · function

```
const FGameFeaturePluginIdentifier & UGameFeaturesSubsystem::GetPluginIdentifier(const UGameFeaturePluginStateMachine * This) const
```

Границы Ctags · строки 4822–4825

```
4824 Возвращает This->StateProperties.PluginIdentifier
```

<a id="sym-611094"></a>

## UGameFeaturesSubsystem::GetPluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4827 · function

```
const FString & UGameFeaturesSubsystem::GetPluginURL(const UGameFeaturePluginStateMachine * This) const
```

Возвращает результат This->StateProperties.PluginIdentifier.GetFullPluginURL без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4827–4830

```
4829 Возвращает This->StateProperties.PluginIdentifier.GetFullPluginURL()
```

<a id="sym-611095"></a>

## UGameFeaturesSubsystem::GetProtocolMetadata

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4832 · function

```
const FGameFeatureProtocolMetadata & UGameFeaturesSubsystem::GetProtocolMetadata(const UGameFeaturePluginStateMachine * This) const
```

Границы Ctags · строки 4832–4835

```
4834 Возвращает This->StateProperties.ProtocolMetadata
```

<a id="sym-611096"></a>

## UGameFeaturesSubsystem::GetProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4837 · function

```
const FGameFeatureProtocolOptions & UGameFeaturesSubsystem::GetProtocolOptions(const UGameFeaturePluginStateMachine * This) const
```

Границы Ctags · строки 4837–4840

```
4839 Возвращает This->StateProperties.ProtocolOptions
```

<a id="sym-611097"></a>

## UGameFeaturesSubsystem::RecycleProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4842 · function

```
FGameFeatureProtocolOptions UGameFeaturesSubsystem::RecycleProtocolOptions(const UGameFeaturePluginStateMachine * This) const
```

Возвращает результат This->StateProperties.RecycleProtocolOptions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4842–4845

```
4844 Возвращает This->StateProperties.RecycleProtocolOptions()
```

<a id="sym-611098"></a>

## UGameFeaturesSubsystem::GetPluginName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4847 · function

```
const FString & UGameFeaturesSubsystem::GetPluginName(const UGameFeaturePluginStateMachine * This) const
```

Границы Ctags · строки 4847–4850

```
4849 Возвращает This->StateProperties.PluginName
```

<a id="sym-611099"></a>

## UGameFeaturesSubsystem::GetPluginFilename

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4852 · function

```
bool UGameFeaturesSubsystem::GetPluginFilename(const UGameFeaturePluginStateMachine * This,FString & OutPluginFilename) const
```

AST · строки 4852–4856

```
4854 Записывает в OutPluginFilename значение This->StateProperties.PluginInstalledFilename
4855 Возвращает !OutPluginFilename.IsEmpty()
```

<a id="sym-611100"></a>

## UGameFeaturesSubsystem::GetCurrentState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4858 · function

```
EGameFeaturePluginState UGameFeaturesSubsystem::GetCurrentState(const UGameFeaturePluginStateMachine * This) const
```

AST · строки 4858–4861

```
4860 Возвращает GetCurrentStateInfo(This).State
```

<a id="sym-611101"></a>

## UGameFeaturesSubsystem::GetDestination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4863 · function

```
FGameFeaturePluginStateRange UGameFeaturesSubsystem::GetDestination(const UGameFeaturePluginStateMachine * This) const
```

AST · строки 4863–4866

```
4865 Возвращает This->StateProperties.Destination
```

<a id="sym-611102"></a>

## UGameFeaturesSubsystem::GetCurrentStateInfo

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4868 · function

```
FGameFeaturePluginStateInfo UGameFeaturesSubsystem::GetCurrentStateInfo(const UGameFeaturePluginStateMachine * This) const
```

AST · строки 4868–4871

```
4870 Возвращает FGameFeaturePluginStateInfo{ This->StateProperties.CurrentState, This->StateProperties.StateProgress }
```

<a id="sym-611103"></a>

## UGameFeaturesSubsystem::IsRunning

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4873 · function

```
bool UGameFeaturesSubsystem::IsRunning(const UGameFeaturePluginStateMachine * This) const
```

AST · строки 4873–4876

```
4875 Возвращает !This->StateProperties.Destination.Contains(This->StateProperties.CurrentState)
```

<a id="sym-611104"></a>

## UGameFeaturesSubsystem::IsStatusKnown

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4878 · function

```
bool UGameFeaturesSubsystem::IsStatusKnown(const UGameFeaturePluginStateMachine * This) const
```

AST · строки 4878–4884

```
4880 Возвращает GetCurrentState(This) == EGameFeaturePluginState::ErrorUnavailable || GetCurrentState(This) == EGameFeaturePluginState::Uninstalling || GetCurrentState(This) == EGameFeaturePluginState::ErrorUninstalling || GetCurrentState(This) >= EGameFeaturePluginState::StatusKnown
```

<a id="sym-611105"></a>

## UGameFeaturesSubsystem::IsAvailable

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4886 · function

```
bool UGameFeaturesSubsystem::IsAvailable(const UGameFeaturePluginStateMachine * This) const
```

AST · строки 4886–4890

```
4888 Вызывает ensure(IsStatusKnown(This))
4889 Возвращает GetCurrentState(This) >= EGameFeaturePluginState::StatusKnown
```

<a id="sym-611106"></a>

## UGameFeaturesSubsystem::IsInErrorState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4892 · function

```
bool UGameFeaturesSubsystem::IsInErrorState(const UGameFeaturePluginStateMachine * This) const
```

AST · строки 4892–4895

```
4894 Возвращает IsValidErrorState(This, GetCurrentState(This))
```

<a id="sym-611107"></a>

## UGameFeaturesSubsystem::AllowAsyncLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4897 · function

```
bool UGameFeaturesSubsystem::AllowAsyncLoading(const UGameFeaturePluginStateMachine * This) const
```

Возвращает результат This->StateProperties.AllowAsyncLoading без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4897–4900

```
4899 Возвращает This->StateProperties.AllowAsyncLoading()
```

<a id="sym-611108"></a>

## UGameFeaturesSubsystem::HasAssetStreamingDependencies

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4902 · function

```
bool UGameFeaturesSubsystem::HasAssetStreamingDependencies(const UGameFeaturePluginStateMachine * This) const
```

AST · строки 4902–4911

```
4904 Вызывает ensure(IsStatusKnown(This))
4905 Если (This->StateProperties.ProtocolMetadata.HasSubtype<FInstallBundlePluginProtocolMetaData>())
4907   Объявляет — const FInstallBundlePluginProtocolMetaData& ProtocolData = This->StateProperties.ProtocolMetadata.GetSubtype<FInstallBundlePluginProtocolMetaData>();
4908   Возвращает !ProtocolData.InstallBundlesWithAssetDependencies.IsEmpty()
4910 Возвращает false
```

<a id="sym-611109"></a>

## UGameFeaturesSubsystem::SetWasLoadedAsBuiltIn

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4913 · function

```
void UGameFeaturesSubsystem::SetWasLoadedAsBuiltIn(UGameFeaturePluginStateMachine * This)
```

Выполняет присваивание This->StateProperties.bWasLoadedAsBuiltInGameFeaturePlugin из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4913–4916

```
4915 Записывает в This->StateProperties.bWasLoadedAsBuiltInGameFeaturePlugin значение true
```

<a id="sym-611110"></a>

## UGameFeaturesSubsystem::WasLoadedAsBuiltIn

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4918 · function

```
bool UGameFeaturesSubsystem::WasLoadedAsBuiltIn(const UGameFeaturePluginStateMachine * This) const
```

AST · строки 4918–4921

```
4920 Возвращает This->StateProperties.bWasLoadedAsBuiltInGameFeaturePlugin
```

<a id="sym-611111"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4923 · function

```
UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugin(UGameFeaturePluginStateMachine * This) const
```

AST · строки 4923–4931

```
4925 Если (GetCurrentState(This) == EGameFeaturePluginState::Active)
4927   Возвращает This->StateProperties.GameFeatureData
4930 Возвращает nullptr
```

<a id="sym-611112"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4933 · function

```
const UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugin(const UGameFeaturePluginStateMachine * This) const
```

AST · строки 4933–4941

```
4935 Если (GetCurrentState(This) == EGameFeaturePluginState::Active)
4937   Возвращает This->StateProperties.GameFeatureData
4940 Возвращает nullptr
```

<a id="sym-611113"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4943 · function

```
UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPlugin(UGameFeaturePluginStateMachine * This,bool bCheckForRegistering) const
```

AST · строки 4943–4953

```
4945 Объявляет — const EGameFeaturePluginState CurrentState = GetCurrentState(This);
4947 Если (CurrentState >= EGameFeaturePluginState::Registered || (bCheckForRegistering && (CurrentState == EGameFeaturePluginState::Registering)))
4949   Возвращает This->StateProperties.GameFeatureData
4952 Возвращает nullptr
```

<a id="sym-611114"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4955 · function

```
const UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPlugin(const UGameFeaturePluginStateMachine * This,bool bCheckForRegistering) const
```

AST · строки 4955–4965

```
4957 Объявляет — const EGameFeaturePluginState CurrentState = GetCurrentState(This);
4959 Если (CurrentState >= EGameFeaturePluginState::Registered || (bCheckForRegistering && (CurrentState == EGameFeaturePluginState::Registering)))
4961   Возвращает This->StateProperties.GameFeatureData
4964 Возвращает nullptr
```

<a id="sym-611115"></a>

## UGameFeaturesSubsystem::GetProperties

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4967 · function

```
const FGameFeaturePluginStateMachineProperties & UGameFeaturesSubsystem::GetProperties(const UGameFeaturePluginStateMachine * This) const
```

Границы Ctags · строки 4967–4970

```
4969 Возвращает This->StateProperties
```

<a id="sym-611116"></a>

## UGameFeaturesSubsystem::IsErrorStateUnrecoverable

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4972 · function

```
bool UGameFeaturesSubsystem::IsErrorStateUnrecoverable(const UGameFeaturePluginStateMachine * This) const
```

AST · строки 4972–4975

```
4974 Возвращает This->bIsInUnrecoverableError
```

<a id="sym-611117"></a>

## UGameFeaturesSubsystem::SetUnrecoverableError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4977 · function

```
void UGameFeaturesSubsystem::SetUnrecoverableError(UGameFeaturePluginStateMachine * This) const
```

Выполняет присваивание This->bIsInUnrecoverableError из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4977–4980

```
4979 Записывает в This->bIsInUnrecoverableError значение true
```

<a id="sym-611118"></a>

## UGameFeaturesSubsystem::IsValidTransitionState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4982 · function

```
bool UGameFeaturesSubsystem::IsValidTransitionState(const UGameFeaturePluginStateMachine * This,EGameFeaturePluginState InState) const
```

AST · строки 4982–4986

```
4984 Вызывает check(InState != EGameFeaturePluginState::MAX)
4985 Возвращает This->AllStates[InState]->GetStateType() == EGameFeaturePluginStateType::Transition
```

<a id="sym-611119"></a>

## UGameFeaturesSubsystem::IsValidDestinationState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4988 · function

```
bool UGameFeaturesSubsystem::IsValidDestinationState(const UGameFeaturePluginStateMachine * This,EGameFeaturePluginState InDestinationState) const
```

AST · строки 4988–4992

```
4990 Вызывает check(InDestinationState != EGameFeaturePluginState::MAX)
4991 Возвращает This->AllStates[InDestinationState]->GetStateType() == EGameFeaturePluginStateType::Destination
```

<a id="sym-611120"></a>

## UGameFeaturesSubsystem::IsValidErrorState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 4994 · function

```
bool UGameFeaturesSubsystem::IsValidErrorState(const UGameFeaturePluginStateMachine * This,EGameFeaturePluginState InDestinationState) const
```

AST · строки 4994–4998

```
4996 Вызывает check(InDestinationState != EGameFeaturePluginState::MAX)
4997 Возвращает This->AllStates[InDestinationState]->GetStateType() == EGameFeaturePluginStateType::Error
```

<a id="sym-611121"></a>

## UE_TRACE_EVENT_BEGIN

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5000 · function

```
UE_TRACE_EVENT_BEGIN(Cpu,GFP_UpdateStateMachine,NoSync)
```

Границы Ctags · строки 5000–5230

```
5018 Вызывает LLM_SCOPE_BYTAG(GFP)
5020 Объявляет — const EGameFeaturePluginState InitialState = GetCurrentState(This);
5021 Объявляет — EGameFeaturePluginState CurrentState = InitialState;
5022 Если (This->bInUpdateStateMachine)
5024   Вызывает UE_LOGF(LogGameFeatures, Verbose, "Game feature state machine skipping update for %ls in ::UpdateStateMachine. Current State: %ls", *GetGameFeatureName(This), *UE::GameFeatures::ToString(CurrentState))
5025   Завершает вызов без значения
5028 Операция — UE_TRACE_LOG_SCOPED_T(Cpu, GFP_UpdateStateMachine, CpuChannel) << GFP_UpdateStateMachine.PluginName(*GetGameFeatureName(This))
5031 Объявляет — TOptional<TGuardValue<bool>> ScopeGuard(InPlace, This->bInUpdateStateMachine, true);
5033 Операция — using StateIt = std::underlying_type<EGameFeaturePluginState>::type;
5035 Объявляет — auto DoCallbacks = [This](const UE::GameFeatures::FResult& Result, StateIt Begin, StateIt End) { TRACE_CPUPROFILER_EVENT_SCOPE(GFP_UpdateStateMachine_DoCallbacks); for (StateIt iState = Begin; iState < End; ++iState) { if (FDestinationGameFeaturePluginState* DestState = This->AllStates[iState]->AsDestinationState()) { // Use a local callback on the stack. If SetDestination() is called from the callback then we don't want to stomp the callback // for the new state transition request. // Callback from terminal state could also trigger a GC that would destroy the state machine UE::GameFeatures::FBroadcastingOnDestinationStateReached LocalOnDestinationStateReached(MoveTemp(DestState->OnDestinationStateReached)); DestState->OnDestinationStateReached.Clear(); LocalOnDestinationStateReached.CallbackDelegate.Broadcast(This, Result); } } };
5054 Объявляет — auto DoCallback = [&DoCallbacks](const UE::GameFeatures::FResult& Result, StateIt InState) { DoCallbacks(Result, InState, InState + 1); };
5059 Вызывает RegisterAsTransitioningStateMachine(This)
5061 Объявляет — bool bKeepProcessing = false;
5062 Объявляет — int32 NumTransitions = 0;
5063 Объявляет — const int32 MaxTransitions = InMaxTransitions.Get(10000);
5064 Тело цикла — do
5066   Записывает в bKeepProcessing значение false
5068   Объявляет — FGameFeaturePluginStateStatus StateStatus;
5070   Объявляет — const FGameFeaturePluginStateMachineProperties& Props = This->AllStates[CurrentState]->StateProperties;
5071   Объявляет — FName LoaderName = Props.GameFeatureData ? Props.GameFeatureData->GetPackage()->GetFName() : FName(Props.PluginName);
5072   Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(LoaderName, UE::GameFeatures::GetStateName(CurrentState))
5074   Операция — UE_TRACE_LOG_SCOPED_T(Cpu, GFP_UpdateStateMachine_UpdateState, CpuChannel) << GFP_UpdateStateMachine_UpdateState.State(*UE::GameFeatures::ToString(CurrentState))
5076   Вызывает This->AllStates[CurrentState]->UpdateState(StateStatus)
5079   Если (StateStatus.TransitionToState == CurrentState)
5081     Вызывает UE_LOGF(LogGameFeatures, Fatal, "Game feature state %ls transitioning to itself. GameFeature: %ls", *UE::GameFeatures::ToString(CurrentState), *GetGameFeatureName(This))
5084   Если (StateStatus.TransitionToState != EGameFeaturePluginState::Uninitialized)
5086     Вызывает UE_LOGF(LogGameFeatures, Verbose, "Game feature '%ls' transitioning state (%ls -> %ls)", *GetGameFeatureName(This), *UE::GameFeatures::ToString(CurrentState), *UE::GameFeatures::ToString(StateStatus.TransitionToState))
5088     Операция — UE_TRACE_LOG_SCOPED_T(Cpu, GFP_UpdateStateMachine_EndState, CpuChannel) << GFP_UpdateStateMachine_EndState.State(*UE::GameFeatures::ToString(CurrentState))
5090     Вызывает This->AllStates[CurrentState]->EndState()
5091     Вызывает CheckAndCancelBatchingRequestForCurrentState(This)
5093     Записывает в This->StateProperties.CurrentState значение StateStatus.TransitionToState
5094     Записывает в This->StateProperties.StateProgress значение 0.0f
5095     Записывает в CurrentState значение StateStatus.TransitionToState
5096     Вызывает check(CurrentState != EGameFeaturePluginState::MAX)
5098     Объявляет — const FGameFeaturePluginStateMachineProperties& Props = This->AllStates[CurrentState]->StateProperties;
5099     Объявляет — FName LoaderName = Props.GameFeatureData ? Props.GameFeatureData->GetPackage()->GetFName() : FName(Props.PluginName);
5100     Вызывает UE_TRACK_REFERENCING_PACKAGE_SCOPED(LoaderName, UE::GameFeatures::GetStateName(CurrentState))
5103     Операция — UE_TRACE_LOG_SCOPED_T(Cpu, GFP_UpdateStateMachine_BeginState, CpuChannel) << GFP_UpdateStateMachine_BeginState.State(*UE::GameFeatures::ToString(CurrentState))
5105     Вызывает CheckAddBatchingRequestForCurrentState(This)
5106     Вызывает This->AllStates[CurrentState]->BeginState()
5109     Если (CurrentState == EGameFeaturePluginState::Terminal)
5111       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_UpdateStateMachine_BeginTerm)
5115       Вызывает BeginTermination(This)
5118     Если (This->StateProperties.bTryCancel && This->AllStates[CurrentState]->GetStateType() != EGameFeaturePluginStateType::Transition)
5120       Записывает в This->StateProperties.Destination значение FGameFeaturePluginStateRange(CurrentState)
5122       Записывает в This->StateProperties.bTryCancel значение false
5123       Записывает в bKeepProcessing значение false
5126       Вызывает ScopeGuard.Reset()
5129       Вызывает DoCallbacks(UE::GameFeatures::CanceledResult, 0, EGameFeaturePluginState::MAX)
5132       Объявляет — UE::GameFeatures::FBroadcastingOnTransitionCanceled LocalOnTransitionCanceled(MoveTemp(This->StateProperties.OnTransitionCanceled));
5133       Вызывает This->StateProperties.OnTransitionCanceled.Clear()
5134       Вызывает LocalOnTransitionCanceled.CallbackDelegate.Broadcast(This)
5136     Иначе
5136       Если (const bool bError = !StateStatus.TransitionResult.HasValue(); bError)
5138         Вызывает check(IsValidErrorState(This, CurrentState))
5139         Записывает в This->StateProperties.Destination значение FGameFeaturePluginStateRange(CurrentState)
5141         Записывает в bKeepProcessing значение false
5144         Вызывает ScopeGuard.Reset()
5147         Вызывает DoCallbacks(StateStatus.TransitionResult, 0, EGameFeaturePluginState::MAX)
5149       Иначе
5151         Записывает в bKeepProcessing значение This->AllStates[CurrentState]->GetStateType() == EGameFeaturePluginStateType::Transition || !This->StateProperties.Destination.Contains(CurrentState)
5152         Если (!bKeepProcessing)
5155           Вызывает ScopeGuard.Reset()
5158         Вызывает DoCallback(StateStatus.TransitionResult, CurrentState)
5161     Если (!bKeepProcessing)
5163       Вызывает UnregisterAsTransitioningStateMachine(This)
5166     Если (CurrentState == EGameFeaturePluginState::Terminal)
5168       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_UpdateStateMachine_FinishTerm)
5170       Вызывает UnregisterAsTransitioningStateMachine(This)
5172       Вызывает check(bKeepProcessing == false)
5174       Вызывает FinishTermination(This)
5175       Вызывает This->MarkAsGarbage()
5178   Иначе
5178     Если (!IsRunning(This))
5180       Вызывает UnregisterAsTransitioningStateMachine(This)
5184   Если (!bKeepProcessing && InitialState != CurrentState)
5186     Если (!StateStatus.TransitionResult.HasValue())
5188       Объявляет — constexpr static const TCHAR ErrLogFmt[] = TEXT("Game feature '%s' transition failed. Ending state: %s [%s, %s]. Result: %s");
5189       Если (StateStatus.bSuppressErrorLog)
5191         Вызывает UE_LOG(LogGameFeatures, Display, ErrLogFmt, *GetGameFeatureName(This), *UE::GameFeatures::ToString(CurrentState), *UE::GameFeatures::ToString(This->StateProperties.Destination.MinState), *UE::GameFeatures::ToString(This->StateProperties.Destination.MaxState), *UE::GameFeatures::ToString(StateStatus.TransitionResult))
5198       Иначе
5200         Вызывает UE_LOG(LogGameFeatures, Error, ErrLogFmt, *GetGameFeatureName(This), *UE::GameFeatures::ToString(CurrentState), *UE::GameFeatures::ToString(This->StateProperties.Destination.MinState), *UE::GameFeatures::ToString(This->StateProperties.Destination.MaxState), *UE::GameFeatures::ToString(StateStatus.TransitionResult))
5208     Иначе
5208       Если (This->StateProperties.Destination.Contains(CurrentState))
5210         Вызывает UE_LOGF(LogGameFeatures, Display, "Game feature '%ls' transitioned successfully. Ending state: %ls [%ls, %ls]", *GetGameFeatureName(This), *UE::GameFeatures::ToString(CurrentState), *UE::GameFeatures::ToString(This->StateProperties.Destination.MinState), *UE::GameFeatures::ToString(This->StateProperties.Destination.MaxState))
5218   Если (++NumTransitions >= MaxTransitions)
5220     Вызывает UE_CLOGF(!InMaxTransitions.IsSet(), LogGameFeatures, Fatal, "Infinite loop in game feature state machine transitions. Current state %ls. GameFeature: %ls", *UE::GameFeatures::ToString(CurrentState), *GetGameFeatureName(This))
5223     Если (bKeepProcessing)
5225       Вызывает This->StateProperties.UpdateStateMachineDeferred(0.0f)
5227     Выходит из ближайшего цикла или switch — break;
5064 Условие продолжения — (bKeepProcessing)
```

<a id="sym-611122"></a>

## UE_TRACE_EVENT_BEGIN::__anon821baa5f1e02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5036 · function

```
UE_TRACE_EVENT_BEGIN::__anon821baa5f1e02(const UE::GameFeatures::FResult& Result, StateIt Begin, StateIt End)
```

Лямбда AST · строки 5036–5052

```
5035 Захват лямбды — [This]
5037 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_UpdateStateMachine_DoCallbacks)
5039 Цикл — for (StateIt iState = Begin; iState < End; ++iState)
5041   Если (FDestinationGameFeaturePluginState* DestState = This->AllStates[iState]->AsDestinationState())
5046     Объявляет — UE::GameFeatures::FBroadcastingOnDestinationStateReached LocalOnDestinationStateReached(MoveTemp(DestState->OnDestinationStateReached));
5047     Вызывает DestState->OnDestinationStateReached.Clear()
5049     Вызывает LocalOnDestinationStateReached.CallbackDelegate.Broadcast(This, Result)
```

<a id="sym-611123"></a>

## UE_TRACE_EVENT_BEGIN::__anon821baa5f1f02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5055 · function

```
UE_TRACE_EVENT_BEGIN::__anon821baa5f1f02(const UE::GameFeatures::FResult& Result, StateIt InState)
```

Лямбда AST · строки 5055–5057

```
5054 Захват лямбды — [&DoCallbacks]
5056 Вызывает DoCallbacks(Result, InState, InState + 1)
```

<a id="sym-611124"></a>

## UGameFeaturesSubsystem::RegisterAsTransitioningStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5232 · function

```
void UGameFeaturesSubsystem::RegisterAsTransitioningStateMachine(UGameFeaturePluginStateMachine * This)
```

AST · строки 5232–5241

```
5234 Если (This->bRegisteredAsTransitioningGFPSM)
5236   Завершает вызов без значения
5239 Вызывает RegisterRunningStateMachine(This)
5240 Записывает в This->bRegisteredAsTransitioningGFPSM значение true
```

<a id="sym-611125"></a>

## UGameFeaturesSubsystem::UnregisterAsTransitioningStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5243 · function

```
void UGameFeaturesSubsystem::UnregisterAsTransitioningStateMachine(UGameFeaturePluginStateMachine * This)
```

AST · строки 5243–5252

```
5245 Если (!This->bRegisteredAsTransitioningGFPSM)
5247   Завершает вызов без значения
5250 Вызывает UnregisterRunningStateMachine(This)
5251 Записывает в This->bRegisteredAsTransitioningGFPSM значение false
```

<a id="sym-611126"></a>

## UGameFeaturesSubsystem::CheckAddBatchingRequestForCurrentState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5254 · function

```
void UGameFeaturesSubsystem::CheckAddBatchingRequestForCurrentState(UGameFeaturePluginStateMachine * This)
```

AST · строки 5254–5270

```
5256 Вызывает check(!This->StateProperties.BatchProcessingHandle.IsValid())
5258 Объявляет — const bool bCanBatchProcess = UE::GameFeatures::BatchProcessingHelperFunctors[This->StateProperties.CurrentState].ImplementsBatchProcess() && This->StateProperties.CanBatchProcess() && This->AllStates[This->StateProperties.CurrentState]->CanBatchProcess();
5263 Если (bCanBatchProcess)
5265   Вызывает UE_LOGF(LogGameFeatures, Verbose, "Game feature '%ls' awaiting batch processing of state (%ls)", *GetGameFeatureName(This), *UE::GameFeatures::ToString(This->StateProperties.CurrentState))
5266   Записывает в This->StateProperties.BatchProcessingHandle значение AddBatchingRequest( This->StateProperties.CurrentState, This->StateProperties.OnRequestUpdateStateMachine)
```

<a id="sym-611127"></a>

## UGameFeaturesSubsystem::CheckAndCancelBatchingRequestForCurrentState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5272 · function

```
void UGameFeaturesSubsystem::CheckAndCancelBatchingRequestForCurrentState(UGameFeaturePluginStateMachine * This)
```

AST · строки 5272–5288

```
5275 Записывает в This->StateProperties.bWasBatchProcessed значение false
5278 Если (This->StateProperties.IsWaitingForBatchProcessing())
5280   Вызывает UE_LOGF(LogGameFeatures, Verbose, "Game feature '%ls' cancelled batch processing of state (%ls)", *GetGameFeatureName(This), *UE::GameFeatures::ToString(This->StateProperties.CurrentState))
5281   Вызывает CancelBatchingRequest( This->StateProperties.CurrentState, This->StateProperties.BatchProcessingHandle)
5285   Вызывает This->StateProperties.BatchProcessingHandle.Reset()
5286   Вызывает UpdateStateMachine(This)
```

<a id="sym-611128"></a>

## UGameFeaturesSubsystem::BatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5290 · function

```
void UGameFeaturesSubsystem::BatchProcess(EGameFeaturePluginState State,TConstArrayView<UGameFeaturePluginStateMachine * > GFPSMs)
```

AST · строки 5290–5298

```
5292 Вызывает UE::GameFeatures::BatchProcessingHelperFunctors[State].BatchProcess(GFPSMs)
5293 Перебор — for (UGameFeaturePluginStateMachine* GFPSM : GFPSMs)
5295   Вызывает GFPSM->StateProperties.BatchProcessingHandle.Reset()
5296   Записывает в GFPSM->StateProperties.bWasBatchProcessed значение true
```

<a id="sym-611129"></a>

## UGameFeaturesSubsystem::ExcludeFromBatchProcessing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5300 · function

```
void UGameFeaturesSubsystem::ExcludeFromBatchProcessing(UGameFeaturePluginStateMachine * This)
```

AST · строки 5300–5315

```
5303 Если (This->StateProperties.ProtocolOptions.bBatchProcess)
5305   Вызывает UE_LOGF(LogGameFeatures, Verbose, "Game feature '%ls' excluded from batch processing", *GetGameFeatureName(This))
5307   Объявляет — FGameFeatureProtocolOptions NewOptions = This->StateProperties.ProtocolOptions;
5308   Записывает в NewOptions.bBatchProcess значение false
5310   Объявляет — bool bOutDidUpdate = false;
5311   Вызывает TryUpdatePluginProtocolOptions(This, NewOptions, bOutDidUpdate)
5312   Вызывает check(bOutDidUpdate)
5313   Вызывает CheckAndCancelBatchingRequestForCurrentState(This)
```

<a id="sym-611130"></a>

## UGameFeaturesSubsystem::TryUpdateStateMachineImmediate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5317 · function

```
void UGameFeaturesSubsystem::TryUpdateStateMachineImmediate(int64 Id)
```

AST · строки 5317–5327

```
5319 Если (StateMachineExecutor)
5321   Вызывает StateMachineExecutor->TryUpdateStateMachineImmediate(Id)
5323 Иначе
5323   Если (UGameFeaturePluginStateMachine* StateMachine = GameFeaturePluginStateMachines.FindRef(Id))
5325     Вызывает UpdateStateMachine(StateMachine)
```

<a id="sym-611131"></a>

## FGameFeaturePluginStateMachineProperties::FGameFeaturePluginStateMachineProperties

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5329 · function

```
FGameFeaturePluginStateMachineProperties::FGameFeaturePluginStateMachineProperties(int64 InId,FGameFeaturePluginIdentifier InPluginIdentifier,EGameFeaturePluginState InitialState,UE::GameFeatures::FStateMachineExecutor * InExecutor,const FGameFeaturePluginRequestUpdateStateMachine & RequestUpdateStateMachineDelegate)
```

AST · строки 5329–5342

```
5335 Инициализирует — : Id(InId) , CurrentState(InitialState) , PluginIdentifier(MoveTemp(InPluginIdentifier)) , Destination(FGameFeaturePluginStateRange(InitialState)) , OnRequestUpdateStateMachine(RequestUpdateStateMachineDelegate) , Executor(InExecutor)
5341 Пустое тело функции.
```

<a id="sym-611132"></a>

## FGameFeaturePluginStateMachineProperties::UpdateStateMachineImmediate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5344 · function

```
void FGameFeaturePluginStateMachineProperties::UpdateStateMachineImmediate()
```

AST · строки 5344–5354

```
5346 Если (Executor)
5348   Вызывает Executor->TryUpdateStateMachineImmediate(*this)
5350 Иначе
5352   Вызывает OnRequestUpdateStateMachine.ExecuteIfBound()
```

<a id="sym-611133"></a>

## FGameFeaturePluginStateMachineProperties::UpdateStateMachineDeferred

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5356 · function

```
bool FGameFeaturePluginStateMachineProperties::UpdateStateMachineDeferred(float Delay)
```

AST · строки 5356–5364

```
5358 Если (Executor)
5360   Вызывает Executor->QueueUpdateStateMachine(*this)
5361   Возвращает true
5363 Возвращает false
```

<a id="sym-611134"></a>

## FGameFeaturePluginStateMachineProperties::GetPluginProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5366 · function

```
EGameFeaturePluginProtocol FGameFeaturePluginStateMachineProperties::GetPluginProtocol() const
```

Возвращает результат PluginIdentifier.GetPluginProtocol без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5366–5369

```
5368 Возвращает PluginIdentifier.GetPluginProtocol()
```

<a id="sym-611135"></a>

## FInstallBundlePluginProtocolMetaData::ToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5371 · function

```
FString FInstallBundlePluginProtocolMetaData::ToString() const
```

AST · строки 5371–5392

```
5373 Объявляет — FString ReturnedString;
5376 Записывает в ReturnedString значение FString(UE::GameFeatures::PluginURLStructureInfo::OptionSeperator) + LexToString(EGameFeatureURLOptions::Bundles) + UE::GameFeatures::PluginURLStructureInfo::OptionAssignOperator
5379 Объявляет — FNameBuilder NameBuilder;
5380 Объявляет — const FString BundlesList = FString::JoinBy(InstallBundles, UE::GameFeatures::PluginURLStructureInfo::OptionListSeperator, [&NameBuilder](const FName& BundleName) { BundleName.ToString(NameBuilder); return FStringView(NameBuilder); });
5386 Вызывает ReturnedString.Append(BundlesList)
5389 Операция — static_assert(FGenericPlatformMath::CountBits64(static_cast<uint64>(EGameFeatureURLOptions::All)) == 1, "Update this function to handle the newly added EGameFeatureInstallBundleProtocolOptions value!");
5391 Возвращает ReturnedString
```

<a id="sym-611136"></a>

## FInstallBundlePluginProtocolMetaData::ToString::__anon821baa5f2002

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5382 · function

```
FInstallBundlePluginProtocolMetaData::ToString::__anon821baa5f2002(const FName& BundleName)
```

Лямбда AST · строки 5382–5385

```
5381 Захват лямбды — [&NameBuilder]
5383 Вызывает BundleName.ToString(NameBuilder)
5384 Возвращает FStringView(NameBuilder)
```

<a id="sym-611137"></a>

## FInstallBundlePluginProtocolMetaData::FromString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5394 · function

```
TValueOrError<FInstallBundlePluginProtocolMetaData,FString> FInstallBundlePluginProtocolMetaData::FromString(FStringView URLOptionsString)
```

AST · строки 5394–5417

```
5396 Объявляет — TArray<FName> InstallBundles;
5398 Объявляет — bool bParseSuccess = UGameFeaturesSubsystem::ParsePluginURLOptions(URLOptionsString, EGameFeatureURLOptions::Bundles, [&InstallBundles](EGameFeatureURLOptions Option, FStringView OptionName, FStringView OptionValue) { check(Option == EGameFeatureURLOptions::Bundles); InstallBundles.Emplace(OptionValue); });
5406 Если (!bParseSuccess || InstallBundles.Num() == 0)
5408   Записывает в bParseSuccess значение false
5409   Вызывает UE_LOGF(LogGameFeatures, Error, "Error parsing InstallBundle protocol options URL %.*ls", URLOptionsString.Len(), URLOptionsString.GetData())
5410   Возвращает MakeError(TEXTVIEW("Bad_PluginURL"))
5413 Объявляет — FInstallBundlePluginProtocolMetaData Ret;
5414 Записывает в Ret.InstallBundles значение MoveTemp(InstallBundles)
5416 Возвращает MakeValue<FInstallBundlePluginProtocolMetaData>(MoveTemp(Ret))
```

<a id="sym-611138"></a>

## FInstallBundlePluginProtocolMetaData::FromString::__anon821baa5f2102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5400 · function

```
FInstallBundlePluginProtocolMetaData::FromString::__anon821baa5f2102(EGameFeatureURLOptions Option, FStringView OptionName, FStringView OptionValue)
```

Лямбда AST · строки 5400–5403

```
5399 Захват лямбды — [&InstallBundles]
5401 Вызывает check(Option == EGameFeatureURLOptions::Bundles)
5402 Вызывает InstallBundles.Emplace(OptionValue)
```

<a id="sym-611139"></a>

## FGameFeaturePluginStateMachineProperties::ParseURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5419 · function

```
TValueOrError<void,FString> FGameFeaturePluginStateMachineProperties::ParseURL()
```

AST · строки 5419–5484

```
5421 Объявляет — const FStringView BadUrlError = TEXTVIEW("Bad_PluginURL");
5423 Если (!ensureMsgf(!PluginIdentifier.IdentifyingURLSubset.IsEmpty(), TEXT("Unexpected empty IdentifyingURLSubset while parsing URL!")))
5425   Возвращает MakeError(BadUrlError)
5428 Объявляет — FStringView PluginPathFromURL;
5429 Объявляет — FStringView URLOptions;
5430 Если (!UGameFeaturesSubsystem::ParsePluginURL(PluginIdentifier.GetFullPluginURL(), nullptr, &PluginPathFromURL, &URLOptions))
5432   Возвращает MakeError(BadUrlError)
5435 Записывает в PluginInstalledFilename значение PluginPathFromURL
5436 Записывает в PluginName значение FPaths::GetBaseFilename(PluginInstalledFilename)
5438 Если (PluginInstalledFilename.IsEmpty() || !PluginInstalledFilename.EndsWith(TEXT(".uplugin")))
5440   Вызывает ensureMsgf(false, TEXT("PluginInstalledFilename must have a uplugin extension. PluginInstalledFilename: %s"), *PluginInstalledFilename)
5441   Возвращает MakeError(BadUrlError)
5445 Если (GetPluginProtocol() == EGameFeaturePluginProtocol::InstallBundle)
5447   Объявляет — TValueOrError<FInstallBundlePluginProtocolMetaData, FString> MaybeMetaData = FInstallBundlePluginProtocolMetaData::FromString(URLOptions);
5448   Если (MaybeMetaData.HasError())
5450     Вызывает ensureMsgf(false, TEXT("Failure to parse URL %s into a valid FInstallBundlePluginProtocolMetaData"), *PluginIdentifier.GetFullPluginURL())
5451     Возвращает MakeError(MaybeMetaData.StealError())
5454   Объявляет — FInstallBundlePluginProtocolMetaData& MetaData = *ProtocolMetadata.SetSubtype<FInstallBundlePluginProtocolMetaData>();
5455   Записывает в MetaData значение MaybeMetaData.StealValue()
5458   Если (!ProtocolOptions.HasSubtype<FInstallBundlePluginProtocolOptions>())
5460     Если (ProtocolOptions.HasSubtype<FNull>())
5462       Вызывает ProtocolOptions.SetSubtype<FInstallBundlePluginProtocolOptions>()
5464     Иначе
5466       Вызывает ensureMsgf(false, TEXT("Protocol options type is incorrect for URL %s"), *PluginIdentifier.GetFullPluginURL())
5467       Возвращает MakeError(BadUrlError)
5471 Иначе
5474   Если (!ProtocolOptions.HasSubtype<FNull>())
5476     Вызывает ensureMsgf(false, TEXT("Protocol options type is incorrect for URL %s"), *PluginIdentifier.GetFullPluginURL())
5477     Возвращает MakeError(BadUrlError)
5481 Операция — static_assert(static_cast<uint8>(EGameFeaturePluginProtocol::Count) == 3, "Update FGameFeaturePluginStateMachineProperties::ParseURL to handle any new Metadata parsing required for new EGameFeaturePluginProtocol. If no metadata is required just increment this counter.");
5483 Возвращает MakeValue()
```

<a id="sym-611140"></a>

## FGameFeaturePluginStateMachineProperties::ValidateProtocolOptionsUpdate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5486 · function

```
UE::GameFeatures::FResult FGameFeaturePluginStateMachineProperties::ValidateProtocolOptionsUpdate(const FGameFeatureProtocolOptions & NewProtocolOptions) const
```

AST · строки 5486–5520

```
5488 Если (GetPluginProtocol() == EGameFeaturePluginProtocol::InstallBundle)
5490   Объявляет — const FStringView ShortUrl = PluginIdentifier.GetIdentifyingString();
5493   Если (!ensureAlwaysMsgf(NewProtocolOptions.HasSubtype<FInstallBundlePluginProtocolOptions>() ,TEXT("Error with InstallBundle protocol FGameFeaturePluginStateMachineProperties having an invalid ProtocolOptions. URL: %.*s") ,ShortUrl.Len(), ShortUrl.GetData()))
5497     Возвращает MakeError(UE::GameFeatures::StateMachineErrorNamespace + TEXT("ProtocolOptions.Invalid_Protocol"))
5500   Если (ProtocolOptions.HasSubtype<FInstallBundlePluginProtocolOptions>())
5502     Объявляет — const FInstallBundlePluginProtocolOptions& OldOptions = ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>();
5503     Объявляет — const FInstallBundlePluginProtocolOptions& NewOptions = NewProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>();
5505     Если (!ensureMsgf(OldOptions.bAllowIniLoading == NewOptions.bAllowIniLoading, TEXT("Unexpected change to AllowIniLoading when updating ProtocolOptions. URL: %.*s "), ShortUrl.Len(), ShortUrl.GetData()))
5507       Возвращает MakeError(UE::GameFeatures::StateMachineErrorNamespace + TEXT("ProtocolOptions.Invalid_Update"))
5511   Возвращает MakeValue()
5514 Если (NewProtocolOptions.HasSubtype<FNull>())
5516   Возвращает MakeValue()
5519 Возвращает MakeError(UE::GameFeatures::StateMachineErrorNamespace + TEXT("ProtocolOptions.Unknown_Protocol"))
```

<a id="sym-611141"></a>

## FGameFeaturePluginStateMachineProperties::RecycleProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5522 · function

```
FGameFeatureProtocolOptions FGameFeaturePluginStateMachineProperties::RecycleProtocolOptions() const
```

AST · строки 5522–5531

```
5524 Объявляет — FGameFeatureProtocolOptions Result = ProtocolOptions;
5525 Если (Result.HasSubtype<FInstallBundlePluginProtocolOptions>())
5528   Записывает в Result.GetSubtype<FInstallBundlePluginProtocolOptions>().bUninstallBeforeTerminate значение false
5530 Возвращает Result
```

<a id="sym-611142"></a>

## FGameFeaturePluginStateMachineProperties::AllowAsyncLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5533 · function

```
bool FGameFeaturePluginStateMachineProperties::AllowAsyncLoading() const
```

AST · строки 5533–5540

```
5537 Возвращает !ProtocolOptions.bForceSyncLoading && UGameFeaturesSubsystem::Get().GetPolicy().AllowAsyncLoad(PluginIdentifier.GetFullPluginURL())
```

<a id="sym-611143"></a>

## FGameFeaturePluginStateMachineProperties::CanBatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5542 · function

```
bool FGameFeaturePluginStateMachineProperties::CanBatchProcess() const
```

AST · строки 5542–5545

```
5544 Возвращает ProtocolOptions.bBatchProcess && !UE::GameFeatures::bUseNewExecutor && UE::GameFeatures::CVarEnableBatchProcessing.GetValueOnGameThread()
```

<a id="sym-611144"></a>

## FGameFeaturePluginStateMachineProperties::IsWaitingForBatchProcessing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5547 · function

```
bool FGameFeaturePluginStateMachineProperties::IsWaitingForBatchProcessing() const
```

Возвращает результат BatchProcessingHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5547–5550

```
5549 Возвращает BatchProcessingHandle.IsValid()
```

<a id="sym-611145"></a>

## FGameFeaturePluginStateMachineProperties::WasBatchProcessed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.cpp, строка 5552 · function

```
bool FGameFeaturePluginStateMachineProperties::WasBatchProcessed() const
```

AST · строки 5552–5555

```
5554 Возвращает bWasBatchProcessed
```

<a id="sym-611146"></a>

## UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesGrouped

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 198 · prototype

```
bool UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesGrouped(double StartTime,float DeltaTime,EGameFeaturePluginState State,TConstArrayView<UGameFeaturePluginStateMachine * > StateMachines)
```

[Разбор связанной реализации](symbols-0612.md#sym-611078)

Комментарий исходника

```
Update a set of state machines which are expected to be in the same state. 
Returns true in realtime mode if time limit was exhausted.
```

<a id="sym-611147"></a>

## UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesGrouped

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 202 · prototype

```
bool UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesGrouped(double StartTime,float DeltaTime,TConstArrayView<UGameFeaturePluginStateMachine * > StateMachines)
```

[Разбор связанной реализации](symbols-0612.md#sym-611079)

Комментарий исходника

```
Templated to allow custom implementation per state
```

<a id="sym-611148"></a>

## UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesRealtime

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 205 · prototype

```
bool UE::GameFeatures::FStateMachineExecutor::UpdateStateMachinesRealtime(double StartTime,float DeltaTime,TConstArrayView<UGameFeaturePluginStateMachine * > StateMachines)
```

[Разбор связанной реализации](symbols-0612.md#sym-611077)

Комментарий исходника

```
Helper to update a list of state machines, requeing if we run out of time
```

<a id="sym-611149"></a>

## UE::GameFeatures::FStateMachineExecutor::FStateMachineExecutor

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 208 · prototype

```
UE::GameFeatures::FStateMachineExecutor::FStateMachineExecutor(UGameFeaturesSubsystem * InOwningSubsystem)
```

[Разбор связанной реализации](symbols-0612.md#sym-611071)

<a id="sym-611150"></a>

## UE::GameFeatures::FStateMachineExecutor::~FStateMachineExecutor

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 209 · prototype

```
UE::GameFeatures::FStateMachineExecutor::~FStateMachineExecutor()
```

[Разбор связанной реализации](symbols-0612.md#sym-611072)

<a id="sym-611151"></a>

## UE::GameFeatures::FStateMachineExecutor::UE_NONCOPYABLE

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 210 · prototype

```
UE::GameFeatures::FStateMachineExecutor::UE_NONCOPYABLE(FStateMachineExecutor)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-611152"></a>

## UE::GameFeatures::FStateMachineExecutor::UpdateStateMachines

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 213 · prototype

```
bool UE::GameFeatures::FStateMachineExecutor::UpdateStateMachines(float DeltaTime,int32 MaxIterations=10000)
```

[Разбор связанной реализации](symbols-0612.md#sym-611075)

Комментарий исходника

```
Update all state machines which are not at their target state and are not waiting on async work to complete
```

<a id="sym-611153"></a>

## UE::GameFeatures::FStateMachineExecutor::PauseExecution

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 219 · prototype

```
bool UE::GameFeatures::FStateMachineExecutor::PauseExecution()
```

[Разбор связанной реализации](symbols-0612.md#sym-611073)

Комментарий исходника

```
Pause immediate execution of state machine updates and return whether it was already paused.
The return value should be passed back to TryResumeExecution from a scoped object.
```

<a id="sym-611154"></a>

## UE::GameFeatures::FStateMachineExecutor::TryResumeExecution

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 225 · prototype

```
void UE::GameFeatures::FStateMachineExecutor::TryResumeExecution(bool bInStayPaused)
```

[Разбор связанной реализации](symbols-0612.md#sym-611074)

Комментарий исходника

```
Try and resume immediately executing state machines.
If the argument is false, execution is resumed and any queued updates are performed.
```

<a id="sym-611155"></a>

## UE::GameFeatures::FStateMachineExecutor::QueueUpdateStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 231 · prototype

```
void UE::GameFeatures::FStateMachineExecutor::QueueUpdateStateMachine(FGameFeaturePluginStateMachineProperties & InProperties)
```

[Разбор связанной реализации](symbols-0612.md#sym-611080)

Комментарий исходника

```
Store the given state machine as needing to be updated to transition to the next state 
TODO: Do we need a delay timer, or can that be replaced with proper events?
```

<a id="sym-611156"></a>

## UE::GameFeatures::FStateMachineExecutor::TryUpdateStateMachineImmediate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 237 · prototype

```
void UE::GameFeatures::FStateMachineExecutor::TryUpdateStateMachineImmediate(FGameFeaturePluginStateMachineProperties & InProperties)
```

[Разбор связанной реализации](symbols-0612.md#sym-611082)

Комментарий исходника

```
If immediate execution is allowed, update the given state machine.
Otherwise queue it for deferred execution.
```

<a id="sym-611157"></a>

## UE::GameFeatures::FStateMachineExecutor::TryUpdateStateMachineImmediate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 238 · prototype

```
void UE::GameFeatures::FStateMachineExecutor::TryUpdateStateMachineImmediate(int64 Id)
```

[Разбор связанной реализации](symbols-0612.md#sym-611081)

<a id="sym-611158"></a>

## UE::GameFeatures::FScopedPauseStateMachineExecution::FScopedPauseStateMachineExecution

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 243 · prototype

```
UE::GameFeatures::FScopedPauseStateMachineExecution::FScopedPauseStateMachineExecution(FStateMachineExecutor * InExecutor)
```

Реализация для этой записи пока не установлена.

<a id="sym-611159"></a>

## UE::GameFeatures::FScopedPauseStateMachineExecution::~FScopedPauseStateMachineExecution

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 244 · prototype

```
UE::GameFeatures::FScopedPauseStateMachineExecution::~FScopedPauseStateMachineExecution()
```

[Разбор связанной реализации](symbols-0612.md#sym-611070)

<a id="sym-611160"></a>

## UE::GameFeatures::FScopedPauseStateMachineExecution::UE_NONCOPYABLE

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 245 · prototype

```
UE::GameFeatures::FScopedPauseStateMachineExecution::UE_NONCOPYABLE(FScopedPauseStateMachineExecution)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-611161"></a>

## FGameFeaturePluginStateRange::FGameFeaturePluginStateRange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 260 · prototype

```
FGameFeaturePluginStateRange::FGameFeaturePluginStateRange()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-611162"></a>

## FGameFeaturePluginStateRange::FGameFeaturePluginStateRange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 262 · function

```
FGameFeaturePluginStateRange::FGameFeaturePluginStateRange(EGameFeaturePluginState InMinState,EGameFeaturePluginState InMaxState)
```

AST · строки 262–264

```
263 Инициализирует — : MinState(InMinState), MaxState(InMaxState)
264 Пустое тело функции.
```

<a id="sym-611163"></a>

## FGameFeaturePluginStateRange::FGameFeaturePluginStateRange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 266 · function

```
FGameFeaturePluginStateRange::FGameFeaturePluginStateRange(EGameFeaturePluginState InState)
```

AST · строки 266–268

```
267 Инициализирует — : MinState(InState), MaxState(InState)
268 Пустое тело функции.
```

<a id="sym-611164"></a>

## FGameFeaturePluginStateRange::IsValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 270 · function

```
bool FGameFeaturePluginStateRange::IsValid() const
```

Результат определяет оператор <= для левого операнда MinState и правого операнда MaxState.

AST · строки 270–270

```
270 Возвращает MinState <= MaxState
```

<a id="sym-611165"></a>

## FGameFeaturePluginStateRange::Contains

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 273 · function

```
bool FGameFeaturePluginStateRange::Contains(EGameFeaturePluginState InState) const
```

AST · строки 273–276

```
275 Возвращает InState >= MinState && InState <= MaxState
```

<a id="sym-611166"></a>

## FGameFeaturePluginStateRange::Overlaps

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 279 · function

```
bool FGameFeaturePluginStateRange::Overlaps(const FGameFeaturePluginStateRange & Other) const
```

AST · строки 279–282

```
281 Возвращает Other.MinState <= MaxState && Other.MaxState >= MinState
```

<a id="sym-611167"></a>

## FGameFeaturePluginStateRange::Intersect

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 285 · function

```
TOptional<FGameFeaturePluginStateRange> FGameFeaturePluginStateRange::Intersect(const FGameFeaturePluginStateRange & Other) const
```

AST · строки 285–295

```
287 Объявляет — TOptional<FGameFeaturePluginStateRange> Intersection;
289 Если (Overlaps(Other))
291   Вызывает Intersection.Emplace(FMath::Max(Other.MinState, MinState), FMath::Min(Other.MaxState, MaxState))
294 Возвращает Intersection
```

<a id="sym-611168"></a>

## FGameFeaturePluginStateRange::operator ==

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 297 · function

```
bool FGameFeaturePluginStateRange::operator ==(const FGameFeaturePluginStateRange & Other) const
```

AST · строки 297–297

```
297 Возвращает MinState == Other.MinState && MaxState == Other.MaxState
```

<a id="sym-611169"></a>

## FGameFeaturePluginStateRange::operator <

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 298 · function

```
bool FGameFeaturePluginStateRange::operator <(const FGameFeaturePluginStateRange & Other) const
```

Результат определяет оператор < для левого операнда MaxState и правого операнда Other.MinState.

AST · строки 298–298

```
298 Возвращает MaxState < Other.MinState
```

<a id="sym-611170"></a>

## FGameFeaturePluginStateRange::operator >

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 299 · function

```
bool FGameFeaturePluginStateRange::operator >(const FGameFeaturePluginStateRange & Other) const
```

Результат определяет оператор > для левого операнда MinState и правого операнда Other.MaxState.

AST · строки 299–299

```
299 Возвращает MinState > Other.MaxState
```

<a id="sym-611171"></a>

## operator <

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 302 · function

```
bool operator <(EGameFeaturePluginState State,const FGameFeaturePluginStateRange & StateRange)
```

Результат определяет оператор < для левого операнда State и правого операнда StateRange.MinState.

AST · строки 302–305

```
304 Возвращает State < StateRange.MinState
```

<a id="sym-611172"></a>

## operator <

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 307 · function

```
bool operator <(const FGameFeaturePluginStateRange & StateRange,EGameFeaturePluginState State)
```

Результат определяет оператор < для левого операнда StateRange.MaxState и правого операнда State.

AST · строки 307–310

```
309 Возвращает StateRange.MaxState < State
```

<a id="sym-611173"></a>

## operator >

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 312 · function

```
bool operator >(EGameFeaturePluginState State,const FGameFeaturePluginStateRange & StateRange)
```

Результат определяет оператор > для левого операнда State и правого операнда StateRange.MaxState.

AST · строки 312–315

```
314 Возвращает State > StateRange.MaxState
```

<a id="sym-611174"></a>

## operator >

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 317 · function

```
bool operator >(const FGameFeaturePluginStateRange & StateRange,EGameFeaturePluginState State)
```

Результат определяет оператор > для левого операнда StateRange.MinState и правого операнда State.

AST · строки 317–320

```
319 Возвращает StateRange.MinState > State
```

<a id="sym-611175"></a>

## SerializeForLog

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 322 · prototype

```
void SerializeForLog(FCbWriter & Writer,FGameFeaturePluginStateRange InRange)
```

[Разбор связанной реализации](symbols-0611.md#sym-610892)

<a id="sym-611176"></a>

## FInstallBundlePluginProtocolMetaData::FInstallBundlePluginProtocolMetaData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 327 · prototype

```
FInstallBundlePluginProtocolMetaData::FInstallBundlePluginProtocolMetaData()
```

Явное объявление · строки 327–327

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-611177"></a>

## FInstallBundlePluginProtocolMetaData::FInstallBundlePluginProtocolMetaData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 328 · function

```
FInstallBundlePluginProtocolMetaData::FInstallBundlePluginProtocolMetaData(TArray<FName> InInstallBundles)
```

AST · строки 328–328

```
328 Инициализирует — : InstallBundles(MoveTemp(InInstallBundles))
328 Пустое тело функции.
```

<a id="sym-611178"></a>

## FInstallBundlePluginProtocolMetaData::ToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 334 · prototype

```
FString FInstallBundlePluginProtocolMetaData::ToString() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611135)

Комментарий исходника

```
Functions to convert to/from the URL FString representation of this metadata *
```

<a id="sym-611179"></a>

## FInstallBundlePluginProtocolMetaData::FromString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 335 · prototype

```
TValueOrError<FInstallBundlePluginProtocolMetaData,FString> FInstallBundlePluginProtocolMetaData::FromString(FStringView URLOptionsString)
```

[Разбор связанной реализации](symbols-0612.md#sym-611137)

<a id="sym-611180"></a>

## FGameFeatureProtocolMetadata::FGameFeatureProtocolMetadata

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 340 · function

```
FGameFeatureProtocolMetadata::FGameFeatureProtocolMetadata()
```

AST · строки 340–340

```
340 Вызывает SetSubtype<FNull>()
```

<a id="sym-611181"></a>

## FGameFeatureProtocolMetadata::FGameFeatureProtocolMetadata

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 341 · function

```
FGameFeatureProtocolMetadata::FGameFeatureProtocolMetadata(const FInstallBundlePluginProtocolMetaData & InData)
```

AST · строки 341–341

```
341 Инициализирует — : TUnion(InData)
341 Пустое тело функции.
```

<a id="sym-611182"></a>

## FGameFeatureProtocolMetadata::FGameFeatureProtocolMetadata

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 342 · function

```
FGameFeatureProtocolMetadata::FGameFeatureProtocolMetadata(FNull InOptions)
```

AST · строки 342–342

```
342 Вызывает SetSubtype<FNull>(InOptions)
```

<a id="sym-611183"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 346 · prototype

```
DECLARE_DELEGATE_TwoParams(FGameFeatureStateTransitionComplete,UGameFeaturePluginStateMachine *,const UE::GameFeatures::FResult &)
```

Явное объявление · строки 346–346

```
Объявляет одноадресный делегат. Аргументы объявления — (FGameFeatureStateTransitionComplete,UGameFeaturePluginStateMachine *,const UE::GameFeatures::FResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-611184"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 349 · prototype

```
DECLARE_DELEGATE_OneParam(FGameFeatureStateTransitionCanceled,UGameFeaturePluginStateMachine *)
```

Явное объявление · строки 349–349

```
Объявляет одноадресный делегат. Аргументы объявления — (FGameFeatureStateTransitionCanceled,UGameFeaturePluginStateMachine *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-611185"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 352 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FGameFeaturePluginRequestStateMachineDependencies,const FString &,TArray<UGameFeaturePluginStateMachine * > &)
```

Явное объявление · строки 352–352

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGameFeaturePluginRequestStateMachineDependencies,const FString &,TArray<UGameFeaturePluginStateMachine * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-611186"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 355 · prototype

```
DECLARE_DELEGATE_OneParam(FGameFeatureStateProgressUpdate,float Progress)
```

Явное объявление · строки 355–355

```
Объявляет одноадресный делегат. Аргументы объявления — (FGameFeatureStateProgressUpdate,float Progress). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-611187"></a>

## FGameFeaturePluginStateMachineProperties::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 430 · prototype

```
FGameFeaturePluginStateMachineProperties::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTransitionCanceled,UGameFeaturePluginStateMachine *)
```

Явное объявление · строки 430–430

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTransitionCanceled,UGameFeaturePluginStateMachine *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-611188"></a>

## FGameFeaturePluginStateMachineProperties::FGameFeaturePluginStateMachineProperties

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 433 · prototype

```
FGameFeaturePluginStateMachineProperties::FGameFeaturePluginStateMachineProperties()
```

Явное объявление · строки 433–433

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-611189"></a>

## FGameFeaturePluginStateMachineProperties::FGameFeaturePluginStateMachineProperties

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 434 · prototype

```
FGameFeaturePluginStateMachineProperties::FGameFeaturePluginStateMachineProperties(int64 InId,FGameFeaturePluginIdentifier InPluginIdentifier,EGameFeaturePluginState InitialState,UE::GameFeatures::FStateMachineExecutor * Executor,const FGameFeaturePluginRequestUpdateStateMachine & RequestUpdateStateMachineDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611131)

<a id="sym-611190"></a>

## FGameFeaturePluginStateMachineProperties::GetPluginProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 441 · prototype

```
EGameFeaturePluginProtocol FGameFeaturePluginStateMachineProperties::GetPluginProtocol() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611134)

<a id="sym-611191"></a>

## FGameFeaturePluginStateMachineProperties::ParseURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 443 · prototype

```
TValueOrError<void,FString> FGameFeaturePluginStateMachineProperties::ParseURL()
```

[Разбор связанной реализации](symbols-0612.md#sym-611139)

<a id="sym-611192"></a>

## FGameFeaturePluginStateMachineProperties::ValidateProtocolOptionsUpdate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 446 · prototype

```
UE::GameFeatures::FResult FGameFeaturePluginStateMachineProperties::ValidateProtocolOptionsUpdate(const FGameFeatureProtocolOptions & NewProtocolOptions) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611140)

Комментарий исходника

```
Checks to see if any invalid data was changed during a URL update. True if data updated was all values expected to be changed.
```

<a id="sym-611193"></a>

## FGameFeaturePluginStateMachineProperties::RecycleProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 449 · prototype

```
FGameFeatureProtocolOptions FGameFeaturePluginStateMachineProperties::RecycleProtocolOptions() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611141)

Комментарий исходника

```
Returns protocol options suitable for reuse by another state machine
```

<a id="sym-611194"></a>

## FGameFeaturePluginStateMachineProperties::AllowAsyncLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 452 · prototype

```
bool FGameFeaturePluginStateMachineProperties::AllowAsyncLoading() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611142)

Комментарий исходника

```
Whether this machine is allowed to be asynchronous
```

<a id="sym-611195"></a>

## FGameFeaturePluginStateMachineProperties::CanBatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 454 · prototype

```
bool FGameFeaturePluginStateMachineProperties::CanBatchProcess() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611143)

<a id="sym-611196"></a>

## FGameFeaturePluginStateMachineProperties::IsWaitingForBatchProcessing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 455 · prototype

```
bool FGameFeaturePluginStateMachineProperties::IsWaitingForBatchProcessing() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611144)

<a id="sym-611197"></a>

## FGameFeaturePluginStateMachineProperties::WasBatchProcessed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 456 · prototype

```
bool FGameFeaturePluginStateMachineProperties::WasBatchProcessed() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611145)

<a id="sym-611198"></a>

## FGameFeaturePluginStateMachineProperties::UpdateStateMachineImmediate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 458 · prototype

```
void FGameFeaturePluginStateMachineProperties::UpdateStateMachineImmediate()
```

[Разбор связанной реализации](symbols-0612.md#sym-611132)

<a id="sym-611199"></a>

## FGameFeaturePluginStateMachineProperties::UpdateStateMachineDeferred

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 463 · prototype

```
bool FGameFeaturePluginStateMachineProperties::UpdateStateMachineDeferred(float Delay)
```

[Разбор связанной реализации](symbols-0612.md#sym-611133)

Комментарий исходника

```
Queues an update for this state machine in the executor if it is being used and returns true.
Returns false if the executor is not being used
```

<a id="sym-611200"></a>

## FGameFeaturePluginStateStatus::SetTransition

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 492 · prototype

```
void FGameFeaturePluginStateStatus::SetTransition(EGameFeaturePluginState InTransitionToState)
```

[Разбор связанной реализации](symbols-0611.md#sym-610893)

<a id="sym-611201"></a>

## FGameFeaturePluginStateStatus::SetTransitionError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 493 · prototype

```
void FGameFeaturePluginStateStatus::SetTransitionError(EGameFeaturePluginState TransitionToErrorState,UE::GameFeatures::FResult TransitionResult,bool bInSuppressErrorLog=false)
```

[Разбор связанной реализации](symbols-0611.md#sym-610894)

<a id="sym-611202"></a>

## FGameFeaturePluginState::FGameFeaturePluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 509 · function

```
FGameFeaturePluginState::FGameFeaturePluginState(EGameFeaturePluginState InState,FGameFeaturePluginStateMachineProperties & InStateProperties)
```

AST · строки 509–513

```
510 Инициализирует — : StateProperties(InStateProperties) , State(InState)
512 Пустое тело функции.
```

<a id="sym-611203"></a>

## FGameFeaturePluginState::~FGameFeaturePluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 514 · prototype

```
FGameFeaturePluginState::~FGameFeaturePluginState()
```

[Разбор связанной реализации](symbols-0611.md#sym-610900)

<a id="sym-611204"></a>

## FGameFeaturePluginState::BeginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 517 · function

```
void FGameFeaturePluginState::BeginState()
```

AST · строки 517–517

```
517 Пустое тело функции.
```

<a id="sym-611205"></a>

## FGameFeaturePluginState::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 520 · function

```
void FGameFeaturePluginState::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

AST · строки 520–520

```
520 Пустое тело функции.
```

<a id="sym-611206"></a>

## FGameFeaturePluginState::TryCancelState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 523 · function

```
void FGameFeaturePluginState::TryCancelState()
```

AST · строки 523–523

```
523 Пустое тело функции.
```

<a id="sym-611207"></a>

## FGameFeaturePluginState::TryUpdateProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 527 · prototype

```
UE::GameFeatures::FResult FGameFeaturePluginState::TryUpdateProtocolOptions(const FGameFeatureProtocolOptions & NewOptions)
```

[Разбор связанной реализации](symbols-0611.md#sym-610901)

Комментарий исходника

```
Called if we have updated the protocol options for this FGameFeaturePluginState.
Returns false if no update occured or the update failed. True on successful update.
```

<a id="sym-611208"></a>

## FGameFeaturePluginState::EndState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 530 · function

```
void FGameFeaturePluginState::EndState()
```

AST · строки 530–530

```
530 Пустое тело функции.
```

<a id="sym-611209"></a>

## FGameFeaturePluginState::GetStateType

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 533 · function

```
EGameFeaturePluginStateType FGameFeaturePluginState::GetStateType() const
```

AST · строки 533–533

```
533 Возвращает EGameFeaturePluginStateType::Transition
```

<a id="sym-611210"></a>

## FGameFeaturePluginState::AsDestinationState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 535 · prototype

```
FDestinationGameFeaturePluginState * FGameFeaturePluginState::AsDestinationState()
```

[Разбор связанной реализации](symbols-0611.md#sym-610902)

<a id="sym-611211"></a>

## FGameFeaturePluginState::AsErrorState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 536 · prototype

```
FErrorGameFeaturePluginState * FGameFeaturePluginState::AsErrorState()
```

[Разбор связанной реализации](symbols-0611.md#sym-610903)

<a id="sym-611212"></a>

## FGameFeaturePluginState::UpdateStateMachineDeferred

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 542 · prototype

```
void FGameFeaturePluginState::UpdateStateMachineDeferred(float Delay=0.0f) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610904)

<a id="sym-611213"></a>

## FGameFeaturePluginState::UpdateStateMachineImmediate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 543 · prototype

```
void FGameFeaturePluginState::UpdateStateMachineImmediate() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610906)

<a id="sym-611214"></a>

## FGameFeaturePluginState::UpdateProgress

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 545 · prototype

```
void FGameFeaturePluginState::UpdateProgress(float Progress) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610907)

<a id="sym-611215"></a>

## FGameFeaturePluginState::CanBatchProcess

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 547 · prototype

```
bool FGameFeaturePluginState::CanBatchProcess() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610908)

<a id="sym-611216"></a>

## FGameFeaturePluginState::IsWaitingForBatchProcessing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 548 · prototype

```
bool FGameFeaturePluginState::IsWaitingForBatchProcessing() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610909)

<a id="sym-611217"></a>

## FGameFeaturePluginState::WasBatchProcessed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 549 · prototype

```
bool FGameFeaturePluginState::WasBatchProcessed() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610910)

<a id="sym-611218"></a>

## FGameFeaturePluginState::GetErrorResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 554 · prototype

```
UE::GameFeatures::FResult FGameFeaturePluginState::GetErrorResult(const FString & ErrorCode,const FText OptionalErrorText=FText ()) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610895)

Комментарий исходника

```
Builds an end FResult with some minimal error information with overrides for common types we 
need to generate errors from
```

<a id="sym-611219"></a>

## FGameFeaturePluginState::GetErrorResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 555 · prototype

```
UE::GameFeatures::FResult FGameFeaturePluginState::GetErrorResult(const FString & ErrorNamespaceAddition,const FString & ErrorCode,const FText OptionalErrorText=FText ()) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610896)

<a id="sym-611220"></a>

## FGameFeaturePluginState::GetErrorResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 556 · prototype

```
UE::GameFeatures::FResult FGameFeaturePluginState::GetErrorResult(const FString & ErrorNamespaceAddition,const EInstallBundleResult ErrorResult) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610897)

<a id="sym-611221"></a>

## FGameFeaturePluginState::GetErrorResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 557 · prototype

```
UE::GameFeatures::FResult FGameFeaturePluginState::GetErrorResult(const FString & ErrorNamespaceAddition,const EInstallBundleReleaseResult ErrorResult) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610898)

<a id="sym-611222"></a>

## FGameFeaturePluginState::ShouldVisitUninstallStateBeforeTerminal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 561 · prototype

```
bool FGameFeaturePluginState::ShouldVisitUninstallStateBeforeTerminal() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610912)

Комментарий исходника

```
Returns true if this state should transition to the Uninstalled state. 
returns False if it should just go directly to the Terminal state instead.
```

<a id="sym-611223"></a>

## FGameFeaturePluginState::AllowIniLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 563 · prototype

```
bool FGameFeaturePluginState::AllowIniLoading() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610913)

<a id="sym-611224"></a>

## FGameFeaturePluginState::AllowAsyncLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 565 · prototype

```
bool FGameFeaturePluginState::AllowAsyncLoading() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610914)

<a id="sym-611225"></a>

## FGameFeaturePluginState::UseAsyncLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 566 · prototype

```
bool FGameFeaturePluginState::UseAsyncLoading() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610915)

<a id="sym-611226"></a>

## FGameFeaturePluginState::CleanupDeferredUpdateCallbacks

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 569 · prototype

```
void FGameFeaturePluginState::CleanupDeferredUpdateCallbacks() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610911)

<a id="sym-611227"></a>

## FDestinationGameFeaturePluginState::EndState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 580 · prototype

```
void FDestinationGameFeaturePluginState::EndState()
```

[Разбор связанной реализации](symbols-0611.md#sym-610918)

Комментарий исходника

```
Called when this state is no longer the active state
```

<a id="sym-611228"></a>

## FDestinationGameFeaturePluginState::TryCancelState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 582 · prototype

```
void FDestinationGameFeaturePluginState::TryCancelState()
```

[Разбор связанной реализации](symbols-0611.md#sym-610917)

Комментарий исходника

```
Attempt to cancel any pending state transition.
```

<a id="sym-611229"></a>

## FDestinationGameFeaturePluginState::GetStateType

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 585 · function

```
EGameFeaturePluginStateType FDestinationGameFeaturePluginState::GetStateType() const
```

AST · строки 585–585

```
585 Возвращает EGameFeaturePluginStateType::Destination
```

<a id="sym-611230"></a>

## FDestinationGameFeaturePluginState::UpdateState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 588 · prototype

```
void FDestinationGameFeaturePluginState::UpdateState(FGameFeaturePluginStateStatus & StateStatus)
```

[Разбор связанной реализации](symbols-0611.md#sym-610916)

Комментарий исходника

```
Process the state's logic to decide if there should be a state transition.
```

<a id="sym-611231"></a>

## FDestinationGameFeaturePluginState::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 590 · prototype

```
FDestinationGameFeaturePluginState::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnDestinationStateReached,UGameFeaturePluginStateMachine *,const UE::GameFeatures::FResult &)
```

Явное объявление · строки 590–590

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDestinationStateReached,UGameFeaturePluginStateMachine *,const UE::GameFeatures::FResult &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-611232"></a>

## FErrorGameFeaturePluginState::GetStateType

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 600 · function

```
EGameFeaturePluginStateType FErrorGameFeaturePluginState::GetStateType() const
```

AST · строки 600–600

```
600 Возвращает EGameFeaturePluginStateType::Error
```

<a id="sym-611233"></a>

## FGameFeaturePluginStateInfo::FGameFeaturePluginStateInfo

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 612 · prototype

```
FGameFeaturePluginStateInfo::FGameFeaturePluginStateInfo()
```

Явное объявление · строки 612–612

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-611234"></a>

## FGameFeaturePluginStateInfo::FGameFeaturePluginStateInfo

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 613 · function

```
FGameFeaturePluginStateInfo::FGameFeaturePluginStateInfo(EGameFeaturePluginState InState,float InProgress=0.0f)
```

AST · строки 613–617

```
614 Инициализирует — : State(InState) , Progress(InProgress)
616 Пустое тело функции.
```

<a id="sym-611235"></a>

## UGameFeaturePluginStateMachine::UGameFeaturePluginStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 627 · prototype

```
UGameFeaturePluginStateMachine::UGameFeaturePluginStateMachine(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0612.md#sym-611067)

<a id="sym-611236"></a>

## UGameFeaturePluginStateMachine::AsDestinationState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturePluginStateMachine.h, строка 629 · prototype

```
FDestinationGameFeaturePluginState * UGameFeaturePluginStateMachine::AsDestinationState(FGameFeaturePluginState * InState)
```

Реализация для этой записи пока не установлена.

<a id="sym-611237"></a>

## FGameFeatureStateHandle::FGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 8 · function

```
FGameFeatureStateHandle::FGameFeatureStateHandle(const FString & Owner,EGameFeatureStateHandleOptions Options)
```

Передаёт управление InitAndRegister с аргументами Owner, Options. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает InitAndRegister(Owner, Options)
```

<a id="sym-611238"></a>

## FGameFeatureStateHandle::~FGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 13 · function

```
FGameFeatureStateHandle::~FGameFeatureStateHandle()
```

Передаёт управление ReleaseAndUnregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает ReleaseAndUnregister()
```

<a id="sym-611239"></a>

## FGameFeatureStateHandle::FGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 18 · function

```
FGameFeatureStateHandle::FGameFeatureStateHandle(FGameFeatureStateHandle && Other)
```

AST · строки 18–22

```
19 Инициализирует — : UniqueId(Other.UniqueId)
21 Вызывает Other.UniqueId.Invalidate()
```

<a id="sym-611240"></a>

## FGameFeatureStateHandle::operator =

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 24 · function

```
FGameFeatureStateHandle & FGameFeatureStateHandle::operator =(FGameFeatureStateHandle && Other)
```

Границы Ctags · строки 24–35

```
26 Если (this != &Other)
28   Вызывает ReleaseAndUnregister()
30   Записывает в UniqueId значение Other.UniqueId
31   Вызывает Other.UniqueId.Invalidate()
34 Возвращает *this
```

<a id="sym-611241"></a>

## FGameFeatureStateHandle::InitAndRegister

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 37 · function

```
bool FGameFeatureStateHandle::InitAndRegister(const FString & Owner,EGameFeatureStateHandleOptions Options)
```

AST · строки 37–51

```
39 Если (IsValid())
41   Возвращает false
44 Если (FGameFeatureStateHandleReferenceController::Get().IsLifetimeControlEnabled())
46   Записывает в UniqueId значение FGuid::NewGuid()
47   Вызывает FGameFeatureStateHandleReferenceController::Get().RegisterNewStateHandle(*this, Owner, Options)
50 Возвращает true
```

<a id="sym-611242"></a>

## FGameFeatureStateHandle::ReleaseAndUnregister

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 53 · function

```
void FGameFeatureStateHandle::ReleaseAndUnregister(TFunction<void (bool)> ResetCompleteCallback)
```

AST · строки 53–65

```
55 Если (IsValid() && !IsEngineExitRequested())
57   Вызывает FGameFeatureStateHandleReferenceController::Get().ResetGameFeatureStateHandle(*this, ResetCompleteCallback)
58   Вызывает FGameFeatureStateHandleReferenceController::Get().UnregisterStateHandle(*this)
59   Вызывает UniqueId.Invalidate()
61 Иначе
61   Если (ResetCompleteCallback)
63     Вызывает ResetCompleteCallback(false)
```

<a id="sym-611243"></a>

## FGameFeatureStateHandle::GetUniqueId

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 67 · function

```
FGuid FGameFeatureStateHandle::GetUniqueId() const
```

AST · строки 67–70

```
69 Возвращает UniqueId
```

<a id="sym-611244"></a>

## FGameFeatureStateHandle::TakeOwnership

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 72 · function

```
void FGameFeatureStateHandle::TakeOwnership(FGameFeatureStateHandle && FromStateHandle)
```

AST · строки 72–83

```
74 Если (!IsValid())
77   Записывает в *this значение MoveTemp(FromStateHandle)
79 Иначе
81   Вызывает FGameFeatureStateHandleReferenceController::Get().MergeGameFeatureStateHandle(FromStateHandle, *this)
```

<a id="sym-611245"></a>

## FGameFeatureStateHandle::ToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 85 · function

```
FString FGameFeatureStateHandle::ToString() const
```

Возвращает результат UniqueId.ToString с аргументами EGuidFormats::DigitsWithHyphensInParentheses. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает UniqueId.ToString(EGuidFormats::DigitsWithHyphensInParentheses)
```

<a id="sym-611246"></a>

## FGameFeatureStateHandle::IsValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 90 · function

```
bool FGameFeatureStateHandle::IsValid() const
```

Возвращает результат UniqueId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает UniqueId.IsValid()
```

<a id="sym-611247"></a>

## FGameFeatureStateHandle::CompareAndLogGameFeatureDifferences

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 96 · function

```
int32 FGameFeatureStateHandle::CompareAndLogGameFeatureDifferences(const FGameFeatureStateHandle & FinalStateHandle)
```

AST · строки 96–99

```
98 Возвращает FGameFeatureStateHandleReferenceController::Get().CompareAndLogGameFeatureDifferences(*this, FinalStateHandle)
```

<a id="sym-611248"></a>

## FGameFeatureStateHandle::operator ==

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 102 · function

```
bool FGameFeatureStateHandle::operator ==(const FGameFeatureStateHandle & Other) const
```

Результат определяет оператор == для левого операнда UniqueId и правого операнда Other.UniqueId.

AST · строки 102–105

```
104 Возвращает UniqueId == Other.UniqueId
```

<a id="sym-611249"></a>

## FGameFeatureStateHandleInternal::FGameFeatureStateHandleInternal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 107 · function

```
FGameFeatureStateHandleInternal::FGameFeatureStateHandleInternal(const FString & InOwner,EGameFeatureStateHandleOptions InOptions)
```

AST · строки 107–111

```
108 Инициализирует — : Owner(InOwner) , Options(InOptions)
110 Пустое тело функции.
```

<a id="sym-611250"></a>

## FGameFeatureStateHandleInternal::~FGameFeatureStateHandleInternal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 113 · function

```
FGameFeatureStateHandleInternal::~FGameFeatureStateHandleInternal()
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-611251"></a>

## FGameFeatureStateHandleInternal::TakeOwnership

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 117 · function

```
void FGameFeatureStateHandleInternal::TakeOwnership(FGameFeatureStateHandleInternal & StateHandle)
```

AST · строки 117–121

```
119 Вызывает StateHandleData.Append(StateHandle.StateHandleData)
120 Вызывает StateHandle.Empty()
```

<a id="sym-611252"></a>

## FGameFeatureStateHandleInternal::AddOrUpdateOwnershipIfHighestDestState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 123 · function

```
void FGameFeatureStateHandleInternal::AddOrUpdateOwnershipIfHighestDestState(const FString & PluginName,EGameFeaturePluginState DestPluginState)
```

AST · строки 123–130

```
125 Объявляет — EGameFeaturePluginState& PluginState = StateHandleData.FindOrAdd(PluginName);
126 Если (DestPluginState > PluginState)
128   Записывает в PluginState значение DestPluginState
```

<a id="sym-611253"></a>

## FGameFeatureStateHandleInternal::FindPluginRequiredState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 132 · function

```
bool FGameFeatureStateHandleInternal::FindPluginRequiredState(const FString & PluginName,EGameFeaturePluginState & OutPluginState) const
```

AST · строки 132–142

```
134 Если (const EGameFeaturePluginState* FoundPluginState = StateHandleData.Find(PluginName))
136   Записывает в OutPluginState значение *FoundPluginState
137   Возвращает true
140 Записывает в OutPluginState значение EGameFeaturePluginState::UnknownStatus
141 Возвращает false
```

<a id="sym-611254"></a>

## FGameFeatureStateHandleInternal::GetPlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 144 · function

```
const TArray<FString> FGameFeatureStateHandleInternal::GetPlugins() const
```

AST · строки 144–150

```
146 Объявляет — TArray<FString> OutPlugins;
147 Вызывает StateHandleData.GetKeys(OutPlugins)
149 Возвращает OutPlugins
```

<a id="sym-611255"></a>

## FGameFeatureStateHandleInternal::GetPluginCount

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 152 · function

```
int FGameFeatureStateHandleInternal::GetPluginCount() const
```

Возвращает результат StateHandleData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает StateHandleData.Num()
```

<a id="sym-611256"></a>

## FGameFeatureStateHandleInternal::Remove

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 157 · function

```
void FGameFeatureStateHandleInternal::Remove(const FString & PluginName)
```

Передаёт управление StateHandleData.Remove с аргументами PluginName. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает StateHandleData.Remove(PluginName)
```

<a id="sym-611257"></a>

## FGameFeatureStateHandleInternal::Empty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 163 · function

```
void FGameFeatureStateHandleInternal::Empty()
```

Передаёт управление StateHandleData.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает StateHandleData.Empty()
```

<a id="sym-611258"></a>

## FGameFeatureStateHandleInternal::IsEmpty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 168 · function

```
bool FGameFeatureStateHandleInternal::IsEmpty() const
```

Возвращает результат StateHandleData.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает StateHandleData.IsEmpty()
```

<a id="sym-611259"></a>

## FGameFeatureStateHandleInternal::ToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 173 · function

```
FString FGameFeatureStateHandleInternal::ToString() const
```

AST · строки 173–184

```
175 Объявляет — TStringBuilder<512> Out;
176 Вызывает Out.Appendf(TEXT("(%i) ("), StateHandleData.Num())
177 Перебор — for (const TPair<FString, EGameFeaturePluginState>& StateHandle : StateHandleData)
179   Вызывает Out.Appendf(TEXT("%s (%s) "), *StateHandle.Key, *UE::GameFeatures::ToString(StateHandle.Value))
181 Вызывает Out.Appendf(TEXT(")"))
183 Возвращает Out.ToString()
```

<a id="sym-611260"></a>

## FGameFeatureStateHandleInternal::GetOwner

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 186 · function

```
FString FGameFeatureStateHandleInternal::GetOwner() const
```

AST · строки 186–189

```
188 Возвращает Owner
```

<a id="sym-611261"></a>

## FGameFeatureStateHandleInternal::GetOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandle.cpp, строка 191 · function

```
EGameFeatureStateHandleOptions FGameFeatureStateHandleInternal::GetOptions() const
```

AST · строки 191–194

```
193 Возвращает Options
```

<a id="sym-611262"></a>

## FGameFeatureStateHandleInternal::FGameFeatureStateHandleInternal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 16 · prototype

```
FGameFeatureStateHandleInternal::FGameFeatureStateHandleInternal(const FString & Owner,EGameFeatureStateHandleOptions Options)
```

[Разбор связанной реализации](symbols-0612.md#sym-611249)

<a id="sym-611263"></a>

## FGameFeatureStateHandleInternal::FGameFeatureStateHandleInternal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 17 · prototype

```
FGameFeatureStateHandleInternal::FGameFeatureStateHandleInternal(FGameFeatureStateHandleInternal &&)
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-611264"></a>

## FGameFeatureStateHandleInternal::operator =

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 18 · prototype

```
FGameFeatureStateHandleInternal & FGameFeatureStateHandleInternal::operator =(FGameFeatureStateHandleInternal && OtherStateHandle)
```

Явное объявление · строки 18–18

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-611265"></a>

## FGameFeatureStateHandleInternal::~FGameFeatureStateHandleInternal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 20 · prototype

```
FGameFeatureStateHandleInternal::~FGameFeatureStateHandleInternal()
```

[Разбор связанной реализации](symbols-0612.md#sym-611250)

<a id="sym-611266"></a>

## FGameFeatureStateHandleInternal::FGameFeatureStateHandleInternal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 23 · prototype

```
FGameFeatureStateHandleInternal::FGameFeatureStateHandleInternal(const FGameFeatureStateHandleInternal & OtherStateHandle)
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-611267"></a>

## FGameFeatureStateHandleInternal::operator =

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 24 · prototype

```
FGameFeatureStateHandleInternal & FGameFeatureStateHandleInternal::operator =(const FGameFeatureStateHandleInternal & OtherStateHandle)
```

Явное объявление · строки 24–24

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-611268"></a>

## FGameFeatureStateHandleInternal::TakeOwnership

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 26 · prototype

```
void FGameFeatureStateHandleInternal::TakeOwnership(FGameFeatureStateHandleInternal & StateHandle)
```

[Разбор связанной реализации](symbols-0612.md#sym-611251)

<a id="sym-611269"></a>

## FGameFeatureStateHandleInternal::AddOrUpdateOwnershipIfHighestDestState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 28 · prototype

```
void FGameFeatureStateHandleInternal::AddOrUpdateOwnershipIfHighestDestState(const FString & PluginName,EGameFeaturePluginState DestPluginState)
```

[Разбор связанной реализации](symbols-0612.md#sym-611252)

<a id="sym-611270"></a>

## FGameFeatureStateHandleInternal::FindPluginRequiredState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 29 · prototype

```
bool FGameFeatureStateHandleInternal::FindPluginRequiredState(const FString & PluginName,EGameFeaturePluginState & OutPluginState) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611253)

<a id="sym-611271"></a>

## FGameFeatureStateHandleInternal::GetPlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 31 · prototype

```
const TArray<FString> FGameFeatureStateHandleInternal::GetPlugins() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611254)

<a id="sym-611272"></a>

## FGameFeatureStateHandleInternal::GetPluginCount

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 32 · prototype

```
int FGameFeatureStateHandleInternal::GetPluginCount() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611255)

<a id="sym-611273"></a>

## FGameFeatureStateHandleInternal::Empty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 34 · prototype

```
void FGameFeatureStateHandleInternal::Empty()
```

[Разбор связанной реализации](symbols-0612.md#sym-611257)

<a id="sym-611274"></a>

## FGameFeatureStateHandleInternal::IsEmpty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 35 · prototype

```
bool FGameFeatureStateHandleInternal::IsEmpty() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611258)

<a id="sym-611275"></a>

## FGameFeatureStateHandleInternal::Remove

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 37 · prototype

```
void FGameFeatureStateHandleInternal::Remove(const FString & PluginName)
```

[Разбор связанной реализации](symbols-0612.md#sym-611256)

<a id="sym-611276"></a>

## FGameFeatureStateHandleInternal::ToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 39 · prototype

```
FString FGameFeatureStateHandleInternal::ToString() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611259)

<a id="sym-611277"></a>

## FGameFeatureStateHandleInternal::GetOwner

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 40 · prototype

```
FString FGameFeatureStateHandleInternal::GetOwner() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611260)

<a id="sym-611278"></a>

## FGameFeatureStateHandleInternal::GetOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleInternal.h, строка 41 · prototype

```
EGameFeatureStateHandleOptions FGameFeatureStateHandleInternal::GetOptions() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611261)

<a id="sym-611279"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGameFeatureStateHandle,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-611280"></a>

## GetPluginNameFromURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 29 · function

```
FString GetPluginNameFromURL(const FString & PluginURL)
```

AST · строки 29–33

```
31 Объявляет — FGameFeaturePluginIdentifier GFPId(PluginURL);
32 Возвращает FString(GFPId.GetPluginName())
```

<a id="sym-611281"></a>

## GetPluginURLFromName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 35 · function

```
FString GetPluginURLFromName(const FString & PluginName)
```

AST · строки 35–40

```
37 Объявляет — FString OutPluginURL;
38 Вызывает UGameFeaturesSubsystem::Get().GetPluginURLByName(PluginName, OutPluginURL)
39 Возвращает OutPluginURL
```

<a id="sym-611282"></a>

## FGameFeatureStateRefCount::AddRef

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 42 · function

```
void FGameFeatureStateRefCount::AddRef(const FGuid & StateHandleId,EGameFeaturePluginState InDestPluginState)
```

AST · строки 42–54

```
44 Объявляет — EGameFeaturePluginState& DestPluginState = OwnerToDestState.FindOrAdd(StateHandleId);
45 Если (InDestPluginState > DestPluginState)
47   Записывает в DestPluginState значение InDestPluginState
50 Если (DestPluginState > HighestDestPluginState)
52   Записывает в HighestDestPluginState значение DestPluginState
```

<a id="sym-611283"></a>

## FGameFeatureStateRefCount::RemoveRefAndRequiresDowngrading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 56 · function

```
bool FGameFeatureStateRefCount::RemoveRefAndRequiresDowngrading(const FGuid & StateHandleId)
```

AST · строки 56–93

```
58 Объявляет — bool bNeedsDowngrading = false;
60 Объявляет — EGameFeaturePluginState RefDestStateRemoved = EGameFeaturePluginState::Uninitialized;
61 Если (OwnerToDestState.RemoveAndCopyValue(StateHandleId, RefDestStateRemoved))
64   Если (RefDestStateRemoved >= HighestDestPluginState)
67     Объявляет — EGameFeaturePluginState NextHighestDestPluginState = EGameFeaturePluginState::Installed;
68     Перебор — for (const TPair<FGuid, EGameFeaturePluginState>& OwnerState : OwnerToDestState)
70       Если (OwnerState.Value > NextHighestDestPluginState)
72         Записывает в NextHighestDestPluginState значение OwnerState.Value
75         Если (NextHighestDestPluginState >= EGameFeaturePluginState::Active)
77           Выходит из ближайшего цикла или switch — break;
83     Если (NextHighestDestPluginState < HighestDestPluginState)
85       Записывает в HighestDestPluginState значение NextHighestDestPluginState
86       Записывает в bNeedsDowngrading значение true
92 Возвращает bNeedsDowngrading
```

<a id="sym-611284"></a>

## FGameFeatureStateRefCount::GetHighestRefCountDestPluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 95 · function

```
bool FGameFeatureStateRefCount::GetHighestRefCountDestPluginState(EGameFeaturePluginState & OutDestPluginState) const
```

AST · строки 95–105

```
97 Если (OwnerToDestState.IsEmpty())
99   Записывает в OutDestPluginState значение EGameFeaturePluginState::Uninitialized
100   Возвращает false
103 Записывает в OutDestPluginState значение HighestDestPluginState
104 Возвращает true
```

<a id="sym-611285"></a>

## FGameFeatureStateRefCount::IsEmpty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 107 · function

```
bool FGameFeatureStateRefCount::IsEmpty() const
```

Возвращает результат OwnerToDestState.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает OwnerToDestState.IsEmpty()
```

<a id="sym-611286"></a>

## FGameFeatureStateRefCount::GetOwnerToDestMap

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 112 · function

```
const TMap<FGuid,EGameFeaturePluginState> & FGameFeatureStateRefCount::GetOwnerToDestMap() const
```

Границы Ctags · строки 112–115

```
114 Возвращает OwnerToDestState
```

<a id="sym-611287"></a>

## PluginStateToTargetState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 118 · function

```
bool PluginStateToTargetState(EGameFeaturePluginState PluginState,EGameFeatureTargetState & OutTargetState)
```

AST · строки 118–140

```
120 Выбор ветви — switch (PluginState)
122   Ветка EGameFeaturePluginState::Installed
123     Записывает в OutTargetState значение EGameFeatureTargetState::Installed
124     Возвращает true
125   Ветка EGameFeaturePluginState::Registered
126     Записывает в OutTargetState значение EGameFeatureTargetState::Registered
127     Возвращает true
128   Ветка EGameFeaturePluginState::Loaded
129     Записывает в OutTargetState значение EGameFeatureTargetState::Loaded
130     Возвращает true
131   Ветка EGameFeaturePluginState::Active
132     Записывает в OutTargetState значение EGameFeatureTargetState::Active
133     Возвращает true
134   Ветка default
135     Выходит из ближайшего цикла или switch — break;
138 Записывает в OutTargetState значение EGameFeatureTargetState::Installed
139 Возвращает false
```

<a id="sym-611288"></a>

## FGameFeatureStateHandleReferenceController::FGameFeatureStateHandleReferenceController

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 142 · function

```
FGameFeatureStateHandleReferenceController::FGameFeatureStateHandleReferenceController()
```

AST · строки 142–153

```
143 Инициализирует — : Internal(MakeUnique<FGameFeatureStateHandleReferenceControllerInternal>())
145 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("ListGameFeatureStateHandles"), TEXT("List all the GameFeature StateHandles and their RefCounts"), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateLambda([this](const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar) { Internal->ListGameFeatureStateHandles(Args, World, Ar); }), ECVF_Default)
```

<a id="sym-611289"></a>

## FGameFeatureStateHandleReferenceController::FGameFeatureStateHandleReferenceController::__anona51e4e1a0102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 149 · function

```
FGameFeatureStateHandleReferenceController::FGameFeatureStateHandleReferenceController::__anona51e4e1a0102(const TArray<FString>& Args, UWorld* World, FOutputDevice& Ar)
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [this]
150 Вызывает Internal->ListGameFeatureStateHandles(Args, World, Ar)
```

<a id="sym-611290"></a>

## FGameFeatureStateHandleReferenceController::Get

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 155 · function

```
FGameFeatureStateHandleReferenceController & FGameFeatureStateHandleReferenceController::Get()
```

Границы Ctags · строки 155–159

```
157 Объявляет — static FGameFeatureStateHandleReferenceController Singleton;
158 Возвращает Singleton
```

<a id="sym-611291"></a>

## FGameFeatureStateHandleReferenceController::IsLifetimeControlEnabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 161 · function

```
bool FGameFeatureStateHandleReferenceController::IsLifetimeControlEnabled()
```

AST · строки 161–164

```
163 Возвращает GGameFeatureStateHandleEnabled
```

<a id="sym-611292"></a>

## FGameFeatureStateHandleReferenceController::RegisterNewStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 166 · function

```
void FGameFeatureStateHandleReferenceController::RegisterNewStateHandle(const FGameFeatureStateHandle & StateHandle,const FString & Owner,EGameFeatureStateHandleOptions Options)
```

AST · строки 166–180

```
168 Объявляет — FGuid StateHandleId = StateHandle.GetUniqueId();
170 Объявляет — FScopeLock Lock(&Internal->StateHandlesLock);
171 Если (Internal->StateHandles.Contains(StateHandleId))
173   Вызывает UE_LOGF(LogGameFeatureStateHandle, Error, "Registering a StateHandle that already exists, each StateHandle should be uniquely added")
174   Завершает вызов без значения
177 Вызывает Internal->StateHandles.Add(StateHandleId, FGameFeatureStateHandleInternal(Owner, Options))
179 Вызывает UE_LOGF(LogGameFeatureStateHandle, Verbose, "Registered new StateHandle: %ls %ls", *Owner, *StateHandle.ToString())
```

<a id="sym-611293"></a>

## FGameFeatureStateHandleReferenceController::UnregisterStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 182 · function

```
void FGameFeatureStateHandleReferenceController::UnregisterStateHandle(const FGameFeatureStateHandle & StateHandle)
```

AST · строки 182–191

```
184 Если (!IsEngineExitRequested())
186   Объявляет — FScopeLock Lock(&Internal->StateHandlesLock);
187   Вызывает UE_LOGF(LogGameFeatureStateHandle, Verbose, "Unregistereing and invalidating StateHandle: %ls %i", *StateHandle.ToString(), Internal->StateHandles.Num())
189   Вызывает Internal->StateHandles.Remove(StateHandle.GetUniqueId())
```

<a id="sym-611294"></a>

## CollectDependencies

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 194 · function

```
TMap<FString,EGameFeaturePluginState> CollectDependencies(const FString & GameFeaturePluginURL,EGameFeaturePluginState PluginState,const FGameFeatureStateHandleInternal & InternalHandle)
```

AST · строки 194–273

```
196 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GameFeatureStateHandle_CollectDependencies)
198 Объявляет — UGameFeaturesSubsystem& GameFeatures = UGameFeaturesSubsystem::Get();
199 Объявляет — TMap<FString, EGameFeaturePluginState> OutDependencies;
200 Вызывает OutDependencies.Add(GameFeaturePluginURL, PluginState)
202 Объявляет — TArray<FString> DFSStack;
203 Вызывает DFSStack.Add(GameFeaturePluginURL)
204 Цикл с условием — while (!DFSStack.IsEmpty())
206   Объявляет — const FString CurrentPluginURL = DFSStack.Pop(EAllowShrinking::No);
207   Объявляет — EGameFeaturePluginState CurrentPluginRequiredState = EGameFeaturePluginState::Registered;
210   Если (EGameFeaturePluginState* CurrentPluginState = OutDependencies.Find(CurrentPluginURL))
212     Записывает в CurrentPluginRequiredState значение *CurrentPluginState
215   Объявляет — FGameFeaturePluginDetails PluginDetails;
216   Вызывает GameFeatures.GetGameFeaturePluginDetails(CurrentPluginURL, PluginDetails)
226   Перебор — for (const FGameFeaturePluginReferenceDetails& Dependency : PluginDetails.PluginDependencies)
228     Объявляет — FString DependsPluginURL;
229     Если (GameFeatures.GetPluginURLByName(Dependency.PluginName, DependsPluginURL))
231       Объявляет — FGameFeaturePluginDetails DependsPluginDetails;
232       Если (GameFeatures.GetGameFeaturePluginDetails(DependsPluginURL, DependsPluginDetails))
235         Объявляет — EGameFeaturePluginState DependsMinimualRequiredState = UGameFeaturesSubsystem::ConvertInitialFeatureStateToTargetState(DependsPluginDetails.BuiltInAutoState);
236         Если (DependsMinimualRequiredState <= EGameFeaturePluginState::Registered)
238           Записывает в DependsMinimualRequiredState значение EGameFeaturePluginState::Registered
241         Если (Dependency.bShouldActivate && CurrentPluginRequiredState == EGameFeaturePluginState::Active)
243           Записывает в DependsMinimualRequiredState значение EGameFeaturePluginState::Active
246         Если (EGameFeaturePluginState* DependsRequiredState = OutDependencies.Find(DependsPluginURL))
250           Если (DependsMinimualRequiredState > *DependsRequiredState)
252             Записывает в *DependsRequiredState значение DependsMinimualRequiredState
254           Переходит к следующей итерации — continue;
258         Объявляет — const FString DependsPluginName = GetPluginNameFromURL(DependsPluginURL);
259         Объявляет — EGameFeaturePluginState ExistingHandleState;
260         Если (InternalHandle.FindPluginRequiredState(DependsPluginName, ExistingHandleState) && ExistingHandleState >= DependsMinimualRequiredState)
262           Переходит к следующей итерации — continue;
265         Вызывает DFSStack.Add(DependsPluginURL)
266         Вызывает OutDependencies.Add(DependsPluginURL, DependsMinimualRequiredState)
272 Возвращает OutDependencies
```

<a id="sym-611295"></a>

## FGameFeatureStateHandleReferenceController::AddOrUpdateReference

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 275 · function

```
void FGameFeatureStateHandleReferenceController::AddOrUpdateReference(const FGameFeatureStateHandle & StateHandle,const FString & GameFeaturePluginURL,EGameFeaturePluginState PluginState,bool bCollectDepends)
```

AST · строки 275–278

```
277 Вызывает AddOrUpdateReference(StateHandle.GetUniqueId(), GameFeaturePluginURL, PluginState, bCollectDepends)
```

<a id="sym-611296"></a>

## FGameFeatureStateHandleReferenceController::AddOrUpdateReference

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 287 · function

```
void FGameFeatureStateHandleReferenceController::AddOrUpdateReference(const FGuid & StateHandleId,const FString & GameFeaturePluginURL,EGameFeaturePluginState PluginState,bool bCollectDepends)
```

AST · строки 287–343

```
289 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GameFeatureStateHandle_AddReference)
291 Если (!StateHandleId.IsValid())
293   Вызывает UE_LOGF(LogGameFeatureStateHandle, Error, "State Handle was not found valid. Make sure you called InitAndRegister when using GameFeatureStateHandle so it gets registered")
294   Завершает вызов без значения
298 Если (IsEngineExitRequested())
300   Завершает вызов без значения
303 Объявляет — FScopeLock Lock(&Internal->StateHandlesLock);
304 Объявляет — FGameFeatureStateHandleInternal* InternalHandle = Internal->StateHandles.Find(StateHandleId);
305 Если (InternalHandle == nullptr)
307   Вызывает UE_LOGF(LogGameFeatureStateHandle, Error, "Internal State Handle was not found for State Handle past in. Make sure you called InitAndRegister when using GameFeatureStateHandle so it gets registered (%ls)", *StateHandleId.ToString())
308   Завершает вызов без значения
311 Объявляет — FString PluginName = GetPluginNameFromURL(GameFeaturePluginURL);
312 Объявляет — EGameFeaturePluginState CurrentPluginState;
313 Если (InternalHandle->FindPluginRequiredState(PluginName, CurrentPluginState) && CurrentPluginState == PluginState)
315   Завершает вызов без значения
318 Объявляет — UGameFeaturesSubsystem& GameFeatures = UGameFeaturesSubsystem::Get();
320 Объявляет — TMap<FString, EGameFeaturePluginState> AllGFPDependencies;
321 Если (bCollectDepends && EnumHasAnyFlags(InternalHandle->GetOptions(), EGameFeatureStateHandleOptions::TrackDependencies) && PluginState > EGameFeaturePluginState::Installed)
323   Записывает в AllGFPDependencies значение CollectDependencies(GameFeaturePluginURL, PluginState, *InternalHandle)
325 Иначе
327   Вызывает AllGFPDependencies.Add(GameFeaturePluginURL, PluginState)
330 Вызывает UE_LOGF(LogGameFeatureStateHandle, Verbose, "Adding reference to %ls (%ls) and depends. Self + Depends count: %i", *PluginName, *UE::GameFeatures::ToString(PluginState), AllGFPDependencies.Num())
331 Перебор — for (const TPair<FString, EGameFeaturePluginState>& Depends : AllGFPDependencies)
333   Объявляет — FString DependPluginName = GetPluginNameFromURL(Depends.Key);
335   Объявляет — FGameFeatureStateRefCount& DependsRefCount = Internal->GFPReferenceCount.FindOrAdd(DependPluginName);
336   Вызывает DependsRefCount.AddRef(StateHandleId, Depends.Value)
339   Вызывает InternalHandle->AddOrUpdateOwnershipIfHighestDestState(DependPluginName, Depends.Value)
341   Вызывает UE_LOGF(LogGameFeatureStateHandle, Verbose, "  depends %ls (%ls)", *DependPluginName, *UE::GameFeatures::ToString(Depends.Value))
```

<a id="sym-611297"></a>

## FGameFeatureStateHandleReferenceController::GetMinimumRequiredStateForGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 346 · function

```
bool FGameFeatureStateHandleReferenceController::GetMinimumRequiredStateForGameFeaturePlugin(const FString & GameFeaturePluginURL,EGameFeaturePluginState & OutPluginState)
```

AST · строки 346–355

```
348 Объявляет — const FGameFeatureStateRefCount* RefCount = Internal->GFPReferenceCount.Find(GetPluginNameFromURL(GameFeaturePluginURL));
349 Если (RefCount)
351   Возвращает RefCount->GetHighestRefCountDestPluginState(OutPluginState)
354 Возвращает false
```

<a id="sym-611298"></a>

## FGameFeatureStateHandleReferenceController::GetDowngradedTargetState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 357 · function

```
bool FGameFeatureStateHandleReferenceController::GetDowngradedTargetState(const FString & PluginURL,EGameFeaturePluginState & OutTransitionState) const
```

AST · строки 357–408

```
359 Объявляет — const FGameFeatureStateRefCount* RefCount = Internal->GFPReferenceCount.Find(GetPluginNameFromURL(PluginURL));
360 Если (!RefCount)
362   Записывает в OutTransitionState значение EGameFeaturePluginState::Uninitialized
363   Возвращает false
366 Объявляет — UGameFeaturesSubsystem& GameFeatures = UGameFeaturesSubsystem::Get();
368 Если (RefCount->IsEmpty())
372   Если (!GameFeatures.WasGameFeaturePluginLoadedAsBuiltIn(PluginURL))
374     Записывает в OutTransitionState значение EGameFeaturePluginState::Uninitialized
375     Возвращает false
378   Объявляет — FGameFeaturePluginDetails PluginDetails;
379   Если (GameFeatures.GetGameFeaturePluginDetails(PluginURL, PluginDetails))
381     Записывает в OutTransitionState значение UGameFeaturesSubsystem::ConvertInitialFeatureStateToTargetState(PluginDetails.BuiltInAutoState)
382     Вызывает UE_LOGF(LogGameFeatureStateHandle, Verbose, "   depends '%ls' has no references left and was a builtin -> (%ls)", *GetPluginNameFromURL(PluginURL), *UE::GameFeatures::ToString(OutTransitionState))
384     Возвращает true
387 Иначе
387   Если (RefCount->GetHighestRefCountDestPluginState(OutTransitionState))
390     Если (GameFeatures.WasGameFeaturePluginLoadedAsBuiltIn(PluginURL))
392       Объявляет — FGameFeaturePluginDetails PluginDetails;
393       Если (GameFeatures.GetGameFeaturePluginDetails(PluginURL, PluginDetails))
395         Объявляет — EGameFeaturePluginState BuiltinState = UGameFeaturesSubsystem::ConvertInitialFeatureStateToTargetState(PluginDetails.BuiltInAutoState);
396         Если (BuiltinState > OutTransitionState)
398           Записывает в OutTransitionState значение BuiltinState
403     Вызывает UE_LOGF(LogGameFeatureStateHandle, Verbose, "  depends '%ls' downgrading to -> (%ls)", *GetPluginNameFromURL(PluginURL), *UE::GameFeatures::ToString(OutTransitionState))
404     Возвращает true
407 Возвращает false
```

<a id="sym-611299"></a>

## FGameFeatureStateHandleReferenceController::RemoveReferences

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 418 · function

```
void FGameFeatureStateHandleReferenceController::RemoveReferences(const FGameFeatureStateHandle & StateHandle,const TArray<FString> & PluginsToRemoveRefences,TFunction<void (bool)> OnComplete)
```

AST · строки 418–601

```
420 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GameFeatureStateHandle_RemoveReferencesInternal)
422 Если (PluginsToRemoveRefences.IsEmpty())
424   Вызывает OnComplete(true)
425   Завершает вызов без значения
429 Объявляет — TSet<FString> PluginsToDowngrade;
430 Перебор — for (const FString& GameFeaturePluginName : PluginsToRemoveRefences)
432   Объявляет — FGameFeatureStateRefCount* RefCount = Internal->GFPReferenceCount.Find(GameFeaturePluginName);
434   Если (RefCount && RefCount->RemoveRefAndRequiresDowngrading(StateHandle.GetUniqueId()))
436     Вызывает PluginsToDowngrade.Add(GameFeaturePluginName)
440 Объявляет — FString StateHandleOwner;
442 Объявляет — FScopeLock Lock(&Internal->StateHandlesLock);
443 Если (FGameFeatureStateHandleInternal* InternalHandle = Internal->StateHandles.Find(StateHandle.GetUniqueId()))
445   Записывает в StateHandleOwner значение InternalHandle->GetOwner()
447 Иначе
449   Записывает в StateHandleOwner значение StateHandle.ToString()
453 Если (PluginsToDowngrade.IsEmpty())
455   Вызывает UE_LOGF(LogGameFeatureStateHandle, Verbose, "Removing References and Downgrading %i/%i GFPs that was owned from '%ls'", PluginsToDowngrade.Num(), PluginsToRemoveRefences.Num(), *StateHandleOwner)
457 Иначе
459   Вызывает UE_LOGF(LogGameFeatureStateHandle, Display, "Removing References and Downgrading %i/%i GFPs that was owned from '%ls'", PluginsToDowngrade.Num(), PluginsToRemoveRefences.Num(), *StateHandleOwner)
463 Если (PluginsToDowngrade.IsEmpty())
465   Вызывает OnComplete(true)
466   Завершает вызов без значения
469 Объявляет — TArray<FString> PluginsToMoveToLoaded;
470 Объявляет — TArray<FString> PluginsToMoveToRegistered;
471 Объявляет — TArray<FString> PluginsToMoveToInstalled;
472 Объявляет — TArray<FString> PluginsToMoveToTerminate;
473 Перебор — for (const FString& PluginName : PluginsToDowngrade)
475   Объявляет — const FGameFeatureStateRefCount* RefCount = Internal->GFPReferenceCount.Find(PluginName);
477   Если (RefCount)
479     Объявляет — FString PluginURL = GetPluginURLFromName(PluginName);
480     Объявляет — EGameFeaturePluginState TransitionState;
481     Объявляет — EGameFeatureStateHandleOptions Options = EGameFeatureStateHandleOptions::None;
483     Объявляет — FScopeLock Lock(&Internal->StateHandlesLock);
484     Если (FGameFeatureStateHandleInternal* InternalHandle = Internal->StateHandles.Find(StateHandle.GetUniqueId()))
486       Записывает в Options значение InternalHandle->GetOptions()
489     Если (GetDowngradedTargetState(PluginURL, TransitionState))
491       Объявляет — EGameFeatureTargetState TargetState;
492       Если (PluginStateToTargetState(TransitionState, TargetState))
494         Если (TargetState == EGameFeatureTargetState::Installed && EnumHasAnyFlags(Options, EGameFeatureStateHandleOptions::KeepRegistered))
496           Записывает в TargetState значение EGameFeatureTargetState::Registered
499         Выбор ветви — switch (TargetState)
500           Ветка EGameFeatureTargetState::Active
502             Выходит из ближайшего цикла или switch — break;
503           Ветка EGameFeatureTargetState::Loaded
504             Вызывает PluginsToMoveToLoaded.Add(PluginURL)
505             Выходит из ближайшего цикла или switch — break;
506           Ветка EGameFeatureTargetState::Registered
507             Вызывает PluginsToMoveToRegistered.Add(PluginURL)
508             Выходит из ближайшего цикла или switch — break;
509           Ветка EGameFeatureTargetState::Installed
510             Вызывает PluginsToMoveToInstalled.Add(PluginURL)
511             Выходит из ближайшего цикла или switch — break;
512           Ветка default
513             Выходит из ближайшего цикла или switch — break;
516       Иначе
518         Вызывает UE_LOGF(LogGameFeatureStateHandle, Error, "  failed to convert PluginState (%ls) to TargetState, unsure what state downgrade plugin '%ls'", *UE::GameFeatures::ToString(TransitionState), *PluginName)
521     Иначе
523       Если (EnumHasAnyFlags(Options, EGameFeatureStateHandleOptions::KeepRegistered))
525         Вызывает UE_LOGF(LogGameFeatureStateHandle, Verbose, "  depends '%ls' has no references left and was not builtin should be Terminating but StateHandle.KeepRegistered -> (Registered)", *PluginName)
526         Вызывает PluginsToMoveToRegistered.Add(PluginURL)
528       Иначе
531         Вызывает UE_LOGF(LogGameFeatureStateHandle, Verbose, "  depends '%ls' has no references left and was not builtin or was a UEFN island -> (Terminating)", *PluginName)
532         Вызывает PluginsToMoveToTerminate.Add(PluginURL)
536     Если (RefCount->IsEmpty())
538       Вызывает Internal->GFPReferenceCount.Remove(PluginName)
541   Иначе
543     Вызывает UE_LOGF(LogGameFeatureStateHandle, Error, "  depends '%ls' was not in our ref count system, which should not be possible", *PluginName)
547 Операция — struct FContext { FContext(TFunction<void(bool)> InOnComplete) : OnComplete(MoveTemp(InOnComplete)) { } ~FContext() { OnComplete(!bError); } bool bError = false; TFunction<void(bool)> OnComplete; }
563 Объявляет — TSharedRef Context = MakeShared<FContext>(MoveTemp(OnComplete));
566 Объявляет — FMultipleGameFeaturePluginChangeStateComplete ChangeStateCallback = FMultipleGameFeaturePluginChangeStateComplete::CreateLambda([Context](const TMap<FString, UE::GameFeatures::FResult>& Results) { for (const TPair<FString, UE::GameFeatures::FResult>& Result : Results) { if (Result.Value.HasError()) { // possibly propagate an error, or if multiple errors happen what next? Context->bError = true; } } });
578 Объявляет — UGameFeaturesSubsystem& GameFeatures = UGameFeaturesSubsystem::Get();
579 Объявляет — const bool bKeepRegistered = true;
582 Если (!PluginsToMoveToLoaded.IsEmpty())
584   Вызывает GameFeatures.DeactivateGameFeaturePlugin(PluginsToMoveToLoaded, ChangeStateCallback)
587 Если (!PluginsToMoveToRegistered.IsEmpty())
589   Вызывает GameFeatures.UnloadGameFeaturePlugin(PluginsToMoveToRegistered, ChangeStateCallback, bKeepRegistered)
592 Если (!PluginsToMoveToInstalled.IsEmpty())
594   Вызывает GameFeatures.UnloadGameFeaturePlugin(PluginsToMoveToInstalled, ChangeStateCallback, !bKeepRegistered)
597 Если (!PluginsToMoveToTerminate.IsEmpty())
599   Вызывает GameFeatures.TerminateGameFeaturePlugin(PluginsToMoveToTerminate, ChangeStateCallback)
```

<a id="sym-611300"></a>

## FGameFeatureStateHandleReferenceController::RemoveReferences::FContext::FContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 549 · function

```
FGameFeatureStateHandleReferenceController::RemoveReferences::FContext::FContext(TFunction<void (bool)> InOnComplete)
```

AST · строки 549–552

```
550 Инициализирует — : OnComplete(MoveTemp(InOnComplete))
551 Пустое тело функции.
```

<a id="sym-611301"></a>

## FGameFeatureStateHandleReferenceController::RemoveReferences::FContext::~FContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 554 · function

```
FGameFeatureStateHandleReferenceController::RemoveReferences::FContext::~FContext()
```

Передаёт управление OnComplete с аргументами !bError. Сам вызов записан как отдельная инструкция.

AST · строки 554–557

```
556 Вызывает OnComplete(!bError)
```

<a id="sym-611302"></a>

## FGameFeatureStateHandleReferenceController::RemoveReferences::__anona51e4e1a0202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 567 · function

```
FGameFeatureStateHandleReferenceController::RemoveReferences::__anona51e4e1a0202(const TMap<FString, UE::GameFeatures::FResult>& Results)
```

Лямбда AST · строки 567–576

```
566 Захват лямбды — [Context]
568 Перебор — for (const TPair<FString, UE::GameFeatures::FResult>& Result : Results)
570   Если (Result.Value.HasError())
573     Записывает в Context->bError значение true
```

<a id="sym-611303"></a>

## FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 607 · function

```
void FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const UGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

AST · строки 607–618

```
609 Вызывает UGameFeaturesSubsystem::Get().LoadAndActivateGameFeaturePlugin(PluginURL, ProtocolOptions, FGameFeaturePluginLoadComplete::CreateLambda([this, PluginURL, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()](const UE::GameFeatures::FResult& Result) { if (IsLifetimeControlEnabled()) { AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Active); } CompleteDelegate.ExecuteIfBound(Result); }))
```

<a id="sym-611304"></a>

## FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin::__anona51e4e1a0302

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 610 · function

```
FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin::__anona51e4e1a0302(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 610–617

```
609 Захват лямбды — [this, PluginURL, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()]
611 Если (IsLifetimeControlEnabled())
613   Вызывает AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Active)
616 Вызывает CompleteDelegate.ExecuteIfBound(Result)
```

<a id="sym-611305"></a>

## FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 620 · function

```
void FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const TArray<FString> & PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const UMultipleGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

AST · строки 620–634

```
622 Вызывает UGameFeaturesSubsystem::Get().LoadAndActivateGameFeaturePlugin(PluginURLs, ProtocolOptions, FBuiltInGameFeaturePluginsLoaded::CreateLambda([this, PluginURLs, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()](const TMap<FString, UE::GameFeatures::FResult>& Results) { if (IsLifetimeControlEnabled()) { for (const FString& PluginURL : PluginURLs) { AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Active); } } CompleteDelegate.ExecuteIfBound(Results); }))
```

<a id="sym-611306"></a>

## FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin::__anona51e4e1a0402

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 623 · function

```
FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin::__anona51e4e1a0402(const TMap<FString, UE::GameFeatures::FResult>& Results)
```

Лямбда AST · строки 623–633

```
622 Захват лямбды — [this, PluginURLs, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()]
624 Если (IsLifetimeControlEnabled())
626   Перебор — for (const FString& PluginURL : PluginURLs)
628     Вызывает AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Active)
632 Вызывает CompleteDelegate.ExecuteIfBound(Results)
```

<a id="sym-611307"></a>

## FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 636 · function

```
void FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const UGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

AST · строки 636–647

```
638 Вызывает UGameFeaturesSubsystem::Get().LoadGameFeaturePlugin(PluginURL, ProtocolOptions, FGameFeaturePluginLoadComplete::CreateLambda([this, PluginURL, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()](const UE::GameFeatures::FResult& Result) { if (IsLifetimeControlEnabled()) { AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Loaded); } CompleteDelegate.ExecuteIfBound(Result); }))
```

<a id="sym-611308"></a>

## FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin::__anona51e4e1a0502

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 639 · function

```
FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin::__anona51e4e1a0502(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 639–646

```
638 Захват лямбды — [this, PluginURL, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()]
640 Если (IsLifetimeControlEnabled())
642   Вызывает AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Loaded)
645 Вызывает CompleteDelegate.ExecuteIfBound(Result)
```

<a id="sym-611309"></a>

## FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 649 · function

```
void FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const TArray<FString> & PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const UMultipleGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

AST · строки 649–663

```
651 Вызывает UGameFeaturesSubsystem::Get().LoadGameFeaturePlugin(PluginURLs, ProtocolOptions, FBuiltInGameFeaturePluginsLoaded::CreateLambda([this, PluginURLs, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()](const TMap<FString, UE::GameFeatures::FResult>& Results) { if (IsLifetimeControlEnabled()) { for (const FString& PluginURL : PluginURLs) { AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Loaded); } } CompleteDelegate.ExecuteIfBound(Results); }))
```

<a id="sym-611310"></a>

## FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin::__anona51e4e1a0602

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 652 · function

```
FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin::__anona51e4e1a0602(const TMap<FString, UE::GameFeatures::FResult>& Results)
```

Лямбда AST · строки 652–662

```
651 Захват лямбды — [this, PluginURLs, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()]
653 Если (IsLifetimeControlEnabled())
655   Перебор — for (const FString& PluginURL : PluginURLs)
657     Вызывает AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Loaded)
661 Вызывает CompleteDelegate.ExecuteIfBound(Results)
```

<a id="sym-611311"></a>

## FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 665 · function

```
void FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const UGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

AST · строки 665–676

```
667 Вызывает UGameFeaturesSubsystem::Get().RegisterGameFeaturePlugin(PluginURL, ProtocolOptions, FGameFeaturePluginLoadComplete::CreateLambda([this, PluginURL, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()](const UE::GameFeatures::FResult& Result) { if (IsLifetimeControlEnabled()) { AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Registered); } CompleteDelegate.ExecuteIfBound(Result); }))
```

<a id="sym-611312"></a>

## FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin::__anona51e4e1a0702

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 668 · function

```
FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin::__anona51e4e1a0702(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 668–675

```
667 Захват лямбды — [this, PluginURL, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()]
669 Если (IsLifetimeControlEnabled())
671   Вызывает AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Registered)
674 Вызывает CompleteDelegate.ExecuteIfBound(Result)
```

<a id="sym-611313"></a>

## FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 678 · function

```
void FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const TArray<FString> & PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const UMultipleGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

AST · строки 678–692

```
680 Вызывает UGameFeaturesSubsystem::Get().RegisterGameFeaturePlugin(PluginURLs, ProtocolOptions, FBuiltInGameFeaturePluginsLoaded::CreateLambda([this, PluginURLs, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()](const TMap<FString, UE::GameFeatures::FResult>& Results) { if (IsLifetimeControlEnabled()) { for (const FString& PluginURL : PluginURLs) { AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Registered); } } CompleteDelegate.ExecuteIfBound(Results); }))
```

<a id="sym-611314"></a>

## FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin::__anona51e4e1a0802

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 681 · function

```
FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin::__anona51e4e1a0802(const TMap<FString, UE::GameFeatures::FResult>& Results)
```

Лямбда AST · строки 681–691

```
680 Захват лямбды — [this, PluginURLs, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()]
682 Если (IsLifetimeControlEnabled())
684   Перебор — for (const FString& PluginURL : PluginURLs)
686     Вызывает AddOrUpdateReference(StateHandleId, PluginURL, EGameFeaturePluginState::Registered)
690 Вызывает CompleteDelegate.ExecuteIfBound(Results)
```

<a id="sym-611315"></a>

## FGameFeatureStateHandleReferenceController::LoadBuiltInGameFeaturePlugins_Amortized

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 694 · function

```
void FGameFeatureStateHandleReferenceController::LoadBuiltInGameFeaturePlugins_Amortized(const FGameFeatureStateHandle & StateHandle,const TArray<TSharedRef<IPlugin>> & Plugins,const UGameFeaturesSubsystem::FBuiltInPluginAdditionalFilters_Copyable & AdditionalFilter,int32 AmortizeRateMS,const UMultipleGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

AST · строки 694–717

```
696 Вызывает UGameFeaturesSubsystem::Get().LoadBuiltInGameFeaturePlugins_Amortized(Plugins, AdditionalFilter, AmortizeRateMS, FBuiltInGameFeaturePluginsLoaded::CreateLambda([this, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()](const TMap<FString, UE::GameFeatures::FResult>& Results) { if (IsLifetimeControlEnabled()) { UGameFeaturesSubsystem& GameFeatureSubsystem = UGameFeaturesSubsystem::Get(); for (const TPair<FString, UE::GameFeatures::FResult>& Result : Results) { FString PluginURL; if (GameFeatureSubsystem.GetPluginURLByName(Result.Key, PluginURL)) { AddOrUpdateReference(StateHandleId, PluginURL, GameFeatureSubsystem.GetPluginState(PluginURL)); } else { UE_LOGF(LogGameFeatureStateHandle, Error, "Failed to add reference to plugin '%ls'. Unable to find matching PluginURL.", *Result.Key); } } } CompleteDelegate.ExecuteIfBound(Results); }))
```

<a id="sym-611316"></a>

## FGameFeatureStateHandleReferenceController::LoadBuiltInGameFeaturePlugins_Amortized::__anona51e4e1a0902

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 697 · function

```
FGameFeatureStateHandleReferenceController::LoadBuiltInGameFeaturePlugins_Amortized::__anona51e4e1a0902(const TMap<FString, UE::GameFeatures::FResult>& Results)
```

Лямбда AST · строки 697–716

```
696 Захват лямбды — [this, CompleteDelegate, StateHandleId = StateHandle.GetUniqueId()]
698 Если (IsLifetimeControlEnabled())
700   Объявляет — UGameFeaturesSubsystem& GameFeatureSubsystem = UGameFeaturesSubsystem::Get();
701   Перебор — for (const TPair<FString, UE::GameFeatures::FResult>& Result : Results)
703     Объявляет — FString PluginURL;
704     Если (GameFeatureSubsystem.GetPluginURLByName(Result.Key, PluginURL))
706       Вызывает AddOrUpdateReference(StateHandleId, PluginURL, GameFeatureSubsystem.GetPluginState(PluginURL))
708     Иначе
710       Вызывает UE_LOGF(LogGameFeatureStateHandle, Error, "Failed to add reference to plugin '%ls'. Unable to find matching PluginURL.", *Result.Key)
715 Вызывает CompleteDelegate.ExecuteIfBound(Results)
```

<a id="sym-611317"></a>

## FGameFeatureStateHandleReferenceController::ResetGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 719 · function

```
void FGameFeatureStateHandleReferenceController::ResetGameFeatureStateHandle(const FGameFeatureStateHandle & StateHandle,TFunction<void (bool)> OnComplete)
```

AST · строки 719–745

```
721 Если (!IsLifetimeControlEnabled())
723   Вызывает OnComplete(true)
725 Иначе
725   Если (IsEngineExitRequested())
727     Вызывает UE_LOGF(LogGameFeatureStateHandle, Verbose, "Requesting a reset but the Engine is Exiting. This should have likely been done before we existed the Engine. StateHandle Owner '%ls'", *StateHandle.ToString())
728     Вызывает OnComplete(true)
730   Иначе
732     Объявляет — FScopeLock Lock(&Internal->StateHandlesLock);
733     Если (FGameFeatureStateHandleInternal* InternalHandle = Internal->StateHandles.Find(StateHandle.GetUniqueId()))
735       Объявляет — const TArray<FString> Plugins = InternalHandle->GetPlugins();
736       Вызывает InternalHandle->Empty()
738       Вызывает RemoveReferences(StateHandle, Plugins, OnComplete)
740     Иначе
742       Вызывает OnComplete(false)
```

<a id="sym-611318"></a>

## FGameFeatureStateHandleReferenceController::MergeGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 747 · function

```
void FGameFeatureStateHandleReferenceController::MergeGameFeatureStateHandle(const FGameFeatureStateHandle & From,const FGameFeatureStateHandle & To)
```

AST · строки 747–765

```
749 Если (From == To)
751   Завершает вызов без значения
754 Объявляет — FScopeLock Lock(&Internal->StateHandlesLock);
755 Объявляет — FGameFeatureStateHandleInternal* FromStateHandle = Internal->StateHandles.Find(From.GetUniqueId());
756 Объявляет — FGameFeatureStateHandleInternal* ToStateHandle = Internal->StateHandles.Find(To.GetUniqueId());
758 Если (FromStateHandle == nullptr || ToStateHandle == nullptr)
760   Завершает вызов без значения
764 Вызывает ToStateHandle->TakeOwnership(*FromStateHandle)
```

<a id="sym-611319"></a>

## FGameFeatureStateHandleReferenceController::CompareAndLogGameFeatureDifferences

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 768 · function

```
int32 FGameFeatureStateHandleReferenceController::CompareAndLogGameFeatureDifferences(const FGameFeatureStateHandle & A,const FGameFeatureStateHandle & B)
```

AST · строки 768–805

```
770 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GameFeatureStateHandle_CheckAndLogGameFeatureDifferences)
772 Объявляет — FScopeLock Lock(&Internal->StateHandlesLock);
774 Объявляет — FGameFeatureStateHandleInternal* InternalHandleA = A.IsValid() ? Internal->StateHandles.Find(A.GetUniqueId()) : nullptr;
775 Объявляет — FGameFeatureStateHandleInternal* InternalHandleB = B.IsValid() ? Internal->StateHandles.Find(B.GetUniqueId()) : nullptr;
777 Объявляет — const int32 PluginCountA = InternalHandleA == nullptr ? 0 : InternalHandleA->GetPluginCount();
778 Объявляет — const int32 PluginCountB = InternalHandleB == nullptr ? 0 : InternalHandleB->GetPluginCount();
779 Вызывает UE_CLOGFMT(PluginCountA != PluginCountB, LogGameFeatureStateHandle, Verbose, "Plugin counts are different A:{NumA} B:{NumB}", PluginCountA, PluginCountB)
781 Если (InternalHandleA == nullptr || InternalHandleB == nullptr)
783   Если (InternalHandleA != nullptr)
785     Возвращает PluginCountA
787   Иначе
787     Если (InternalHandleB != nullptr)
789       Возвращает PluginCountB
791     Иначе
794       Возвращает 0
799 Объявляет — TSet<FString> PluginsA = TSet<FString>(InternalHandleA->GetPlugins());
800 Объявляет — TSet<FString> PluginsB = TSet<FString>(InternalHandleB->GetPlugins());
801 Объявляет — TSet<FString> Differences = PluginsA.SymmetricDifference(PluginsB);
802 Вызывает UE_CLOGFMT(!Differences.IsEmpty(), LogGameFeatureStateHandle, Verbose, "Plugin differences: {Differences}", *FString::Join(Differences, TEXT(",")))
804 Возвращает Differences.Num()
```

<a id="sym-611320"></a>

## FGameFeatureStateHandleReferenceControllerInternal::ListGameFeatureStateHandles

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceController.cpp, строка 808 · function

```
void FGameFeatureStateHandleReferenceControllerInternal::ListGameFeatureStateHandles(const TArray<FString> & Args,UWorld * World,FOutputDevice & Ar)
```

AST · строки 808–840

```
810 Объявляет — FScopeLock Lock(&StateHandlesLock);
812 Вызывает Ar.Logf(TEXT("ListGameFeatureStateHandles StateHandles (Num=%i)"), StateHandles.Num())
813 Перебор — for (const TPair<FGuid, FGameFeatureStateHandleInternal>& InternalStateHandle : StateHandles)
815   Вызывает Ar.Logf(TEXT("  %s (%s) %s"), *InternalStateHandle.Value.GetOwner(), *InternalStateHandle.Key.ToString(EGuidFormats::DigitsWithHyphensInParentheses), *InternalStateHandle.Value.ToString())
818 Вызывает Ar.Logf(TEXT("RefCounts (Num=%i)"), GFPReferenceCount.Num())
819 Перебор — for (const TPair<FString, FGameFeatureStateRefCount>& RefCount : GFPReferenceCount)
821   Объявляет — const TMap<FGuid, EGameFeaturePluginState>& OwnerToDestMap = RefCount.Value.GetOwnerToDestMap();
823   Объявляет — TStringBuilder<512> RefCountStr;
824   Объявляет — EGameFeaturePluginState HighestDestPluginState;
825   Вызывает RefCount.Value.GetHighestRefCountDestPluginState(HighestDestPluginState)
827   Вызывает RefCountStr.Appendf(TEXT("{ ReqState: (%s) Owners (%i): "), *UE::GameFeatures::ToString(HighestDestPluginState), OwnerToDestMap.Num())
828   Перебор — for (const TPair<FGuid, EGameFeaturePluginState>& OwnerToState : OwnerToDestMap)
830     Если (FGameFeatureStateHandleInternal* InternalHandle = StateHandles.Find(OwnerToState.Key))
832       Вызывает RefCountStr.Appendf(TEXT("(%s (%s))"), *InternalHandle->GetOwner(), *UE::GameFeatures::ToString(OwnerToState.Value))
835   Вызывает RefCountStr.Append(TEXT("}"))
838   Вызывает Ar.Logf(TEXT("  %s [%.*s]"), *RefCount.Key, RefCountStr.Len(), RefCountStr.GetData())
```

<a id="sym-611321"></a>

## FGameFeatureStateRefCount::AddRef

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceControllerInternal.h, строка 20 · prototype

```
void FGameFeatureStateRefCount::AddRef(const FGuid & StateHandleId,EGameFeaturePluginState DestPluginState)
```

[Разбор связанной реализации](symbols-0612.md#sym-611282)

<a id="sym-611322"></a>

## FGameFeatureStateRefCount::RemoveRefAndRequiresDowngrading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceControllerInternal.h, строка 22 · prototype

```
bool FGameFeatureStateRefCount::RemoveRefAndRequiresDowngrading(const FGuid & StateHandleId)
```

[Разбор связанной реализации](symbols-0612.md#sym-611283)

<a id="sym-611323"></a>

## FGameFeatureStateRefCount::GetHighestRefCountDestPluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceControllerInternal.h, строка 24 · prototype

```
bool FGameFeatureStateRefCount::GetHighestRefCountDestPluginState(EGameFeaturePluginState & OutDestPluginState) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611284)

<a id="sym-611324"></a>

## FGameFeatureStateRefCount::IsEmpty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceControllerInternal.h, строка 25 · prototype

```
bool FGameFeatureStateRefCount::IsEmpty() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611285)

<a id="sym-611325"></a>

## FGameFeatureStateRefCount::GetOwnerToDestMap

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceControllerInternal.h, строка 27 · prototype

```
const TMap<FGuid,EGameFeaturePluginState> & FGameFeatureStateRefCount::GetOwnerToDestMap() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611286)

<a id="sym-611326"></a>

## FGameFeatureStateHandleReferenceControllerInternal::ListGameFeatureStateHandles

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureStateHandleReferenceControllerInternal.h, строка 43 · prototype

```
void FGameFeatureStateHandleReferenceControllerInternal::ListGameFeatureStateHandles(const TArray<FString> & Args,UWorld * World,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0612.md#sym-611320)

<a id="sym-611327"></a>

## UE::GameFeatures::ToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureTypes.cpp, строка 11 · function

```
FString UE::GameFeatures::ToString(EGameFeaturePluginState InType)
```

AST с фрагментами · строки 11–20

```
13 Выбор ветви — switch (InType)
15   Вызывает GAME_FEATURE_PLUGIN_STATE_LIST(GAME_FEATURE_PLUGIN_STATE_TO_STRING)
16   Ветка default
17     Вызывает check(0)
18     Возвращает FString()
```

<a id="sym-611328"></a>

## LexToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureTypes.cpp, строка 24 · function

```
const TCHAR * LexToString(EGameFeatureURLOptions InOption)
```

AST с фрагментами · строки 24–35

```
26 Операция — #define GAME_FEATURE_PLUGIN_URL_OPTIONS_STRING(inEnum, inVal) case EGameFeatureURLOptions::inEnum: return TEXT(#inEnum);
27 Выбор ветви — switch (InOption)
29   Вызывает GAME_FEATURE_PLUGIN_URL_OPTIONS_LIST(GAME_FEATURE_PLUGIN_URL_OPTIONS_STRING)
31 Операция — #undef GAME_FEATURE_PLUGIN_URL_OPTIONS_STRING
33 Вызывает check(0)
34 Возвращает TEXT("")
```

<a id="sym-611329"></a>

## LexFromString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureTypes.cpp, строка 37 · function

```
void LexFromString(EGameFeatureURLOptions & ValueOut,const FStringView & StringIn)
```

AST · строки 37–49

```
39 Записывает в ValueOut значение EGameFeatureURLOptions::None
41 Перебор — for (EGameFeatureURLOptions OptionToCheck : MakeFlagsRange(EGameFeatureURLOptions::All))
43   Если (FStringView(LexToString(OptionToCheck)) == StringIn)
45     Записывает в ValueOut значение OptionToCheck
46     Завершает вызов без значения
```

<a id="sym-611330"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGameFeatureVersePathMapper,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-611331"></a>

## GameFeatureVersePathMapper::FArgs::Parse

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 57 · function

```
TOptional<FArgs> GameFeatureVersePathMapper::FArgs::Parse(const TCHAR * CmdLineParams)
```

AST · строки 57–130

```
59 Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Display, "Parsing command line")
61 Объявляет — FArgs Args;
64 Объявляет — FString DevARFilename;
65 Если (FParse::Value(CmdLineParams, TEXT("-DevAR="), DevARFilename))
67   Если (IFileManager::Get().FileExists(*DevARFilename) && FPathViews::GetExtension(DevARFilename) == TEXTVIEW("bin"))
69     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Display, "Using dev asset registry path '{Path}'", DevARFilename)
70     Записывает в Args.DevARPath значение DevARFilename
72   Иначе
74     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "-DevAR did not specify a valid path.")
75     Возвращает {}
80 Если (!FParse::Value(CmdLineParams, TEXT("-Output="), Args.OutputPath))
82   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "-Output is required.")
83   Возвращает {}
87 Объявляет — FString TargetPlatformName;
88 Если (FParse::Value(CmdLineParams, TEXT("-Platform="), TargetPlatformName))
90   Если (const ITargetPlatform* TargetPlatform = GetTargetPlatformManagerRef().FindTargetPlatform(TargetPlatformName))
92     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Display, "Using target platform '{Platform}'", TargetPlatformName)
93     Записывает в Args.TargetPlatform значение TargetPlatform
95   Иначе
97     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Could not find target platfom '{Platform}'.", TargetPlatformName)
98     Возвращает {}
101 Иначе
103   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "-Platform is required.")
104   Возвращает {}
107 Объявляет — bool bSkipDynamicCooked = false;
108 Если (FParse::Bool(CmdLineParams, TEXT("-SkipDynamicCookPlugins="), bSkipDynamicCooked))
110   Записывает в Args.bWithDynamicCookPlugins значение !bSkipDynamicCooked
113 Объявляет — FString ReferencedSetFilename;
114 Если (FParse::Value(CmdLineParams, TEXT("-ReferencedSet="), ReferencedSetFilename))
116   Если (IFileManager::Get().FileExists(*ReferencedSetFilename))
118     Записывает в Args.ReferencedSetPath значение MoveTemp(ReferencedSetFilename)
120   Иначе
122     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "-ReferencedSet did not specify a valid path.")
123     Возвращает {}
127 Записывает в Args.bSerializeVerseLookupBinary значение FParse::Param(CmdLineParams, TEXT("WriteLookupBinary"))
129 Возвращает Args
```

<a id="sym-611332"></a>

## GameFeatureVersePathMapper::GetImplicitDependenciesConfig

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 133 · function

```
const TMap<FString,TArray<FString>> GameFeatureVersePathMapper::GetImplicitDependenciesConfig()
```

AST · строки 133–166

```
135 Объявляет — TMap<FString, TArray<FString>> Result;
137 Объявляет — TArray<FString> ConfigLines;
138 Вызывает GConfig->GetArray( TEXT("/Script/DependentPluginsEditor.DependentPluginsSettings"), TEXT("DependentPlugins"), ConfigLines, TEXT("DefaultDependentPlugins"))
144 Перебор — for (const FString& ConfigLine : ConfigLines)
146   Объявляет — FString PluginName;
147   Если (FParse::Value(*ConfigLine, TEXT("Plugin="), PluginName))
149     Записывает в PluginName значение PluginName.Replace(TEXT("\""), TEXT(""))
151     Объявляет — FString DependenciesString;
152     Если (FParse::Value(*ConfigLine, TEXT("DependentPlugins="), DependenciesString))
154       Вызывает DependenciesString.RemoveFromStart(TEXT("("))
155       Вызывает DependenciesString.RemoveFromEnd(TEXT(")"))
157       Объявляет — TArray<FString> Dependencies;
158       Вызывает DependenciesString.ParseIntoArray(Dependencies, TEXT(","), true)
160       Вызывает Result.FindOrAdd(PluginName).Append(Dependencies)
165 Возвращает Result
```

<a id="sym-611333"></a>

## GameFeatureVersePathMapper::GetVerseAppDomain

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 168 · function

```
FString GameFeatureVersePathMapper::GetVerseAppDomain()
```

AST · строки 168–177

```
170 Объявляет — FString AppDomain;
171 Если (!GConfig->GetString(TEXT("Verse"), TEXT("AppDomain"), AppDomain, GGameIni))
173   Записывает в AppDomain значение FPaths::Combine(TEXTVIEW("/"), FString(FApp::GetProjectName()) + TEXTVIEW(".com"))
175 Вызывает AppDomain.RemoveFromEnd(TEXTVIEW("/"))
176 Возвращает AppDomain
```

<a id="sym-611334"></a>

## GameFeatureVersePathMapper::GetAltVerseAppDomain

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 179 · function

```
FString GameFeatureVersePathMapper::GetAltVerseAppDomain()
```

AST · строки 179–188

```
181 Объявляет — FString AppDomain;
182 Если (!GConfig->GetString(TEXT("Verse"), TEXT("AltAppDomain"), AppDomain, GGameIni))
184   Записывает в AppDomain значение {}
186 Вызывает AppDomain.RemoveFromEnd(TEXTVIEW("/"))
187 Возвращает AppDomain
```

<a id="sym-611335"></a>

## GameFeatureVersePathMapper::FInstallBundleResolver::FInstallBundleResolver

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 197 · function

```
GameFeatureVersePathMapper::FInstallBundleResolver::FInstallBundleResolver(const TCHAR * IniPlatformName=nullptr)
```

AST · строки 197–206

```
199 Объявляет — FConfigFile MaybeLoadedConfig;
200 Объявляет — const FConfigFile* InstallBundleConfig = IniPlatformName ? GConfig->FindOrLoadPlatformConfig(MaybeLoadedConfig, *GInstallBundleIni, IniPlatformName) : GConfig->FindConfigFile(GInstallBundleIni);
205 Записывает в BundleRegexList значение InstallBundleUtil::LoadBundleRegexFromConfig(*InstallBundleConfig)
```

<a id="sym-611336"></a>

## GameFeatureVersePathMapper::FInstallBundleResolver::Resolve

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 208 · function

```
FString GameFeatureVersePathMapper::FInstallBundleResolver::Resolve(const FStringView & PluginName,const FString & ChunkPattern)
```

AST · строки 208–229

```
210 Объявляет — FString InstallBundleName = UGameFeaturesSubsystem::Get().GetInstallBundleName(PluginName);
211 Если (InstallBundleName.IsEmpty() && !ChunkPattern.IsEmpty())
214   Объявляет — UE::TReadScopeLock ReadLock(CachedRegexMatchLock);
215   Если (FString* CachedInstallBundleName = RegexMatchCache.Find(ChunkPattern))
217     Записывает в InstallBundleName значение *CachedInstallBundleName
218     Возвращает InstallBundleName
221   Если (InstallBundleUtil::MatchBundleRegex(BundleRegexList, ChunkPattern, InstallBundleName))
223     Объявляет — UE::TWriteScopeLock WriteLock(CachedRegexMatchLock);
224     Вызывает RegexMatchCache.Add(ChunkPattern, InstallBundleName)
228 Возвращает InstallBundleName
```

<a id="sym-611337"></a>

## GameFeatureVersePathMapper::GetPlatformConfigCacheIni

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 232 · function

```
FConfigCacheIni * GameFeatureVersePathMapper::GetPlatformConfigCacheIni(const FString & IniPlatformName)
```

AST · строки 232–245

```
234 Ветка препроцессора — #if WITH_EDITOR
235   Объявляет — FConfigCacheIni* ConfigCache = FConfigCacheIni::ForPlatform(FName(IniPlatformName));
236   Если (!ConfigCache)
238     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Warning, "Failed to find config for {PlatformName}", *IniPlatformName)
239     Записывает в ConfigCache значение GConfig
241   Ветка препроцессора — #else
242     Объявляет — FConfigCacheIni* ConfigCache = GConfig;
244 Возвращает ConfigCache
```

<a id="sym-611338"></a>

## GameFeatureVersePathMapper::PlatformChunksAreAlwaysResident

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 247 · function

```
bool GameFeatureVersePathMapper::PlatformChunksAreAlwaysResident(const ITargetPlatform * TargetPlatform)
```

AST · строки 247–267

```
249 Объявляет — const FString& IniPlatformName = TargetPlatform ? TargetPlatform->IniPlatformName() : FPlatformProperties::IniPlatformName();
250 Объявляет — FConfigCacheIni* ConfigCache = GetPlatformConfigCacheIni(IniPlatformName);
252 Объявляет — bool bPlatformAlwaysResident = false;
253 Если (!ConfigCache->GetBool(TEXT("GameFeaturePlugins"), TEXT("bGFPAreAlwaysResident"), bPlatformAlwaysResident, GInstallBundleIni))
255   Если (TargetPlatform)
257     Записывает в bPlatformAlwaysResident значение TargetPlatform->IsServerOnly() || TargetPlatform->HasEditorOnlyData()
259   Иначе
262     Записывает в bPlatformAlwaysResident значение IsRunningDedicatedServer() || GIsEditor
266 Возвращает bPlatformAlwaysResident
```

<a id="sym-611339"></a>

## GameFeatureVersePathMapper::GetChunkPatternFormat

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 269 · function

```
FString GameFeatureVersePathMapper::GetChunkPatternFormat(const FString & IniPlatformName)
```

AST · строки 269–280

```
271 Объявляет — FConfigCacheIni* ConfigCache = GetPlatformConfigCacheIni(IniPlatformName);
273 Объявляет — FString ChunkPatternFormat;
274 Если (!ConfigCache->GetString(TEXT("GameFeaturePlugins"), TEXT("GFPBundleRegexMatchPatternFormat"), ChunkPatternFormat, GInstallBundleIni))
276   Записывает в ChunkPatternFormat значение TEXTVIEW("chunk{Chunk}.pak")
279 Возвращает ChunkPatternFormat
```

<a id="sym-611340"></a>

## GameFeatureVersePathMapper::GetChunkPattern

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 282 · function

```
FString GameFeatureVersePathMapper::GetChunkPattern(const FString & ChunkPatternFormat,const FString & ChunkName)
```

AST · строки 282–285

```
284 Возвращает FString::Format(*ChunkPatternFormat, FStringFormatNamedArguments{ {TEXT("Chunk"), ChunkName} })
```

<a id="sym-611341"></a>

## GameFeatureVersePathMapper::GetChunkPattern

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 287 · function

```
FString GameFeatureVersePathMapper::GetChunkPattern(const FString & ChunkPatternFormat,int32 Chunk)
```

AST · строки 287–290

```
289 Возвращает FString::Format(*ChunkPatternFormat, FStringFormatNamedArguments{ {TEXT("Chunk"), Chunk} })
```

<a id="sym-611342"></a>

## GameFeatureVersePathMapper::GetDevARPathForPlatform

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 292 · function

```
FString GameFeatureVersePathMapper::GetDevARPathForPlatform(FStringView PlatformName)
```

AST · строки 292–301

```
294 Возвращает FPaths::Combine( FPaths::ProjectSavedDir(), TEXTVIEW("Cooked"), PlatformName, FApp::GetProjectName(), TEXTVIEW("Metadata"), TEXTVIEW("DevelopmentAssetRegistry.bin"))
```

<a id="sym-611343"></a>

## GameFeatureVersePathMapper::GetDevARPath

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 303 · function

```
FString GameFeatureVersePathMapper::GetDevARPath(const FArgs & Args)
```

AST · строки 303–316

```
305 Если (!Args.DevARPath.IsEmpty())
307   Возвращает Args.DevARPath
310 Если (Args.TargetPlatform)
312   Возвращает GetDevARPathForPlatform(Args.TargetPlatform->PlatformName())
315 Возвращает {}
```

<a id="sym-611344"></a>

## GameFeatureVersePathMapper::TryLoadReferencedSetFromFile

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 325 · function

```
bool GameFeatureVersePathMapper::TryLoadReferencedSetFromFile(const FString & FilePath,TSet<FName> & OutReferencedPackages)
```

AST · строки 325–380

```
327 Объявляет — TArray<FString> LoadedLines;
328 Если (!FFileHelper::LoadFileToStringArray(LoadedLines, *FilePath))
330   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Failed to read ReferencedSet file '{Path}'", FilePath)
331   Возвращает false
333 Если (LoadedLines.IsEmpty())
335   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "ReferencedSet file '{Path}' is empty.", FilePath)
336   Возвращает false
341 Объявляет — bool bHeaderValidated = false;
342 Перебор — for (const FString& Line : LoadedLines)
344   Объявляет — const FStringView Trimmed = FStringView(Line).TrimStartAndEnd();
345   Если (Trimmed.IsEmpty())
347     Переходит к следующей итерации — continue;
349   Если (!Trimmed.StartsWith(TEXTVIEW("# Version 1")))
351     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "ReferencedSet file '{Path}' has unexpected header '{Line}'; expected '# Version 1'.", ("Path", FilePath), ("Line", FString(Trimmed)))
352     Возвращает false
354   Записывает в bHeaderValidated значение true
355   Выходит из ближайшего цикла или switch — break;
357 Если (!bHeaderValidated)
359   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "ReferencedSet file '{Path}' contained no header line.", FilePath)
360   Возвращает false
363 Перебор — for (const FString& Line : LoadedLines)
365   Объявляет — const FStringView Trimmed = FStringView(Line).TrimStartAndEnd();
366   Если (Trimmed.IsEmpty() || Trimmed.StartsWith(TEXT('#')))
368     Переходит к следующей итерации — continue;
370   Вызывает OutReferencedPackages.Add(FName(Trimmed))
373 Если (OutReferencedPackages.IsEmpty())
375   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "ReferencedSet file '{Path}' contained no package lines.", FilePath)
376   Возвращает false
379 Возвращает true
```

<a id="sym-611345"></a>

## GameFeatureVersePathMapper::FindGFPChunksImpl

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 383 · function

```
TMap<FString,int32> GameFeatureVersePathMapper::FindGFPChunksImpl(const EnumeratorFunc & Enumerator,const TSet<FName> * ReferencedPackageNames)
```

AST · строки 383–464

```
385 Объявляет — const IAssetRegistry& AR = IAssetRegistry::GetChecked();
387 Объявляет — FARFilter RawFilter;
388 Ветка препроцессора — #if !WITH_EDITORONLY_DATA
390   Записывает в RawFilter.bIncludeOnlyOnDiskAssets значение true
392 Записывает в RawFilter.bRecursiveClasses значение true
393 Вызывает RawFilter.ClassPaths.Add(UGameFeatureData::StaticClass()->GetClassPathName())
395 Объявляет — FARCompiledFilter Filter;
396 Вызывает AR.CompileFilter(RawFilter, Filter)
398 Объявляет — TMap<FString, int32> GFPChunks;
400 Объявляет — FNameBuilder PackagePathBuilder;
401 Объявляет — auto FindGFDChunks = [&PackagePathBuilder, &GFPChunks, ReferencedPackageNames](const FAssetData& AssetData) -> bool { int32 ChunkId = -1; if (AssetData.GetChunkIDs().Num() > 0) { ChunkId = AssetData.GetChunkIDs()[0]; if (AssetData.GetChunkIDs().Num() > 1) { UE_LOGFMT(LogGameFeatureVersePathMapper, Warning, "Multiple Chunks found for {Package}, using chunk {Chunk}", AssetData.PackageName, ChunkId); } } AssetData.PackageName.ToString(PackagePathBuilder); if (FStringView(PackagePathBuilder.GetData(), PackagePathBuilder.Len()).StartsWith(TEXT("/Game/Developers"))) { // Ignore "Developers" data return true; } // DevAR produced by a prior incremental cook may still contain UGameFeatureData rows for // plugins that have since been disabled or removed. BuildLookup resolves each row to a // plugin via IPluginManager::FindPlugin and emits errors for rows whose plugin no longer // exists. ReferencedSet (written by this cook's JoinCookOutputs) is the authoritative list // of packages actually referenced by the cook session, so we intersect the DevAR // enumeration against it to drop stale rows. if (ReferencedPackageNames) { if (!ReferencedPackageNames->Contains(AssetData.PackageName)) { return true; } } FStringView PackageRoot = FPathViews::GetMountPointNameFromPath(PackagePathBuilder); GFPChunks.Emplace(PackageRoot, ChunkId); return true; };
437 Вызывает Enumerator(Filter, FindGFDChunks)
440 Объявляет — const UGameFeaturesSubsystemSettings* GameFeaturesSettings = GetDefault<UGameFeaturesSubsystemSettings>();
441 Объявляет — IPluginManager& PluginMan = IPluginManager::Get();
442 Объявляет — TArray<TSharedRef<IPlugin>> AllPlugins = PluginMan.GetDiscoveredPlugins();
443 Перебор — for (const TSharedRef<IPlugin>& Plugin : AllPlugins)
445   Если (Plugin->CanContainContent())
447     Переходит к следующей итерации — continue;
450   Если (GFPChunks.Contains(Plugin->GetName()))
452     Переходит к следующей итерации — continue;
455   Если (!GameFeaturesSettings->IsValidGameFeaturePlugin(Plugin->GetDescriptorFileName()))
457     Переходит к следующей итерации — continue;
460   Вызывает GFPChunks.Emplace(Plugin->GetName(), 0)
463 Возвращает GFPChunks
```

<a id="sym-611346"></a>

## GameFeatureVersePathMapper::FindGFPChunksImpl::__anoncbdfe8150102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 402 · function

```
bool GameFeatureVersePathMapper::FindGFPChunksImpl::__anoncbdfe8150102(const FAssetData& AssetData)
```

Лямбда AST · строки 402–435

```
401 Захват лямбды — [&PackagePathBuilder, &GFPChunks, ReferencedPackageNames]
403 Объявляет — int32 ChunkId = -1;
404 Если (AssetData.GetChunkIDs().Num() > 0)
406   Записывает в ChunkId значение AssetData.GetChunkIDs()[0]
407   Если (AssetData.GetChunkIDs().Num() > 1)
409     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Warning, "Multiple Chunks found for {Package}, using chunk {Chunk}", AssetData.PackageName, ChunkId)
412 Вызывает AssetData.PackageName.ToString(PackagePathBuilder)
413 Если (FStringView(PackagePathBuilder.GetData(), PackagePathBuilder.Len()).StartsWith(TEXT("/Game/Developers")))
416   Возвращает true
424 Если (ReferencedPackageNames)
426   Если (!ReferencedPackageNames->Contains(AssetData.PackageName))
428     Возвращает true
431 Объявляет — FStringView PackageRoot = FPathViews::GetMountPointNameFromPath(PackagePathBuilder);
432 Вызывает GFPChunks.Emplace(PackageRoot, ChunkId)
434 Возвращает true
```

<a id="sym-611347"></a>

## GameFeatureVersePathMapper::FindGFPChunks

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 466 · function

```
TMap<FString,int32> GameFeatureVersePathMapper::FindGFPChunks(const FAssetRegistryState & DevAR,const TSet<FName> * ReferencedPackageNames)
```

AST · строки 466–474

```
468 Возвращает FindGFPChunksImpl([&DevAR](const FARCompiledFilter& Filter, TFunctionRef<bool(const FAssetData&)> Callback) { DevAR.EnumerateAssets(Filter, {}, Callback, UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnmountedPaths | UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnfilteredArAssets); }, ReferencedPackageNames)
```

<a id="sym-611348"></a>

## GameFeatureVersePathMapper::FindGFPChunks::__anoncbdfe8150202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 469 · function

```
GameFeatureVersePathMapper::FindGFPChunks::__anoncbdfe8150202(const FARCompiledFilter& Filter, TFunctionRef<bool(const FAssetData&)> Callback)
```

Лямбда AST · строки 469–473

```
468 Захват лямбды — [&DevAR]
470 Вызывает DevAR.EnumerateAssets(Filter, {}, Callback, UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnmountedPaths | UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnfilteredArAssets)
```

<a id="sym-611349"></a>

## GameFeatureVersePathMapper::FindGFPChunks

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 476 · function

```
TMap<FString,int32> GameFeatureVersePathMapper::FindGFPChunks()
```

AST · строки 476–483

```
478 Объявляет — const IAssetRegistry& AR = IAssetRegistry::GetChecked();
479 Возвращает FindGFPChunksImpl([&AR](const FARCompiledFilter& Filter, TFunctionRef<bool(const FAssetData&)> Callback) { AR.EnumerateAssets(Filter, Callback, UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnmountedPaths); }, nullptr)
```

<a id="sym-611350"></a>

## GameFeatureVersePathMapper::FindGFPChunks::__anoncbdfe8150302

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 480 · function

```
GameFeatureVersePathMapper::FindGFPChunks::__anoncbdfe8150302(const FARCompiledFilter& Filter, TFunctionRef<bool(const FAssetData&)> Callback)
```

Лямбда AST · строки 480–482

```
479 Захват лямбды — [&AR]
481 Вызывает AR.EnumerateAssets(Filter, Callback, UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnmountedPaths)
```

<a id="sym-611351"></a>

## GameFeatureVersePathMapper::FindGFPToDLC

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 485 · function

```
TArray<FDLCInfo> GameFeatureVersePathMapper::FindGFPToDLC(const ITargetPlatform * TargetPlatform)
```

AST · строки 485–530

```
487 Объявляет — FConfigFile* InstallBundleConfig = nullptr;
488 Если (TargetPlatform)
490   Объявляет — FConfigFile MaybeLoadedConfig;
491   Объявляет — const FString IniPlatformName = TargetPlatform->IniPlatformName();
492   Записывает в InstallBundleConfig значение GConfig->FindOrLoadPlatformConfig(MaybeLoadedConfig, *GInstallBundleIni, *IniPlatformName)
494 Иначе
496   Записывает в InstallBundleConfig значение GConfig->FindConfigFile(GInstallBundleIni)
499 Объявляет — TArray<FDLCInfo> FoundDLCInfo;
500 Объявляет — const FString DLCInfoSectionPrefix(TEXT("DLCInfo "));
501 Перебор — for (const TPair<FString, FConfigSection>& Pair : *InstallBundleConfig)
503   Объявляет — const FString& Section = Pair.Key;
504   Если (!Section.StartsWith(DLCInfoSectionPrefix))
505     Переходит к следующей итерации — continue;
507   Объявляет — FString InstallBundleName;
508   Если (!InstallBundleConfig->GetString(*Section, TEXT("InstallBundleName"), InstallBundleName))
509     Переходит к следующей итерации — continue;
511   Объявляет — TArray<FString> Plugins;
512   Если (!InstallBundleConfig->GetArray(*Section, TEXT("Plugins"), Plugins))
513     Переходит к следующей итерации — continue;
515   Объявляет — FString DLCAndBundle = Section.RightChop(DLCInfoSectionPrefix.Len());
516   Объявляет — FStringView DLCAndBundleView = FStringView(DLCAndBundle);
517   Объявляет — FStringView DLCName;
518   Объявляет — FStringView DLCBundleName;
519   Если (!UE::String::SplitFirstChar(DLCAndBundleView, TEXT('#'), DLCName, DLCBundleName))
521     Записывает в DLCName значение DLCAndBundleView
523   Объявляет — FDLCInfo& NewDLCInfo = FoundDLCInfo.Emplace_GetRef();
524   Записывает в NewDLCInfo.DLCName значение DLCName
525   Записывает в NewDLCInfo.InstallBundleName значение MoveTemp(InstallBundleName)
526   Записывает в NewDLCInfo.Plugins значение MoveTemp(Plugins)
529 Возвращает FoundDLCInfo
```

<a id="sym-611352"></a>

## GameFeatureVersePathMapper::IsChunkAlwaysResident

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 532 · function

```
bool GameFeatureVersePathMapper::IsChunkAlwaysResident(TConstArrayView<int32> AlwaysResidentChunks,int32 Chunk)
```

AST · строки 532–535

```
534 Возвращает Chunk < 0 || AlwaysResidentChunks.Contains(Chunk)
```

<a id="sym-611353"></a>

## GameFeatureVersePathMapper::IsGFPUpluginInBaseBuild

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 538 · function

```
bool GameFeatureVersePathMapper::IsGFPUpluginInBaseBuild(FStringView GFPName)
```

AST · строки 538–555

```
544 Объявляет — UGameFeaturesSubsystem& GFPSys = UGameFeaturesSubsystem::Get();
546 Объявляет — bool bGFPAddedUplugin = false;
548 Объявляет — FString GFPURL;
549 Если (GFPSys.GetPluginURLByName(GFPName, GFPURL))
551   Вызывает GFPSys.GetGameFeatureControlsUPlugin(GFPURL, bGFPAddedUplugin)
554 Возвращает !bGFPAddedUplugin
```

<a id="sym-611354"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Visit

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 557 · function

```
bool GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Visit(const FName Plugin,TFunctionRef<void (FName,const FString &)> AddOutput)
```

AST · строки 557–598

```
559 Объявляет — const FGameFeaturePluginInfo* MaybePluginInfo = GfpInfoMap.Find(Plugin);
560 Если (!MaybePluginInfo)
562   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "DepthFirstGameFeatureSorter: could not find {PluginName}", Plugin)
563   Возвращает false
565 Объявляет — const FGameFeaturePluginInfo& PluginInfo = *MaybePluginInfo;
569 Объявляет — EVisitState& VisitState = VisitedPlugins.FindOrAdd(Plugin, EVisitState::None);
570 Если (VisitState == EVisitState::Visiting)
572   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "DepthFirstGameFeatureSorter: Cycle detected in plugin dependencies with {PluginName}", Plugin)
573   Возвращает false
576 Если (VisitState == EVisitState::Visited)
578   Возвращает true
581 Записывает в VisitState значение EVisitState::Visiting
584 Перебор — for (const FName DepPlugin : PluginInfo.Dependencies)
586   Если (!Visit(DepPlugin, AddOutput))
588     Возвращает false
592 Записывает в VisitedPlugins.FindChecked(Plugin) значение EVisitState::Visited
593 Если (bIncludeVirtualNodes || !PluginInfo.GfpUri.IsEmpty())
595   Вызывает AddOutput(Plugin, PluginInfo.GfpUri)
597 Возвращает true
```

<a id="sym-611355"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 600 · function

```
bool GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort(TFunctionRef<FName ()> GetNextRootPlugin,TFunctionRef<void (FName,const FString &)> AddOutput)
```

AST · строки 600–610

```
602 Цикл — for (FName RootPlugin = GetNextRootPlugin(); !RootPlugin.IsNone(); RootPlugin = GetNextRootPlugin())
604   Если (!Visit(RootPlugin, AddOutput))
606     Возвращает false
609 Возвращает true
```

<a id="sym-611356"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 612 · function

```
bool GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort(TConstArrayView<FName> RootPlugins,TFunctionRef<void (FName,const FString &)> AddOutput)
```

AST · строки 612–624

```
614 Возвращает Sort( [RootPlugins, i = int32(0)]() mutable -> FName { if (!RootPlugins.IsValidIndex(i)) { return {}; } return RootPlugins[i++]; }, AddOutput)
```

<a id="sym-611357"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort::__anoncbdfe8150402

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 616 · function

```
GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort::__anoncbdfe8150402()
```

Лямбда AST · строки 616–622

```
615 Захват лямбды — [RootPlugins, i = int32(0)]
617 Если (!RootPlugins.IsValidIndex(i))
619   Возвращает {}
621 Возвращает RootPlugins[i++]
```

<a id="sym-611358"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 626 · function

```
bool GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort(TConstArrayView<FName> RootPlugins,TArray<FName> & OutPlugins)
```

AST · строки 626–641

```
628 Возвращает Sort( [RootPlugins, i = int32(0)]() mutable -> FName { if (!RootPlugins.IsValidIndex(i)) { return {}; } return RootPlugins[i++]; }, [&OutPlugins](FName OutPlugin, const FString& URI) { OutPlugins.Add(OutPlugin); })
```

<a id="sym-611359"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort::__anoncbdfe8150502

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 630 · function

```
GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort::__anoncbdfe8150502()
```

Лямбда AST · строки 630–636

```
629 Захват лямбды — [RootPlugins, i = int32(0)]
631 Если (!RootPlugins.IsValidIndex(i))
633   Возвращает {}
635 Возвращает RootPlugins[i++]
```

<a id="sym-611360"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort::__anoncbdfe8150602

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 638 · function

```
GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort::__anoncbdfe8150602(FName OutPlugin, const FString& URI)
```

Лямбда AST · строки 638–640

```
637 Захват лямбды — [&OutPlugins]
639 Вызывает OutPlugins.Add(OutPlugin)
```

<a id="sym-611361"></a>

## GameFeatureVersePathMapper::GetVerseLookupBinaryPath

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 646 · function

```
FString GameFeatureVersePathMapper::GetVerseLookupBinaryPath(FStringView PlatformName)
```

AST · строки 646–655

```
648 Если (PlatformName.IsEmpty())
650   Возвращает FPaths::Combine(FPaths::ProjectDir(), TEXT("GameFeatureVersePaths.bin"))
652 Возвращает FPaths::Combine( FPaths::ProjectSavedDir(), TEXT("Cooked"), PlatformName, FApp::GetProjectName(), TEXT("GameFeatureVersePaths.bin"))
```

<a id="sym-611362"></a>

## GameFeatureVersePathMapper::SerializeLookupBinary

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 657 · function

```
bool GameFeatureVersePathMapper::SerializeLookupBinary(FArchive & Ar,FGameFeatureVersePathLookup & Lookup)
```

AST · строки 657–678

```
659 Объявляет — uint32 Magic = VerseLookupBinaryMagic;
660 Операция — Ar << Magic
661 Если (Ar.IsLoading() && Magic != VerseLookupBinaryMagic)
663   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Binary lookup: unexpected magic {Magic}", Magic)
664   Возвращает false
667 Объявляет — uint32 Version = VerseLookupBinaryVersion;
668 Операция — Ar << Version
669 Если (Ar.IsLoading() && Version != VerseLookupBinaryVersion)
671   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Binary lookup: unsupported version {Version}", Version)
672   Возвращает false
675 Операция — Ar << Lookup.VersePathToGfpMap
676 Операция — Ar << Lookup.GfpInfoMap
677 Возвращает !Ar.IsError()
```

<a id="sym-611363"></a>

## GameFeatureVersePathMapper::BuildLookup

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 680 · function

```
TOptional<FGameFeatureVersePathLookup> GameFeatureVersePathMapper::BuildLookup(const ITargetPlatform * TargetPlatform,const FAssetRegistryState * DevAR,EBuildLookupOptions Options,const TSet<FName> * ReferencedPackageNames)
```

AST · строки 680–992

```
686 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("GameFeatureVersePathMapper::BuildLookup")
692 Объявляет — const bool bHasCookedData = FIoDispatcherInternal::HasPackageData();
693 Ветка препроцессора — #if !WITH_EDITOR
695   Если (TargetPlatform == nullptr && bHasCookedData)
697     Объявляет — static FGameFeatureVersePathLookup BinaryLookup = []() { FGameFeatureVersePathLookup ReturnBinaryLookup; const FString BinaryPath = GetVerseLookupBinaryPath(); TArray<uint8> FileData; if (FFileHelper::LoadFileToArray(FileData, *BinaryPath, FILEREAD_Silent)) { FMemoryReader MemoryReader(FileData, true); if (SerializeLookupBinary(MemoryReader, ReturnBinaryLookup)) { UE_LOGFMT(LogGameFeatureVersePathMapper, Log, "BuildLookup: loaded from binary '{Path}'", BinaryPath); } UE_LOGFMT(LogGameFeatureVersePathMapper, Log, "BuildLookup: failed to deserialize binary '{Path}', falling back to AR scan", BinaryPath); } return ReturnBinaryLookup; }();
713     Если (BinaryLookup.GfpInfoMap.Num() > 0)
715       Возвращает BinaryLookup
720 Объявляет — const TMap<FString, int32> GFPChunks = DevAR ? FindGFPChunks(*DevAR, ReferencedPackageNames) : FindGFPChunks();
721 Объявляет — const TArray<FDLCInfo> DLCInfos = FindGFPToDLC(TargetPlatform);
722 Объявляет — IPluginManager& PluginMan = IPluginManager::Get();
724 Объявляет — FInstallBundleResolver InstallBundleResolver(TargetPlatform ? *TargetPlatform->IniPlatformName() : nullptr);
726 Объявляет — const FString AppDomain = GameFeatureVersePathMapper::GetVerseAppDomain();
727 Объявляет — const FString GameFeatureRootVersePath = UGameFeatureVersePathMapperCommandlet::GetGameFeatureRootVersePath();
729 Объявляет — const FString& IniPlatformName = TargetPlatform ? TargetPlatform->IniPlatformName() : FPlatformProperties::IniPlatformName();
730 Объявляет — const FString ChunkPatternFormat = GetChunkPatternFormat(IniPlatformName);
731 Объявляет — const bool bPlatformChunksAreAlwaysResident = PlatformChunksAreAlwaysResident(TargetPlatform);
733 Объявляет — TMap<int32, FString> ChunkIdStringOverride;
734 Вызывает UAssetManager::Get().GetPakChunkIdToStringMapping(IniPlatformName, ChunkIdStringOverride)
735 Объявляет — const FString NamedChunkPatternFormat = FString::Printf(TEXT("chunk%c{Chunk}%c.pak"), NAMED_PAK_CHUNK_DELIMITER_CHAR, NAMED_PAK_CHUNK_DELIMITER_CHAR);
737 Объявляет — FString TargetPlatformName = TargetPlatform ? TargetPlatform->IniPlatformName() : FPlatformMisc::GetUBTPlatform();
738 Если (TargetPlatformName.Equals(TEXT("Windows"), ESearchCase::IgnoreCase))
741   Записывает в TargetPlatformName значение TEXT("Win64")
743 Операция — struct FGFPBundleInfo { TVariant<int32, FString> ChunkOrBundle; FGameFeaturePluginInfo GfpInfo; bool bSkipped = false; }
749 Объявляет — TMap<FString, FGFPBundleInfo> GFPToChunkOrBundle;
750 Вызывает GFPToChunkOrBundle.Reserve(GFPChunks.Num())
751 Перебор — for (const TPair<FString, int32>& Pair : GFPChunks)
753   Объявляет — FGFPBundleInfo& NewChunkOrBundle = GFPToChunkOrBundle.Add(Pair.Key);
754   Вызывает NewChunkOrBundle.ChunkOrBundle.Set<int32>(Pair.Value)
757 Перебор — for (const FDLCInfo& DLC : DLCInfos)
759   Перебор — for (const FString& Plugin : DLC.Plugins)
761     Объявляет — FGFPBundleInfo& NewChunkOrBundle = GFPToChunkOrBundle.FindOrAdd(Plugin);
762     Если (NewChunkOrBundle.ChunkOrBundle.IsType<int32>())
764       Если (NewChunkOrBundle.ChunkOrBundle.Get<int32>() == 0)
766         Вызывает NewChunkOrBundle.ChunkOrBundle.Set<FString>(DLC.InstallBundleName)
769     Иначе
772       Вызывает NewChunkOrBundle.ChunkOrBundle.Set<FString>(DLC.InstallBundleName)
777 Объявляет — auto PluginIsDynamicCooked = [](const TSharedRef<IPlugin>& Plugin) -> bool { bool bDynamicModule = false; if (TSharedPtr<const FGameFeaturePluginDetails> PluginDetails = UGameFeaturesSubsystem::Get().GetBuiltInGameFeaturePluginDetails(Plugin)) { const TSharedPtr<FJsonValue>& CookBehavior = PluginDetails->AdditionalMetadata.FindRef(PLUGIN_TEXT("CookBehavior")); if (CookBehavior.IsValid() && CookBehavior->Type == EJson::Object) { FString CookType; CookBehavior->AsObject()->TryGetStringField(TEXT("Type"), CookType); bDynamicModule = CookType.Compare(TEXT("ContentWorker"), ESearchCase::IgnoreCase) == 0; } } return bDynamicModule; };
793 Объявляет — UGameFeaturesSubsystem& GameFeaturesSubsystem = UGameFeaturesSubsystem::Get();
794 Объявляет — const UGameFeaturesProjectPolicies& Policy = GameFeaturesSubsystem.GetPolicy();
795 Вызывает ParallelFor(GFPToChunkOrBundle.Num(), [&GFPToChunkOrBundle, &PluginIsDynamicCooked, &PluginMan, &Policy, &ChunkIdStringOverride, &InstallBundleResolver, Options, TargetPlatformName, NamedChunkPatternFormat, ChunkPatternFormat, bPlatformChunksAreAlwaysResident, bHasCookedData](int32 Index) { TPair<FString, FGFPBundleInfo>& PluginGFPInfoPair = GFPToChunkOrBundle.Get(FSetElementId::FromInteger(Index)); const FString& PluginName = PluginGFPInfoPair.Key; FGFPBundleInfo& ChunkOrBundle = PluginGFPInfoPair.Value; TSharedPtr<IPlugin> Plugin = PluginMan.FindPlugin(PluginName); if (!Plugin) { UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Could not find uplugin {PluginName}", PluginName); return; } FStringView PluginNameView(PluginName); if (EnumHasAnyFlags(Options, EBuildLookupOptions::OnlyBaseBuildPlugins)) { if (!IsGFPUpluginInBaseBuild(PluginNameView)) { ChunkOrBundle.bSkipped = true; return; } } // Skip plugins that won't be enabled on the platform.
				if (!Plugin->GetDescriptor().SupportsTargetPlatform(TargetPlatformName))
				{
					ChunkOrBundle.bSkipped = true;
					return;
				}
			
				if (!EnumHasAnyFlags(Options, EBuildLookupOptions::WithDynamicCookPlugins) && PluginIsDynamicCooked(Plugin.ToSharedRef()))
				{
					ChunkOrBundle.bSkipped = true;
					return;
				}
				
				FString InstallBundleName;
				if (ChunkOrBundle.ChunkOrBundle.IsType<FString>() && !ChunkOrBundle.ChunkOrBundle.Get<FString>().IsEmpty())
				{
					// Allow a specific bundle to be defined for a plugin.
					InstallBundleName = UGameFeaturesSubsystem::Get().GetInstallBundleName(PluginNameView);
					if (InstallBundleName.IsEmpty())
					{
						InstallBundleName = ChunkOrBundle.ChunkOrBundle.Get<FString>();
					}
				}
				else
				{
					const bool bIsChunkAlwaysResident = bPlatformChunksAreAlwaysResident;
					FString ChunkPattern;
					if (bIsChunkAlwaysResident)
					{
						// pass. ChunkPattern is empty.
					}
					else if (ChunkIdStringOverride.Contains(ChunkOrBundle.ChunkOrBundle.Get<int32>()))
					{
						FString NamedChunkStr = Plugin->GetName();
						
						TSharedPtr<FJsonObject> ObjectPtr;
						FString FileContents;
						const FString& PluginDescriptorFilename = Plugin->GetDescriptorFileName();
						if (FFileHelper::LoadFileToString(FileContents, *PluginDescriptorFilename))
						{
							TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContents);
							if (FJsonSerializer::Deserialize(Reader, ObjectPtr) && ObjectPtr.IsValid())
							{
								FString CookToNamePakChunk;
								if (ObjectPtr->TryGetStringField(TEXT("CookToNamePakChunk"), CookToNamePakChunk))
								{
									NamedChunkStr = CookToNamePakChunk;
								}
							}
						}
						
						ChunkPattern = GetChunkPattern(NamedChunkPatternFormat, NamedChunkStr);
					}
					else
					{
						ChunkPattern = GetChunkPattern(ChunkPatternFormat, ChunkOrBundle.ChunkOrBundle.Get<int32>());
					}
					InstallBundleName = bIsChunkAlwaysResident ? FString() : InstallBundleResolver.Resolve(PluginNameView, ChunkPattern);
				}

				const FString DescriptorFileName = FPaths::CreateStandardFilename(Plugin->GetDescriptorFileName());
				ChunkOrBundle.GfpInfo.GfpUri = (InstallBundleName.IsEmpty()) ?
					UGameFeaturesSubsystem::GetPluginURL_FileProtocol(DescriptorFileName) :
					UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(DescriptorFileName, InstallBundleName);

				ChunkOrBundle.GfpInfo.Dependencies.Reserve(Plugin->GetDescriptor().Plugins.Num());
				const FString PluginURLFromFile = UGameFeaturesSubsystem::GetPluginURL_FileProtocol(DescriptorFileName);
				for (const FPluginReferenceDescriptor& Dependency : Plugin->GetDescriptor().Plugins)
				{
					// Currently GameFeatureSubsystem only checks bEnabled to determine if it should wait on a dependency, so match that logic here
					if (!Dependency.bEnabled)
					{
						continue;
					}

					if (!GFPToChunkOrBundle.Contains(Dependency.Name))
					{
						// Dependency is not a GFP
						continue;
					}
#if WITH_EDITOR
					if (!bHasCookedData)
					{
						// if we are in uncooked then resolve dependencies as they might be stripped as part of the cook and packaging
						TValueOrError<FString, FString> DependencyURLInfo = Policy.ResolvePluginDependency(PluginURLFromFile, Dependency.Name);
						if (DependencyURLInfo.HasError() || DependencyURLInfo.GetValue().IsEmpty())
						{
							continue;
						}
					}
#endif // WITH_EDITOR
					if (!Dependency.IsSupportedTargetPlatform(TargetPlatformName))
					{
						continue;
					}
					TSharedPtr<IPlugin> DepPlugin = PluginMan.FindPlugin(Dependency.Name);
					if (!DepPlugin)
					{
						UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Could not find uplugin dependency {PluginName}", Dependency.Name);
						continue;
					}
					if (!DepPlugin->GetDescriptor().SupportsTargetPlatform(TargetPlatformName))
					{
						continue;
					}

					if (!EnumHasAnyFlags(Options, EBuildLookupOptions::WithDynamicCookPlugins) && PluginIsDynamicCooked(DepPlugin.ToSharedRef()))
					{
						if (!PluginIsDynamicCooked(Plugin.ToSharedRef()))
						{
							UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Static plugin '{PluginName}' depends on dynamic plugin '{DependentPluginName}'. Remove the dependency or mark {PluginName} as CookBehavior.ContentWorker",
								("PluginName", Plugin->GetName()), ("DependentPluginName", Dependency.Name)); } else { continue; } } ChunkOrBundle.GfpInfo.Dependencies.Emplace(FStringView(Dependency.Name)); } })
941 Объявляет — FGameFeatureVersePathLookup Output;
942 Вызывает Output.VersePathToGfpMap.Reserve(GFPToChunkOrBundle.Num())
943 Вызывает Output.GfpInfoMap.Reserve(GFPToChunkOrBundle.Num())
944 Объявляет — const TMap<FString, TArray<FString>> ImplicitDependenciesConfig = GetImplicitDependenciesConfig();
945 Перебор — for (TPair<FString, FGFPBundleInfo>& Pair : GFPToChunkOrBundle)
947   Объявляет — const FString& PluginName = Pair.Key;
949   Объявляет — TSharedPtr<IPlugin> Plugin = PluginMan.FindPlugin(PluginName);
950   Если (!Plugin)
952     Переходит к следующей итерации — continue;
954   Если (Pair.Value.bSkipped)
956     Переходит к следующей итерации — continue;
959   Объявляет — const FName PluginFName(PluginName);
960   Объявляет — FStringView PluginNameView(PluginName);
961   Вызывает Output.VersePathToGfpMap.Add(FPaths::Combine(GameFeatureRootVersePath, PluginNameView), PluginFName)
964   Объявляет — const FString& VersePath = Plugin->GetVersePath();
965   Если (!VersePath.IsEmpty() && VersePath != AppDomain)
969     Объявляет — FName& VirtualGFPName = Output.VersePathToGfpMap.FindOrAdd(VersePath);
970     Если (VirtualGFPName.IsNone())
972       Записывает в VirtualGFPName значение FName(FStringView(TEXTVIEW("V_") + VersePath))
975     Объявляет — FGameFeaturePluginInfo& GfpInfo = Output.GfpInfoMap.FindOrAdd(VirtualGFPName);
977     Объявляет — const TArray<FString>* ImplicitDependencies = ImplicitDependenciesConfig.Find(PluginName);
978     Если (ImplicitDependencies && !ImplicitDependencies->IsEmpty())
980       Вызывает GfpInfo.ImplicitDependencies.Append(*ImplicitDependencies)
983     Вызывает GfpInfo.Dependencies.Add(PluginFName)
986   Вызывает Output.GfpInfoMap.Add(PluginFName, MoveTemp(Pair.Value.GfpInfo))
989 Вызывает check(Output.VersePathToGfpMap.Num() == Output.GfpInfoMap.Num())
991 Возвращает Output
```

<a id="sym-611364"></a>

## GameFeatureVersePathMapper::BuildLookup::__anoncbdfe8150702

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 698 · function

```
GameFeatureVersePathMapper::BuildLookup::__anoncbdfe8150702()
```

Лямбда AST · строки 698–712

```
697 Захват лямбды — []
699 Объявляет — FGameFeatureVersePathLookup ReturnBinaryLookup;
700 Объявляет — const FString BinaryPath = GetVerseLookupBinaryPath();
701 Объявляет — TArray<uint8> FileData;
702 Если (FFileHelper::LoadFileToArray(FileData, *BinaryPath, FILEREAD_Silent))
704   Объявляет — FMemoryReader MemoryReader(FileData, true);
705   Если (SerializeLookupBinary(MemoryReader, ReturnBinaryLookup))
707     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Log, "BuildLookup: loaded from binary '{Path}'", BinaryPath)
709   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Log, "BuildLookup: failed to deserialize binary '{Path}', falling back to AR scan", BinaryPath)
711 Возвращает ReturnBinaryLookup
```

<a id="sym-611365"></a>

## GameFeatureVersePathMapper::BuildLookup::__anoncbdfe8150802

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 778 · function

```
bool GameFeatureVersePathMapper::BuildLookup::__anoncbdfe8150802(const TSharedRef<IPlugin>& Plugin)
```

Лямбда AST · строки 778–791

```
777 Захват лямбды — []
779 Объявляет — bool bDynamicModule = false;
780 Если (TSharedPtr<const FGameFeaturePluginDetails> PluginDetails = UGameFeaturesSubsystem::Get().GetBuiltInGameFeaturePluginDetails(Plugin))
782   Объявляет — const TSharedPtr<FJsonValue>& CookBehavior = PluginDetails->AdditionalMetadata.FindRef(PLUGIN_TEXT("CookBehavior"));
783   Если (CookBehavior.IsValid() && CookBehavior->Type == EJson::Object)
785     Объявляет — FString CookType;
786     Вызывает CookBehavior->AsObject()->TryGetStringField(TEXT("Type"), CookType)
787     Записывает в bDynamicModule значение CookType.Compare(TEXT("ContentWorker"), ESearchCase::IgnoreCase) == 0
790 Возвращает bDynamicModule
```

<a id="sym-611366"></a>

## GameFeatureVersePathMapper::BuildLookup::__anoncbdfe8150902

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 796 · function

```
GameFeatureVersePathMapper::BuildLookup::__anoncbdfe8150902(int32 Index)
```

Лямбда AST · строки 796–939

```
795 Захват лямбды — [&GFPToChunkOrBundle, &PluginIsDynamicCooked, &PluginMan, &Policy, &ChunkIdStringOverride, &InstallBundleResolver, Options, TargetPlatformName, NamedChunkPatternFormat, ChunkPatternFormat, bPlatformChunksAreAlwaysResident, bHasCookedData]
797 Объявляет — TPair<FString, FGFPBundleInfo>& PluginGFPInfoPair = GFPToChunkOrBundle.Get(FSetElementId::FromInteger(Index));
798 Объявляет — const FString& PluginName = PluginGFPInfoPair.Key;
799 Объявляет — FGFPBundleInfo& ChunkOrBundle = PluginGFPInfoPair.Value;
801 Объявляет — TSharedPtr<IPlugin> Plugin = PluginMan.FindPlugin(PluginName);
802 Если (!Plugin)
804   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Could not find uplugin {PluginName}", PluginName)
805   Завершает вызов без значения
808 Объявляет — FStringView PluginNameView(PluginName);
809 Если (EnumHasAnyFlags(Options, EBuildLookupOptions::OnlyBaseBuildPlugins))
811   Если (!IsGFPUpluginInBaseBuild(PluginNameView))
813     Записывает в ChunkOrBundle.bSkipped значение true
814     Завершает вызов без значения
819 Если (!Plugin->GetDescriptor().SupportsTargetPlatform(TargetPlatformName))
821   Записывает в ChunkOrBundle.bSkipped значение true
822   Завершает вызов без значения
825 Если (!EnumHasAnyFlags(Options, EBuildLookupOptions::WithDynamicCookPlugins) && PluginIsDynamicCooked(Plugin.ToSharedRef()))
827   Записывает в ChunkOrBundle.bSkipped значение true
828   Завершает вызов без значения
831 Объявляет — FString InstallBundleName;
832 Если (ChunkOrBundle.ChunkOrBundle.IsType<FString>() && !ChunkOrBundle.ChunkOrBundle.Get<FString>().IsEmpty())
835   Записывает в InstallBundleName значение UGameFeaturesSubsystem::Get().GetInstallBundleName(PluginNameView)
836   Если (InstallBundleName.IsEmpty())
838     Записывает в InstallBundleName значение ChunkOrBundle.ChunkOrBundle.Get<FString>()
841 Иначе
843   Объявляет — const bool bIsChunkAlwaysResident = bPlatformChunksAreAlwaysResident;
844   Объявляет — FString ChunkPattern;
845   Если (bIsChunkAlwaysResident)
849   Иначе
849     Если (ChunkIdStringOverride.Contains(ChunkOrBundle.ChunkOrBundle.Get<int32>()))
851       Объявляет — FString NamedChunkStr = Plugin->GetName();
853       Объявляет — TSharedPtr<FJsonObject> ObjectPtr;
854       Объявляет — FString FileContents;
855       Объявляет — const FString& PluginDescriptorFilename = Plugin->GetDescriptorFileName();
856       Если (FFileHelper::LoadFileToString(FileContents, *PluginDescriptorFilename))
858         Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContents);
859         Если (FJsonSerializer::Deserialize(Reader, ObjectPtr) && ObjectPtr.IsValid())
861           Объявляет — FString CookToNamePakChunk;
862           Если (ObjectPtr->TryGetStringField(TEXT("CookToNamePakChunk"), CookToNamePakChunk))
864             Записывает в NamedChunkStr значение CookToNamePakChunk
869       Записывает в ChunkPattern значение GetChunkPattern(NamedChunkPatternFormat, NamedChunkStr)
871     Иначе
873       Записывает в ChunkPattern значение GetChunkPattern(ChunkPatternFormat, ChunkOrBundle.ChunkOrBundle.Get<int32>())
875   Записывает в InstallBundleName значение bIsChunkAlwaysResident ? FString() : InstallBundleResolver.Resolve(PluginNameView, ChunkPattern)
878 Объявляет — const FString DescriptorFileName = FPaths::CreateStandardFilename(Plugin->GetDescriptorFileName());
879 Записывает в ChunkOrBundle.GfpInfo.GfpUri значение (InstallBundleName.IsEmpty()) ? UGameFeaturesSubsystem::GetPluginURL_FileProtocol(DescriptorFileName) : UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(DescriptorFileName, InstallBundleName)
883 Вызывает ChunkOrBundle.GfpInfo.Dependencies.Reserve(Plugin->GetDescriptor().Plugins.Num())
884 Объявляет — const FString PluginURLFromFile = UGameFeaturesSubsystem::GetPluginURL_FileProtocol(DescriptorFileName);
885 Перебор — for (const FPluginReferenceDescriptor& Dependency : Plugin->GetDescriptor().Plugins)
888   Если (!Dependency.bEnabled)
890     Переходит к следующей итерации — continue;
893   Если (!GFPToChunkOrBundle.Contains(Dependency.Name))
896     Переходит к следующей итерации — continue;
898   Ветка препроцессора — #if WITH_EDITOR
899     Если (!bHasCookedData)
902       Объявляет — TValueOrError<FString, FString> DependencyURLInfo = Policy.ResolvePluginDependency(PluginURLFromFile, Dependency.Name);
903       Если (DependencyURLInfo.HasError() || DependencyURLInfo.GetValue().IsEmpty())
905         Переходит к следующей итерации — continue;
909   Если (!Dependency.IsSupportedTargetPlatform(TargetPlatformName))
911     Переходит к следующей итерации — continue;
913   Объявляет — TSharedPtr<IPlugin> DepPlugin = PluginMan.FindPlugin(Dependency.Name);
914   Если (!DepPlugin)
916     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Could not find uplugin dependency {PluginName}", Dependency.Name)
917     Переходит к следующей итерации — continue;
919   Если (!DepPlugin->GetDescriptor().SupportsTargetPlatform(TargetPlatformName))
921     Переходит к следующей итерации — continue;
924   Если (!EnumHasAnyFlags(Options, EBuildLookupOptions::WithDynamicCookPlugins) && PluginIsDynamicCooked(DepPlugin.ToSharedRef()))
926     Если (!PluginIsDynamicCooked(Plugin.ToSharedRef()))
928       Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Static plugin '{PluginName}' depends on dynamic plugin '{DependentPluginName}'. Remove the dependency or mark {PluginName} as CookBehavior.ContentWorker", ("PluginName", Plugin->GetName()), ("DependentPluginName", Dependency.Name))
931     Иначе
933       Переходит к следующей итерации — continue;
937   Вызывает ChunkOrBundle.GfpInfo.Dependencies.Emplace(FStringView(Dependency.Name))
```

<a id="sym-611367"></a>

## UGameFeatureVersePathMapperCommandlet::Main

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 995 · function

```
int32 UGameFeatureVersePathMapperCommandlet::Main(const FString & CmdLineParams)
```

AST · строки 995–1147

```
997 Объявляет — const TOptional<GameFeatureVersePathMapper::FArgs> MaybeArgs = GameFeatureVersePathMapper::FArgs::Parse(*CmdLineParams);
998 Если (!MaybeArgs)
1001   Возвращает 1
1003 Объявляет — const GameFeatureVersePathMapper::FArgs& Args = MaybeArgs.GetValue();
1005 Объявляет — FString DevArPath = GameFeatureVersePathMapper::GetDevARPath(Args);
1009 Объявляет — FAssetRegistryState DevAR;
1010 Объявляет — const FAssetRegistryState* DevARPtr = nullptr;
1011 Если (!DevArPath.IsEmpty())
1013   Если (!FPaths::FileExists(DevArPath))
1015     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Could not find development asset registry at '{Path}'", DevArPath)
1016     Возвращает 1
1018   Если (!FAssetRegistryState::LoadFromDisk(*DevArPath, FAssetRegistryLoadOptions(), DevAR))
1020     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Failed to load development asset registry from {Path}", DevArPath)
1021     Возвращает 1
1023   Записывает в DevARPtr значение &DevAR
1025 Иначе
1027   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Display, "No -DevAR= provided; using the global asset registry.")
1032 Объявляет — TSet<FName> ReferencedPackages;
1033 Объявляет — const TSet<FName>* ReferencedPackageNamesPtr = nullptr;
1034 Если (!Args.ReferencedSetPath.IsEmpty() && DevARPtr)
1036   Если (!GameFeatureVersePathMapper::TryLoadReferencedSetFromFile(Args.ReferencedSetPath, ReferencedPackages))
1038     Возвращает 1
1040   Записывает в ReferencedPackageNamesPtr значение &ReferencedPackages
1041   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Display, "Filtering DevAR GFP enumeration using ReferencedSet '{Path}' ({Count} packages)", ("Path", Args.ReferencedSetPath), ("Count", ReferencedPackages.Num()))
1044 Объявляет — GameFeatureVersePathMapper::EBuildLookupOptions BuildOptions = GameFeatureVersePathMapper::EBuildLookupOptions::None;
1045 Если (Args.bWithDynamicCookPlugins)
1047   Обновляет BuildOptions операцией |= с GameFeatureVersePathMapper::EBuildLookupOptions::WithDynamicCookPlugins
1049 Объявляет — TOptional<GameFeatureVersePathMapper::FGameFeatureVersePathLookup> MaybeLookup = GameFeatureVersePathMapper::BuildLookup(Args.TargetPlatform, DevARPtr, BuildOptions, ReferencedPackageNamesPtr);
1050 Если (!MaybeLookup)
1053   Возвращает 1
1055 Объявляет — GameFeatureVersePathMapper::FGameFeatureVersePathLookup& Lookup = *MaybeLookup;
1058 Если (Args.TargetPlatform && Args.bSerializeVerseLookupBinary)
1060   Объявляет — const FString BinaryOutputPath = GameFeatureVersePathMapper::GetVerseLookupBinaryPath(Args.TargetPlatform->PlatformName());
1061   Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(BinaryOutputPath))
1063   Объявляет — TArray<uint8> Data;
1064   Объявляет — FMemoryWriter MemoryWriter(Data, true);
1065   Если (!GameFeatureVersePathMapper::SerializeLookupBinary(MemoryWriter, Lookup))
1067     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Failed to serialize binary lookup to {Path}", BinaryOutputPath)
1068     Возвращает 1
1070   Если (!FFileHelper::SaveArrayToFile(Data, *BinaryOutputPath))
1072     Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Failed to write binary lookup to {Path}", BinaryOutputPath)
1073     Возвращает 1
1075   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Display, "Wrote binary lookup to {Path}", BinaryOutputPath)
1078 Объявляет — TSharedRef<FJsonObject> OutJsonObject = MakeShared<FJsonObject>();
1082 Объявляет — TMap<FName, TSharedRef<FJsonValueString>> TempGfpVersePathMap;
1083 Вызывает TempGfpVersePathMap.Reserve(Lookup.VersePathToGfpMap.Num())
1084 Перебор — for (const TPair<FString, FName>& Pair : Lookup.VersePathToGfpMap)
1086   Вызывает TempGfpVersePathMap.Emplace(Pair.Value, MakeShared<FJsonValueString>(Pair.Key))
1089 Объявляет — TSharedRef<FJsonObject> GfpVersePathMap = MakeShared<FJsonObject>();
1092 Объявляет — GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter Sorter(Lookup.GfpInfoMap, true /*bIncludeVirtualNodes*/);
1093 Вызывает Sorter.Sort( [It = TempGfpVersePathMap.CreateConstIterator()]() mutable -> FName { if (!It) { return {}; } FName Plugin = It.Key(); ++It; return Plugin; }, [&TempGfpVersePathMap, GfpVersePathMap](FName OutPlugin, const FString& OutGfpUri) { GfpVersePathMap->SetField(OutPlugin.ToString(), TempGfpVersePathMap.FindChecked(OutPlugin)); })
1109 Вызывает OutJsonObject->SetField(TEXT("GfpVersePathMap"), MakeShared<FJsonValueObject>(GfpVersePathMap))
1113 Объявляет — TSharedRef<FJsonObject> GfpInfoMap = MakeShared<FJsonObject>();
1114 Перебор — for (TPair<FName, FGameFeaturePluginInfo>& Pair : Lookup.GfpInfoMap)
1116   Объявляет — TSharedRef<FJsonObject> GfpInfo = MakeShared<FJsonObject>();
1117   Вызывает GfpInfo->SetField(TEXT("GfpUri"), MakeShared<FJsonValueString>(MoveTemp(Pair.Value.GfpUri)))
1119   Объявляет — TArray<TSharedPtr<FJsonValue>> Dependencies;
1120   Вызывает Dependencies.Reserve(Pair.Value.Dependencies.Num())
1121   Вызывает Algo::Transform(Pair.Value.Dependencies, Dependencies, [](FName Name) { return MakeShared<FJsonValueString>(Name.ToString()); })
1122   Вызывает GfpInfo->SetField(TEXT("Dependencies"), MakeShared<FJsonValueArray>(MoveTemp(Dependencies)))
1124   Объявляет — TArray<TSharedPtr<FJsonValue>> ImplicitDependencies;
1125   Вызывает ImplicitDependencies.Reserve(Pair.Value.ImplicitDependencies.Num())
1126   Вызывает Algo::Transform(Pair.Value.ImplicitDependencies, ImplicitDependencies, [](FName Name) { return MakeShared<FJsonValueString>(Name.ToString()); })
1127   Вызывает GfpInfo->SetField(TEXT("ImplicitDependencies"), MakeShared<FJsonValueArray>(MoveTemp(ImplicitDependencies)))
1129   Вызывает GfpInfoMap->SetField(Pair.Key.ToString(), MakeShared<FJsonValueObject>(GfpInfo))
1132 Вызывает OutJsonObject->SetField(TEXT("GfpInfoMap"), MakeShared<FJsonValueObject>(GfpInfoMap))
1136 Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(Args.OutputPath))
1138 Объявляет — TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*Args.OutputPath));
1139 Объявляет — TSharedRef<TJsonWriter<UTF8CHAR>> JsonWriter = TJsonWriterFactory<UTF8CHAR>::Create(FileWriter.Get());
1140 Если (!FJsonSerializer::Serialize(OutJsonObject, JsonWriter))
1142   Вызывает UE_LOGFMT(LogGameFeatureVersePathMapper, Error, "Failed to save output file at {Path}", Args.OutputPath)
1143   Возвращает 1
1146 Возвращает 0
```

<a id="sym-611368"></a>

## UGameFeatureVersePathMapperCommandlet::Main::__anoncbdfe8150a02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 1095 · function

```
UGameFeatureVersePathMapperCommandlet::Main::__anoncbdfe8150a02()
```

Лямбда AST · строки 1095–1103

```
1094 Захват лямбды — [It = TempGfpVersePathMap.CreateConstIterator()]
1096 Если (!It)
1098   Возвращает {}
1100 Объявляет — FName Plugin = It.Key();
1101 Операция — ++It
1102 Возвращает Plugin
```

<a id="sym-611369"></a>

## UGameFeatureVersePathMapperCommandlet::Main::__anoncbdfe8150b02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 1105 · function

```
UGameFeatureVersePathMapperCommandlet::Main::__anoncbdfe8150b02(FName OutPlugin, const FString& OutGfpUri)
```

Лямбда AST · строки 1105–1107

```
1104 Захват лямбды — [&TempGfpVersePathMap, GfpVersePathMap]
1106 Вызывает GfpVersePathMap->SetField(OutPlugin.ToString(), TempGfpVersePathMap.FindChecked(OutPlugin))
```

<a id="sym-611370"></a>

## UGameFeatureVersePathMapperCommandlet::Main::__anoncbdfe8150c02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 1121 · function

```
UGameFeatureVersePathMapperCommandlet::Main::__anoncbdfe8150c02(FName Name)
```

Лямбда AST · строки 1121–1121

```
1121 Захват лямбды — []
1121 Возвращает MakeShared<FJsonValueString>(Name.ToString())
```

<a id="sym-611371"></a>

## UGameFeatureVersePathMapperCommandlet::Main::__anoncbdfe8150d02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 1126 · function

```
UGameFeatureVersePathMapperCommandlet::Main::__anoncbdfe8150d02(FName Name)
```

Лямбда AST · строки 1126–1126

```
1126 Захват лямбды — []
1126 Возвращает MakeShared<FJsonValueString>(Name.ToString())
```

<a id="sym-611372"></a>

## UGameFeatureVersePathMapperCommandlet::GetGameFeatureRootVersePath

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 1149 · function

```
FString UGameFeatureVersePathMapperCommandlet::GetGameFeatureRootVersePath()
```

AST · строки 1149–1152

```
1151 Возвращает FPaths::Combine(GameFeatureVersePathMapper::GetVerseAppDomain(), TEXTVIEW("GameFeatures"))
```

<a id="sym-611373"></a>

## FGameFeaturePluginInfo::Serialize

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeatureVersePathMapperCommandlet.cpp, строка 1154 · function

```
bool FGameFeaturePluginInfo::Serialize(FArchive & Ar)
```

AST · строки 1154–1159

```
1156 Объявляет — UScriptStruct* Struct = FGameFeaturePluginInfo::StaticStruct();
1157 Вызывает Struct->SerializeTaggedProperties(Ar, reinterpret_cast<uint8*>(this), Struct, nullptr)
1158 Возвращает true
```

<a id="sym-611374"></a>

## UE::GameFeatures::GetCVarForceAsyncLoad

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 18 · function

```
const TAutoConsoleVariable<bool> & UE::GameFeatures::GetCVarForceAsyncLoad()
```

Границы Ctags · строки 18–21

```
20 Возвращает CVarForceAsyncLoad
```

<a id="sym-611375"></a>

## UGameFeaturesProjectPolicies::GetThreadSafetyVersion

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 25 · function

```
EGameFeaturesProjectPoliciesThreadSafetyVersion UGameFeaturesProjectPolicies::GetThreadSafetyVersion() const
```

AST · строки 25–33

```
27 Если ( GetClass() == UGameFeaturesProjectPolicies::StaticClass() || GetClass() == UDefaultGameFeaturesProjectPolicies::StaticClass())
30   Возвращает EGameFeaturesProjectPoliciesThreadSafetyVersion::Initial
32 Возвращает EGameFeaturesProjectPoliciesThreadSafetyVersion::None
```

<a id="sym-611376"></a>

## UDefaultGameFeaturesProjectPolicies::InitGameFeatureManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 35 · function

```
void UDefaultGameFeaturesProjectPolicies::InitGameFeatureManager()
```

AST · строки 35–51

```
37 Вызывает UE_LOGF(LogGameFeatures, Log, "Scanning for built-in game feature plugins")
39 Объявляет — auto AdditionalFilter = [&](const FString& PluginFilename, const FGameFeaturePluginDetails& PluginDetails, FBuiltInGameFeaturePluginBehaviorOptions& OutOptions) -> bool { // By default, force all initially loaded plugins to synchronously load, this overrides the behavior of GameFeaturePlugin.AsyncLoad which will be used for later loads OutOptions.bForceSyncLoading = true; // By default, no plugins are filtered so we expect all built-in dependencies to be created before their parent GFPs OutOptions.bLogWarningOnForcedDependencyCreation = true; return true; };
50 Вызывает UGameFeaturesSubsystem::Get().LoadBuiltInGameFeaturePlugins(AdditionalFilter)
```

<a id="sym-611377"></a>

## UDefaultGameFeaturesProjectPolicies::InitGameFeatureManager::__anonf2cc753c0102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 40 · function

```
bool UDefaultGameFeaturesProjectPolicies::InitGameFeatureManager::__anonf2cc753c0102(const FString& PluginFilename, const FGameFeaturePluginDetails& PluginDetails, FBuiltInGameFeaturePluginBehaviorOptions& OutOptions)
```

Лямбда AST · строки 40–48

```
39 Захват лямбды — [&]
42 Записывает в OutOptions.bForceSyncLoading значение true
45 Записывает в OutOptions.bLogWarningOnForcedDependencyCreation значение true
47 Возвращает true
```

<a id="sym-611378"></a>

## UDefaultGameFeaturesProjectPolicies::GetGameFeatureLoadingMode

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 53 · function

```
void UDefaultGameFeaturesProjectPolicies::GetGameFeatureLoadingMode(bool & bLoadClientData,bool & bLoadServerData) const
```

AST · строки 53–58

```
56 Записывает в bLoadClientData значение !IsRunningDedicatedServer()
57 Записывает в bLoadServerData значение !IsRunningClientOnly()
```

<a id="sym-611379"></a>

## UDefaultGameFeaturesProjectPolicies::GetPreloadBundleStateForPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 60 · function

```
const TArray<FName> UDefaultGameFeaturesProjectPolicies::GetPreloadBundleStateForPlugin(const FString & PluginName) const
```

AST · строки 60–76

```
63 Объявляет — bool bLoadClientData, bLoadServerData;
64 Вызывает GetGameFeatureLoadingMode(bLoadClientData, bLoadServerData)
66 Объявляет — TArray<FName> FeatureBundles;
67 Если (bLoadClientData)
69   Вызывает FeatureBundles.Add(UGameFeaturesSubsystemSettings::LoadStateClient)
71 Если (bLoadServerData)
73   Вызывает FeatureBundles.Add(UGameFeaturesSubsystemSettings::LoadStateServer)
75 Возвращает FeatureBundles
```

<a id="sym-611380"></a>

## UGameFeaturesProjectPolicies::IsLoadingStartupPlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 78 · function

```
bool UGameFeaturesProjectPolicies::IsLoadingStartupPlugins() const
```

AST · строки 78–93

```
80 Если (GIsRunning && GFrameCounter > 2)
83   Возвращает false
86 Если (IsRunningCommandlet() && GEngine && GEngine->IsInitialized())
89   Возвращает false
92 Возвращает true
```

<a id="sym-611381"></a>

## UGameFeaturesProjectPolicies::GetGameFeaturePluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 95 · function

```
bool UGameFeaturesProjectPolicies::GetGameFeaturePluginURL(const TSharedRef<IPlugin> & Plugin,FString & OutPluginURL) const
```

AST · строки 95–113

```
99 Объявляет — const FString& PluginDescriptorFilename = Plugin->GetDescriptorFileName();
100 Если (!PluginDescriptorFilename.IsEmpty())
102   Если (GetDefault<UGameFeaturesSubsystemSettings>()->IsValidGameFeaturePlugin(FPaths::ConvertRelativePathToFull(PluginDescriptorFilename)))
104     Записывает в OutPluginURL значение UGameFeaturesSubsystem::GetPluginURL_FileProtocol(PluginDescriptorFilename)
106   Иначе
108     Записывает в OutPluginURL значение TEXT("")
110   Возвращает true
112 Возвращает false
```

<a id="sym-611382"></a>

## UGameFeaturesProjectPolicies::WillPluginBeCooked

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 115 · function

```
bool UGameFeaturesProjectPolicies::WillPluginBeCooked(const FString & PluginFilename,const FGameFeaturePluginDetails & PluginDetails) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–118

```
117 Возвращает true
```

<a id="sym-611383"></a>

## UGameFeaturesProjectPolicies::ResolvePluginDependency

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 120 · function

```
TValueOrError<FString,FString> UGameFeaturesProjectPolicies::ResolvePluginDependency(const FString & PluginURL,const FString & DependencyName,FPluginDependencyDetails & OutDetails) const
```

AST · строки 120–124

```
122 Записывает в OutDetails значение {}
123 Возвращает ResolvePluginDependency(PluginURL, DependencyName)
```

<a id="sym-611384"></a>

## UGameFeaturesProjectPolicies::ResolvePluginDependency

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 126 · function

```
TValueOrError<FString,FString> UGameFeaturesProjectPolicies::ResolvePluginDependency(const FString & PluginURL,const FString & DependencyName) const
```

AST · строки 126–148

```
128 Объявляет — FString DependencyURL;
129 Объявляет — bool bResolvedDependency = false;
132 Если (UGameFeaturesSubsystem::Get().GetPluginURLByName(DependencyName, DependencyURL))
134   Записывает в bResolvedDependency значение true
137 Иначе
137   Если (TSharedPtr<IPlugin> DependencyPlugin = IPluginManager::Get().FindPlugin(DependencyName))
139     Записывает в bResolvedDependency значение GetGameFeaturePluginURL(DependencyPlugin.ToSharedRef(), DependencyURL)
142 Если (bResolvedDependency)
144   Возвращает MakeValue(MoveTemp(DependencyURL))
147 Возвращает MakeError(TEXT("NotFound"))
```

<a id="sym-611385"></a>

## UGameFeaturesProjectPolicies::GetStreamingAssetInstallModes

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 150 · function

```
TValueOrError<TArray<EStreamingAssetInstallMode>,FString> UGameFeaturesProjectPolicies::GetStreamingAssetInstallModes(FStringView PluginURL,TConstArrayView<FName> InstallBundleNames) const
```

AST · строки 150–160

```
152 Объявляет — TArray<EStreamingAssetInstallMode> InstallModes;
153 Вызывает InstallModes.Reserve(InstallBundleNames.Num())
154 Цикл с условием — while (InstallModes.Num() < InstallBundleNames.Num())
156   Вызывает InstallModes.Emplace(EStreamingAssetInstallMode::Full)
159 Возвращает MakeValue(MoveTemp(InstallModes))
```

<a id="sym-611386"></a>

## UGameFeaturesProjectPolicies::ExplicitLoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 162 · function

```
void UGameFeaturesProjectPolicies::ExplicitLoadGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginLoadComplete & CompleteDelegate,const bool bActivateGameFeatures)
```

AST · строки 162–172

```
164 Если (bActivateGameFeatures)
166   Вызывает UGameFeaturesSubsystem::Get().LoadAndActivateGameFeaturePlugin(PluginURL, CompleteDelegate)
168 Иначе
170   Вызывает UGameFeaturesSubsystem::Get().LoadGameFeaturePlugin(PluginURL, CompleteDelegate)
```

<a id="sym-611387"></a>

## UGameFeaturesProjectPolicies::AllowAsyncLoad

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 174 · function

```
bool UGameFeaturesProjectPolicies::AllowAsyncLoad(FStringView) const
```

AST · строки 174–177

```
176 Возвращает !IsRunningCommandlet() || UE::GameFeatures::CVarForceAsyncLoad.GetValueOnGameThread()
```

<a id="sym-611388"></a>

## UGameFeaturesProjectPolicies::GetInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 179 · function

```
FString UGameFeaturesProjectPolicies::GetInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist)
```

Возвращает результат UGameFeatureData::GetInstallBundleName с аргументами PluginName, bEvenIfDoesntExist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает UGameFeatureData::GetInstallBundleName(PluginName, bEvenIfDoesntExist)
```

<a id="sym-611389"></a>

## UGameFeaturesProjectPolicies::GetOptionalInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesProjectPolicies.cpp, строка 184 · function

```
FString UGameFeaturesProjectPolicies::GetOptionalInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist)
```

Возвращает результат UGameFeatureData::GetOptionalInstallBundleName с аргументами PluginName, bEvenIfDoesntExist. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает UGameFeatureData::GetOptionalInstallBundleName(PluginName, bEvenIfDoesntExist)
```

<a id="sym-611390"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 53 · prototype

```
DEFINE_LOG_CATEGORY(LogGameFeatures)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-611391"></a>

## UE::GameFeatures::GameFeaturePluginProtocolPrefix

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 84 · function

```
const TCHAR * UE::GameFeatures::GameFeaturePluginProtocolPrefix(EGameFeaturePluginProtocol Protocol)
```

AST с фрагментами · строки 84–93

```
86 Выбор ветви — switch (Protocol)
88   Вызывает GAME_FEATURE_PLUGIN_PROTOCOL_LIST(GAME_FEATURE_PLUGIN_PROTOCOL_PREFIX)
91 Вызывает check(false)
92 Возвращает nullptr
```

<a id="sym-611392"></a>

## UE::GameFeatures::GetPluginUrlForConsoleCommand

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 173 · function

```
TOptional<FString> UE::GameFeatures::GetPluginUrlForConsoleCommand(const TArray<FString> & Args,FOutputDevice & Ar)
```

AST · строки 173–203

```
175 Объявляет — TOptional<FString> PluginURL;
176 Если (Args.Num() > 0)
178   Объявляет — EGameFeaturePluginProtocol Protocol = UGameFeaturesSubsystem::GetPluginURLProtocol(Args[0]);
179   Если (Protocol != EGameFeaturePluginProtocol::Unknown)
181     Вызывает PluginURL.Emplace(Args[0])
183   Иначе
185     Объявляет — FString PluginURLStr;
186     Если (UGameFeaturesSubsystem::Get().GetPluginURLByName(Args[0], /*out*/ PluginURLStr))
188       Вызывает PluginURL.Emplace(MoveTemp(PluginURLStr))
193 Если (PluginURL)
195   Вызывает Ar.Logf(TEXT("Using URL %s for console command"), *PluginURL.GetValue())
197 Иначе
199   Вызывает Ar.Logf(TEXT("Expected a game feature plugin URL or name as an argument"))
202 Возвращает PluginURL
```

<a id="sym-611393"></a>

## UE::GameFeatures::FPackageLoadTracker::FPackageLoadTracker

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 226 · function

```
UE::GameFeatures::FPackageLoadTracker::FPackageLoadTracker()
```

Передаёт управление GUObjectArray.AddUObjectCreateListener с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 226–229

```
228 Вызывает GUObjectArray.AddUObjectCreateListener(this)
```

<a id="sym-611394"></a>

## UE::GameFeatures::FPackageLoadTracker::~FPackageLoadTracker

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 231 · function

```
UE::GameFeatures::FPackageLoadTracker::~FPackageLoadTracker()
```

Передаёт управление GUObjectArray.RemoveUObjectCreateListener с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает GUObjectArray.RemoveUObjectCreateListener(this)
```

<a id="sym-611395"></a>

## UE::GameFeatures::FPackageLoadTracker::OnUObjectArrayShutdown

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 236 · function

```
void UE::GameFeatures::FPackageLoadTracker::OnUObjectArrayShutdown()
```

Передаёт управление GUObjectArray.RemoveUObjectCreateListener с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает GUObjectArray.RemoveUObjectCreateListener(this)
```

<a id="sym-611396"></a>

## UE::GameFeatures::FPackageLoadTracker::NotifyUObjectCreated

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 241 · function

```
void UE::GameFeatures::FPackageLoadTracker::NotifyUObjectCreated(const UObjectBase * Object,int32 Index)
```

AST · строки 241–270

```
243 Если (Object->GetClass() == UPackage::StaticClass())
245   Объявляет — using namespace PackageAccessTracking_Private;
247   Объявляет — const UPackage* Package = Cast<UPackage>(Object);
248   Объявляет — FString Path = Package->GetPathName();
253   Объявляет — const FTrackedData* Data = FPackageAccessRefScope::GetCurrentThreadAccumulatedData();
254   Если (Data && !Data->PackageName.IsNone())
256     Объявляет — FName LoaderName = Data->PackageName;
257     Если (TArray<FStat>* LoadedPackages = Stats.Find(LoaderName))
259       Объявляет — FName LoadeeName = Object->GetFName();
260       Вызывает LoadedPackages->Add({ LoadeeName, Data->OpName })
261       Вызывает Stats.Add(LoadeeName)
264   Иначе
266     Объявляет — FName LoadeeName = Object->GetFName();
267     Вызывает UntrackedLoads.Add(LoadeeName)
```

<a id="sym-611397"></a>

## UE::GameFeatures::FPackageLoadTracker::AddRoot

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 272 · function

```
void UE::GameFeatures::FPackageLoadTracker::AddRoot(FName PackageName)
```

AST · строки 272–276

```
274 Вызывает Roots.Add(PackageName)
275 Вызывает Stats.Add(PackageName)
```

<a id="sym-611398"></a>

## UE::GameFeatures::FPackageLoadTracker::PrintLoadStats

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 278 · function

```
void UE::GameFeatures::FPackageLoadTracker::PrintLoadStats(bool bShowUntracked) const
```

AST · строки 278–323

```
280 Операция — struct Local { static void VisitPackage(FStringBuilderBase& Buf, const TMap<FName, TArray<FStat>>& Stats, FName Package) { if (const TArray<FStat>* LoadedList = Stats.Find(Package)) { for (const FStat& Loaded : *LoadedList) { Buf << TEXT("\n\t\t") << Loaded.Op << TEXT(","); int32 Pad = FMath::Max(0, int32(23 - Loaded.Op.GetStringLength())); Buf.Appendf(TEXT("%*s"), Pad, TEXT("")); Buf << Loaded.Package; VisitPackage(Buf, Stats, Loaded.Package); } } } }
298 Объявляет — TStringBuilder<1024> Buf;
299 Операция — Buf << TEXT("GameFeaturePlugin Package Load Stats")
301 Перебор — for (FName Root : Roots)
303   Операция — Buf << TEXT("\n\t") << Root << TEXT(": {")
304   Вызывает Local::VisitPackage(Buf, Stats, Root)
305   Операция — Buf << TEXT("\n\t}")
308 Если (bShowUntracked)
310   Операция — Buf << TEXT("\n\tUntracked: {")
311   Перебор — for (FName Untracked : UntrackedLoads)
313     Операция — Buf << TEXT("\n\t\t") << Untracked
315   Операция — Buf << TEXT("\n\t}")
317 Иначе
319   Операция — Buf << TEXT("\n\tUntracked: ") << UntrackedLoads.Num()
322 Вызывает UE_LOGF(LogGameFeatures, Display, "%ls", Buf.ToString())
```

<a id="sym-611399"></a>

## UE::GameFeatures::FPackageLoadTracker::PrintLoadStats::Local::VisitPackage

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 282 · function

```
void UE::GameFeatures::FPackageLoadTracker::PrintLoadStats::Local::VisitPackage(FStringBuilderBase & Buf,const TMap<FName,TArray<FStat>> & Stats,FName Package)
```

AST · строки 282–295

```
284 Если (const TArray<FStat>* LoadedList = Stats.Find(Package))
286   Перебор — for (const FStat& Loaded : *LoadedList)
288     Операция — Buf << TEXT("\n\t\t") << Loaded.Op << TEXT(",")
289     Объявляет — int32 Pad = FMath::Max(0, int32(23 - Loaded.Op.GetStringLength()));
290     Вызывает Buf.Appendf(TEXT("%*s"), Pad, TEXT(""))
291     Операция — Buf << Loaded.Package
292     Вызывает VisitPackage(Buf, Stats, Loaded.Package)
```

<a id="sym-611400"></a>

## LexToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 332 · function

```
const FString LexToString(const EBuiltInAutoState BuiltInAutoState)
```

AST · строки 332–350

```
334 Выбор ветви — switch (BuiltInAutoState)
336   Ветка EBuiltInAutoState::Invalid
337     Возвращает TEXT("Invalid")
338   Ветка EBuiltInAutoState::Installed
339     Возвращает TEXT("Installed")
340   Ветка EBuiltInAutoState::Registered
341     Возвращает TEXT("Registered")
342   Ветка EBuiltInAutoState::Loaded
343     Возвращает TEXT("Loaded")
344   Ветка EBuiltInAutoState::Active
345     Возвращает TEXT("Active")
346   Ветка default
347     Вызывает check(false)
348     Возвращает TEXT("Unknown")
```

<a id="sym-611401"></a>

## LexToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 352 · function

```
const FString LexToString(const EGameFeatureTargetState GameFeatureTargetState)
```

AST · строки 352–371

```
354 Выбор ветви — switch (GameFeatureTargetState)
356   Ветка EGameFeatureTargetState::Installed
357     Возвращает TEXT("Installed")
358   Ветка EGameFeatureTargetState::Registered
359     Возвращает TEXT("Registered")
361   Ветка EGameFeatureTargetState::Loaded
362     Возвращает TEXT("Loaded")
363   Ветка EGameFeatureTargetState::Active
364     Возвращает TEXT("Active")
365   Ветка default
366     Вызывает check(false)
367     Возвращает TEXT("Unknown")
370 Операция — static_assert((uint8)EGameFeatureTargetState::Count == 4, "Update LexToString to include new EGameFeatureTargetState");
```

<a id="sym-611402"></a>

## LexFromString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 373 · function

```
void LexFromString(EGameFeatureTargetState & ValueOut,const TCHAR * StringIn)
```

AST · строки 373–395

```
376 Записывает в ValueOut значение EGameFeatureTargetState::Count
378 Если (!StringIn || StringIn[0] == '\0')
380   Вызывает ensureAlwaysMsgf(false, TEXT("Invalid empty FString used for EGameFeatureTargetState LexFromString."))
381   Завершает вызов без значения
384 Цикл — for (uint8 EnumIndex = 0; EnumIndex < static_cast<uint8>(EGameFeatureTargetState::Count); ++EnumIndex)
386   Объявляет — EGameFeatureTargetState StateToCheck = static_cast<EGameFeatureTargetState>(EnumIndex);
387   Если (LexToString(StateToCheck).Equals(StringIn, ESearchCase::IgnoreCase))
389     Записывает в ValueOut значение StateToCheck
390     Завершает вызов без значения
394 Вызывает ensureAlwaysMsgf(false, TEXT("Invalid FString { %s } used for EGameFeatureTargetState LexFromString. Does not correspond to any EGameFeatureTargetState!"), StringIn)
```

<a id="sym-611403"></a>

## FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 397 · function

```
FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier(FString PluginURL)
```

AST · строки 397–400

```
399 Вызывает FromPluginURL(MoveTemp(PluginURL))
```

<a id="sym-611404"></a>

## FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 402 · function

```
FGameFeaturePluginIdentifier::FGameFeaturePluginIdentifier(FGameFeaturePluginIdentifier && Other)
```

AST · строки 402–407

```
403 Инициализирует — : FGameFeaturePluginIdentifier(MoveTemp(Other.PluginURL))
405 Вызывает Other.IdentifyingURLSubset.Reset()
406 Записывает в Other.PluginProtocol значение EGameFeaturePluginProtocol::Unknown
```

<a id="sym-611405"></a>

## FGameFeaturePluginIdentifier::operator =

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 409 · function

```
FGameFeaturePluginIdentifier & FGameFeaturePluginIdentifier::operator =(FGameFeaturePluginIdentifier && Other)
```

Границы Ctags · строки 409–415

```
411 Вызывает FromPluginURL(MoveTemp(Other.PluginURL))
412 Вызывает Other.IdentifyingURLSubset.Reset()
413 Записывает в Other.PluginProtocol значение EGameFeaturePluginProtocol::Unknown
414 Возвращает *this
```

<a id="sym-611406"></a>

## FGameFeaturePluginIdentifier::FromPluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 417 · function

```
void FGameFeaturePluginIdentifier::FromPluginURL(FString PluginURLIn)
```

AST · строки 417–431

```
420 Вызывает IdentifyingURLSubset.Reset()
421 Записывает в PluginURL значение MoveTemp(PluginURLIn)
423 Если (UGameFeaturesSubsystem::ParsePluginURL(PluginURL, &PluginProtocol, &IdentifyingURLSubset))
425   Если (!IdentifyingURLSubset.IsEmpty())
428     Записывает в IdentifyingURLSubset значение FPathViews::GetCleanFilename(IdentifyingURLSubset)
```

<a id="sym-611407"></a>

## FGameFeaturePluginIdentifier::operator ==

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 433 · function

```
bool FGameFeaturePluginIdentifier::operator ==(const FGameFeaturePluginIdentifier & Other) const
```

AST · строки 433–437

```
435 Возвращает ((PluginProtocol == Other.PluginProtocol) && (IdentifyingURLSubset.Equals(Other.IdentifyingURLSubset, ESearchCase::CaseSensitive)))
```

<a id="sym-611408"></a>

## FGameFeaturePluginIdentifier::ExactMatchesURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 439 · function

```
bool FGameFeaturePluginIdentifier::ExactMatchesURL(const FString & PluginURLIn) const
```

AST · строки 439–442

```
441 Возвращает GetFullPluginURL().Equals(PluginURLIn, ESearchCase::IgnoreCase)
```

<a id="sym-611409"></a>

## FGameFeaturePluginIdentifier::GetPluginName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 444 · function

```
FStringView FGameFeaturePluginIdentifier::GetPluginName() const
```

Возвращает результат FPathViews::GetBaseFilename с аргументами IdentifyingURLSubset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 444–447

```
446 Возвращает FPathViews::GetBaseFilename(IdentifyingURLSubset)
```

<a id="sym-611410"></a>

## FGameFeatureStateChangeContext::SetRequiredWorldContextHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 449 · function

```
void FGameFeatureStateChangeContext::SetRequiredWorldContextHandle(FName Handle)
```

Выполняет присваивание WorldContextHandle из Handle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 449–452

```
451 Записывает в WorldContextHandle значение Handle
```

<a id="sym-611411"></a>

## FGameFeatureStateChangeContext::ShouldApplyToWorldContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 454 · function

```
bool FGameFeatureStateChangeContext::ShouldApplyToWorldContext(const FWorldContext & WorldContext) const
```

AST · строки 454–465

```
456 Если (WorldContextHandle.IsNone())
458   Возвращает true
460 Если (WorldContext.ContextHandle == WorldContextHandle)
462   Возвращает true
464 Возвращает false
```

<a id="sym-611412"></a>

## FGameFeatureStateChangeContext::ShouldApplyUsingOtherContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 467 · function

```
bool FGameFeatureStateChangeContext::ShouldApplyUsingOtherContext(const FGameFeatureStateChangeContext & OtherContext) const
```

AST · строки 467–481

```
469 Если (OtherContext == *this)
471   Возвращает true
475 Если (OtherContext.WorldContextHandle.IsNone())
477   Возвращает true
480 Возвращает false
```

<a id="sym-611413"></a>

## FGameFeatureDeactivatingContext::PauseDeactivationUntilComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 483 · function

```
FSimpleDelegate FGameFeatureDeactivatingContext::PauseDeactivationUntilComplete(FString InPauserTag)
```

AST · строки 483–491

```
485 Вызывает UE_LOGF(LogGameFeatures, Display, "Deactivation of %.*ls paused by %ls", PluginName.Len(), PluginName.GetData(), *InPauserTag)
487 Операция — ++NumPausers
488 Возвращает FSimpleDelegate::CreateLambda( [CompletionCallback = CompletionCallback, PauserTag = MoveTemp(InPauserTag)]() { CompletionCallback(PauserTag); } )
```

<a id="sym-611414"></a>

## FGameFeatureDeactivatingContext::PauseDeactivationUntilComplete::__anonfd85459c0102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 489 · function

```
FGameFeatureDeactivatingContext::PauseDeactivationUntilComplete::__anonfd85459c0102()
```

Лямбда AST · строки 489–489

```
489 Захват лямбды — [CompletionCallback = CompletionCallback, PauserTag = MoveTemp(InPauserTag)]
489 Вызывает CompletionCallback(PauserTag)
```

<a id="sym-611415"></a>

## FGameFeaturePostMountingContext::PauseUntilComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 493 · function

```
FSimpleDelegate FGameFeaturePostMountingContext::PauseUntilComplete(FString InPauserTag)
```

AST · строки 493–501

```
495 Вызывает UE_LOGF(LogGameFeatures, Display, "Post-mount of %.*ls paused by %ls", PluginName.Len(), PluginName.GetData(), *InPauserTag)
497 Операция — ++NumPausers
498 Возвращает FSimpleDelegate::CreateLambda( [CompletionCallback = CompletionCallback, PauserTag = MoveTemp(InPauserTag)]() { CompletionCallback(PauserTag); } )
```

<a id="sym-611416"></a>

## FGameFeaturePostMountingContext::PauseUntilComplete::__anonfd85459c0202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 499 · function

```
FGameFeaturePostMountingContext::PauseUntilComplete::__anonfd85459c0202()
```

Лямбда AST · строки 499–499

```
499 Захват лямбды — [CompletionCallback = CompletionCallback, PauserTag = MoveTemp(InPauserTag)]
499 Вызывает CompletionCallback(PauserTag)
```

<a id="sym-611417"></a>

## FInstallBundlePluginProtocolOptions::FInstallBundlePluginProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 503 · function

```
FInstallBundlePluginProtocolOptions::FInstallBundlePluginProtocolOptions()
```

AST · строки 503–510

```
504 Инициализирует — : InstallBundleFlags(EInstallBundleRequestFlags::Defaults) , ReleaseInstallBundleFlags(EInstallBundleReleaseRequestFlags::None) , bUninstallBeforeTerminate(false) , bUserPauseDownload(false) , bAllowIniLoading(false) , bDoNotDownload(false)
510 Пустое тело функции.
```

<a id="sym-611418"></a>

## FInstallBundlePluginProtocolOptions::operator ==

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 512 · function

```
bool FInstallBundlePluginProtocolOptions::operator ==(const FInstallBundlePluginProtocolOptions & Other) const
```

AST · строки 512–520

```
514 Возвращает InstallBundleFlags == Other.InstallBundleFlags && bUninstallBeforeTerminate == Other.bUninstallBeforeTerminate && bUserPauseDownload == Other.bUserPauseDownload && bAllowIniLoading == Other.bAllowIniLoading && bDoNotDownload == Other.bDoNotDownload
```

<a id="sym-611419"></a>

## FGameFeatureProtocolOptions::FGameFeatureProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 522 · function

```
FGameFeatureProtocolOptions::FGameFeatureProtocolOptions()
```

AST · строки 522–529

```
523 Инициализирует — : bForceSyncLoading(false) , bBatchProcess(false) , bLogWarningOnForcedDependencyCreation(false) , bLogErrorOnForcedDependencyCreation(false)
528 Вызывает SetSubtype<FNull>()
```

<a id="sym-611420"></a>

## FGameFeatureProtocolOptions::FGameFeatureProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 531 · function

```
FGameFeatureProtocolOptions::FGameFeatureProtocolOptions(const FInstallBundlePluginProtocolOptions & InOptions)
```

AST · строки 531–537

```
532 Инициализирует — : TUnion(InOptions) , bForceSyncLoading(false) , bLogWarningOnForcedDependencyCreation(false) , bLogErrorOnForcedDependencyCreation(false)
536 Пустое тело функции.
```

<a id="sym-611421"></a>

## FGameFeatureProtocolOptions::FGameFeatureProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 539 · function

```
FGameFeatureProtocolOptions::FGameFeatureProtocolOptions(FNull InOptions)
```

AST · строки 539–546

```
540 Инициализирует — : bForceSyncLoading(false) , bBatchProcess(false) , bLogWarningOnForcedDependencyCreation(false) , bLogErrorOnForcedDependencyCreation(false)
545 Вызывает SetSubtype<FNull>(InOptions)
```

<a id="sym-611422"></a>

## UGameFeaturesSubsystem::UGameFeaturesSubsystem

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 548 · function

```
UGameFeaturesSubsystem::UGameFeaturesSubsystem(const FObjectInitializer & ObjectInitializer)
```

AST · строки 548–555

```
549 Инициализирует — : Super()
551 Если (UE::GameFeatures::bUseNewExecutor && !HasAnyFlags(RF_ClassDefaultObject))
553   Записывает в StateMachineExecutor значение MakePimpl<UE::GameFeatures::FStateMachineExecutor>(this)
```

<a id="sym-611423"></a>

## UGameFeaturesSubsystem::Initialize

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 557 · function

```
void UGameFeaturesSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST с фрагментами · строки 557–725

```
559 Вызывает UE_LOGF(LogGameFeatures, Log, "Initializing game features subsystem")
562 Вызывает check(!bInitializedPolicyManager && (GameSpecificPolicies == nullptr))
564 Объявляет — const FSoftClassPath& PolicyClassPath = GetDefault<UGameFeaturesSubsystemSettings>()->GameFeaturesManagerClassName;
566 Объявляет — UClass* SingletonClass = nullptr;
567 Если (!PolicyClassPath.IsNull())
569   Записывает в SingletonClass значение LoadClass<UGameFeaturesProjectPolicies>(nullptr, *PolicyClassPath.ToString())
572 Если (SingletonClass == nullptr)
574   Записывает в SingletonClass значение UDefaultGameFeaturesProjectPolicies::StaticClass()
577 Записывает в GameSpecificPolicies значение NewObject<UGameFeaturesProjectPolicies>(this, SingletonClass)
578 Вызывает check(GameSpecificPolicies)
580 Вызывает UAssetManager::CallOrRegister_OnAssetManagerCreated(FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &ThisClass::OnAssetManagerCreated))
582 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("ListGameFeaturePlugins"), TEXT("Prints game features plugins and their current state to log. (options: [-activeonly] [-csv])"), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateUObject(this, &ThisClass::ListGameFeaturePlugins), ECVF_Default)
588 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("LoadGameFeaturePlugin"), TEXT("Loads and activates a game feature plugin by PluginName or URL"), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateLambda([](const TArray<FString>& Args, UWorld*, FOutputDevice& Ar) { if (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar)) { UGameFeaturesSubsystem::Get().LoadAndActivateGameFeaturePlugin(PluginURL.GetValue(), FGameFeaturePluginLoadComplete()); } }), ECVF_Cheat)
600 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("DeactivateGameFeaturePlugin"), TEXT("Deactivates a game feature plugin by PluginName or URL"), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateLambda([](const TArray<FString>& Args, UWorld*, FOutputDevice& Ar) { if (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar)) { UGameFeaturesSubsystem::Get().DeactivateGameFeaturePlugin(PluginURL.GetValue(), FGameFeaturePluginLoadComplete()); } }), ECVF_Cheat)
612 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("UnloadGameFeaturePlugin"), TEXT("Unloads a game feature plugin by PluginName or URL"), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateLambda([](const TArray<FString>& Args, UWorld*, FOutputDevice& Ar) { if (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar)) { UGameFeaturesSubsystem::Get().UnloadGameFeaturePlugin(PluginURL.GetValue()); } }), ECVF_Cheat)
624 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("UnloadAndKeepRegisteredGameFeaturePlugin"), TEXT("Unloads a game feature plugin by PluginName or URL but keeps it registered"), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateLambda([](const TArray<FString>& Args, UWorld*, FOutputDevice& Ar) { if (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar)) { UGameFeaturesSubsystem::Get().UnloadGameFeaturePlugin(PluginURL.GetValue(), true); } }), ECVF_Cheat)
636 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("ReleaseGameFeaturePlugin"), TEXT("Releases a game feature plugin's InstallBundle data by PluginName or URL"), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateLambda([](const TArray<FString>& Args, UWorld*, FOutputDevice& Ar) { if (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar)) { UGameFeaturesSubsystem::Get().ReleaseGameFeaturePlugin(PluginURL.GetValue()); } }), ECVF_Cheat)
648 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("CancelGameFeaturePlugin"), TEXT("Cancel any state changes for a game feature plugin by PluginName or URL"), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateLambda([](const TArray<FString>& Args, UWorld*, FOutputDevice& Ar) { if (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar)) { UGameFeaturesSubsystem::Get().CancelGameFeatureStateChange(PluginURL.GetValue()); } }), ECVF_Cheat)
660 Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("TerminateGameFeaturePlugin"), TEXT("Terminates a game feature plugin by PluginName or URL"), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateLambda([](const TArray<FString>& Args, UWorld*, FOutputDevice& Ar) { if (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar)) { UGameFeaturesSubsystem::Get().TerminateGameFeaturePlugin(PluginURL.GetValue()); } }), ECVF_Cheat)
672 Ветка препроцессора — #if !UE_BUILD_SHIPPING
673   Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("EnableDebugGameFeatureState"), TEXT("Trigger a debug breakpoint if when the state of the gameplay feature changes"), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateLambda([](const TArray<FString>& Args, UWorld*, FOutputDevice& Ar) { if (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar)) { UGameFeaturesSubsystem::Get().SetPluginDebugStateEnabled(PluginURL.GetValue(), true); } }), ECVF_Cheat)
685   Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("DisableDebugGameFeatureState"), TEXT("Turn off triggering a debug breakpoint if when the state of the gameplay feature changes"), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateLambda([](const TArray<FString>& Args, UWorld*, FOutputDevice& Ar) { if (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar)) { UGameFeaturesSubsystem::Get().SetPluginDebugStateEnabled(PluginURL.GetValue(), false); } }), ECVF_Cheat)
698 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
699   Если (UE::GameFeatures::CVarTrackLoadStats->GetBool())
701     Записывает в PackageLoadTracker значение MakeUnique<UE::GameFeatures::FPackageLoadTracker>()
702     Вызывает IConsoleManager::Get().RegisterConsoleCommand( TEXT("GameFeaturePlugin.PrintLoadStats"), TEXT("Print a list of all packages loaded by each GFP. If a package is loaded by multiple GFPs, it will only be") TEXT("attributed to the first one that actually causes the load") TEXT("\nUsage: GameFeaturePlugin.PrintLoadStats [-ShowUntracked]") TEXT("\n-ShowUntracked - Print a list of packages that were loaded, but don't have tracking to know why"), FConsoleCommandWithArgsDelegate::CreateLambda([&Tracker = PackageLoadTracker](const TArray<FString>& Args) { bool bShowUntracked = Args.Contains(TEXT("-ShowUntracked")); Tracker->PrintLoadStats(bShowUntracked); }) )
717 Записывает в GetExplanationForUnavailablePackageDelegateHandle значение IPluginManager::Get().GetExplanationForUnavailablePackageWithPluginInfoDelegate().AddUObject(this, &UGameFeaturesSubsystem::GetExplanationForUnavailablePackage)
719 Вызывает IPluginManager::Get().OnPluginUnmounted().AddWeakLambda(this, [this] (const IPlugin& Plugin) { PruneCachedGameFeaturePluginDetails(/* doesnt use URL */ FString(""), Plugin.GetDescriptorFileName()); })
720 Вызывает IPluginManager::Get().OnPluginEdited().AddWeakLambda(this, [this](IPlugin& Plugin) { PruneCachedGameFeaturePluginDetails(/* doesnt use URL */ FString(""), Plugin.GetDescriptorFileName()); })
722 Ветка препроцессора — #if WITH_EDITOR
723   Записывает в GameFeatureDataExternalAssetsPathCache значение MakeUnique<FGameFeatureDataExternalAssetsPathCache>()
```

<a id="sym-611424"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0302

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 592 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0302(const TArray<FString>& Args, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 592–597

```
591 Захват лямбды — []
593 Если (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar))
595   Вызывает UGameFeaturesSubsystem::Get().LoadAndActivateGameFeaturePlugin(PluginURL.GetValue(), FGameFeaturePluginLoadComplete())
```

<a id="sym-611425"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0402

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 604 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0402(const TArray<FString>& Args, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 604–609

```
603 Захват лямбды — []
605 Если (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar))
607   Вызывает UGameFeaturesSubsystem::Get().DeactivateGameFeaturePlugin(PluginURL.GetValue(), FGameFeaturePluginLoadComplete())
```

<a id="sym-611426"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0502

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 616 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0502(const TArray<FString>& Args, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 616–621

```
615 Захват лямбды — []
617 Если (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar))
619   Вызывает UGameFeaturesSubsystem::Get().UnloadGameFeaturePlugin(PluginURL.GetValue())
```

<a id="sym-611427"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0602

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 628 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0602(const TArray<FString>& Args, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 628–633

```
627 Захват лямбды — []
629 Если (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar))
631   Вызывает UGameFeaturesSubsystem::Get().UnloadGameFeaturePlugin(PluginURL.GetValue(), true)
```

<a id="sym-611428"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0702

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 640 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0702(const TArray<FString>& Args, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 640–645

```
639 Захват лямбды — []
641 Если (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar))
643   Вызывает UGameFeaturesSubsystem::Get().ReleaseGameFeaturePlugin(PluginURL.GetValue())
```

<a id="sym-611429"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0802

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 652 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0802(const TArray<FString>& Args, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 652–657

```
651 Захват лямбды — []
653 Если (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar))
655   Вызывает UGameFeaturesSubsystem::Get().CancelGameFeatureStateChange(PluginURL.GetValue())
```

<a id="sym-611430"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0902

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 664 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0902(const TArray<FString>& Args, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 664–669

```
663 Захват лямбды — []
665 Если (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar))
667   Вызывает UGameFeaturesSubsystem::Get().TerminateGameFeaturePlugin(PluginURL.GetValue())
```

<a id="sym-611431"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0a02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 677 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0a02(const TArray<FString>& Args, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 677–682

```
676 Захват лямбды — []
678 Если (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar))
680   Вызывает UGameFeaturesSubsystem::Get().SetPluginDebugStateEnabled(PluginURL.GetValue(), true)
```

<a id="sym-611432"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0b02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 689 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0b02(const TArray<FString>& Args, UWorld*, FOutputDevice& Ar)
```

Лямбда AST · строки 689–694

```
688 Захват лямбды — []
690 Если (TOptional<FString> PluginURL = UE::GameFeatures::GetPluginUrlForConsoleCommand(Args, Ar))
692   Вызывает UGameFeaturesSubsystem::Get().SetPluginDebugStateEnabled(PluginURL.GetValue(), false)
```

<a id="sym-611433"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0c02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 709 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0c02(const TArray<FString>& Args)
```

Лямбда AST · строки 709–712

```
708 Захват лямбды — [&Tracker = PackageLoadTracker]
710 Объявляет — bool bShowUntracked = Args.Contains(TEXT("-ShowUntracked"));
711 Вызывает Tracker->PrintLoadStats(bShowUntracked)
```

<a id="sym-611434"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0d02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 719 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0d02(const IPlugin& Plugin)
```

Лямбда AST · строки 719–719

```
719 Захват лямбды — [this]
719 Вызывает PruneCachedGameFeaturePluginDetails(/* doesnt use URL */ FString(""), Plugin.GetDescriptorFileName())
```

<a id="sym-611435"></a>

## UGameFeaturesSubsystem::Initialize::__anonfd85459c0e02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 720 · function

```
UGameFeaturesSubsystem::Initialize::__anonfd85459c0e02(IPlugin& Plugin)
```

Лямбда AST · строки 720–720

```
720 Захват лямбды — [this]
720 Вызывает PruneCachedGameFeaturePluginDetails(/* doesnt use URL */ FString(""), Plugin.GetDescriptorFileName())
```

<a id="sym-611436"></a>

## UGameFeaturesSubsystem::Deinitialize

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 727 · function

```
void UGameFeaturesSubsystem::Deinitialize()
```

AST · строки 727–773

```
729 Вызывает UE_LOGF(LogGameFeatures, Log, "Shutting down game features subsystem")
730 Вызывает IPluginManager::Get().GetExplanationForUnavailablePackageWithPluginInfoDelegate().Remove(GetExplanationForUnavailablePackageDelegateHandle)
731 Вызывает GetExplanationForUnavailablePackageDelegateHandle.Reset()
733 Если ((GameSpecificPolicies != nullptr) && bInitializedPolicyManager)
735   Вызывает GameSpecificPolicies->ShutdownGameFeatureManager()
737 Записывает в GameSpecificPolicies значение nullptr
738 Записывает в bInitializedPolicyManager значение false
740 Если (TickHandle.IsValid())
742   Вызывает FTSTicker::RemoveTicker(MoveTemp(TickHandle))
743   Вызывает TickHandle.Reset()
746 Ветка препроцессора — #if WITH_EDITOR
747   Вызывает GameFeatureDataExternalAssetsPathCache.Reset()
752 Перебор — for (TPair<int64, TObjectPtr<UGameFeaturePluginStateMachine>>& Pair : GameFeaturePluginStateMachines)
754   Если (Pair.Value)
756     Перебор — for (TUniquePtr<FGameFeaturePluginState>& Ptr : Pair.Value->AllStates)
758       Вызывает Ptr.Reset()
763 Перебор — for (TObjectPtr<UGameFeaturePluginStateMachine> Terminal : TerminalGameFeaturePluginStateMachines)
765   Если (Terminal)
767     Перебор — for (TUniquePtr<FGameFeaturePluginState>& Ptr : Terminal->AllStates)
769       Вызывает Ptr.Reset()
```

<a id="sym-611437"></a>

## UGameFeaturesSubsystem::OnAssetManagerCreated

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 775 · function

```
void UGameFeaturesSubsystem::OnAssetManagerCreated()
```

AST · строки 775–800

```
777 Вызывает check(!bInitializedPolicyManager && (GameSpecificPolicies != nullptr))
780 Объявляет — FPrimaryAssetId DummyGameFeatureDataAssetId(UGameFeatureData::StaticClass()->GetFName(), NAME_None);
781 Объявляет — FPrimaryAssetRules GameDataRules = UAssetManager::Get().GetPrimaryAssetRules(DummyGameFeatureDataAssetId);
782 Если (GameDataRules.IsDefault())
784   Объявляет — const bool bHasProject = FApp::HasProjectName();
785   Вызывает UE_CLOGF(bHasProject, LogGameFeatures, Error, "Asset manager settings do not include a rule for assets of type %ls, which is required for game feature plugins to function", *UGameFeatureData::StaticClass()->GetName())
789 Вызывает OnGameFeaturePolicyPreInit.Broadcast()
792 Вызывает UE_LOGF(LogGameFeatures, Verbose, "Initializing game features policy (type %ls)", *GameSpecificPolicies->GetClass()->GetName())
793 Записывает в bInitializedPolicyManager значение true
794 Вызывает GameSpecificPolicies->InitGameFeatureManager()
796 Вызывает LoadAllBuiltInGameFeaturePluginDetails()
799 Вызывает OnGameFeaturePolicyPostInit.Broadcast()
```

<a id="sym-611438"></a>

## UGameFeaturesSubsystem::LoadAllBuiltInGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 802 · function

```
void UGameFeaturesSubsystem::LoadAllBuiltInGameFeaturePluginDetails(bool bForce)
```

AST · строки 802–837

```
805 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UGameFeaturesSubsystem::LoadAllBuiltInGameFeaturePluginDetails")
806 Если (bLoadedBuiltInDetails && !bForce)
808   Завершает вызов без значения
810 Записывает в bLoadedBuiltInDetails значение true
811 Объявляет — TArray<TSharedRef<IPlugin>> BuiltinPlugins = GetInternalEnabledPlugins();
812 Объявляет — TArray<UE::Tasks::TTask<TSharedPtr<const FGameFeaturePluginDetails>>> Tasks;
813 Вызывает Tasks.Reserve(BuiltinPlugins.Num())
814 Вызывает Tasks.AddDefaulted(BuiltinPlugins.Num())
816 Объявляет — EParallelForFlags Flags = EParallelForFlags::ForceSingleThread;
818 Если (WITH_EDITOR || FPluginDescriptor::CustomPluginDescriptorReaderDelegate.IsBound())
821   Записывает в Flags значение EParallelForFlags::ForceSingleThread
823 Вызывает ParallelFor(BuiltinPlugins.Num(), [&BuiltinPlugins, &Tasks, this](int32 PluginIndex) { const FString& DescriptorFilename = BuiltinPlugins[PluginIndex]->GetDescriptorFileName(); if (DescriptorFilename.IsEmpty() || !GetDefault<UGameFeaturesSubsystemSettings>()->IsValidGameFeaturePlugin(DescriptorFilename)) { Tasks[PluginIndex] = UE::Tasks::MakeCompletedTask<TSharedPtr<const FGameFeaturePluginDetails>>(); } else { Tasks[PluginIndex] = LoadGameFeaturePluginDetailsAsync(DescriptorFilename); } }, Flags)
836 Вызывает UE::Tasks::Wait(Tasks)
```

<a id="sym-611439"></a>

## UGameFeaturesSubsystem::LoadAllBuiltInGameFeaturePluginDetails::__anonfd85459c0f02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 824 · function

```
UGameFeaturesSubsystem::LoadAllBuiltInGameFeaturePluginDetails::__anonfd85459c0f02(int32 PluginIndex)
```

Лямбда AST · строки 824–834

```
823 Захват лямбды — [&BuiltinPlugins, &Tasks, this]
825 Объявляет — const FString& DescriptorFilename = BuiltinPlugins[PluginIndex]->GetDescriptorFileName();
826 Если (DescriptorFilename.IsEmpty() || !GetDefault<UGameFeaturesSubsystemSettings>()->IsValidGameFeaturePlugin(DescriptorFilename))
828   Записывает в Tasks[PluginIndex] значение UE::Tasks::MakeCompletedTask<TSharedPtr<const FGameFeaturePluginDetails>>()
830 Иначе
832   Записывает в Tasks[PluginIndex] значение LoadGameFeaturePluginDetailsAsync(DescriptorFilename)
```

<a id="sym-611440"></a>

## UGameFeaturesSubsystem::IsPluginAllowed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 839 · function

```
bool UGameFeaturesSubsystem::IsPluginAllowed(const FString & PluginURL,FString * OutReason) const
```

AST · строки 839–843

```
841 Вызывает ensureMsgf(bInitializedPolicyManager, TEXT("Attemting to load plugin [%s] before GameFeaturesSubsystem is ready!"), *PluginURL)
842 Возвращает bInitializedPolicyManager && GameSpecificPolicies->IsPluginAllowed(PluginURL, OutReason)
```

<a id="sym-611441"></a>

## UGameFeaturesSubsystem::LoadGameFeatureData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 845 · function

```
TSharedPtr<FStreamableHandle> UGameFeaturesSubsystem::LoadGameFeatureData(const FString & GameFeatureToLoad,bool bStartStalled)
```

AST · строки 845–854

```
847 Возвращает UAssetManager::Get().GetStreamableManager().RequestAsyncLoad( FSoftObjectPath(GameFeatureToLoad), FStreamableDelegate(), FStreamableManager::DefaultAsyncLoadPriority, false, bStartStalled, TEXT("LoadGameFeatureData"))
```

<a id="sym-611442"></a>

## UGameFeaturesSubsystem::UnloadGameFeatureData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 856 · function

```
void UGameFeaturesSubsystem::UnloadGameFeatureData(const UGameFeatureData * GameFeatureToUnload)
```

AST · строки 856–860

```
858 Объявляет — UAssetManager& LocalAssetManager = UAssetManager::Get();
859 Вызывает LocalAssetManager.UnloadPrimaryAsset(GameFeatureToUnload->GetPrimaryAssetId())
```

<a id="sym-611443"></a>

## UGameFeaturesSubsystem::AddGameFeatureToAssetManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 862 · function

```
void UGameFeaturesSubsystem::AddGameFeatureToAssetManager(const UGameFeatureData * GameFeatureToAdd,const FString & PluginName,TArray<FName> & OutNewPrimaryAssetTypes)
```

AST · строки 862–934

```
864 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_AddToAssetManager)
865 Вызывает check(GameFeatureToAdd)
866 Объявляет — FString PluginRootPath = TEXT("/") + PluginName + TEXT("/");
867 Объявляет — UAssetManager& LocalAssetManager = UAssetManager::Get();
868 Объявляет — IAssetRegistry& LocalAssetRegistry = LocalAssetManager.GetAssetRegistry();
870 Вызывает LocalAssetManager.PushBulkScanning()
873 Ветка препроцессора — #if WITH_EDITOR
875   Вызывает LocalAssetManager.RegisterSpecificPrimaryAsset(GameFeatureToAdd->GetPrimaryAssetId(), FAssetData(GameFeatureToAdd))
876   Ветка препроцессора — #else
878     Вызывает LocalAssetManager.RegisterSpecificPrimaryAsset(GameFeatureToAdd->GetPrimaryAssetId(), LocalAssetRegistry.GetAssetByObjectPath(FSoftObjectPath(GameFeatureToAdd), true))
888 Объявляет — const bool bForceSynchronousScan = !LocalAssetRegistry.IsGathering();
890 Перебор — for (FPrimaryAssetTypeInfo TypeInfo : GameFeatureToAdd->GetPrimaryAssetTypesToScan())
892   Перебор — for (FDirectoryPath& Path : TypeInfo.GetDirectories())
895     Вызывает FixPluginPackagePath(Path.Path, PluginRootPath, false)
899   Если (!LocalAssetManager.ShouldScanPrimaryAssetType(TypeInfo))
901     Переходит к следующей итерации — continue;
904   Объявляет — FPrimaryAssetTypeInfo ExistingAssetTypeInfo;
905   Объявляет — const bool bAlreadyExisted = LocalAssetManager.GetPrimaryAssetTypeInfo(FPrimaryAssetType(TypeInfo.PrimaryAssetType), /*out*/ ExistingAssetTypeInfo);
906   Вызывает LocalAssetManager.ScanPathsForPrimaryAssets(TypeInfo.PrimaryAssetType, TypeInfo.AssetScanPaths, TypeInfo.AssetBaseClassLoaded, TypeInfo.bHasBlueprintClasses, TypeInfo.bIsEditorOnly, bForceSynchronousScan)
908   Если (!bAlreadyExisted)
910     Вызывает OutNewPrimaryAssetTypes.Add(TypeInfo.PrimaryAssetType)
913     Объявляет — const FPrimaryAssetTypeInfo* ConfigTypeInfo = LocalAssetManager.GetSettings().PrimaryAssetTypesToScan.FindByPredicate([&TypeInfo](const FPrimaryAssetTypeInfo& PATI) -> bool { return PATI.PrimaryAssetType == TypeInfo.PrimaryAssetType; });
914     Если (ConfigTypeInfo)
916       Вызывает LocalAssetManager.SetPrimaryAssetTypeRules(TypeInfo.PrimaryAssetType, ConfigTypeInfo->Rules)
918     Иначе
920       Вызывает LocalAssetManager.SetPrimaryAssetTypeRules(TypeInfo.PrimaryAssetType, TypeInfo.Rules)
924 Вызывает LocalAssetManager.PopBulkScanning()
926 Объявляет — const UAssetManagerSettings& Settings = LocalAssetManager.GetSettings();
927 Перебор — for (const FPrimaryAssetRulesCustomOverride& Override : Settings.CustomPrimaryAssetRules)
929   Если (Override.FilterDirectory.Path.StartsWith(PluginRootPath))
931     Вызывает LocalAssetManager.ApplyCustomPrimaryAssetRulesOverride(Override)
```

<a id="sym-611444"></a>

## UGameFeaturesSubsystem::AddGameFeatureToAssetManager::__anonfd85459c1002

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 913 · function

```
bool UGameFeaturesSubsystem::AddGameFeatureToAssetManager::__anonfd85459c1002(const FPrimaryAssetTypeInfo& PATI)
```

Лямбда AST · строки 913–913

```
913 Захват лямбды — [&TypeInfo]
913 Возвращает PATI.PrimaryAssetType == TypeInfo.PrimaryAssetType
```

<a id="sym-611445"></a>

## UGameFeaturesSubsystem::RemoveGameFeatureFromAssetManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 936 · function

```
void UGameFeaturesSubsystem::RemoveGameFeatureFromAssetManager(const UGameFeatureData * GameFeatureToRemove,const FString & PluginName,const TArray<FName> & AddedPrimaryAssetTypes)
```

AST · строки 936–969

```
938 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_RemoveFromAssetManager)
939 Вызывает check(GameFeatureToRemove)
940 Объявляет — FString PluginRootPath = TEXT("/") + PluginName + TEXT("/");
941 Объявляет — UAssetManager& LocalAssetManager = UAssetManager::Get();
944 Перебор — for (FPrimaryAssetTypeInfo TypeInfo : GameFeatureToRemove->GetPrimaryAssetTypesToScan())
946   Перебор — for (FDirectoryPath& Path : TypeInfo.GetDirectories())
948     Вызывает FixPluginPackagePath(Path.Path, PluginRootPath, false)
952   Если (!LocalAssetManager.ShouldScanPrimaryAssetType(TypeInfo))
954     Переходит к следующей итерации — continue;
957   Если (AddedPrimaryAssetTypes.Contains(TypeInfo.PrimaryAssetType))
959     Вызывает LocalAssetManager.RemovePrimaryAssetType(TypeInfo.PrimaryAssetType)
960     Переходит к следующей итерации — continue;
963   Вызывает LocalAssetManager.RemoveScanPathsForPrimaryAssets(TypeInfo.PrimaryAssetType, TypeInfo.AssetScanPaths, TypeInfo.AssetBaseClassLoaded, TypeInfo.bHasBlueprintClasses, TypeInfo.bIsEditorOnly)
964   Если (UE::GameFeatures::bUnloadPrimaryAssetsOnUnregister)
966     Вызывает LocalAssetManager.RemovePrimaryAssetsForTypeInMountPoint(TypeInfo.PrimaryAssetType, PluginRootPath)
```

<a id="sym-611446"></a>

## UGameFeaturesSubsystem::ForEachGameFeature

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 971 · function

```
void UGameFeaturesSubsystem::ForEachGameFeature(TFunctionRef<void (FGameFeatureInfo &&)> Visitor) const
```

AST · строки 971–981

```
973 Цикл — for (auto StateMachineIt = GameFeaturePluginStateMachines.CreateConstIterator(); StateMachineIt; ++StateMachineIt)
975   Если (UGameFeaturePluginStateMachine* GFSM = StateMachineIt.Value())
977     Объявляет — FGameFeatureInfo GameFeatureInfo = { GetPluginName(GFSM), GetPluginURL(GFSM), WasLoadedAsBuiltIn(GFSM), GetCurrentState(GFSM) };
978     Вызывает Visitor(MoveTemp(GameFeatureInfo))
```

<a id="sym-611447"></a>

## UGameFeaturesSubsystem::AddObserver

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 983 · function

```
void UGameFeaturesSubsystem::AddObserver(UObject * Observer)
```

Передаёт управление AddObserver с аргументами Observer, EObserverPluginStateUpdateMode::CurrentAndFuture. Сам вызов записан как отдельная инструкция.

AST · строки 983–987

```
986 Вызывает AddObserver(Observer, EObserverPluginStateUpdateMode::CurrentAndFuture)
```

<a id="sym-611448"></a>

## UGameFeaturesSubsystem::AddObserver

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 989 · function

```
void UGameFeaturesSubsystem::AddObserver(UObject * Observer,EObserverPluginStateUpdateMode UpdateMode)
```

AST · строки 989–1028

```
991 Вызывает QUICK_SCOPE_CYCLE_COUNTER(UGameFeaturesSubsystem_AddObserver)
993 Вызывает check(Observer)
994 Объявляет — IGameFeatureStateChangeObserver* Interface = Cast<IGameFeatureStateChangeObserver>(Observer);
995 Если (ensureAlwaysMsgf(Interface != nullptr, TEXT("Observers must implement the IGameFeatureStateChangeObserver interface.")))
997   Вызывает Observers.AddUnique(Observer)
999   Если (UpdateMode == EObserverPluginStateUpdateMode::CurrentAndFuture)
1002     Цикл — for (auto StateMachineIt = GameFeaturePluginStateMachines.CreateConstIterator(); StateMachineIt; ++StateMachineIt)
1004       Если (UGameFeaturePluginStateMachine* GFSM = StateMachineIt.Value())
1006         Если (const UGameFeatureData* GameFeatureData = GetGameFeatureDataForRegisteredPlugin(GFSM, false))
1008           Объявляет — const FString& PluginName = GetPluginName(GFSM);
1009           Объявляет — const FString& PluginURL = GetPluginURL(GFSM);
1011           Вызывает Interface->OnGameFeatureRegistering(GameFeatureData, PluginName, PluginURL)
1013           Если (GetCurrentState(GFSM) >= EGameFeaturePluginState::Loaded)
1015             Вызывает Interface->OnGameFeatureLoading(GameFeatureData, PluginURL)
1018           Если (GetCurrentState(GFSM) >= EGameFeaturePluginState::Active)
1020             Вызывает Interface->OnGameFeatureActivating(GameFeatureData, PluginURL)
1021             Вызывает Interface->OnGameFeatureActivated(GameFeatureData, PluginURL)
```

<a id="sym-611449"></a>

## UGameFeaturesSubsystem::RemoveObserver

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1030 · function

```
void UGameFeaturesSubsystem::RemoveObserver(UObject * Observer)
```

AST · строки 1030–1034

```
1032 Вызывает check(Observer)
1033 Вызывает Observers.RemoveSingleSwap(Observer)
```

<a id="sym-611450"></a>

## UGameFeaturesSubsystem::GetPluginURL_FileProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1036 · function

```
FString UGameFeaturesSubsystem::GetPluginURL_FileProtocol(const FString & PluginDescriptorPath)
```

AST · строки 1036–1039

```
1038 Возвращает UE::GameFeatures::GameFeaturePluginProtocolPrefix(EGameFeaturePluginProtocol::File) + PluginDescriptorPath
```

<a id="sym-611451"></a>

## UGameFeaturesSubsystem::GetPluginURL_FileProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1041 · function

```
FString UGameFeaturesSubsystem::GetPluginURL_FileProtocol(const FString & PluginDescriptorPath,TArrayView<const TPair<FString,FString>> AdditionalOptions)
```

AST · строки 1041–1056

```
1043 Объявляет — FString Path;
1044 Обновляет Path операцией += с UE::GameFeatures::GameFeaturePluginProtocolPrefix(EGameFeaturePluginProtocol::File)
1045 Обновляет Path операцией += с PluginDescriptorPath
1046 Если (AdditionalOptions.Num() > 0)
1048   Обновляет Path операцией += с UE::GameFeatures::PluginURLStructureInfo::OptionSeperator
1049   Обновляет Path операцией += с FString::JoinBy(AdditionalOptions, UE::GameFeatures::PluginURLStructureInfo::OptionSeperator, [](const TPair<FString, FString>& OptionPair) { return OptionPair.Key + UE::GameFeatures::PluginURLStructureInfo::OptionAssignOperator + OptionPair.Value; })
1055 Возвращает Path
```

<a id="sym-611452"></a>

## UGameFeaturesSubsystem::GetPluginURL_FileProtocol::__anonfd85459c1102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1051 · function

```
UGameFeaturesSubsystem::GetPluginURL_FileProtocol::__anonfd85459c1102(const TPair<FString, FString>& OptionPair)
```

Лямбда AST · строки 1051–1053

```
1050 Захват лямбды — []
1052 Возвращает OptionPair.Key + UE::GameFeatures::PluginURLStructureInfo::OptionAssignOperator + OptionPair.Value
```

<a id="sym-611453"></a>

## UGameFeaturesSubsystem::GetPluginFilename_FileProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1058 · function

```
FString UGameFeaturesSubsystem::GetPluginFilename_FileProtocol(const FString & PluginUrlFileProtocol)
```

AST · строки 1058–1068

```
1060 Объявляет — const TCHAR* Prefix = UE::GameFeatures::GameFeaturePluginProtocolPrefix(EGameFeaturePluginProtocol::File);
1061 Объявляет — FStringView PrefixView(Prefix);
1062 Объявляет — FString Result;
1063 Если (ensureAlwaysMsgf(PluginUrlFileProtocol.StartsWith(Prefix), TEXT("Unexpected protocol for %s"), *PluginUrlFileProtocol))
1065   Записывает в Result значение PluginUrlFileProtocol.RightChop(PrefixView.Len())
1067 Возвращает Result
```

<a id="sym-611454"></a>

## UGameFeaturesSubsystem::GetExplanationForUnavailablePackage

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1070 · function

```
void UGameFeaturesSubsystem::GetExplanationForUnavailablePackage(const FString & UnavailablePackage,IPlugin * PluginIfFound,FStringBuilderBase & InOutExplanation)
```

AST · строки 1070–1089

```
1072 Ветка препроцессора — #if WITH_EDITOR
1073   Если (PluginIfFound)
1075     Если (FString* Explanation = UnmountedPluginNameToExplanation.Find(PluginIfFound->GetName()))
1077       Вызывает InOutExplanation.Appendf(TEXT("\nUGameFeaturesSubsystem: Explanation for not mounting plugin %s: %s"), *PluginIfFound->GetFriendlyName(), **Explanation)
1080   Иначе
1082     Объявляет — FString ContentDirName = FPackageName::SplitPackageNameRoot(UnavailablePackage, nullptr).GetData();
1083     Если (FString* Explanation = UnmountedPluginNameToExplanation.Find(ContentDirName))
1085       Вызывает InOutExplanation.Appendf(TEXT("\nUGameFeaturesSubsystem: Explanation for not mounting plugin %s: %s"), *ContentDirName, **Explanation)
```

<a id="sym-611455"></a>

## GetPluginURL_InstallBundleProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1091 · function

```
FString GetPluginURL_InstallBundleProtocol(const FString & PluginName,const FInstallBundlePluginProtocolMetaData & ProtocolMetadata,TArrayView<const TPair<FString,FString>> AdditionalOptions={})
```

AST · строки 1091–1109

```
1093 Вызывает ensure(ProtocolMetadata.InstallBundles.Num() > 0)
1094 Объявляет — FString Path;
1095 Обновляет Path операцией += с UE::GameFeatures::GameFeaturePluginProtocolPrefix(EGameFeaturePluginProtocol::InstallBundle)
1096 Обновляет Path операцией += с PluginName
1097 Обновляет Path операцией += с ProtocolMetadata.ToString()
1098 Если (AdditionalOptions.Num() > 0)
1100   Обновляет Path операцией += с UE::GameFeatures::PluginURLStructureInfo::OptionSeperator
1101   Обновляет Path операцией += с FString::JoinBy(AdditionalOptions, UE::GameFeatures::PluginURLStructureInfo::OptionSeperator, [](const TPair<FString, FString>& OptionPair) { return OptionPair.Key + UE::GameFeatures::PluginURLStructureInfo::OptionAssignOperator + OptionPair.Value; })
1108 Возвращает Path
```

<a id="sym-611456"></a>

## GetPluginURL_InstallBundleProtocol::__anonfd85459c1202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1103 · function

```
GetPluginURL_InstallBundleProtocol::__anonfd85459c1202(const TPair<FString, FString>& OptionPair)
```

Лямбда AST · строки 1103–1105

```
1102 Захват лямбды — []
1104 Возвращает OptionPair.Key + UE::GameFeatures::PluginURLStructureInfo::OptionAssignOperator + OptionPair.Value
```

<a id="sym-611457"></a>

## UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1111 · function

```
FString UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(const FString & PluginName,TArrayView<const FString> BundleNames)
```

AST · строки 1111–1119

```
1113 Объявляет — FInstallBundlePluginProtocolMetaData ProtocolMetadata;
1114 Перебор — for (const FString& BundleName : BundleNames)
1116   Вызывает ProtocolMetadata.InstallBundles.Emplace(BundleName)
1118 Возвращает ::GetPluginURL_InstallBundleProtocol(PluginName, ProtocolMetadata)
```

<a id="sym-611458"></a>

## UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1121 · function

```
FString UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(const FString & PluginName,const FString & BundleName)
```

AST · строки 1121–1124

```
1123 Возвращает GetPluginURL_InstallBundleProtocol(PluginName, MakeArrayView(&BundleName, 1))
```

<a id="sym-611459"></a>

## UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1126 · function

```
FString UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(const FString & PluginName,const TArrayView<const FName> BundleNames)
```

AST · строки 1126–1129

```
1128 Возвращает GetPluginURL_InstallBundleProtocol(PluginName, BundleNames, TArrayView<const TPair<FString, FString>>())
```

<a id="sym-611460"></a>

## UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1131 · function

```
FString UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(const FString & PluginName,FName BundleName)
```

AST · строки 1131–1134

```
1133 Возвращает GetPluginURL_InstallBundleProtocol(PluginName, MakeArrayView(&BundleName, 1))
```

<a id="sym-611461"></a>

## UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1136 · function

```
FString UGameFeaturesSubsystem::GetPluginURL_InstallBundleProtocol(const FString & PluginName,TArrayView<const FName> BundleNames,TArrayView<const TPair<FString,FString>> AdditionalOptions)
```

AST · строки 1136–1141

```
1138 Объявляет — FInstallBundlePluginProtocolMetaData ProtocolMetadata;
1139 Вызывает ProtocolMetadata.InstallBundles.Append(BundleNames.GetData(), BundleNames.Num())
1140 Возвращает ::GetPluginURL_InstallBundleProtocol(PluginName, ProtocolMetadata, AdditionalOptions)
```

<a id="sym-611462"></a>

## UGameFeaturesSubsystem::GetPluginURLProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1143 · function

```
EGameFeaturePluginProtocol UGameFeaturesSubsystem::GetPluginURLProtocol(FStringView PluginURL)
```

AST · строки 1143–1153

```
1145 Перебор — for (EGameFeaturePluginProtocol Protocol : TEnumRange<EGameFeaturePluginProtocol>())
1147   Если (UGameFeaturesSubsystem::IsPluginURLProtocol(PluginURL, Protocol))
1149     Возвращает Protocol
1152 Возвращает EGameFeaturePluginProtocol::Unknown
```

<a id="sym-611463"></a>

## UGameFeaturesSubsystem::IsPluginURLProtocol

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1155 · function

```
bool UGameFeaturesSubsystem::IsPluginURLProtocol(FStringView PluginURL,EGameFeaturePluginProtocol PluginProtocol)
```

AST · строки 1155–1158

```
1157 Возвращает PluginURL.StartsWith(UE::GameFeatures::GameFeaturePluginProtocolPrefix(PluginProtocol))
```

<a id="sym-611464"></a>

## UGameFeaturesSubsystem::ParsePluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1160 · function

```
bool UGameFeaturesSubsystem::ParsePluginURL(FStringView PluginURL,EGameFeaturePluginProtocol * OutProtocol,FStringView * OutPath,FStringView * OutOptions)
```

AST · строки 1160–1207

```
1162 Объявляет — FStringView Path;
1163 Объявляет — FStringView Options;
1164 Объявляет — EGameFeaturePluginProtocol PluginProtocol = UGameFeaturesSubsystem::GetPluginURLProtocol(PluginURL);
1166 Если (ensureAlwaysMsgf(PluginProtocol != EGameFeaturePluginProtocol::Unknown && PluginProtocol != EGameFeaturePluginProtocol::Count, TEXT("Invalid PluginProtocol in PluginURL %.*s"), PluginURL.Len(), PluginURL.GetData()))
1169   Объявляет — int32 PluginProtocolLen = FCString::Strlen(UE::GameFeatures::GameFeaturePluginProtocolPrefix(PluginProtocol));
1170   Объявляет — int32 FirstOptionIndex = UE::String::FindFirst(PluginURL, UE::GameFeatures::PluginURLStructureInfo::OptionSeperator, ESearchCase::IgnoreCase);
1173   Если (FirstOptionIndex == INDEX_NONE)
1175     Записывает в Path значение PluginURL.RightChop(PluginProtocolLen)
1178   Иначе
1180     Объявляет — const int32 IdentifierCharCount = (FirstOptionIndex - PluginProtocolLen);
1181     Записывает в Path значение PluginURL.Mid(PluginProtocolLen, IdentifierCharCount)
1182     Записывает в Options значение PluginURL.RightChop(FirstOptionIndex)
1185   Если (ensureAlwaysMsgf(Path.EndsWith(TEXTVIEW(".uplugin")), TEXT("Invalid path in PluginURL %.*s"), PluginURL.Len(), PluginURL.GetData()))
1187     Если (OutProtocol)
1189       Записывает в *OutProtocol значение PluginProtocol
1192     Если (OutPath)
1194       Записывает в *OutPath значение Path
1197     Если (OutOptions)
1199       Записывает в *OutOptions значение Options
1202     Возвращает true
1206 Возвращает false
```

<a id="sym-611465"></a>

## GameFeaturesSubsystem::SplitOption

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1211 · function

```
bool GameFeaturesSubsystem::SplitOption(FStringView OptionPair,FStringView & OutOptionName,FStringView & OutOptionValue)
```

AST · строки 1211–1239

```
1213 Объявляет — int32 TokenCount = 0;
1214 Объявляет — FStringView OptionName;
1215 Объявляет — FStringView OptionValue;
1216 Вызывает UE::String::ParseTokens(OptionPair, UE::GameFeatures::PluginURLStructureInfo::OptionAssignOperator, [&TokenCount, &OptionName, &OptionValue](FStringView Token) { ++TokenCount; switch (TokenCount) { case 1: OptionName = Token; break; case 2: OptionValue = Token; break; } })
1231 Объявляет — const bool bSuccess = TokenCount == 2;
1232 Если (bSuccess)
1234   Записывает в OutOptionName значение OptionName
1235   Записывает в OutOptionValue значение OptionValue
1238 Возвращает bSuccess
```

<a id="sym-611466"></a>

## GameFeaturesSubsystem::SplitOption::__anonfd85459c1302

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1218 · function

```
GameFeaturesSubsystem::SplitOption::__anonfd85459c1302(FStringView Token)
```

Лямбда AST · строки 1218–1229

```
1217 Захват лямбды — [&TokenCount, &OptionName, &OptionValue]
1219 Операция — ++TokenCount
1220 Выбор ветви — switch (TokenCount)
1222   Ветка 1
1223     Записывает в OptionName значение Token
1224     Выходит из ближайшего цикла или switch — break;
1225   Ветка 2
1226     Записывает в OptionValue значение Token
1227     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-611467"></a>

## GameFeaturesSubsystem::ParsePluginURLOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1247 · function

```
bool GameFeaturesSubsystem::ParsePluginURLOptions(FStringView URLOptionsString,const FParsePluginURLOptionsFilter * OptionsFilter,TFunctionRef<void (EGameFeatureURLOptions Option,FStringView OptionString,FStringView OptionValue)> Output)
```

AST · строки 1247–1300

```
1250 Операция — enum class EParseState : uint8 { First, OK, Error }
1259 Объявляет — EParseState ParseState = EParseState::First;
1260 Вызывает UE::String::ParseTokens(URLOptionsString, UE::GameFeatures::PluginURLStructureInfo::OptionSeperator, [OptionsFilter, Output, &ParseState](FStringView Token) { if (ParseState == EParseState::Error) { return; } if (ParseState == EParseState::First) { ParseState = EParseState::OK; return; } FStringView OptionName; FStringView OptionValue; if (!GameFeaturesSubsystem::SplitOption(Token, OptionName, OptionValue)) { ParseState = EParseState::Error; return; } EGameFeatureURLOptions OptionEnum = EGameFeatureURLOptions::None; if (!OptionsFilter || OptionsFilter->OptionsFlags != EGameFeatureURLOptions::None) { LexFromString(OptionEnum, OptionName); } if (!OptionsFilter || EnumHasAnyFlags(OptionsFilter->OptionsFlags, OptionEnum) || OptionsFilter->AdditionalOptions.Contains(OptionName)) { UE::String::ParseTokens(OptionValue, UE::GameFeatures::PluginURLStructureInfo::OptionListSeperator, [Output, OptionEnum, OptionName](FStringView ListToken) { Output(OptionEnum, OptionName, ListToken); }); } })
1299 Возвращает ParseState == EParseState::OK
```

<a id="sym-611468"></a>

## GameFeaturesSubsystem::ParsePluginURLOptions::__anonfd85459c1402

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1262 · function

```
GameFeaturesSubsystem::ParsePluginURLOptions::__anonfd85459c1402(FStringView Token)
```

Лямбда AST · строки 1262–1297

```
1261 Захват лямбды — [OptionsFilter, Output, &ParseState]
1263 Если (ParseState == EParseState::Error)
1265   Завершает вызов без значения
1268 Если (ParseState == EParseState::First)
1270   Записывает в ParseState значение EParseState::OK
1271   Завершает вызов без значения
1274 Объявляет — FStringView OptionName;
1275 Объявляет — FStringView OptionValue;
1276 Если (!GameFeaturesSubsystem::SplitOption(Token, OptionName, OptionValue))
1278   Записывает в ParseState значение EParseState::Error
1279   Завершает вызов без значения
1282 Объявляет — EGameFeatureURLOptions OptionEnum = EGameFeatureURLOptions::None;
1284 Если (!OptionsFilter || OptionsFilter->OptionsFlags != EGameFeatureURLOptions::None)
1286   Вызывает LexFromString(OptionEnum, OptionName)
1289 Если (!OptionsFilter || EnumHasAnyFlags(OptionsFilter->OptionsFlags, OptionEnum) || OptionsFilter->AdditionalOptions.Contains(OptionName))
1291   Вызывает UE::String::ParseTokens(OptionValue, UE::GameFeatures::PluginURLStructureInfo::OptionListSeperator, [Output, OptionEnum, OptionName](FStringView ListToken) { Output(OptionEnum, OptionName, ListToken); })
```

<a id="sym-611469"></a>

## GameFeaturesSubsystem::ParsePluginURLOptions::__anonfd85459c1402::__anonfd85459c1502

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1293 · function

```
GameFeaturesSubsystem::ParsePluginURLOptions::__anonfd85459c1402::__anonfd85459c1502(FStringView ListToken)
```

Лямбда AST · строки 1293–1295

```
1292 Захват лямбды — [Output, OptionEnum, OptionName]
1294 Вызывает Output(OptionEnum, OptionName, ListToken)
```

<a id="sym-611470"></a>

## UGameFeaturesSubsystem::ParsePluginURLOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1303 · function

```
bool UGameFeaturesSubsystem::ParsePluginURLOptions(FStringView URLOptionsString,TFunctionRef<void (EGameFeatureURLOptions Option,FStringView OptionString,FStringView OptionValue)> Output)
```

Возвращает результат GameFeaturesSubsystem::ParsePluginURLOptions с аргументами URLOptionsString, nullptr, Output. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1303–1307

```
1306 Возвращает GameFeaturesSubsystem::ParsePluginURLOptions(URLOptionsString, nullptr, Output)
```

<a id="sym-611471"></a>

## UGameFeaturesSubsystem::ParsePluginURLOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1309 · function

```
bool UGameFeaturesSubsystem::ParsePluginURLOptions(FStringView URLOptionsString,EGameFeatureURLOptions OptionsFlags,TFunctionRef<void (EGameFeatureURLOptions Option,FStringView OptionString,FStringView OptionValue)> Output)
```

AST · строки 1309–1314

```
1312 Объявляет — const GameFeaturesSubsystem::FParsePluginURLOptionsFilter OptionsFilter{ OptionsFlags, {} };
1313 Возвращает GameFeaturesSubsystem::ParsePluginURLOptions(URLOptionsString, &OptionsFilter, Output)
```

<a id="sym-611472"></a>

## UGameFeaturesSubsystem::ParsePluginURLOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1316 · function

```
bool UGameFeaturesSubsystem::ParsePluginURLOptions(FStringView URLOptionsString,TConstArrayView<FStringView> AdditionalOptions,TFunctionRef<void (EGameFeatureURLOptions Option,FStringView OptionString,FStringView OptionValue)> Output)
```

AST · строки 1316–1321

```
1319 Объявляет — const GameFeaturesSubsystem::FParsePluginURLOptionsFilter OptionsFilter{ EGameFeatureURLOptions::None, AdditionalOptions };
1320 Возвращает GameFeaturesSubsystem::ParsePluginURLOptions(URLOptionsString, &OptionsFilter, Output)
```

<a id="sym-611473"></a>

## UGameFeaturesSubsystem::ParsePluginURLOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1323 · function

```
bool UGameFeaturesSubsystem::ParsePluginURLOptions(FStringView URLOptionsString,EGameFeatureURLOptions OptionsFlags,TConstArrayView<FStringView> AdditionalOptions,TFunctionRef<void (EGameFeatureURLOptions Option,FStringView OptionString,FStringView OptionValue)> Output)
```

AST · строки 1323–1328

```
1326 Объявляет — const GameFeaturesSubsystem::FParsePluginURLOptionsFilter OptionsFilter{ OptionsFlags, AdditionalOptions };
1327 Возвращает GameFeaturesSubsystem::ParsePluginURLOptions(URLOptionsString, &OptionsFilter, Output)
```

<a id="sym-611474"></a>

## UGameFeaturesSubsystem::OnGameFeatureTerminating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1330 · function

```
void UGameFeaturesSubsystem::OnGameFeatureTerminating(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 1330–1341

```
1332 Вызывает CallbackObservers(EObserverCallback::Terminating, PluginIdentifier, &PluginName)
1334 Если (!PluginName.IsEmpty())
1336   Объявляет — UE::TWriteScopeLock WriteLock(GameFeaturePluginNameToPathMapLock);
1339   Вызывает GameFeaturePluginNameToPathMap.Remove(TO_PLUGIN_STRING(PluginName))
```

<a id="sym-611475"></a>

## UGameFeaturesSubsystem::OnGameFeatureCheckingStatus

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1343 · function

```
void UGameFeaturesSubsystem::OnGameFeatureCheckingStatus(const FGameFeaturePluginIdentifier & PluginIdentifier)
```

Передаёт управление CallbackObservers с аргументами EObserverCallback::CheckingStatus, PluginIdentifier. Сам вызов записан как отдельная инструкция.

AST · строки 1343–1346

```
1345 Вызывает CallbackObservers(EObserverCallback::CheckingStatus, PluginIdentifier)
```

<a id="sym-611476"></a>

## UGameFeaturesSubsystem::OnGameFeatureStatusKnown

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1348 · function

```
void UGameFeaturesSubsystem::OnGameFeatureStatusKnown(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST с фрагментами · строки 1348–1359

```
1350 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FPluginString Name = TO_PLUGIN_STRING(PluginName);
1352 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Map plugin name to plugin URL UE::TWriteScopeLock WriteLock(GameFeaturePluginNameToPathMapLock);
1355 Если (ensure(!GameFeaturePluginNameToPathMap.Contains(Name)))
1357   Вызывает GameFeaturePluginNameToPathMap.Add(MoveTemp(Name), TO_PLUGIN_STRING(PluginIdentifier.GetFullPluginURL()))
```

<a id="sym-611477"></a>

## UGameFeaturesSubsystem::OnGameFeaturePredownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1361 · function

```
void UGameFeaturesSubsystem::OnGameFeaturePredownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

Передаёт управление CallbackObservers с аргументами EObserverCallback::Predownloading, PluginIdentifier, &PluginName. Сам вызов записан как отдельная инструкция.

AST · строки 1361–1364

```
1363 Вызывает CallbackObservers(EObserverCallback::Predownloading, PluginIdentifier, &PluginName)
```

<a id="sym-611478"></a>

## UGameFeaturesSubsystem::OnGameFeaturePostPredownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1366 · function

```
void UGameFeaturesSubsystem::OnGameFeaturePostPredownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

Передаёт управление CallbackObservers с аргументами EObserverCallback::PostPredownloading, PluginIdentifier, &PluginName. Сам вызов записан как отдельная инструкция.

AST · строки 1366–1369

```
1368 Вызывает CallbackObservers(EObserverCallback::PostPredownloading, PluginIdentifier, &PluginName)
```

<a id="sym-611479"></a>

## UGameFeaturesSubsystem::OnGameFeatureDownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1371 · function

```
void UGameFeaturesSubsystem::OnGameFeatureDownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

Передаёт управление CallbackObservers с аргументами EObserverCallback::Downloading, PluginIdentifier, &PluginName. Сам вызов записан как отдельная инструкция.

AST · строки 1371–1374

```
1373 Вызывает CallbackObservers(EObserverCallback::Downloading, PluginIdentifier, &PluginName)
```

<a id="sym-611480"></a>

## UGameFeaturesSubsystem::OnGameFeatureReleasing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1376 · function

```
void UGameFeaturesSubsystem::OnGameFeatureReleasing(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

Передаёт управление CallbackObservers с аргументами EObserverCallback::Releasing, PluginIdentifier, &PluginName. Сам вызов записан как отдельная инструкция.

AST · строки 1376–1379

```
1378 Вызывает CallbackObservers(EObserverCallback::Releasing, PluginIdentifier, &PluginName)
```

<a id="sym-611481"></a>

## UGameFeaturesSubsystem::OnGameFeaturePreMounting

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1381 · function

```
void UGameFeaturesSubsystem::OnGameFeaturePreMounting(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier,FGameFeaturePreMountingContext & Context)
```

Передаёт управление CallbackObservers с аргументами EObserverCallback::PreMounting, PluginIdentifier, &PluginName, /*GameFeatureData=*/nullptr, &Context. Сам вызов записан как отдельная инструкция.

AST · строки 1381–1384

```
1383 Вызывает CallbackObservers(EObserverCallback::PreMounting, PluginIdentifier, &PluginName, /*GameFeatureData=*/nullptr, &Context)
```

<a id="sym-611482"></a>

## UGameFeaturesSubsystem::OnGameFeaturePostMounting

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1386 · function

```
void UGameFeaturesSubsystem::OnGameFeaturePostMounting(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier,FGameFeaturePostMountingContext & Context)
```

Передаёт управление CallbackObservers с аргументами EObserverCallback::PostMounting, PluginIdentifier, &PluginName, /*GameFeatureData=*/nullptr, &Context. Сам вызов записан как отдельная инструкция.

AST · строки 1386–1389

```
1388 Вызывает CallbackObservers(EObserverCallback::PostMounting, PluginIdentifier, &PluginName, /*GameFeatureData=*/nullptr, &Context)
```

<a id="sym-611483"></a>

## UGameFeaturesSubsystem::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1391 · function

```
void UGameFeaturesSubsystem::OnGameFeatureRegistering(const UGameFeatureData * GameFeatureData,const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 1391–1402

```
1393 Вызывает CallbackObservers(EObserverCallback::Registering, PluginIdentifier, &PluginName, GameFeatureData)
1395 Перебор — for (UGameFeatureAction* Action : GameFeatureData->GetActions())
1397   Если (Action != nullptr)
1399     Вызывает Action->OnGameFeatureRegistering()
```

<a id="sym-611484"></a>

## UGameFeaturesSubsystem::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1404 · function

```
void UGameFeaturesSubsystem::OnGameFeatureUnregistering(const UGameFeatureData * GameFeatureData,const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST с фрагментами · строки 1404–1422

```
1406 Вызывает CallbackObservers(EObserverCallback::Unregistering, PluginIdentifier, &PluginName, GameFeatureData)
1408 Ветка препроцессора — #if !WITH_EDITOR
1409   Вызывает check(GameFeatureData)
1410   Ветка препроцессора — #else
1411     Если (GameFeatureData)
1411       Операция — 
1414 Перебор — for (UGameFeatureAction* Action : GameFeatureData->GetActions())
1416   Если (Action != nullptr)
1418     Вызывает Action->OnGameFeatureUnregistering()
```

<a id="sym-611485"></a>

## UGameFeaturesSubsystem::OnGameFeatureLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1424 · function

```
void UGameFeaturesSubsystem::OnGameFeatureLoading(const UGameFeatureData * GameFeatureData,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 1424–1435

```
1426 Вызывает CallbackObservers(EObserverCallback::Loading, PluginIdentifier, nullptr, GameFeatureData)
1428 Перебор — for (UGameFeatureAction* Action : GameFeatureData->GetActions())
1430   Если (Action != nullptr)
1432     Вызывает Action->OnGameFeatureLoading()
```

<a id="sym-611486"></a>

## UGameFeaturesSubsystem::OnGameFeatureUnloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1436 · function

```
void UGameFeaturesSubsystem::OnGameFeatureUnloading(const UGameFeatureData * GameFeatureData,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST с фрагментами · строки 1436–1454

```
1438 Вызывает CallbackObservers(EObserverCallback::Unloading, PluginIdentifier, nullptr, GameFeatureData)
1440 Ветка препроцессора — #if !WITH_EDITOR
1441   Вызывает check(GameFeatureData)
1442   Ветка препроцессора — #else
1443     Если (GameFeatureData)
1443       Операция — 
1446 Перебор — for (UGameFeatureAction* Action : GameFeatureData->GetActions())
1448   Если (Action != nullptr)
1450     Вызывает Action->OnGameFeatureUnloading()
```

<a id="sym-611487"></a>

## UGameFeaturesSubsystem::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1456 · function

```
void UGameFeaturesSubsystem::OnGameFeatureActivating(const UGameFeatureData * GameFeatureData,const FString & PluginName,FGameFeatureActivatingContext & Context,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 1456–1473

```
1459 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_OnActivating_CallbackObservers)
1460 Вызывает CallbackObservers(EObserverCallback::Activating, PluginIdentifier, &PluginName, GameFeatureData)
1464 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_OnActivating_CallbackActions)
1465 Перебор — for (UGameFeatureAction* Action : GameFeatureData->GetActions())
1467   Если (Action != nullptr)
1469     Вызывает Action->OnGameFeatureActivating(Context)
```

<a id="sym-611488"></a>

## UGameFeaturesSubsystem::OnGameFeatureActivated

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1475 · function

```
void UGameFeaturesSubsystem::OnGameFeatureActivated(const UGameFeatureData * GameFeatureData,const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 1475–1492

```
1478 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_OnActivated_CallbackObservers)
1479 Вызывает CallbackObservers(EObserverCallback::Activated, PluginIdentifier, &PluginName, GameFeatureData)
1483 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_OnActivated_CallbackActions)
1484 Перебор — for (UGameFeatureAction* Action : GameFeatureData->GetActions())
1486   Если (Action != nullptr)
1488     Вызывает Action->OnGameFeatureActivated()
```

<a id="sym-611489"></a>

## UGameFeaturesSubsystem::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1494 · function

```
void UGameFeaturesSubsystem::OnGameFeatureDeactivating(const UGameFeatureData * GameFeatureData,const FString & PluginName,FGameFeatureDeactivatingContext & Context,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST с фрагментами · строки 1494–1515

```
1496 Ветка препроцессора — #if !WITH_EDITOR
1497   Вызывает check(GameFeatureData)
1498   Ветка препроцессора — #else
1499     Если (GameFeatureData)
1499       Операция — 
1502 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_OnDeactivating_CallbackObservers)
1503 Вызывает CallbackObservers(EObserverCallback::Deactivating, PluginIdentifier, &PluginName, GameFeatureData, &Context)
1506 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_OnDeactivating_OnGameFeatureDeactivating)
1507 Перебор — for (UGameFeatureAction* Action : GameFeatureData->GetActions())
1509   Если (Action != nullptr)
1511     Вызывает Action->OnGameFeatureDeactivating(Context)
```

<a id="sym-611490"></a>

## UGameFeaturesSubsystem::OnGameFeaturePauseChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1517 · function

```
void UGameFeaturesSubsystem::OnGameFeaturePauseChange(const FGameFeaturePluginIdentifier & PluginIdentifier,const FString & PluginName,FGameFeaturePauseStateChangeContext & Context)
```

Передаёт управление CallbackObservers с аргументами EObserverCallback::PauseChanged, PluginIdentifier, &PluginName, nullptr, &Context. Сам вызов записан как отдельная инструкция.

AST · строки 1517–1520

```
1519 Вызывает CallbackObservers(EObserverCallback::PauseChanged, PluginIdentifier, &PluginName, nullptr, &Context)
```

<a id="sym-611491"></a>

## UGameFeaturesSubsystem::GetDataForStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1522 · function

```
const UGameFeatureData * UGameFeaturesSubsystem::GetDataForStateMachine(UGameFeaturePluginStateMachine * GFSM) const
```

Возвращает результат GetGameFeatureDataForActivePlugin с аргументами GFSM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1522–1525

```
1524 Возвращает GetGameFeatureDataForActivePlugin(GFSM)
```

<a id="sym-611492"></a>

## UGameFeaturesSubsystem::GetRegisteredDataForStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1527 · function

```
const UGameFeatureData * UGameFeaturesSubsystem::GetRegisteredDataForStateMachine(UGameFeaturePluginStateMachine * GFSM) const
```

Возвращает результат GetGameFeatureDataForRegisteredPlugin с аргументами GFSM. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1527–1530

```
1529 Возвращает GetGameFeatureDataForRegisteredPlugin(GFSM)
```

<a id="sym-611493"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1532 · function

```
void UGameFeaturesSubsystem::GetGameFeatureDataForActivePlugins(TArray<const UGameFeatureData * > & OutActivePluginFeatureDatas)
```

AST · строки 1532–1544

```
1534 Цикл — for (auto StateMachineIt = GameFeaturePluginStateMachines.CreateConstIterator(); StateMachineIt; ++StateMachineIt)
1536   Если (UGameFeaturePluginStateMachine* GFSM = StateMachineIt.Value())
1538     Если (const UGameFeatureData* GameFeatureData = GetGameFeatureDataForActivePlugin(GFSM))
1540       Вызывает OutActivePluginFeatureDatas.Add(GameFeatureData)
```

<a id="sym-611494"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForActivePluginByURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1546 · function

```
const UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForActivePluginByURL(const FString & PluginURL)
```

AST · строки 1546–1554

```
1548 Если (UGameFeaturePluginStateMachine* GFSM = FindGameFeaturePluginStateMachine(PluginURL))
1550   Возвращает GetGameFeatureDataForActivePlugin(GFSM)
1553 Возвращает nullptr
```

<a id="sym-611495"></a>

## UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPluginByURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1556 · function

```
const UGameFeatureData * UGameFeaturesSubsystem::GetGameFeatureDataForRegisteredPluginByURL(const FString & PluginURL,bool bCheckForRegistering)
```

AST · строки 1556–1564

```
1558 Если (UGameFeaturePluginStateMachine* GFSM = FindGameFeaturePluginStateMachine(PluginURL))
1560   Возвращает GetGameFeatureDataForRegisteredPlugin(GFSM, bCheckForRegistering)
1563 Возвращает nullptr
```

<a id="sym-611496"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginInErrorState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1566 · function

```
bool UGameFeaturesSubsystem::IsGameFeaturePluginInErrorState(const FString & PluginURL) const
```

AST · строки 1566–1573

```
1568 Если (const UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
1570   Возвращает IsInErrorState(StateMachine)
1572 Возвращает false
```

<a id="sym-611497"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginInstalled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1575 · function

```
bool UGameFeaturesSubsystem::IsGameFeaturePluginInstalled(const FString & PluginURL) const
```

AST · строки 1575–1582

```
1577 Если (const UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
1579   Возвращает GetCurrentState(StateMachine) >= EGameFeaturePluginState::Installed
1581 Возвращает false
```

<a id="sym-611498"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginMounted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1584 · function

```
bool UGameFeaturesSubsystem::IsGameFeaturePluginMounted(const FString & PluginURL) const
```

AST · строки 1584–1591

```
1586 Если (const UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
1588   Возвращает GetCurrentState(StateMachine) > EGameFeaturePluginState::Mounting
1590 Возвращает false
```

<a id="sym-611499"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginRegistered

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1593 · function

```
bool UGameFeaturesSubsystem::IsGameFeaturePluginRegistered(const FString & PluginURL,bool bCheckForRegistering) const
```

AST · строки 1593–1602

```
1595 Если (const UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
1597   Объявляет — const EGameFeaturePluginState CurrentState = GetCurrentState(StateMachine);
1599   Возвращает GetCurrentState(StateMachine) >= EGameFeaturePluginState::Registered || (bCheckForRegistering && CurrentState == EGameFeaturePluginState::Registering)
1601 Возвращает false
```

<a id="sym-611500"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginLoaded

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1604 · function

```
bool UGameFeaturesSubsystem::IsGameFeaturePluginLoaded(const FString & PluginURL) const
```

AST · строки 1604–1611

```
1606 Если (const UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
1608   Возвращает GetCurrentState(StateMachine) >= EGameFeaturePluginState::Loaded
1610 Возвращает false
```

<a id="sym-611501"></a>

## UGameFeaturesSubsystem::WasGameFeaturePluginLoadedAsBuiltIn

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1613 · function

```
bool UGameFeaturesSubsystem::WasGameFeaturePluginLoadedAsBuiltIn(const FString & PluginURL) const
```

AST · строки 1613–1620

```
1615 Если (const UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
1617   Возвращает WasLoadedAsBuiltIn(StateMachine)
1619 Возвращает false
```

<a id="sym-611502"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1622 · function

```
void UGameFeaturesSubsystem::LoadGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

AST · строки 1622–1625

```
1624 Вызывает LoadGameFeaturePlugin(PluginURL, FGameFeatureProtocolOptions(), CompleteDelegate)
```

<a id="sym-611503"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1627 · function

```
void UGameFeaturesSubsystem::LoadGameFeaturePlugin(const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

AST · строки 1627–1659

```
1629 Объявляет — const bool bIsPluginAllowed = IsPluginAllowed(PluginURL);
1630 Если (!bIsPluginAllowed)
1632   Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::PluginNotAllowed)))
1633   Завершает вызов без значения
1636 Объявляет — UGameFeaturePluginStateMachine* StateMachine = FindOrCreateGameFeaturePluginStateMachine(PluginURL, ProtocolOptions);
1638 Если (!IsRunning(StateMachine) && GetCurrentState(StateMachine) == EGameFeaturePluginState::Active)
1645   Вызывает CallbackObservers(EObserverCallback::Activating, GetPluginIdentifier(StateMachine), &GetPluginName(StateMachine), GetGameFeatureDataForActivePlugin(StateMachine))
1648 Если (ShouldUpdatePluginProtocolOptions(StateMachine, ProtocolOptions))
1650   Объявляет — const UE::GameFeatures::FResult Result = UpdateGameFeatureProtocolOptions(StateMachine, ProtocolOptions);
1651   Если (Result.HasError())
1653     Вызывает CompleteDelegate.ExecuteIfBound(Result)
1654     Завершает вызов без значения
1658 Вызывает ChangeGameFeatureDestination(StateMachine, ProtocolOptions, FGameFeaturePluginStateRange(EGameFeaturePluginState::Loaded, EGameFeaturePluginState::Active), CompleteDelegate)
```

<a id="sym-611504"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1661 · function

```
void UGameFeaturesSubsystem::LoadGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const FMultipleGameFeaturePluginsLoaded & CompleteDelegate)
```

AST · строки 1661–1714

```
1663 Операция — struct FLoadContext { TMap<FString, UE::GameFeatures::FResult> Results; FMultipleGameFeaturePluginsLoaded CompleteDelegate; int32 NumPluginsLoaded = 0; bool bPushedTagsBroadcast = false; FLoadContext() { if (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated()) { TagsManager->PushDeferOnGameplayTagTreeChangedBroadcast(); bPushedTagsBroadcast = true; } } ~FLoadContext() { if (bPushedTagsBroadcast) { if (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated()) { TagsManager->PopDeferOnGameplayTagTreeChangedBroadcast(); } } CompleteDelegate.ExecuteIfBound(Results); } }
1693 Объявляет — TSharedRef<FLoadContext> LoadContext = MakeShared<FLoadContext>();
1694 Записывает в LoadContext->CompleteDelegate значение CompleteDelegate
1696 Вызывает LoadContext->Results.Reserve(PluginURLs.Num())
1697 Перебор — for (const FString& PluginURL : PluginURLs)
1699   Вызывает LoadContext->Results.Add(PluginURL, MakeError("Pending"))
1702 Объявляет — const int32 NumPluginsToLoad = PluginURLs.Num();
1703 Вызывает UE_LOGF(LogGameFeatures, Log, "Loading %i GFPs", NumPluginsToLoad)
1705 Перебор — for (const FString& PluginURL : PluginURLs)
1707   Вызывает LoadGameFeaturePlugin(PluginURL, ProtocolOptions, FGameFeaturePluginChangeStateComplete::CreateLambda([LoadContext, PluginURL](const UE::GameFeatures::FResult& Result) { LoadContext->Results.Add(PluginURL, Result); ++LoadContext->NumPluginsLoaded; UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Loading %i GFPs", LoadContext->NumPluginsLoaded); }))
```

<a id="sym-611505"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePlugin::FLoadContext::FLoadContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1671 · function

```
UGameFeaturesSubsystem::LoadGameFeaturePlugin::FLoadContext::FLoadContext()
```

AST · строки 1671–1678

```
1673 Если (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated())
1675   Вызывает TagsManager->PushDeferOnGameplayTagTreeChangedBroadcast()
1676   Записывает в bPushedTagsBroadcast значение true
```

<a id="sym-611506"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePlugin::FLoadContext::~FLoadContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1680 · function

```
UGameFeaturesSubsystem::LoadGameFeaturePlugin::FLoadContext::~FLoadContext()
```

AST · строки 1680–1691

```
1682 Если (bPushedTagsBroadcast)
1684   Если (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated())
1686     Вызывает TagsManager->PopDeferOnGameplayTagTreeChangedBroadcast()
1690 Вызывает CompleteDelegate.ExecuteIfBound(Results)
```

<a id="sym-611507"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePlugin::__anonfd85459c1602

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1708 · function

```
UGameFeaturesSubsystem::LoadGameFeaturePlugin::__anonfd85459c1602(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 1708–1712

```
1707 Захват лямбды — [LoadContext, PluginURL]
1709 Вызывает LoadContext->Results.Add(PluginURL, Result)
1710 Операция — ++LoadContext->NumPluginsLoaded
1711 Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Loading %i GFPs", LoadContext->NumPluginsLoaded)
```

<a id="sym-611508"></a>

## UGameFeaturesSubsystem::RegisterGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1716 · function

```
void UGameFeaturesSubsystem::RegisterGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

AST · строки 1716–1719

```
1718 Вызывает RegisterGameFeaturePlugin(PluginURL, FGameFeatureProtocolOptions(), CompleteDelegate)
```

<a id="sym-611509"></a>

## UGameFeaturesSubsystem::RegisterGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1721 · function

```
void UGameFeaturesSubsystem::RegisterGameFeaturePlugin(const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

AST · строки 1721–1755

```
1723 Объявляет — FString PluginDisallowedReason;
1724 Объявляет — const bool bIsPluginAllowed = IsPluginAllowed(PluginURL, &PluginDisallowedReason);
1725 Если (!bIsPluginAllowed)
1727   Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::PluginNotAllowed), FText::Format(NSLOCTEXT("GameFeatures", "PluginDisallowedText", "Plugin disallowed reason: {0}"), FText::FromString(PluginDisallowedReason))))
1729   Завершает вызов без значения
1732 Объявляет — UGameFeaturePluginStateMachine* StateMachine = FindOrCreateGameFeaturePluginStateMachine(PluginURL, ProtocolOptions);
1734 Если (!IsRunning(StateMachine) && GetCurrentState(StateMachine) == EGameFeaturePluginState::Active)
1741   Вызывает CallbackObservers(EObserverCallback::Activating, GetPluginIdentifier(StateMachine), &GetPluginName(StateMachine), GetGameFeatureDataForActivePlugin(StateMachine))
1744 Если (ShouldUpdatePluginProtocolOptions(StateMachine, ProtocolOptions))
1746   Объявляет — const UE::GameFeatures::FResult Result = UpdateGameFeatureProtocolOptions(StateMachine, ProtocolOptions);
1747   Если (Result.HasError())
1749     Вызывает CompleteDelegate.ExecuteIfBound(Result)
1750     Завершает вызов без значения
1754 Вызывает ChangeGameFeatureDestination(StateMachine, ProtocolOptions, FGameFeaturePluginStateRange(EGameFeaturePluginState::Registered, EGameFeaturePluginState::Active), CompleteDelegate)
```

<a id="sym-611510"></a>

## UGameFeaturesSubsystem::RegisterGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1757 · function

```
void UGameFeaturesSubsystem::RegisterGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const FMultipleGameFeaturePluginsLoaded & CompleteDelegate)
```

AST · строки 1757–1810

```
1759 Операция — struct FLoadContext { TMap<FString, UE::GameFeatures::FResult> Results; FMultipleGameFeaturePluginsLoaded CompleteDelegate; int32 NumPluginsLoaded = 0; bool bPushedTagsBroadcast = false; FLoadContext() { if (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated()) { TagsManager->PushDeferOnGameplayTagTreeChangedBroadcast(); bPushedTagsBroadcast = true; } } ~FLoadContext() { if (bPushedTagsBroadcast) { if (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated()) { TagsManager->PopDeferOnGameplayTagTreeChangedBroadcast(); } } CompleteDelegate.ExecuteIfBound(Results); } }
1789 Объявляет — TSharedRef<FLoadContext> LoadContext = MakeShared<FLoadContext>();
1790 Записывает в LoadContext->CompleteDelegate значение CompleteDelegate
1792 Вызывает LoadContext->Results.Reserve(PluginURLs.Num())
1793 Перебор — for (const FString& PluginURL : PluginURLs)
1795   Вызывает LoadContext->Results.Add(PluginURL, MakeError("Pending"))
1798 Объявляет — const int32 NumPluginsToLoad = PluginURLs.Num();
1799 Вызывает UE_LOGF(LogGameFeatures, Log, "Registering %i GFPs", NumPluginsToLoad)
1801 Перебор — for (const FString& PluginURL : PluginURLs)
1803   Вызывает RegisterGameFeaturePlugin(PluginURL, ProtocolOptions, FGameFeaturePluginChangeStateComplete::CreateLambda([LoadContext, PluginURL](const UE::GameFeatures::FResult& Result) { LoadContext->Results.Add(PluginURL, Result); ++LoadContext->NumPluginsLoaded; UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Registering %i GFPs", LoadContext->NumPluginsLoaded); }))
```

<a id="sym-611511"></a>

## UGameFeaturesSubsystem::RegisterGameFeaturePlugin::FLoadContext::FLoadContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1767 · function

```
UGameFeaturesSubsystem::RegisterGameFeaturePlugin::FLoadContext::FLoadContext()
```

AST · строки 1767–1774

```
1769 Если (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated())
1771   Вызывает TagsManager->PushDeferOnGameplayTagTreeChangedBroadcast()
1772   Записывает в bPushedTagsBroadcast значение true
```

<a id="sym-611512"></a>

## UGameFeaturesSubsystem::RegisterGameFeaturePlugin::FLoadContext::~FLoadContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1776 · function

```
UGameFeaturesSubsystem::RegisterGameFeaturePlugin::FLoadContext::~FLoadContext()
```

AST · строки 1776–1787

```
1778 Если (bPushedTagsBroadcast)
1780   Если (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated())
1782     Вызывает TagsManager->PopDeferOnGameplayTagTreeChangedBroadcast()
1786 Вызывает CompleteDelegate.ExecuteIfBound(Results)
```

<a id="sym-611513"></a>

## UGameFeaturesSubsystem::RegisterGameFeaturePlugin::__anonfd85459c1702

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1804 · function

```
UGameFeaturesSubsystem::RegisterGameFeaturePlugin::__anonfd85459c1702(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 1804–1808

```
1803 Захват лямбды — [LoadContext, PluginURL]
1805 Вызывает LoadContext->Results.Add(PluginURL, Result)
1806 Операция — ++LoadContext->NumPluginsLoaded
1807 Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Registering %i GFPs", LoadContext->NumPluginsLoaded)
```

<a id="sym-611514"></a>

## UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1812 · function

```
void UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

Передаёт управление ChangeGameFeatureTargetState с аргументами PluginURL, EGameFeatureTargetState::Active, CompleteDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 1812–1815

```
1814 Вызывает ChangeGameFeatureTargetState(PluginURL, EGameFeatureTargetState::Active, CompleteDelegate)
```

<a id="sym-611515"></a>

## UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1817 · function

```
void UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin(const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

Передаёт управление ChangeGameFeatureTargetState с аргументами PluginURL, ProtocolOptions, EGameFeatureTargetState::Active, CompleteDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 1817–1820

```
1819 Вызывает ChangeGameFeatureTargetState(PluginURL, ProtocolOptions, EGameFeatureTargetState::Active, CompleteDelegate)
```

<a id="sym-611516"></a>

## UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1822 · function

```
void UGameFeaturesSubsystem::LoadAndActivateGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const FMultipleGameFeaturePluginsLoaded & CompleteDelegate)
```

Передаёт управление ChangeGameFeatureTargetState с аргументами PluginURLs, ProtocolOptions, EGameFeatureTargetState::Active, CompleteDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 1822–1825

```
1824 Вызывает ChangeGameFeatureTargetState(PluginURLs, ProtocolOptions, EGameFeatureTargetState::Active, CompleteDelegate)
```

<a id="sym-611517"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureTargetState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1827 · function

```
void UGameFeaturesSubsystem::ChangeGameFeatureTargetState(const FString & PluginURL,EGameFeatureTargetState TargetState,const FGameFeaturePluginChangeStateComplete & CompleteDelegate)
```

AST · строки 1827–1830

```
1829 Вызывает ChangeGameFeatureTargetState(PluginURL, FGameFeatureProtocolOptions(), TargetState, CompleteDelegate)
```

<a id="sym-611518"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureTargetState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1832 · function

```
void UGameFeaturesSubsystem::ChangeGameFeatureTargetState(const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,EGameFeatureTargetState TargetState,const FGameFeaturePluginChangeStateComplete & CompleteDelegate)
```

AST · строки 1832–1908

```
1834 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UGameFeaturesSubsystem::ChangeGameFeatureTargetState")
1835 Объявляет — EGameFeaturePluginState TargetPluginState = EGameFeaturePluginState::MAX;
1837 Выбор ветви — switch (TargetState)
1839   Ветка EGameFeatureTargetState::Installed
1839     Записывает в TargetPluginState значение EGameFeaturePluginState::Installed
1839     Выходит из ближайшего цикла или switch — break;
1840   Ветка EGameFeatureTargetState::Registered
1840     Записывает в TargetPluginState значение EGameFeaturePluginState::Registered
1840     Выходит из ближайшего цикла или switch — break;
1841   Ветка EGameFeatureTargetState::Loaded
1841     Записывает в TargetPluginState значение EGameFeaturePluginState::Loaded
1841     Выходит из ближайшего цикла или switch — break;
1842   Ветка EGameFeatureTargetState::Active
1842     Записывает в TargetPluginState значение EGameFeaturePluginState::Active
1842     Выходит из ближайшего цикла или switch — break;
1846 Операция — static_assert(std::underlying_type<EGameFeatureTargetState>::type(EGameFeatureTargetState::Count) == 4, "");
1847 Вызывает check(TargetPluginState != EGameFeaturePluginState::MAX)
1850 Объявляет — FString PluginDisallowedReason;
1851 Объявляет — const bool bIsPluginAllowed = IsPluginAllowed(PluginURL, &PluginDisallowedReason);
1853 Объявляет — UGameFeaturePluginStateMachine* StateMachine = nullptr;
1854 Если (!bIsPluginAllowed)
1856   Записывает в StateMachine значение FindGameFeaturePluginStateMachine(PluginURL)
1857   Если (!StateMachine)
1859     Вызывает UE_LOGF(LogGameFeatures, Log, "Cannot create GFP State Machine: Plugin not allowed %ls", *PluginURL)
1861     Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::PluginNotAllowed), FText::Format(NSLOCTEXT("GameFeatures", "PluginDisallowedText", "Plugin disallowed reason: {0}"), FText::FromString(PluginDisallowedReason))))
1863     Завершает вызов без значения
1866 Иначе
1868   Записывает в StateMachine значение FindOrCreateGameFeaturePluginStateMachine(PluginURL, ProtocolOptions)
1871 Вызывает check(StateMachine)
1873 Если (!bIsPluginAllowed)
1875   Если (TargetPluginState > GetCurrentState(StateMachine) || TargetPluginState > GetDestination(StateMachine))
1877     Вызывает UE_LOGF(LogGameFeatures, Log, "Cannot change game feature target state: Plugin not allowed %ls", *PluginURL)
1879     Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::PluginNotAllowed), FText::Format(NSLOCTEXT("GameFeatures", "PluginDisallowedText", "Plugin disallowed reason: {0}"), FText::FromString(PluginDisallowedReason))))
1881     Завершает вызов без значения
1885 Если (TargetState == EGameFeatureTargetState::Active && !IsRunning(StateMachine) && GetCurrentState(StateMachine) == TargetPluginState)
1894   Вызывает CallbackObservers(EObserverCallback::Activating, GetPluginIdentifier(StateMachine), &GetPluginName(StateMachine), GetGameFeatureDataForActivePlugin(StateMachine))
1897 Если (ShouldUpdatePluginProtocolOptions(StateMachine, ProtocolOptions))
1899   Объявляет — const UE::GameFeatures::FResult Result = UpdateGameFeatureProtocolOptions(StateMachine, ProtocolOptions);
1900   Если (Result.HasError())
1902     Вызывает CompleteDelegate.ExecuteIfBound(Result)
1903     Завершает вызов без значения
1907 Вызывает ChangeGameFeatureDestination(StateMachine, ProtocolOptions, FGameFeaturePluginStateRange(TargetPluginState), CompleteDelegate)
```

<a id="sym-611519"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureTargetState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1910 · function

```
void UGameFeaturesSubsystem::ChangeGameFeatureTargetState(TConstArrayView<FString> PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,EGameFeatureTargetState TargetState,const FMultipleGameFeaturePluginsLoaded & CompleteDelegate)
```

AST · строки 1910–1963

```
1912 Операция — struct FLoadContext { TMap<FString, UE::GameFeatures::FResult> Results; FMultipleGameFeaturePluginsLoaded CompleteDelegate; int32 NumPluginsLoaded = 0; bool bPushedTagsBroadcast = false; FLoadContext() { if (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated()) { TagsManager->PushDeferOnGameplayTagTreeChangedBroadcast(); bPushedTagsBroadcast = true; } } ~FLoadContext() { if (bPushedTagsBroadcast) { if (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated()) { TagsManager->PopDeferOnGameplayTagTreeChangedBroadcast(); } } CompleteDelegate.ExecuteIfBound(Results); } }
1942 Объявляет — TSharedRef<FLoadContext> LoadContext = MakeShared<FLoadContext>();
1943 Записывает в LoadContext->CompleteDelegate значение CompleteDelegate
1945 Вызывает LoadContext->Results.Reserve(PluginURLs.Num())
1946 Перебор — for (const FString& PluginURL : PluginURLs)
1948   Вызывает LoadContext->Results.Add(PluginURL, MakeError("Pending"))
1951 Объявляет — const int32 NumPluginsToLoad = PluginURLs.Num();
1952 Вызывает UE_LOGF(LogGameFeatures, Log, "Transitioning (%ls) %i GFPs", *LexToString(TargetState), NumPluginsToLoad)
1954 Перебор — for (const FString& PluginURL : PluginURLs)
1956   Вызывает ChangeGameFeatureTargetState(PluginURL, ProtocolOptions, TargetState, FGameFeaturePluginChangeStateComplete::CreateLambda([LoadContext, PluginURL, TargetState](const UE::GameFeatures::FResult& Result) { LoadContext->Results.Add(PluginURL, Result); ++LoadContext->NumPluginsLoaded; UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Transitioning (%ls) %i GFPs", *LexToString(TargetState), LoadContext->NumPluginsLoaded); }))
```

<a id="sym-611520"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureTargetState::FLoadContext::FLoadContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1920 · function

```
UGameFeaturesSubsystem::ChangeGameFeatureTargetState::FLoadContext::FLoadContext()
```

AST · строки 1920–1927

```
1922 Если (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated())
1924   Вызывает TagsManager->PushDeferOnGameplayTagTreeChangedBroadcast()
1925   Записывает в bPushedTagsBroadcast значение true
```

<a id="sym-611521"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureTargetState::FLoadContext::~FLoadContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1929 · function

```
UGameFeaturesSubsystem::ChangeGameFeatureTargetState::FLoadContext::~FLoadContext()
```

AST · строки 1929–1940

```
1931 Если (bPushedTagsBroadcast)
1933   Если (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated())
1935     Вызывает TagsManager->PopDeferOnGameplayTagTreeChangedBroadcast()
1939 Вызывает CompleteDelegate.ExecuteIfBound(Results)
```

<a id="sym-611522"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureTargetState::__anonfd85459c1802

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1957 · function

```
UGameFeaturesSubsystem::ChangeGameFeatureTargetState::__anonfd85459c1802(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 1957–1961

```
1956 Захват лямбды — [LoadContext, PluginURL, TargetState]
1958 Вызывает LoadContext->Results.Add(PluginURL, Result)
1959 Операция — ++LoadContext->NumPluginsLoaded
1960 Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Transitioning (%ls) %i GFPs", *LexToString(TargetState), LoadContext->NumPluginsLoaded)
```

<a id="sym-611523"></a>

## UGameFeaturesSubsystem::UpdateGameFeatureProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1965 · function

```
UE::GameFeatures::FResult UGameFeaturesSubsystem::UpdateGameFeatureProtocolOptions(const FString & PluginURL,const FGameFeatureProtocolOptions & NewOptions,bool * bOutDidUpdate)
```

AST · строки 1965–1969

```
1967 Объявляет — UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL);
1968 Возвращает UpdateGameFeatureProtocolOptions(StateMachine, NewOptions, bOutDidUpdate)
```

<a id="sym-611524"></a>

## UGameFeaturesSubsystem::UpdateGameFeatureProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1971 · function

```
UE::GameFeatures::FResult UGameFeaturesSubsystem::UpdateGameFeatureProtocolOptions(UGameFeaturePluginStateMachine * StateMachine,const FGameFeatureProtocolOptions & NewOptions,bool * bOutDidUpdate)
```

AST · строки 1971–1991

```
1973 Если (bOutDidUpdate)
1975   Записывает в *bOutDidUpdate значение false
1978 Если (!StateMachine)
1980   Возвращает MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::BadURL)
1983 Объявляет — bool bUpdated = false;
1984 Объявляет — UE::GameFeatures::FResult Result = TryUpdatePluginProtocolOptions(StateMachine, NewOptions, bUpdated);
1985 Если (bOutDidUpdate)
1987   Записывает в *bOutDidUpdate значение bUpdated
1990 Возвращает Result
```

<a id="sym-611525"></a>

## UGameFeaturesSubsystem::ShouldUpdatePluginProtocolOptions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 1993 · function

```
bool UGameFeaturesSubsystem::ShouldUpdatePluginProtocolOptions(const UGameFeaturePluginStateMachine * StateMachine,const FGameFeatureProtocolOptions & NewOptions)
```

AST · строки 1993–2017

```
1995 Если (NewOptions.HasSubtype<FNull>())
1997   Возвращает false
2000 Если (!StateMachine)
2002   Возвращает false
2006 Если (TerminalGameFeaturePluginStateMachines.Contains(StateMachine) || GetCurrentState(StateMachine) == EGameFeaturePluginState::Terminal)
2008   Возвращает false
2011 Если (GetProtocolOptions(StateMachine) == NewOptions)
2013   Возвращает false
2016 Возвращает true
```

<a id="sym-611526"></a>

## UE::GameFeatures::CombineInstallProgress

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2021 · function

```
float UE::GameFeatures::CombineInstallProgress(float InstallProgress,float AssetDependencyProgress)
```

AST · строки 2021–2027

```
2026 Возвращает 0.2f * InstallProgress + 0.8f * AssetDependencyProgress
```

<a id="sym-611527"></a>

## UGameFeaturesSubsystem::GetGameFeaturePluginInstallPercent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2030 · function

```
bool UGameFeaturesSubsystem::GetGameFeaturePluginInstallPercent(const FString & PluginURL,float & Install_Percent) const
```

AST · строки 2030–2069

```
2032 Если (const UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
2034   Если (IsStatusKnown(StateMachine) && IsAvailable(StateMachine))
2036     Объявляет — const FGameFeaturePluginStateInfo& StateInfo = GetCurrentStateInfo(StateMachine);
2038     Объявляет — float InstallProgress = 0.0f;
2039     Если (StateInfo.State == EGameFeaturePluginState::Downloading)
2041       Записывает в InstallProgress значение StateInfo.Progress
2043     Иначе
2043       Если (StateInfo.State >= EGameFeaturePluginState::Installed)
2045         Записывает в InstallProgress значение 1.0f
2048     Если (!HasAssetStreamingDependencies(StateMachine))
2050       Записывает в Install_Percent значение InstallProgress
2051       Возвращает true
2054     Объявляет — float AssetDependencyProgress = 0.0f;
2055     Если (StateInfo.State == EGameFeaturePluginState::AssetDependencyStreaming)
2057       Записывает в AssetDependencyProgress значение StateInfo.Progress
2059     Иначе
2059       Если (StateInfo.State >= EGameFeaturePluginState::Registering)
2061         Записывает в AssetDependencyProgress значение 1.0f
2064     Записывает в Install_Percent значение UE::GameFeatures::CombineInstallProgress(InstallProgress, AssetDependencyProgress)
2065     Возвращает true
2068 Возвращает false
```

<a id="sym-611528"></a>

## UGameFeaturesSubsystem::GetGameFeaturePluginInstallPercent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2071 · function

```
bool UGameFeaturesSubsystem::GetGameFeaturePluginInstallPercent(TConstArrayView<FString> PluginURLs,float & Install_Percent) const
```

AST · строки 2071–2093

```
2073 Объявляет — float TotalInstallPercent = 0;
2074 Объявляет — int32 NumFound = 0;
2076 Перебор — for (const FString& URL : PluginURLs)
2078   Объявляет — float SingleInstallPercent = 0;
2079   Если (GetGameFeaturePluginInstallPercent(URL, SingleInstallPercent))
2081     Обновляет TotalInstallPercent операцией += с SingleInstallPercent
2082     Операция — ++NumFound
2086 Если (NumFound > 0)
2088   Записывает в Install_Percent значение TotalInstallPercent / NumFound
2089   Возвращает true
2092 Возвращает false
```

<a id="sym-611529"></a>

## UGameFeaturesSubsystem::DoesGameFeaturePluginNeedUpdate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2095 · function

```
bool UGameFeaturesSubsystem::DoesGameFeaturePluginNeedUpdate(const FString & PluginURL) const
```

AST · строки 2095–2119

```
2097 Объявляет — TArray<FName> InstallBundles;
2098 Объявляет — const bool bParseSuccess = UGameFeaturesSubsystem::ParsePluginURLOptions(PluginURL, EGameFeatureURLOptions::Bundles, [&InstallBundles](EGameFeatureURLOptions Option, FStringView OptionName, FStringView OptionValue) { check(Option == EGameFeatureURLOptions::Bundles); InstallBundles.Emplace(OptionValue); });
2105 Если (InstallBundles.IsEmpty())
2107   Возвращает false
2110 Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
2111 Объявляет — TValueOrError<FInstallBundleCombinedInstallState, EInstallBundleResult> InstallStateResult = BundleManager->GetInstallStateSynchronous(InstallBundles, false);
2112 Если (InstallStateResult.HasError())
2114   Вызывает UE_LOGF(LogGameFeatures, Error, "Failed to get install state for PluginURL %ls : Error reason %ls", *PluginURL, LexToString(InstallStateResult.GetError()))
2115   Возвращает false
2118 Возвращает InstallStateResult.GetValue().GetAnyBundleHasState(EInstallBundleInstallState::NeedsUpdate)
```

<a id="sym-611530"></a>

## UGameFeaturesSubsystem::DoesGameFeaturePluginNeedUpdate::__anonfd85459c1902

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2100 · function

```
UGameFeaturesSubsystem::DoesGameFeaturePluginNeedUpdate::__anonfd85459c1902(EGameFeatureURLOptions Option, FStringView OptionName, FStringView OptionValue)
```

Лямбда AST · строки 2100–2103

```
2099 Захват лямбды — [&InstallBundles]
2101 Вызывает check(Option == EGameFeatureURLOptions::Bundles)
2102 Вызывает InstallBundles.Emplace(OptionValue)
```

<a id="sym-611531"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginActive

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2121 · function

```
bool UGameFeaturesSubsystem::IsGameFeaturePluginActive(const FString & PluginURL,bool bCheckForActivating) const
```

AST · строки 2121–2131

```
2123 Если (const UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
2125   Объявляет — const EGameFeaturePluginState CurrentState = GetCurrentState(StateMachine);
2127   Возвращает CurrentState == EGameFeaturePluginState::Active || (bCheckForActivating && CurrentState == EGameFeaturePluginState::Activating)
2130 Возвращает false
```

<a id="sym-611532"></a>

## UGameFeaturesSubsystem::IsGameFeaturePluginActiveByName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2133 · function

```
bool UGameFeaturesSubsystem::IsGameFeaturePluginActiveByName(FStringView PluginName,bool bCheckForActivating) const
```

AST · строки 2133–2149

```
2135 Объявляет — FString PluginURLName;
2136 Если (GetPluginURLByName(PluginName, PluginURLName))
2138   Если (!IsGameFeaturePluginActive(PluginURLName, bCheckForActivating))
2140     Возвращает false
2143 Иначе
2145   Возвращает false
2148 Возвращает true
```

<a id="sym-611533"></a>

## GameFeaturesSubsystem::FNotifyObservers::FNotifyObservers

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2156 · function

```
UE_NODISCARD_CTOR GameFeaturesSubsystem::FNotifyObservers::FNotifyObservers()
```

AST · строки 2156–2162

```
2158 Если (GEngine)
2160   Вызывает UGameFeaturesSubsystem::Get().BatchCallbackObservers(UGameFeaturesSubsystem::EBatchObserverCallback::BatchOperationStarted)
```

<a id="sym-611534"></a>

## GameFeaturesSubsystem::FNotifyObservers::~FNotifyObservers

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2164 · function

```
GameFeaturesSubsystem::FNotifyObservers::~FNotifyObservers()
```

AST · строки 2164–2170

```
2166 Если (GEngine)
2168   Вызывает UGameFeaturesSubsystem::Get().BatchCallbackObservers(UGameFeaturesSubsystem::EBatchObserverCallback::BatchOperationComplete)
```

<a id="sym-611535"></a>

## GameFeaturesSubsystem::FSuspendRenderAssetStreamer::FSuspendRenderAssetStreamer

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2175 · function

```
UE_NODISCARD_CTOR GameFeaturesSubsystem::FSuspendRenderAssetStreamer::FSuspendRenderAssetStreamer()
```

Передаёт управление SuspendRenderAssetStreaming без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2175–2178

```
2177 Вызывает SuspendRenderAssetStreaming()
```

<a id="sym-611536"></a>

## GameFeaturesSubsystem::FSuspendRenderAssetStreamer::~FSuspendRenderAssetStreamer

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2180 · function

```
GameFeaturesSubsystem::FSuspendRenderAssetStreamer::~FSuspendRenderAssetStreamer()
```

Передаёт управление ResumeRenderAssetStreaming без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2180–2183

```
2182 Вызывает ResumeRenderAssetStreaming()
```

<a id="sym-611537"></a>

## GameFeaturesSubsystem::FSuspendPluginManager::FSuspendPluginManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2188 · function

```
UE_NODISCARD_CTOR GameFeaturesSubsystem::FSuspendPluginManager::FSuspendPluginManager()
```

AST · строки 2188–2191

```
2190 Вызывает IPluginManager::Get().SuppressPluginUnloadGC()
```

<a id="sym-611538"></a>

## GameFeaturesSubsystem::FSuspendPluginManager::~FSuspendPluginManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2193 · function

```
GameFeaturesSubsystem::FSuspendPluginManager::~FSuspendPluginManager()
```

AST · строки 2193–2196

```
2195 Вызывает IPluginManager::Get().ResumePluginUnloadGC()
```

<a id="sym-611539"></a>

## GameFeaturesSubsystem::FSuspendGameplayTagTreeChangedBroadcast::FSuspendGameplayTagTreeChangedBroadcast

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2201 · function

```
UE_NODISCARD_CTOR GameFeaturesSubsystem::FSuspendGameplayTagTreeChangedBroadcast::FSuspendGameplayTagTreeChangedBroadcast()
```

AST · строки 2201–2208

```
2203 Если (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated())
2205   Вызывает TagsManager->PushDeferOnGameplayTagTreeChangedBroadcast()
2206   Записывает в bWasSuspended значение true
```

<a id="sym-611540"></a>

## GameFeaturesSubsystem::FSuspendGameplayTagTreeChangedBroadcast::~FSuspendGameplayTagTreeChangedBroadcast

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2210 · function

```
GameFeaturesSubsystem::FSuspendGameplayTagTreeChangedBroadcast::~FSuspendGameplayTagTreeChangedBroadcast()
```

AST · строки 2210–2219

```
2212 Если (bWasSuspended)
2214   Если (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated())
2216     Вызывает TagsManager->PopDeferOnGameplayTagTreeChangedBroadcast()
```

<a id="sym-611541"></a>

## GameFeaturesSubsystem::FTransitionContenxt::FTransitionContenxt

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2248 · function

```
UE_NODISCARD_CTOR GameFeaturesSubsystem::FTransitionContenxt::FTransitionContenxt(ETransitionOptions TransitionOptions=ETransitionOptions::All)
```

AST · строки 2248–2280

```
2250 Если (EnumHasAnyFlags(TransitionOptions, ETransitionOptions::SuspendRenderAssetStreamer))
2252   Если (!IsEngineExitRequested())
2254     Вызывает SuspendRenderAssetStreamer.Emplace()
2258 Если (EnumHasAnyFlags(TransitionOptions, ETransitionOptions::SuspendPluginManager))
2260   Если (!IsEngineExitRequested())
2262     Вызывает SuspendPluginManager.Emplace()
2266 Если (EnumHasAnyFlags(TransitionOptions, ETransitionOptions::SuspendGameplayTagTreeBroadcast))
2268   Вызывает SuspendGameplayTagTreeBroadcast.Emplace()
2271 Если (EnumHasAnyFlags(TransitionOptions, ETransitionOptions::SuspendAssetRegistry))
2273   Вызывает SuspendAssetRegistry.Emplace()
2276 Если (EnumHasAnyFlags(TransitionOptions, ETransitionOptions::NotifyObservers))
2278   Вызывает NotifyObservers.Emplace()
```

<a id="sym-611542"></a>

## GameFeaturesSubsystem::FTransitionContenxt::~FTransitionContenxt

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2282 · function

```
GameFeaturesSubsystem::FTransitionContenxt::~FTransitionContenxt()
```

AST · строки 2282–2295

```
2284 Вызывает CompleteDelegate.ExecuteIfBound(Results)
2290 Вызывает NotifyObservers.Reset()
2291 Вызывает SuspendAssetRegistry.Reset()
2292 Вызывает SuspendGameplayTagTreeBroadcast.Reset()
2293 Вызывает SuspendPluginManager.Reset()
2294 Вызывает SuspendRenderAssetStreamer.Reset()
```

<a id="sym-611543"></a>

## UGameFeaturesSubsystem::DeactivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2299 · function

```
void UGameFeaturesSubsystem::DeactivateGameFeaturePlugin(const FString & PluginURL)
```

AST · строки 2299–2302

```
2301 Вызывает DeactivateGameFeaturePlugin(PluginURL, FGameFeaturePluginDeactivateComplete())
```

<a id="sym-611544"></a>

## UGameFeaturesSubsystem::DeactivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2304 · function

```
void UGameFeaturesSubsystem::DeactivateGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginDeactivateComplete & CompleteDelegate)
```

AST · строки 2304–2314

```
2306 Если (UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
2308   Вызывает ChangeGameFeatureDestination(StateMachine, FGameFeaturePluginStateRange(EGameFeaturePluginState::Terminal, EGameFeaturePluginState::Loaded), CompleteDelegate)
2310 Иначе
2312   Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::BadURL)))
```

<a id="sym-611545"></a>

## UGameFeaturesSubsystem::DeactivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2316 · function

```
void UGameFeaturesSubsystem::DeactivateGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FMultipleGameFeaturePluginsDeactivate & CompleteDelegate)
```

AST · строки 2316–2340

```
2319 Объявляет — GameFeaturesSubsystem::ETransitionOptions TransitionOptions = GameFeaturesSubsystem::ETransitionOptions::None;
2320 Объявляет — TSharedRef<GameFeaturesSubsystem::FTransitionContenxt> TransitionContext = MakeShared<GameFeaturesSubsystem::FTransitionContenxt>(TransitionOptions);
2321 Записывает в TransitionContext->CompleteDelegate значение CompleteDelegate
2323 Вызывает TransitionContext->Results.Reserve(PluginURLs.Num())
2324 Перебор — for (const FString& PluginURL : PluginURLs)
2326   Вызывает TransitionContext->Results.Add(PluginURL, MakeError("Pending"))
2329 Вызывает UE_LOGF(LogGameFeatures, Log, "Deactivating %i GFPs", PluginURLs.Num())
2331 Перебор — for (const FString& PluginURL : PluginURLs)
2333   Вызывает DeactivateGameFeaturePlugin(PluginURL, FGameFeaturePluginDeactivateComplete::CreateLambda([TransitionContext, PluginURL](const UE::GameFeatures::FResult& Result) { TransitionContext->Results[PluginURL] = Result; ++TransitionContext->NumPluginsTransitioned; UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Deactivating %i/%i GFPs", TransitionContext->NumPluginsTransitioned, TransitionContext->Results.Num()); }))
```

<a id="sym-611546"></a>

## UGameFeaturesSubsystem::DeactivateGameFeaturePlugin::__anonfd85459c1a02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2334 · function

```
UGameFeaturesSubsystem::DeactivateGameFeaturePlugin::__anonfd85459c1a02(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 2334–2338

```
2333 Захват лямбды — [TransitionContext, PluginURL]
2335 Записывает в TransitionContext->Results[PluginURL] значение Result
2336 Операция — ++TransitionContext->NumPluginsTransitioned
2337 Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Deactivating %i/%i GFPs", TransitionContext->NumPluginsTransitioned, TransitionContext->Results.Num())
```

<a id="sym-611547"></a>

## UGameFeaturesSubsystem::UnloadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2342 · function

```
void UGameFeaturesSubsystem::UnloadGameFeaturePlugin(const FString & PluginURL,bool bKeepRegistered)
```

AST · строки 2342–2345

```
2344 Вызывает UnloadGameFeaturePlugin(PluginURL, FGameFeaturePluginUnloadComplete(), bKeepRegistered)
```

<a id="sym-611548"></a>

## UGameFeaturesSubsystem::UnloadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2347 · function

```
void UGameFeaturesSubsystem::UnloadGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginUnloadComplete & CompleteDelegate,bool bKeepRegistered)
```

AST · строки 2347–2358

```
2349 Если (UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
2351   Объявляет — EGameFeaturePluginState TargetPluginState = bKeepRegistered ? EGameFeaturePluginState::Registered : EGameFeaturePluginState::Installed;
2352   Вызывает ChangeGameFeatureDestination(StateMachine, FGameFeaturePluginStateRange(EGameFeaturePluginState::Terminal, TargetPluginState), CompleteDelegate)
2354 Иначе
2356   Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::BadURL)))
```

<a id="sym-611549"></a>

## UGameFeaturesSubsystem::UnloadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2360 · function

```
void UGameFeaturesSubsystem::UnloadGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FMultipleGameFeaturePluginsUnload & CompleteDelegate,bool bKeepRegistered)
```

AST · строки 2360–2397

```
2363 Объявляет — GameFeaturesSubsystem::ETransitionOptions TransitionOptions = GameFeaturesSubsystem::ETransitionOptions::None;
2364 Если (bKeepRegistered)
2366   Записывает в TransitionOptions значение GameFeaturesSubsystem::ETransitionOptions::All
2368 Если (UE::GameFeatures::CVarDisablePluginUnloadBatchingDuringUnload->GetBool())
2370   Вызывает EnumRemoveFlags(TransitionOptions, GameFeaturesSubsystem::ETransitionOptions::SuspendPluginManager)
2372 Если (!UE::GameFeatures::CVarTransitionContextSuspendStreamingManager->GetBool())
2374   Вызывает EnumRemoveFlags(TransitionOptions, GameFeaturesSubsystem::ETransitionOptions::SuspendRenderAssetStreamer)
2377 Объявляет — TSharedRef<GameFeaturesSubsystem::FTransitionContenxt> TransitionContext = MakeShared<GameFeaturesSubsystem::FTransitionContenxt>(TransitionOptions);
2378 Записывает в TransitionContext->CompleteDelegate значение CompleteDelegate
2380 Вызывает TransitionContext->Results.Reserve(PluginURLs.Num())
2381 Перебор — for (const FString& PluginURL : PluginURLs)
2383   Вызывает TransitionContext->Results.Add(PluginURL, MakeError("Pending"))
2386 Вызывает UE_LOGF(LogGameFeatures, Log, "Unloading %i GFPs bKeepRegistered(%i)", PluginURLs.Num(), bKeepRegistered)
2388 Перебор — for (const FString& PluginURL : PluginURLs)
2390   Вызывает UnloadGameFeaturePlugin(PluginURL, FGameFeaturePluginUnloadComplete::CreateLambda([TransitionContext, PluginURL](const UE::GameFeatures::FResult& Result) { TransitionContext->Results[PluginURL] = Result; ++TransitionContext->NumPluginsTransitioned; UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Unloading %i/%i GFPs", TransitionContext->NumPluginsTransitioned, TransitionContext->Results.Num()); }), bKeepRegistered)
```

<a id="sym-611550"></a>

## UGameFeaturesSubsystem::UnloadGameFeaturePlugin::__anonfd85459c1b02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2391 · function

```
UGameFeaturesSubsystem::UnloadGameFeaturePlugin::__anonfd85459c1b02(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 2391–2395

```
2390 Захват лямбды — [TransitionContext, PluginURL]
2392 Записывает в TransitionContext->Results[PluginURL] значение Result
2393 Операция — ++TransitionContext->NumPluginsTransitioned
2394 Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Unloading %i/%i GFPs", TransitionContext->NumPluginsTransitioned, TransitionContext->Results.Num())
```

<a id="sym-611551"></a>

## UGameFeaturesSubsystem::ReleaseGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2399 · function

```
void UGameFeaturesSubsystem::ReleaseGameFeaturePlugin(const FString & PluginURL)
```

AST · строки 2399–2402

```
2401 Вызывает ReleaseGameFeaturePlugin(PluginURL, FGameFeaturePluginReleaseComplete())
```

<a id="sym-611552"></a>

## UGameFeaturesSubsystem::ReleaseGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2404 · function

```
void UGameFeaturesSubsystem::ReleaseGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginReleaseComplete & CompleteDelegate)
```

AST · строки 2404–2414

```
2406 Если (UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
2408   Вызывает ChangeGameFeatureDestination(StateMachine, FGameFeaturePluginStateRange(EGameFeaturePluginState::Terminal, EGameFeaturePluginState::StatusKnown), CompleteDelegate)
2410 Иначе
2412   Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::BadURL)))
```

<a id="sym-611553"></a>

## UGameFeaturesSubsystem::ReleaseGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2416 · function

```
void UGameFeaturesSubsystem::ReleaseGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FMultipleGameFeaturePluginsReleased & CompleteDelegate)
```

AST · строки 2416–2438

```
2418 Объявляет — TSharedRef<GameFeaturesSubsystem::FTransitionContenxt> TransitionContext = MakeShared<GameFeaturesSubsystem::FTransitionContenxt>();
2419 Записывает в TransitionContext->CompleteDelegate значение CompleteDelegate
2421 Вызывает TransitionContext->Results.Reserve(PluginURLs.Num())
2422 Перебор — for (const FString& PluginURL : PluginURLs)
2424   Вызывает TransitionContext->Results.Add(PluginURL, MakeError("Pending"))
2427 Вызывает UE_LOGF(LogGameFeatures, Log, "Releasing %i GFPs", PluginURLs.Num())
2429 Перебор — for (const FString& PluginURL : PluginURLs)
2431   Вызывает ReleaseGameFeaturePlugin(PluginURL, FGameFeaturePluginReleaseComplete::CreateLambda([TransitionContext, PluginURL](const UE::GameFeatures::FResult& Result) { TransitionContext->Results[PluginURL] = Result; ++TransitionContext->NumPluginsTransitioned; UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Releasing %i/%i GFPs", TransitionContext->NumPluginsTransitioned, TransitionContext->Results.Num()); }))
```

<a id="sym-611554"></a>

## UGameFeaturesSubsystem::ReleaseGameFeaturePlugin::__anonfd85459c1c02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2432 · function

```
UGameFeaturesSubsystem::ReleaseGameFeaturePlugin::__anonfd85459c1c02(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 2432–2436

```
2431 Захват лямбды — [TransitionContext, PluginURL]
2433 Записывает в TransitionContext->Results[PluginURL] значение Result
2434 Операция — ++TransitionContext->NumPluginsTransitioned
2435 Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Releasing %i/%i GFPs", TransitionContext->NumPluginsTransitioned, TransitionContext->Results.Num())
```

<a id="sym-611555"></a>

## UGameFeaturesSubsystem::UninstallGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2440 · function

```
void UGameFeaturesSubsystem::UninstallGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginUninstallComplete & CompleteDelegate)
```

AST · строки 2440–2443

```
2442 Вызывает UninstallGameFeaturePlugin(PluginURL, FGameFeatureProtocolOptions(), CompleteDelegate)
```

<a id="sym-611556"></a>

## UGameFeaturesSubsystem::UninstallGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2445 · function

```
void UGameFeaturesSubsystem::UninstallGameFeaturePlugin(const FString & PluginURL,const FGameFeatureProtocolOptions & InProtocolOptions,const FGameFeaturePluginUninstallComplete & CompleteDelegate)
```

AST · строки 2445–2507

```
2450 Объявляет — UGameFeaturePluginStateMachine* StateMachine = FindOrCreateGameFeaturePluginStateMachine(PluginURL, InProtocolOptions);
2451 Вызывает check(StateMachine)
2454 Объявляет — FGameFeatureProtocolOptions ProtocolOptions = GetProtocolOptions(StateMachine);
2457 Если (GetPluginIdentifier(StateMachine).GetPluginProtocol() == EGameFeaturePluginProtocol::InstallBundle)
2460   Если (!ProtocolOptions.HasSubtype<FInstallBundlePluginProtocolOptions>())
2462     Вызывает ensureMsgf(ProtocolOptions.HasSubtype<FNull>(), TEXT("Protocol options type is incorrect for URL %s"), *PluginURL)
2463     Вызывает ProtocolOptions.SetSubtype<FInstallBundlePluginProtocolOptions>()
2467   Объявляет — FInstallBundlePluginProtocolOptions& InstallBundleOptions = ProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>();
2468   Если (!InstallBundleOptions.bUninstallBeforeTerminate)
2470     Записывает в InstallBundleOptions.bUninstallBeforeTerminate значение true
2480 Если (ShouldUpdatePluginProtocolOptions(StateMachine, ProtocolOptions))
2482   Объявляет — const UE::GameFeatures::FResult Result = UpdateGameFeatureProtocolOptions(StateMachine, ProtocolOptions);
2483   Если (Result.HasError())
2485     Вызывает CompleteDelegate.ExecuteIfBound(Result)
2486     Завершает вызов без значения
2492 Вызывает ChangeGameFeatureDestination(StateMachine, ProtocolOptions, FGameFeaturePluginStateRange(EGameFeaturePluginState::Uninstalled), FGameFeaturePluginTerminateComplete::CreateWeakLambda(this, [this, PluginURL, CompleteDelegate](const UE::GameFeatures::FResult& Result) { // THIRD: // Kick off the actual Terminate after we successfully transition to Uninstalled state if (Result.HasValue()) { TerminateGameFeaturePlugin(PluginURL, CompleteDelegate); } //If we failed just bubble error up else { CompleteDelegate.ExecuteIfBound(Result); } }))
```

<a id="sym-611557"></a>

## UGameFeaturesSubsystem::UninstallGameFeaturePlugin::__anonfd85459c1d02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2494 · function

```
UGameFeaturesSubsystem::UninstallGameFeaturePlugin::__anonfd85459c1d02(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 2494–2506

```
2493 Захват лямбды — [this, PluginURL, CompleteDelegate]
2497 Если (Result.HasValue())
2499   Вызывает TerminateGameFeaturePlugin(PluginURL, CompleteDelegate)
2502 Иначе
2504   Вызывает CompleteDelegate.ExecuteIfBound(Result)
```

<a id="sym-611558"></a>

## UGameFeaturesSubsystem::TerminateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2509 · function

```
void UGameFeaturesSubsystem::TerminateGameFeaturePlugin(const FString & PluginURL)
```

AST · строки 2509–2512

```
2511 Вызывает TerminateGameFeaturePlugin(PluginURL, FGameFeaturePluginTerminateComplete())
```

<a id="sym-611559"></a>

## UGameFeaturesSubsystem::TerminateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2514 · function

```
void UGameFeaturesSubsystem::TerminateGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginTerminateComplete & CompleteDelegate)
```

AST · строки 2514–2524

```
2516 Если (UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
2518   Вызывает ChangeGameFeatureDestination(StateMachine, FGameFeaturePluginStateRange(EGameFeaturePluginState::Terminal), CompleteDelegate)
2520 Иначе
2522   Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::BadURL)))
```

<a id="sym-611560"></a>

## UGameFeaturesSubsystem::TerminateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2526 · function

```
void UGameFeaturesSubsystem::TerminateGameFeaturePlugin(TConstArrayView<FString> PluginURLs,const FMultipleGameFeaturePluginsTerminated & CompleteDelegate)
```

AST · строки 2526–2558

```
2528 Объявляет — GameFeaturesSubsystem::ETransitionOptions TransitionOptions = GameFeaturesSubsystem::ETransitionOptions::All;
2529 Если (UE::GameFeatures::CVarDisablePluginUnloadBatchingDuringTermination->GetBool())
2531   Вызывает EnumRemoveFlags(TransitionOptions, GameFeaturesSubsystem::ETransitionOptions::SuspendPluginManager)
2533 Если (!UE::GameFeatures::CVarTransitionContextSuspendStreamingManager->GetBool())
2535   Вызывает EnumRemoveFlags(TransitionOptions, GameFeaturesSubsystem::ETransitionOptions::SuspendRenderAssetStreamer)
2538 Объявляет — TSharedRef<GameFeaturesSubsystem::FTransitionContenxt> TransitionContext = MakeShared<GameFeaturesSubsystem::FTransitionContenxt>(TransitionOptions);
2539 Записывает в TransitionContext->CompleteDelegate значение CompleteDelegate
2541 Вызывает TransitionContext->Results.Reserve(PluginURLs.Num())
2542 Перебор — for (const FString& PluginURL : PluginURLs)
2544   Вызывает TransitionContext->Results.Add(PluginURL, MakeError("Pending"))
2547 Вызывает UE_LOGF(LogGameFeatures, Log, "Terminating %i GFPs", PluginURLs.Num())
2549 Перебор — for (const FString& PluginURL : PluginURLs)
2551   Вызывает TerminateGameFeaturePlugin(PluginURL, FGameFeaturePluginTerminateComplete::CreateLambda([TransitionContext, PluginURL](const UE::GameFeatures::FResult& Result) { TransitionContext->Results.Add(PluginURL, Result); ++TransitionContext->NumPluginsTransitioned; UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Terminating %i GFPs", TransitionContext->NumPluginsTransitioned); }))
```

<a id="sym-611561"></a>

## UGameFeaturesSubsystem::TerminateGameFeaturePlugin::__anonfd85459c1e02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2552 · function

```
UGameFeaturesSubsystem::TerminateGameFeaturePlugin::__anonfd85459c1e02(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 2552–2556

```
2551 Захват лямбды — [TransitionContext, PluginURL]
2553 Вызывает TransitionContext->Results.Add(PluginURL, Result)
2554 Операция — ++TransitionContext->NumPluginsTransitioned
2555 Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Terminating %i GFPs", TransitionContext->NumPluginsTransitioned)
```

<a id="sym-611562"></a>

## UGameFeaturesSubsystem::CancellAmortizedLoads

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2560 · function

```
bool UGameFeaturesSubsystem::CancellAmortizedLoads(const FString & PluginURL)
```

AST · строки 2560–2589

```
2562 Объявляет — bool bDidCancellAnything = false;
2563 Объявляет — const FGameFeaturePluginIdentifier CancellingPluginNameId(PluginURL);
2564 Объявляет — const FString CancellingPluginName = FString(CancellingPluginNameId.GetPluginName());
2565 Если (!CancellingPluginName.IsEmpty())
2567   Перебор — for (TPair<FGuid, TWeakPtr<FAmmortizedLoadContext>>& AmmortizedLoad : ActiveAmmoritzedLoads)
2569     Если (AmmortizedLoad.Value.IsValid())
2571       Перебор — for (const TPair<FString, UE::GameFeatures::FResult>& PluginToResult : AmmortizedLoad.Value.Pin()->Results)
2573         Если (PluginToResult.Key.Equals(CancellingPluginName, ESearchCase::IgnoreCase))
2575           Записывает в AmmortizedLoad.Value.Pin()->bCancelled значение true
2576           Записывает в bDidCancellAnything значение true
2577           Выходит из ближайшего цикла или switch — break;
2583 Иначе
2585   Вызывает UE_LOGF(LogGameFeatures, Error, "Failed to find the PluginName from the PluginURL(%ls) failing to cancel this plugin", *PluginURL)
2588 Возвращает bDidCancellAnything
```

<a id="sym-611563"></a>

## UGameFeaturesSubsystem::CancelGameFeatureStateChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2591 · function

```
void UGameFeaturesSubsystem::CancelGameFeatureStateChange(const FString & PluginURL)
```

AST · строки 2591–2594

```
2593 Вызывает CancelGameFeatureStateChange(PluginURL, FGameFeaturePluginChangeStateComplete())
```

<a id="sym-611564"></a>

## UGameFeaturesSubsystem::CancelGameFeatureStateChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2596 · function

```
void UGameFeaturesSubsystem::CancelGameFeatureStateChange(const FString & PluginURL,const FGameFeaturePluginChangeStateComplete & CompleteDelegate)
```

AST · строки 2596–2616

```
2598 Вызывает CancellAmortizedLoads(PluginURL)
2600 Если (UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginURL))
2602   Объявляет — const bool bCancelPending = TryCancel(StateMachine, FGameFeatureStateTransitionCanceled::CreateWeakLambda(this, [CompleteDelegate](UGameFeaturePluginStateMachine* Machine) { CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeValue())); }));
2607   Если (!bCancelPending)
2609     Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeValue()))
2612 Иначе
2614   Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::BadURL)))
```

<a id="sym-611565"></a>

## UGameFeaturesSubsystem::CancelGameFeatureStateChange::__anonfd85459c1f02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2603 · function

```
UGameFeaturesSubsystem::CancelGameFeatureStateChange::__anonfd85459c1f02(UGameFeaturePluginStateMachine* Machine)
```

Лямбда AST · строки 2603–2605

```
2602 Захват лямбды — [CompleteDelegate]
2604 Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeValue()))
```

<a id="sym-611566"></a>

## UGameFeaturesSubsystem::CancelGameFeatureStateChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2618 · function

```
void UGameFeaturesSubsystem::CancelGameFeatureStateChange(TConstArrayView<FString> PluginURLs,const FMultipleGameFeaturePluginChangeStateComplete & CompleteDelegate)
```

AST · строки 2618–2652

```
2620 Операция — struct FContext { TMap<FString, UE::GameFeatures::FResult> Results; FMultipleGameFeaturePluginsLoaded CompleteDelegate; int32 NumPluginsCanceled = 0; ~FContext() { CompleteDelegate.ExecuteIfBound(Results); } }
2632 Объявляет — TSharedRef<FContext> CancelContext = MakeShared<FContext>();
2633 Записывает в CancelContext->CompleteDelegate значение CompleteDelegate
2635 Вызывает CancelContext->Results.Reserve(PluginURLs.Num())
2636 Перебор — for (const FString& PluginURL : PluginURLs)
2638   Вызывает CancelContext->Results.Add(PluginURL, MakeError("Pending"))
2641 Вызывает UE_LOGF(LogGameFeatures, Log, "Canceling %i GFP transitions", PluginURLs.Num())
2643 Перебор — for (const FString& PluginURL : PluginURLs)
2645   Вызывает CancelGameFeatureStateChange(PluginURL, FGameFeaturePluginChangeStateComplete::CreateLambda([CancelContext, PluginURL](const UE::GameFeatures::FResult& Result) { CancelContext->Results.Add(PluginURL, Result); ++CancelContext->NumPluginsCanceled; UE_LOGF(LogGameFeatures, VeryVerbose, "Finished canceling %i GFP transitions", CancelContext->NumPluginsCanceled); }))
```

<a id="sym-611567"></a>

## UGameFeaturesSubsystem::CancelGameFeatureStateChange::FContext::~FContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2627 · function

```
UGameFeaturesSubsystem::CancelGameFeatureStateChange::FContext::~FContext()
```

Передаёт управление CompleteDelegate.ExecuteIfBound с аргументами Results. Сам вызов записан как отдельная инструкция.

AST · строки 2627–2630

```
2629 Вызывает CompleteDelegate.ExecuteIfBound(Results)
```

<a id="sym-611568"></a>

## UGameFeaturesSubsystem::CancelGameFeatureStateChange::__anonfd85459c2002

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2646 · function

```
UGameFeaturesSubsystem::CancelGameFeatureStateChange::__anonfd85459c2002(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 2646–2650

```
2645 Захват лямбды — [CancelContext, PluginURL]
2647 Вызывает CancelContext->Results.Add(PluginURL, Result)
2648 Операция — ++CancelContext->NumPluginsCanceled
2649 Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Finished canceling %i GFP transitions", CancelContext->NumPluginsCanceled)
```

<a id="sym-611569"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2654 · function

```
void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugin(const TSharedRef<IPlugin> & Plugin,FBuiltInPluginAdditionalFilters AdditionalFilter,const FGameFeaturePluginLoadComplete & CompleteDelegate)
```

AST с фрагментами · строки 2654–2800

```
2656 Вызывает UE_SCOPED_ENGINE_ACTIVITY(TEXT("Loading GameFeaturePlugin %s"), *Plugin->GetName())
2658 Ветка препроцессора — #if WITH_EDITOR
2659   Объявляет — auto AddUnmountedPluginExplination = [this, &Plugin](const UE::GameFeatures::FResult& Result) { UnmountedPluginNameToExplanation.FindOrAdd(Plugin->GetName()) = UE::GameFeatures::ToString(Result); return Result; };
2664   Ветка препроцессора — #else
2665     Объявляет — auto AddUnmountedPluginExplination = [](const UE::GameFeatures::FResult& Result) { return Result; };
2671 Вызывает UAssetManager::Get().PushBulkScanning()
2672 Операция — ON_SCOPE_EXIT { UAssetManager::Get().PopBulkScanning(); }
2677 Объявляет — const FString& PluginDescriptorFilename = Plugin->GetDescriptorFileName();
2679 Объявляет — FString PluginURL;
2681 Если (PluginDescriptorFilename.IsEmpty())
2683   Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::PluginDetailsNotFound)))
2684   Завершает вызов без значения
2686 Иначе
2686   Если (!GetDefault<UGameFeaturesSubsystemSettings>()->IsValidGameFeaturePlugin(FPaths::ConvertRelativePathToFull(PluginDescriptorFilename)))
2689     Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeValue()))
2690     Завершает вызов без значения
2692   Иначе
2692     Если (!FPaths::FileExists(PluginDescriptorFilename))
2694       Вызывает CompleteDelegate.ExecuteIfBound(AddUnmountedPluginExplination(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::PluginDetailsNotFound)))
2695       Завершает вызов без значения
2698 Объявляет — TSharedPtr<const FGameFeaturePluginDetails> PluginDetails = GetGameFeaturePluginDetailsInternal(PluginDescriptorFilename);
2699 Если (PluginDetails == nullptr)
2701   Вызывает CompleteDelegate.ExecuteIfBound(AddUnmountedPluginExplination(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::PluginDetailsNotFound)))
2703 Иначе
2703   Если (!GetBuiltInGameFeaturePluginURL(Plugin, PluginURL))
2705     Вызывает CompleteDelegate.ExecuteIfBound(AddUnmountedPluginExplination(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::PluginURLNotFound)))
2707   Иначе
2707     Если (FString PluginDisallowedReason; !IsPluginAllowed(PluginURL, &PluginDisallowedReason))
2709       Вызывает CompleteDelegate.ExecuteIfBound( AddUnmountedPluginExplination( UE::GameFeatures::FResult( MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::PluginNotAllowed), FText::Format(NSLOCTEXT("GameFeatures", "PluginDisallowedText", "Plugin disallowed reason: {0}"), FText::FromString(PluginDisallowedReason)) ) ) )
2718     Иначе
2720       Объявляет — FBuiltInGameFeaturePluginBehaviorOptions BehaviorOptions;
2721       Объявляет — const bool bShouldProcess = AdditionalFilter(Plugin->GetDescriptorFileName(), *PluginDetails, BehaviorOptions);
2722       Если (!bShouldProcess)
2724         Вызывает CompleteDelegate.ExecuteIfBound(AddUnmountedPluginExplination(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::PluginFiltered)))
2726       Иначе
2728         Если (UE::GameFeatures::bAllowDownloadingAfterFirstDownloadRequest)
2730           Если (const UGameFeaturePluginStateMachine* GFSM = FindGameFeaturePluginStateMachine(PluginURL))
2732             Объявляет — FGameFeatureProtocolOptions CurrentProtocolOptions = GetProtocolOptions(GFSM);
2733             Если (CurrentProtocolOptions.HasSubtype<FInstallBundlePluginProtocolOptions>())
2735               Объявляет — const FInstallBundlePluginProtocolOptions& CurrentInstallBundleOptions = CurrentProtocolOptions.GetSubtype<FInstallBundlePluginProtocolOptions>();
2736               Обновляет BehaviorOptions.bDoNotDownload операцией &= с CurrentInstallBundleOptions.bDoNotDownload
2740         Объявляет — FGameFeatureProtocolOptions ProtocolOptions;
2741         Если (UGameFeaturesSubsystem::GetPluginURLProtocol(PluginURL) == EGameFeaturePluginProtocol::InstallBundle)
2743           Объявляет — FInstallBundlePluginProtocolOptions InstallBundleOptions;
2744           Записывает в InstallBundleOptions.bAllowIniLoading значение true
2745           Записывает в InstallBundleOptions.bDoNotDownload значение BehaviorOptions.bDoNotDownload
2746           Записывает в ProtocolOptions значение FGameFeatureProtocolOptions(InstallBundleOptions)
2748         Записывает в ProtocolOptions.bForceSyncLoading значение BehaviorOptions.bForceSyncLoading
2749         Записывает в ProtocolOptions.bLogWarningOnForcedDependencyCreation значение BehaviorOptions.bLogWarningOnForcedDependencyCreation
2750         Записывает в ProtocolOptions.bLogErrorOnForcedDependencyCreation значение BehaviorOptions.bLogErrorOnForcedDependencyCreation
2751         Записывает в ProtocolOptions.bBatchProcess значение BehaviorOptions.bBatchProcess
2753         Объявляет — bool bFoundExisting = false;
2754         Объявляет — UGameFeaturePluginStateMachine* StateMachine = FindOrCreateGameFeaturePluginStateMachine(PluginURL, ProtocolOptions, &bFoundExisting);
2755         Если (bFoundExisting && ShouldUpdatePluginProtocolOptions(StateMachine, ProtocolOptions))
2757           Объявляет — const UE::GameFeatures::FResult Result = UpdateGameFeatureProtocolOptions(StateMachine, ProtocolOptions);
2758           Если (Result.HasError())
2760             Вызывает CompleteDelegate.ExecuteIfBound(Result)
2761             Завершает вызов без значения
2765         Объявляет — EGameFeaturePluginState MaximumState = EGameFeaturePluginState::Active;
2766         Выбор ветви — switch (BehaviorOptions.MaximumState)
2768           Ветка EGameFeatureTargetState::Installed
2768             Записывает в MaximumState значение EGameFeaturePluginState::Installed
2768             Выходит из ближайшего цикла или switch — break;
2769           Ветка EGameFeatureTargetState::Registered
2769             Записывает в MaximumState значение EGameFeaturePluginState::Registered
2769             Выходит из ближайшего цикла или switch — break;
2770           Ветка EGameFeatureTargetState::Loaded
2770             Записывает в MaximumState значение EGameFeaturePluginState::Loaded
2770             Выходит из ближайшего цикла или switch — break;
2771           Ветка EGameFeatureTargetState::Active
2771             Записывает в MaximumState значение EGameFeaturePluginState::Active
2771             Выходит из ближайшего цикла или switch — break;
2774         Вызывает UE_CLOGFMT(bFoundExisting && StateMachine->StateProperties.CurrentState > MaximumState, LogGameFeatures, Error, "Attempted to limit builtin GFP {PluginName} to state {MaximumState} but it was already in a higher state {CurrentState}", Plugin->GetName(), MaximumState, StateMachine->StateProperties.CurrentState)
2777         Записывает в StateMachine->StateProperties.MaximumState значение MaximumState
2779         Объявляет — EBuiltInAutoState InitialAutoState = (BehaviorOptions.AutoStateOverride != EBuiltInAutoState::Invalid) ? BehaviorOptions.AutoStateOverride : PluginDetails->BuiltInAutoState;
2781         Если (InitialAutoState < EBuiltInAutoState::Registered && IsRunningCookCommandlet())
2783           Вызывает UE_LOGF(LogGameFeatures, Display, "%ls will be set to Registered for cooking", *Plugin->GetName())
2784           Записывает в InitialAutoState значение EBuiltInAutoState::Registered
2786         Объявляет — const EGameFeaturePluginState DestinationState = ConvertInitialFeatureStateToTargetState(InitialAutoState);
2788         Вызывает SetWasLoadedAsBuiltIn(StateMachine)
2791         Объявляет — FGameFeaturePluginStateRange Destination(DestinationState, EGameFeaturePluginState::Active);
2792         Вызывает ChangeGameFeatureDestination(StateMachine, ProtocolOptions, Destination, FGameFeaturePluginChangeStateComplete::CreateWeakLambda(this, [this, StateMachine, Destination, CompleteDelegate](const UE::GameFeatures::FResult& Result) { LoadBuiltInGameFeaturePluginComplete(Result, StateMachine, Destination); CompleteDelegate.ExecuteIfBound(Result); }))
```

<a id="sym-611570"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugin::__anonfd85459c2102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2660 · function

```
UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugin::__anonfd85459c2102(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 2660–2663

```
2659 Захват лямбды — [this, &Plugin]
2661 Записывает в UnmountedPluginNameToExplanation.FindOrAdd(Plugin->GetName()) значение UE::GameFeatures::ToString(Result)
2662 Возвращает Result
```

<a id="sym-611571"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugin::__anonfd85459c2202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2666 · function

```
UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugin::__anonfd85459c2202(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 2666–2668

```
2665 Захват лямбды — []
2667 Возвращает Result
```

<a id="sym-611572"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugin::__anonfd85459c2302

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2794 · function

```
UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugin::__anonfd85459c2302(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 2794–2797

```
2793 Захват лямбды — [this, StateMachine, Destination, CompleteDelegate]
2795 Вызывает LoadBuiltInGameFeaturePluginComplete(Result, StateMachine, Destination)
2796 Вызывает CompleteDelegate.ExecuteIfBound(Result)
```

<a id="sym-611573"></a>

## FBuiltInPluginLoadTimeTrackerScope::FBuiltInPluginLoadTimeTrackerScope

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2807 · function

```
FBuiltInPluginLoadTimeTrackerScope::FBuiltInPluginLoadTimeTrackerScope(FBuiltInPluginLoadTimeTracker & InTracker,const TSharedRef<IPlugin> & Plugin)
```

Границы Ctags · строки 2807–2807

```
2807 Пустое тело функции.
```

<a id="sym-611574"></a>

## FBuiltInPluginLoadTimeTracker::FBuiltInPluginLoadTimeTracker

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2813 · function

```
FBuiltInPluginLoadTimeTracker::FBuiltInPluginLoadTimeTracker()
```

AST · строки 2813–2816

```
2815 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-611575"></a>

## FBuiltInPluginLoadTimeTracker::~FBuiltInPluginLoadTimeTracker

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2818 · function

```
FBuiltInPluginLoadTimeTracker::~FBuiltInPluginLoadTimeTracker()
```

AST · строки 2818–2843

```
2820 Объявляет — double TotalLoadTime = FPlatformTime::Seconds() - StartTime;
2821 Вызывает UE_LOGF(LogGameFeatures, Display, "Total built in plugin load time %.4fs", TotalLoadTime)
2823 Если (PluginLoadTimes.Num() > 0)
2825   Вызывает UE_LOGF(LogGameFeatures, Display, "There were %d built in plugins that took longer than %.4fs to load. Listing worst offenders.", PluginLoadTimes.Num(), UE::GameFeatures::GBuiltInPluginLoadTimeReportThreshold)
2826   Объявляет — const int32 NumToReport = FMath::Min(PluginLoadTimes.Num(), UE::GameFeatures::GBuiltInPluginLoadTimeMaxReportCount);
2827   Вызывает Algo::Sort(PluginLoadTimes, [](const TPair<FString, double>& A, TPair<FString, double>& B) { return A.Value > B.Value; })
2828   Цикл — for (int32 PluginIdx = 0; PluginIdx < NumToReport; ++PluginIdx)
2830     Объявляет — const TPair<FString, double>& Plugin = PluginLoadTimes[PluginIdx];
2831     Объявляет — double LoadTime = Plugin.Value;
2832     Если (LoadTime >= UE::GameFeatures::GBuiltInPluginLoadTimeErrorThreshold)
2834       Вызывает UE_LOGF(LogGameFeatures, Warning, "%ls took %.4f seconds to load. Something was done to significantly increase the load time of this plugin and it is now well outside what is acceptable. Reduce the load time to much less than %.4f seconds. Ideally, reduce the load time to less than %.4f seconds.", *Plugin.Key, Plugin.Value, UE::GameFeatures::GBuiltInPluginLoadTimeErrorThreshold, UE::GameFeatures::GBuiltInPluginLoadTimeReportThreshold)
2837     Иначе
2839       Вызывает UE_LOGF(LogGameFeatures, Display, "  %.4fs\t%ls", Plugin.Value, *Plugin.Key)
```

<a id="sym-611576"></a>

## FBuiltInPluginLoadTimeTracker::~FBuiltInPluginLoadTimeTracker::__anonfd85459c2402

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2827 · function

```
FBuiltInPluginLoadTimeTracker::~FBuiltInPluginLoadTimeTracker::__anonfd85459c2402(const TPair<FString, double>& A, TPair<FString, double>& B)
```

Лямбда AST · строки 2827–2827

```
2827 Захват лямбды — []
2827 Возвращает A.Value > B.Value
```

<a id="sym-611577"></a>

## FBuiltInPluginLoadTimeTracker::ReportPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2845 · function

```
void FBuiltInPluginLoadTimeTracker::ReportPlugin(const FString & PluginName,double LoadTime)
```

Передаёт управление PluginLoadTimes.Emplace с аргументами PluginName, LoadTime. Сам вызов записан как отдельная инструкция.

AST · строки 2845–2848

```
2847 Вызывает PluginLoadTimes.Emplace(PluginName, LoadTime)
```

<a id="sym-611578"></a>

## FBuiltInPluginLoadTimeTrackerScope::FBuiltInPluginLoadTimeTrackerScope

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2858 · function

```
FBuiltInPluginLoadTimeTrackerScope::FBuiltInPluginLoadTimeTrackerScope(FBuiltInPluginLoadTimeTracker & InTracker,const TSharedRef<IPlugin> & Plugin)
```

AST · строки 2858–2860

```
2859 Инициализирует — : Tracker(InTracker), PluginName(Plugin->GetName()), StartTime(FPlatformTime::Seconds())
2860 Пустое тело функции.
```

<a id="sym-611579"></a>

## FBuiltInPluginLoadTimeTrackerScope::~FBuiltInPluginLoadTimeTrackerScope

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2862 · function

```
FBuiltInPluginLoadTimeTrackerScope::~FBuiltInPluginLoadTimeTrackerScope()
```

AST · строки 2862–2869

```
2864 Объявляет — double LoadTime = FPlatformTime::Seconds() - StartTime;
2865 Если (LoadTime >= UE::GameFeatures::GBuiltInPluginLoadTimeReportThreshold)
2867   Вызывает Tracker.ReportPlugin(PluginName, LoadTime)
```

<a id="sym-611580"></a>

## UGameFeaturesSubsystem::GetInternalEnabledPlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2879 · function

```
TArray<TSharedRef<IPlugin>> UGameFeaturesSubsystem::GetInternalEnabledPlugins() const
```

AST · строки 2879–2895

```
2881 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UGameFeaturesSubsystem::GetInternalEnabledPlugins")
2882 Объявляет — TArray<TSharedRef<IPlugin>> EnabledPlugins = IPluginManager::Get().GetEnabledPlugins();
2884 Если (UE::GameFeatures::bTrimNonStartupEnabledPlugins)
2886   Объявляет — const TSet<FString>& CompiledInPlugins = IPluginManager::Get().GetPluginsEnabledAtStartup();
2887   Вызывает EnabledPlugins.RemoveAllSwap([&CompiledInPlugins](const TSharedRef<IPlugin>& Plugin) { const bool bRemove = !CompiledInPlugins.Contains(Plugin->GetName()); return bRemove; })
2894 Возвращает EnabledPlugins
```

<a id="sym-611581"></a>

## UGameFeaturesSubsystem::GetInternalEnabledPlugins::__anonfd85459c2502

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2888 · function

```
UGameFeaturesSubsystem::GetInternalEnabledPlugins::__anonfd85459c2502(const TSharedRef<IPlugin>& Plugin)
```

Лямбда AST · строки 2888–2891

```
2887 Захват лямбды — [&CompiledInPlugins]
2889 Объявляет — const bool bRemove = !CompiledInPlugins.Contains(Plugin->GetName());
2890 Возвращает bRemove
```

<a id="sym-611582"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2897 · function

```
void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins(FBuiltInPluginAdditionalFilters AdditionalFilter,const FBuiltInGameFeaturePluginsLoaded & InCompleteDelegate)
```

AST · строки 2897–2901

```
2899 Объявляет — FBuiltInPluginAdditionalFilters_Copyable NullCopyable;
2900 Вызывает LoadBuiltInGameFeaturePluginsInternal(GetInternalEnabledPlugins(), AdditionalFilter, NullCopyable, 0, InCompleteDelegate)
```

<a id="sym-611583"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins_Amortized

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2903 · function

```
void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins_Amortized(const FBuiltInPluginAdditionalFilters_Copyable & AdditionalFilter_Copyable,int32 AmortizeRate,const FBuiltInGameFeaturePluginsLoaded & InCompleteDelegate)
```

AST · строки 2903–2906

```
2905 Вызывает LoadBuiltInGameFeaturePluginsInternal(GetInternalEnabledPlugins(), AdditionalFilter_Copyable, AdditionalFilter_Copyable, AmortizeRate, InCompleteDelegate)
```

<a id="sym-611584"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins_Amortized

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2908 · function

```
void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins_Amortized(const TArray<TSharedRef<IPlugin>> & Plugins,const FBuiltInPluginAdditionalFilters_Copyable & AdditionalFilter_Copyable,int32 AmortizeRate,const FBuiltInGameFeaturePluginsLoaded & InCompleteDelegate)
```

Передаёт управление LoadBuiltInGameFeaturePluginsInternal с аргументами Plugins, AdditionalFilter_Copyable, AdditionalFilter_Copyable, AmortizeRate, InCompleteDelegate. Сам вызов записан как отдельная инструкция.

AST · строки 2908–2911

```
2910 Вызывает LoadBuiltInGameFeaturePluginsInternal(Plugins, AdditionalFilter_Copyable, AdditionalFilter_Copyable, AmortizeRate, InCompleteDelegate)
```

<a id="sym-611585"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2913 · function

```
void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal(TArray<TSharedRef<IPlugin>> Plugins,FBuiltInPluginAdditionalFilters AdditionalFilter,const FBuiltInPluginAdditionalFilters_Copyable & AdditionalFilter_Copyable,int32 AmortizeRate,const FBuiltInGameFeaturePluginsLoaded & InCompleteDelegate)
```

AST · строки 2913–3023

```
2915 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UGameFeaturesSubsystem::LoadBuiltInGameFeaturePlugins")
2917 Если (UE::GameFeatures::bSkipBuiltInGameFeatures)
2919   Вызывает UE_LOGF(LogGameFeatures, Log, "Skipping built-in GFP loading (GameFeaturePlugin.SkipBuiltInGameFeatures)")
2920   Вызывает InCompleteDelegate.ExecuteIfBound(TMap<FString, UE::GameFeatures::FResult>())
2921   Завершает вызов без значения
2924 Объявляет — TSharedRef<FAmmortizedLoadContext> LoadContext = MakeShared<FAmmortizedLoadContext>();
2925 Объявляет — FGuid ReferenceGuid = FGuid::NewGuid();
2926 Записывает в LoadContext->GUID значение ReferenceGuid
2927 Вызывает ActiveAmmoritzedLoads.Add(ReferenceGuid, LoadContext)
2929 Записывает в LoadContext->CompleteDelegate значение InCompleteDelegate
2931 Объявляет — FBuiltInPluginLoadTimeTracker PluginLoadTimeTracker;
2933 Вызывает LoadContext->Results.Reserve(Plugins.Num())
2934 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
2936   Вызывает LoadContext->Results.Add(Plugin->GetName(), MakeError("Pending"))
2939 Объявляет — const int32 NumPluginsToLoad = Plugins.Num();
2940 Вызывает UE_LOGFMT(LogGameFeatures, Log, "Loading {Num} BuiltIn GameFeaturePlugins. {Amortized}. {Plugins}.", NumPluginsToLoad, AmortizeRate > 0 ? TEXT("Amortized") : TEXT("Not Amortized"), [&Plugins]() { TArray<FString> Names; for (const TSharedRef<IPlugin>& Plugin : Plugins) { Names.Add(Plugin->GetName()); } return Names; }())
2954 Объявляет — TArray<TSharedRef<IPlugin>> Dependencies;
2955 Объявляет — auto GetPluginDependencies = [&Dependencies](TSharedRef<IPlugin> CurrentPlugin) { IPluginManager& PluginManager = IPluginManager::Get(); Dependencies.Reset(); const FPluginDescriptor& Desc = CurrentPlugin->GetDescriptor(); for (const FPluginReferenceDescriptor& Dependency : Desc.Plugins) { if (Dependency.bEnabled) { if (TSharedPtr<IPlugin> FoundPlugin = PluginManager.FindEnabledPlugin(Dependency.Name)) { Dependencies.Add(FoundPlugin.ToSharedRef()); } } } return Dependencies; };
2975 Вызывает Algo::TopologicalSort(Plugins, GetPluginDependencies)
2977 Объявляет — auto ProcessGameFeaturePlugin = [this](const TSharedRef<IPlugin>& PluginToProcess, const TSharedRef<FAmmortizedLoadContext>& LoadContextToProcess, const FBuiltInPluginAdditionalFilters& AdditionalFilterForProcess) { LoadBuiltInGameFeaturePlugin(PluginToProcess, AdditionalFilterForProcess, FGameFeaturePluginLoadComplete::CreateLambda([LoadContextToProcess, PluginToProcess](const UE::GameFeatures::FResult& Result) { LoadContextToProcess->Results.Add(PluginToProcess->GetName(), Result); ++LoadContextToProcess->NumPluginsLoaded; UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Loading %i builtins", LoadContextToProcess->NumPluginsLoaded); })); };
2987 Если (AmortizeRate > 0 && NumPluginsToLoad > 0)
2989   Записывает в LoadContext->PluginAmortizeRate значение AmortizeRate
2990   Записывает в LoadContext->AmortizedPluginsRemaining значение Plugins
2992   Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateWeakLambda(this, [this, LoadContext, AdditionalFilter_Copyable, ProcessGameFeaturePlugin](float) { if (GameSpecificPolicies && !LoadContext->bCancelled) { // This PluginAmortizeRate use to be how many GFPs per tick, but we have moved this rate to mean milliseconds now double MaxMillisecondsPerFrame = LoadContext->PluginAmortizeRate / 1000.0; double StartTime = FPlatformTime::Seconds(); int32 NumPluginsThisFrame = 0; int32 NumPluginsLeft = LoadContext->AmortizedPluginsRemaining.Num(); do { const TSharedRef<IPlugin>& Plugin = LoadContext->AmortizedPluginsRemaining[NumPluginsThisFrame++]; ProcessGameFeaturePlugin(Plugin, LoadContext, AdditionalFilter_Copyable); } while (FPlatformTime::Seconds() - StartTime < MaxMillisecondsPerFrame && NumPluginsThisFrame < NumPluginsLeft); LoadContext->AmortizedPluginsRemaining.RemoveAt(0, NumPluginsThisFrame); } return GameSpecificPolicies && LoadContext->AmortizedPluginsRemaining.Num() > 0 && !LoadContext->bCancelled; }))
3013 Иначе
3016   Объявляет — UE::GameFeatures::FScopedPauseStateMachineExecution PauseExecution(UE::GameFeatures::bLoadBuiltin_DeferExecution ? StateMachineExecutor.Get() : nullptr);
3017   Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
3019     Объявляет — FBuiltInPluginLoadTimeTrackerScope TrackerScope(PluginLoadTimeTracker, Plugin);
3020     Вызывает ProcessGameFeaturePlugin(Plugin, LoadContext, AdditionalFilter)
```

<a id="sym-611586"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal::__anonfd85459c2602

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2944 · function

```
UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal::__anonfd85459c2602()
```

Лямбда AST · строки 2944–2951

```
2943 Захват лямбды — [&Plugins]
2945 Объявляет — TArray<FString> Names;
2946 Перебор — for (const TSharedRef<IPlugin>& Plugin : Plugins)
2948   Вызывает Names.Add(Plugin->GetName())
2950 Возвращает Names
```

<a id="sym-611587"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal::__anonfd85459c2702

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2957 · function

```
UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal::__anonfd85459c2702(TSharedRef<IPlugin> CurrentPlugin)
```

Лямбда AST · строки 2957–2973

```
2956 Захват лямбды — [&Dependencies]
2958 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
2959 Вызывает Dependencies.Reset()
2961 Объявляет — const FPluginDescriptor& Desc = CurrentPlugin->GetDescriptor();
2962 Перебор — for (const FPluginReferenceDescriptor& Dependency : Desc.Plugins)
2964   Если (Dependency.bEnabled)
2966     Если (TSharedPtr<IPlugin> FoundPlugin = PluginManager.FindEnabledPlugin(Dependency.Name))
2968       Вызывает Dependencies.Add(FoundPlugin.ToSharedRef())
2972 Возвращает Dependencies
```

<a id="sym-611588"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal::__anonfd85459c2802

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2978 · function

```
UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal::__anonfd85459c2802(const TSharedRef<IPlugin>& PluginToProcess, const TSharedRef<FAmmortizedLoadContext>& LoadContextToProcess, const FBuiltInPluginAdditionalFilters& AdditionalFilterForProcess)
```

Лямбда AST · строки 2978–2985

```
2977 Захват лямбды — [this]
2979 Вызывает LoadBuiltInGameFeaturePlugin(PluginToProcess, AdditionalFilterForProcess, FGameFeaturePluginLoadComplete::CreateLambda([LoadContextToProcess, PluginToProcess](const UE::GameFeatures::FResult& Result) { LoadContextToProcess->Results.Add(PluginToProcess->GetName(), Result); ++LoadContextToProcess->NumPluginsLoaded; UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Loading %i builtins", LoadContextToProcess->NumPluginsLoaded); }))
```

<a id="sym-611589"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal::__anonfd85459c2802::__anonfd85459c2902

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2980 · function

```
UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal::__anonfd85459c2802::__anonfd85459c2902(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 2980–2984

```
2979 Захват лямбды — [LoadContextToProcess, PluginToProcess]
2981 Вызывает LoadContextToProcess->Results.Add(PluginToProcess->GetName(), Result)
2982 Операция — ++LoadContextToProcess->NumPluginsLoaded
2983 Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Finished Loading %i builtins", LoadContextToProcess->NumPluginsLoaded)
```

<a id="sym-611590"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal::__anonfd85459c2a02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 2993 · function

```
UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginsInternal::__anonfd85459c2a02(float)
```

Лямбда AST · строки 2993–3011

```
2992 Захват лямбды — [this, LoadContext, AdditionalFilter_Copyable, ProcessGameFeaturePlugin]
2994 Если (GameSpecificPolicies && !LoadContext->bCancelled)
2997   Объявляет — double MaxMillisecondsPerFrame = LoadContext->PluginAmortizeRate / 1000.0;
2998   Объявляет — double StartTime = FPlatformTime::Seconds();
2999   Объявляет — int32 NumPluginsThisFrame = 0;
3000   Объявляет — int32 NumPluginsLeft = LoadContext->AmortizedPluginsRemaining.Num();
3002   Тело цикла — do
3004     Объявляет — const TSharedRef<IPlugin>& Plugin = LoadContext->AmortizedPluginsRemaining[NumPluginsThisFrame++];
3005     Вызывает ProcessGameFeaturePlugin(Plugin, LoadContext, AdditionalFilter_Copyable)
3002   Условие продолжения — (FPlatformTime::Seconds() - StartTime < MaxMillisecondsPerFrame && NumPluginsThisFrame < NumPluginsLeft)
3008   Вызывает LoadContext->AmortizedPluginsRemaining.RemoveAt(0, NumPluginsThisFrame)
3010 Возвращает GameSpecificPolicies && LoadContext->AmortizedPluginsRemaining.Num() > 0 && !LoadContext->bCancelled
```

<a id="sym-611591"></a>

## UGameFeaturesSubsystem::GetPluginURLByName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3025 · function

```
bool UGameFeaturesSubsystem::GetPluginURLByName(FStringView PluginName,FString & OutPluginURL) const
```

AST с фрагментами · строки 3025–3038

```
3027 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::TReadScopeLock ReadLock(GameFeaturePluginNameToPathMapLock);
3030 Если (const FPluginString* PluginURL = GameFeaturePluginNameToPathMap.FindByHash(GetTypeHash(PluginName), TO_PLUGIN_STRING(PluginName)))
3032   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OutPluginURL = FString(*PluginURL);
3034   Возвращает true
3037 Возвращает false
```

<a id="sym-611592"></a>

## UGameFeaturesSubsystem::GetPluginURLByName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3040 · function

```
bool UGameFeaturesSubsystem::GetPluginURLByName(FUtf8StringView PluginName,FString & OutPluginURL) const
```

AST с фрагментами · строки 3040–3052

```
3042 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::TReadScopeLock ReadLock(GameFeaturePluginNameToPathMapLock);
3044 Если (const FPluginString* PluginURL = GameFeaturePluginNameToPathMap.FindByHash(GetTypeHash(PluginName), FPluginString(PluginName)))
3046   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS OutPluginURL = FString(*PluginURL);
3048   Возвращает true
3051 Возвращает false
```

<a id="sym-611593"></a>

## UGameFeaturesSubsystem::GetPluginFilenameFromPluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3054 · function

```
FString UGameFeaturesSubsystem::GetPluginFilenameFromPluginURL(const FString & PluginURL) const
```

AST · строки 3054–3063

```
3056 Объявляет — FString PluginFilename;
3057 Объявляет — const UGameFeaturePluginStateMachine* GFSM = FindGameFeaturePluginStateMachine(PluginURL);
3058 Если (GFSM == nullptr || !GetPluginFilename(GFSM, PluginFilename))
3060   Вызывает UE_LOGF(LogGameFeatures, Error, "UGameFeaturesSubsystem could not get the plugin path from the plugin URL. URL:%ls ", *PluginURL)
3062 Возвращает PluginFilename
```

<a id="sym-611594"></a>

## UGameFeaturesSubsystem::GetPluginNameFromPluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3065 · function

```
FString UGameFeaturesSubsystem::GetPluginNameFromPluginURL(const FString & PluginURL) const
```

AST · строки 3065–3074

```
3067 Объявляет — const UGameFeaturePluginStateMachine* GFSM = FindGameFeaturePluginStateMachine(PluginURL);
3068 Если (GFSM == nullptr)
3070   Вызывает UE_LOGF(LogGameFeatures, Error, "UGameFeaturesSubsystem could not get the plugin name from the plugin URL. URL:%ls ", *PluginURL)
3071   Возвращает FString()
3073 Возвращает GetPluginName(GFSM)
```

<a id="sym-611595"></a>

## UGameFeaturesSubsystem::FixPluginPackagePath

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3076 · function

```
void UGameFeaturesSubsystem::FixPluginPackagePath(FString & PathToFix,const FString & PluginRootPath,bool bMakeRelativeToPluginRoot)
```

AST · строки 3076–3090

```
3078 Если (bMakeRelativeToPluginRoot)
3081   Вызывает PathToFix.RemoveFromStart(PluginRootPath)
3083 Иначе
3085   Если (!FPackageName::IsValidLongPackageName(PathToFix))
3087     Записывает в PathToFix значение PluginRootPath / PathToFix
```

<a id="sym-611596"></a>

## UGameFeaturesSubsystem::GetLoadedGameFeaturePluginFilenamesForCooking

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3092 · function

```
void UGameFeaturesSubsystem::GetLoadedGameFeaturePluginFilenamesForCooking(TArray<FString> & OutLoadedPluginFilenames) const
```

AST · строки 3092–3106

```
3094 Цикл — for (auto StateMachineIt = GameFeaturePluginStateMachines.CreateConstIterator(); StateMachineIt; ++StateMachineIt)
3096   Объявляет — UGameFeaturePluginStateMachine* GFSM = StateMachineIt.Value();
3097   Если (GFSM && GetCurrentState(GFSM) > EGameFeaturePluginState::Installed)
3099     Объявляет — FString PluginFilename;
3100     Если (GetPluginFilename(GFSM, PluginFilename))
3102       Вызывает OutLoadedPluginFilenames.Add(PluginFilename)
```

<a id="sym-611597"></a>

## UGameFeaturesSubsystem::GetPluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3108 · function

```
EGameFeaturePluginState UGameFeaturesSubsystem::GetPluginState(const FString & PluginURL) const
```

AST · строки 3108–3112

```
3110 Объявляет — FGameFeaturePluginIdentifier PluginIdentifier(PluginURL);
3111 Возвращает GetPluginState(PluginIdentifier)
```

<a id="sym-611598"></a>

## UGameFeaturesSubsystem::GetPluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3114 · function

```
EGameFeaturePluginState UGameFeaturesSubsystem::GetPluginState(FGameFeaturePluginIdentifier PluginIdentifier) const
```

AST · строки 3114–3124

```
3116 Если (UGameFeaturePluginStateMachine* StateMachine = FindGameFeaturePluginStateMachine(PluginIdentifier))
3118   Возвращает GetCurrentState(StateMachine)
3120 Иначе
3122   Возвращает EGameFeaturePluginState::UnknownStatus
```

<a id="sym-611599"></a>

## UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3126 · function

```
bool UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginDetails(const TSharedRef<IPlugin> & Plugin,struct FGameFeaturePluginDetails & OutPluginDetails) const
```

AST · строки 3126–3135

```
3128 Объявляет — TSharedPtr<const FGameFeaturePluginDetails> Ptr = GetBuiltInGameFeaturePluginDetails(Plugin);
3129 Если (Ptr)
3131   Записывает в OutPluginDetails значение *Ptr
3132   Возвращает true
3134 Возвращает false
```

<a id="sym-611600"></a>

## UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3137 · function

```
TSharedPtr<const FGameFeaturePluginDetails> UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginDetails(const TSharedRef<IPlugin> & Plugin) const
```

AST · строки 3137–3147

```
3139 Объявляет — const FString& PluginDescriptorFilename = Plugin->GetDescriptorFileName();
3141 Если (!PluginDescriptorFilename.IsEmpty() && GetDefault<UGameFeaturesSubsystemSettings>()->IsValidGameFeaturePlugin(PluginDescriptorFilename))
3143   Возвращает GetGameFeaturePluginDetailsInternal(PluginDescriptorFilename)
3146 Возвращает {}
```

<a id="sym-611601"></a>

## UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3150 · function

```
bool UGameFeaturesSubsystem::GetBuiltInGameFeaturePluginURL(const TSharedRef<IPlugin> & Plugin,FString & OutPluginURL) const
```

AST · строки 3150–3169

```
3155 Объявляет — const FString& PluginDescriptorFilename = Plugin->GetDescriptorFileName();
3157 Если (!PluginDescriptorFilename.IsEmpty() && GetDefault<UGameFeaturesSubsystemSettings>()->IsValidGameFeaturePlugin(FPaths::ConvertRelativePathToFull(PluginDescriptorFilename)))
3159   Объявляет — const FString& PluginName = Plugin->GetName();
3160   Объявляет — bool bFoundPluginURL = GetPluginURLByName(PluginName, OutPluginURL);
3161   Если (!bFoundPluginURL)
3163     Записывает в bFoundPluginURL значение GameSpecificPolicies->GetGameFeaturePluginURL(Plugin, OutPluginURL)
3165   Возвращает bFoundPluginURL
3168 Возвращает false
```

<a id="sym-611602"></a>

## UGameFeaturesSubsystem::GetGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3171 · function

```
bool UGameFeaturesSubsystem::GetGameFeaturePluginDetails(const FString & PluginURL,FGameFeaturePluginDetails & OutPluginDetails) const
```

AST · строки 3171–3181

```
3173 Объявляет — TSharedPtr<const FGameFeaturePluginDetails> PluginDetails = GetGameFeaturePluginDetails(PluginURL);
3174 Если (PluginDetails)
3176   Записывает в OutPluginDetails значение *PluginDetails
3177   Возвращает true
3180 Возвращает false
```

<a id="sym-611603"></a>

## UGameFeaturesSubsystem::GetGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3183 · function

```
TSharedPtr<const FGameFeaturePluginDetails> UGameFeaturesSubsystem::GetGameFeaturePluginDetails(const FString & PluginURL) const
```

AST · строки 3183–3192

```
3185 Объявляет — FStringView PluginPath;
3186 Если (UGameFeaturesSubsystem::ParsePluginURL(PluginURL, nullptr, &PluginPath))
3188   Возвращает GetGameFeaturePluginDetailsInternal(FString(PluginPath))
3191 Возвращает {}
```

<a id="sym-611604"></a>

## UGameFeaturesSubsystem::GetGameFeatureControlsUPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3194 · function

```
bool UGameFeaturesSubsystem::GetGameFeatureControlsUPlugin(const FString & PluginURL,bool & OutGameFeatureControlsUPlugin) const
```

AST · строки 3194–3203

```
3196 Если (UGameFeaturePluginStateMachine* Machine = FindGameFeaturePluginStateMachine(PluginURL))
3198   Записывает в OutGameFeatureControlsUPlugin значение GetProperties(Machine).bAddedPluginToManager
3199   Возвращает true
3202 Возвращает false
```

<a id="sym-611605"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePluginDetailsAsync

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3205 · function

```
UE::Tasks::TTask<TSharedPtr<const FGameFeaturePluginDetails>> UGameFeaturesSubsystem::LoadGameFeaturePluginDetailsAsync(const FString & PluginDescriptorFilename) const
```

AST · строки 3205–3325

```
3207 Объявляет — using namespace UE::Tasks;
3209 Если (PluginDescriptorFilename.IsEmpty())
3211   Возвращает MakeCompletedTask<TSharedPtr<const FGameFeaturePluginDetails>>()
3214 Если (!GameSpecificPolicies->ShouldReadPluginDetails(PluginDescriptorFilename))
3216   Возвращает MakeCompletedTask<TSharedPtr<const FGameFeaturePluginDetails>>()
3220 Объявляет — UE::TReadScopeLock ReadLock(CachedGameFeaturePluginDetailsLock);
3221 Если (TSharedRef<const FGameFeaturePluginDetails>* PluginDetails = CachedPluginDetailsByFilename.Find(PluginDescriptorFilename))
3223   Возвращает MakeCompletedTask<TSharedPtr<const FGameFeaturePluginDetails>>(*PluginDetails)
3228 Если (WITH_EDITOR || FPluginDescriptor::CustomPluginDescriptorReaderDelegate.IsBound())
3233   Объявляет — auto CompleteAndCache = [this, PluginDescriptorFilename](TSharedPtr<const FGameFeaturePluginDetails> Result) { if (Result) { UE::TWriteScopeLock Lock(CachedGameFeaturePluginDetailsLock); CachedPluginDetailsByFilename.Add(PluginDescriptorFilename, Result.ToSharedRef()); } return MakeCompletedTask<TSharedPtr<const FGameFeaturePluginDetails>>(Result); };
3243   Ветка препроцессора — #if WITH_EDITOR
3247     Объявляет — bool bPluginWasAdded = false;
3248     Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(FPathViews::GetBaseFilename(PluginDescriptorFilename));
3249     Если (!Plugin.IsValid())
3251       Если (IPluginManager::Get().AddToPluginsList(PluginDescriptorFilename))
3253         Записывает в bPluginWasAdded значение true
3254         Записывает в Plugin значение IPluginManager::Get().FindPlugin(FPathViews::GetBaseFilename(PluginDescriptorFilename))
3258     Если (Plugin)
3260       Если (TSharedPtr<FJsonObject> ObjectPtr = Plugin->GetDescriptorJson())
3262         Объявляет — TSharedPtr<const FGameFeaturePluginDetails> OutPluginDetails = ParseGameFeaturePluginDetails(PluginDescriptorFilename, ObjectPtr.ToSharedRef());
3263         Если (bPluginWasAdded)
3265           Вызывает verify(IPluginManager::Get().RemoveFromPluginsList(PluginDescriptorFilename))
3267         Возвращает CompleteAndCache(OutPluginDetails)
3272   Если (FPluginDescriptor::CustomPluginDescriptorReaderDelegate.IsBound())
3274     Объявляет — bool TryWithNative = false;
3275     Объявляет — FText FailReason;
3276     Объявляет — TSharedPtr<FJsonObject> ObjectPtr;
3277     Объявляет — bool Success = FPluginDescriptor::CustomPluginDescriptorReaderDelegate.Execute(*PluginDescriptorFilename, &FailReason, ObjectPtr, TryWithNative);
3278     Если (!TryWithNative)
3280       Если (Success)
3282         Объявляет — TSharedPtr<const FGameFeaturePluginDetails> OutPluginDetails = ParseGameFeaturePluginDetails(PluginDescriptorFilename, ObjectPtr.ToSharedRef());
3283         Возвращает CompleteAndCache(OutPluginDetails)
3285       Иначе
3287         Вызывает UE_LOGFMT(LogGameFeatures, Error, "Failed to read plugin descriptor {Filename}. Reason: {FailReason}", PluginDescriptorFilename, FailReason.ToString())
3288         Возвращает CompleteAndCache({})
3294   Объявляет — FString FileContents;
3295   Если (!FFileHelper::LoadFileToString(FileContents, *PluginDescriptorFilename))
3297     Вызывает UE_LOGF(LogGameFeatures, Error, "UGameFeaturesSubsystem could not load plugin descriptor. Failed to read file. File:%ls Error:%d", *PluginDescriptorFilename, FPlatformMisc::GetLastError())
3298     Возвращает CompleteAndCache({})
3302   Объявляет — TSharedPtr<const FGameFeaturePluginDetails> OutPluginDetails = ParseGameFeaturePluginDetails(PluginDescriptorFilename, FileContents);
3303   Возвращает CompleteAndCache(OutPluginDetails)
3305 Иначе
3308   Объявляет — TTask<TValueOrError<FString, FFileSystemError>> StringTask = FFileHelper::LoadFileToStringAsync(*PluginDescriptorFilename, {});
3309   Возвращает UE::Tasks::Launch(TEXT("ParsePluginDesc"), [StringTask, this, PluginDescriptorFilename]() mutable -> TSharedPtr<const FGameFeaturePluginDetails> { TValueOrError<FString, FFileSystemError>& Result = StringTask.GetResult(); if (Result.HasValue()) { TSharedPtr<const FGameFeaturePluginDetails> Details = ParseGameFeaturePluginDetails(PluginDescriptorFilename, Result.GetValue()); if (Details) { UE::TWriteScopeLock Lock(CachedGameFeaturePluginDetailsLock); CachedPluginDetailsByFilename.Add(PluginDescriptorFilename, Details.ToSharedRef()); } return Details; } return {}; }, UE::Tasks::Prerequisites(StringTask))
```

<a id="sym-611606"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePluginDetailsAsync::__anonfd85459c2b02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3234 · function

```
UGameFeaturesSubsystem::LoadGameFeaturePluginDetailsAsync::__anonfd85459c2b02(TSharedPtr<const FGameFeaturePluginDetails> Result)
```

Лямбда AST · строки 3234–3241

```
3233 Захват лямбды — [this, PluginDescriptorFilename]
3235 Если (Result)
3237   Объявляет — UE::TWriteScopeLock Lock(CachedGameFeaturePluginDetailsLock);
3238   Вызывает CachedPluginDetailsByFilename.Add(PluginDescriptorFilename, Result.ToSharedRef())
3240 Возвращает MakeCompletedTask<TSharedPtr<const FGameFeaturePluginDetails>>(Result)
```

<a id="sym-611607"></a>

## UGameFeaturesSubsystem::LoadGameFeaturePluginDetailsAsync::__anonfd85459c2c02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3310 · function

```
UGameFeaturesSubsystem::LoadGameFeaturePluginDetailsAsync::__anonfd85459c2c02()
```

Лямбда AST · строки 3310–3323

```
3309 Захват лямбды — [StringTask, this, PluginDescriptorFilename]
3311 Объявляет — TValueOrError<FString, FFileSystemError>& Result = StringTask.GetResult();
3312 Если (Result.HasValue())
3314   Объявляет — TSharedPtr<const FGameFeaturePluginDetails> Details = ParseGameFeaturePluginDetails(PluginDescriptorFilename, Result.GetValue());
3315   Если (Details)
3317     Объявляет — UE::TWriteScopeLock Lock(CachedGameFeaturePluginDetailsLock);
3318     Вызывает CachedPluginDetailsByFilename.Add(PluginDescriptorFilename, Details.ToSharedRef())
3320   Возвращает Details
3322 Возвращает {}
```

<a id="sym-611608"></a>

## UGameFeaturesSubsystem::GetGameFeaturePluginDetailsInternal

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3327 · function

```
TSharedPtr<const FGameFeaturePluginDetails> UGameFeaturesSubsystem::GetGameFeaturePluginDetailsInternal(const FString & PluginDescriptorFilename) const
```

AST · строки 3327–3333

```
3329 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_GetPluginDetails)
3330 Объявляет — UE::Tasks::TTask<TSharedPtr<const FGameFeaturePluginDetails>> Task = LoadGameFeaturePluginDetailsAsync(PluginDescriptorFilename);
3331 Вызывает Task.Wait()
3332 Возвращает Task.GetResult()
```

<a id="sym-611609"></a>

## UGameFeaturesSubsystem::ParseGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3336 · function

```
TSharedPtr<const FGameFeaturePluginDetails> UGameFeaturesSubsystem::ParseGameFeaturePluginDetails(const FString & ErrorContext,TArrayView<TCHAR> JsonTxt) const
```

AST · строки 3336–3357

```
3338 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UGameFeaturesSubsystem::ParseGameFeaturePluginDetails")
3339 Объявляет — TValueOrError<UE::Json::FDocument, UE::Json::FParseError> Result = UE::Json::ParseInPlace(JsonTxt);
3340 Если (Result.HasValue())
3342   Если (TOptional<UE::Json::FConstObject> Root = UE::Json::GetRootObject(Result.GetValue()); Root.IsSet())
3344     Возвращает ParseGameFeaturePluginDetails(ErrorContext, Root.GetValue())
3348 Если (Result.HasError())
3350   Вызывает UE_LOGFMT(LogGameFeatures, Error, "Failed to parse plugin descriptor from {ErrorContext}. Error: {Error}", ErrorContext, Result.GetError().CreateMessage(FStringView(JsonTxt)))
3352 Иначе
3354   Вызывает UE_LOGFMT(LogGameFeatures, Error, "Failed to parse plugin descriptor from {ErrorContext}. No root object element?", ErrorContext)
3356 Возвращает {}
```

<a id="sym-611610"></a>

## UGameFeaturesSubsystem::ParseGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3360 · function

```
TSharedPtr<const FGameFeaturePluginDetails> UGameFeaturesSubsystem::ParseGameFeaturePluginDetails(const FString & ErrorContext,UE::Json::FConstObject InObject) const
```

AST · строки 3360–3423

```
3362 Объявляет — FGameFeaturePluginDetails PluginDetails;
3365 Записывает в PluginDetails.bHotfixable значение UE::Json::GetBoolField(InObject, TEXT("Hotfixable")).Get(true)
3368 Записывает в PluginDetails.BuiltInAutoState значение DetermineBuiltInInitialFeatureState(InObject, ErrorContext)
3371 Перебор — for (const FString& ExtraKey : GetDefault<UGameFeaturesSubsystemSettings>()->AdditionalPluginMetadataKeys)
3373   Объявляет — UE::Json::FValue::ConstMemberIterator Field = InObject.FindMember(*ExtraKey);
3374   Если (Field != InObject.MemberEnd())
3376     Вызывает PluginDetails.AdditionalMetadata.Add(TO_PLUGIN_STRING(ExtraKey), UE::Json::ConvertRapidJsonToSharedJsonValue(Field->value))
3378   Иначе
3380     Вызывает PluginDetails.AdditionalMetadata.Add(TO_PLUGIN_STRING(ExtraKey), MakeShared<FJsonValueString>(TEXT("")))
3385 Если (TOptional<UE::Json::FConstArray> PluginsArray = UE::Json::GetArrayField(InObject, TEXT("Plugins")); PluginsArray.IsSet())
3387   Объявляет — constexpr const TCHAR* NameField = TEXT("Name");
3388   Объявляет — constexpr const TCHAR* EnabledField = TEXT("Enabled");
3389   Объявляет — constexpr const TCHAR* ActivateField = TEXT("Activate");
3390   Перебор — for (const UE::Json::FValue& PluginElement : *PluginsArray)
3392     Если (!PluginElement.IsObject())
3394       Переходит к следующей итерации — continue;
3396     Объявляет — UE::Json::FConstObject ElementObject = PluginElement.GetObject();
3398     Объявляет — FStringView DependencyName = UE::Json::GetStringField(ElementObject, NameField).Get({});
3399     Если (DependencyName.IsEmpty())
3401       Вызывает UE_LOGFMT(LogGameFeatures, Error, "Error parsing dependency name in {PluginDescriptorFilename}! Invalid JSON data!", ErrorContext)
3402       Переходит к следующей итерации — continue;
3405     Объявляет — const bool bElementEnabled = UE::Json::GetBoolField(ElementObject, EnabledField).Get(false);
3406     Если (!bElementEnabled)
3408       Вызывает UE_LOGFMT(LogGameFeatures, VeryVerbose, "Skipping adding dependency {DependencyName} in {PluginDescriptorFileName}. Plugin is disabled.", DependencyName, ErrorContext)
3410       Переходит к следующей итерации — continue;
3414     Объявляет — bool bElementActivate = UE::Json::GetBoolField(ElementObject, ActivateField).Get(false);
3416     Объявляет — FGameFeaturePluginReferenceDetails& RefDetails = PluginDetails.PluginDependencies.Emplace_GetRef();
3417     Записывает в RefDetails.PluginName значение TO_PLUGIN_STRING(DependencyName)
3418     Записывает в RefDetails.bShouldActivate значение bElementActivate
3422 Возвращает MakeShared<FGameFeaturePluginDetails>(MoveTemp(PluginDetails))
```

<a id="sym-611611"></a>

## UGameFeaturesSubsystem::ParseGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3426 · function

```
TSharedPtr<const FGameFeaturePluginDetails> UGameFeaturesSubsystem::ParseGameFeaturePluginDetails(const FString & ErrorContext,TSharedRef<FJsonObject> ObjectPtr) const
```

AST · строки 3426–3501

```
3428 Объявляет — FGameFeaturePluginDetails PluginDetails;
3431 Записывает в PluginDetails.bHotfixable значение true
3432 Вызывает ObjectPtr->TryGetBoolField(TEXTVIEW("Hotfixable"), PluginDetails.bHotfixable)
3435 Записывает в PluginDetails.BuiltInAutoState значение DetermineBuiltInInitialFeatureState(ObjectPtr, ErrorContext)
3438 Перебор — for (const FString& ExtraKey : GetDefault<UGameFeaturesSubsystemSettings>()->AdditionalPluginMetadataKeys)
3440   Объявляет — TSharedPtr<FJsonValue> Field = ObjectPtr->TryGetField(ExtraKey);
3441   Если (Field.IsValid())
3443     Вызывает PluginDetails.AdditionalMetadata.Add(TO_PLUGIN_STRING(ExtraKey), Field)
3445   Иначе
3447     Вызывает PluginDetails.AdditionalMetadata.Add(TO_PLUGIN_STRING(ExtraKey), MakeShared<FJsonValueString>(TEXT("")))
3452 Объявляет — const TArray<TSharedPtr<FJsonValue>>* PluginsArray = nullptr;
3453 Вызывает ObjectPtr->TryGetArrayField(TEXTVIEW("Plugins"), PluginsArray)
3454 Если (PluginsArray)
3456   Объявляет — const FStringView NameField = TEXTVIEW("Name");
3457   Объявляет — const FStringView EnabledField = TEXTVIEW("Enabled");
3458   Объявляет — const FStringView ActivateField = TEXTVIEW("Activate");
3459   Перебор — for (const TSharedPtr<FJsonValue>& PluginElement : *PluginsArray)
3461     Если (!PluginElement)
3463       Переходит к следующей итерации — continue;
3466     Объявляет — const TSharedPtr<FJsonObject>* ElementObjectPtr = nullptr;
3467     Вызывает PluginElement->TryGetObject(ElementObjectPtr)
3468     Если (!ElementObjectPtr || !ElementObjectPtr->IsValid())
3470       Переходит к следующей итерации — continue;
3472     Объявляет — const TSharedPtr<FJsonObject>& ElementObject = *ElementObjectPtr;
3474     Объявляет — FString DependencyName;
3475     Вызывает ElementObject->TryGetStringField(NameField, DependencyName)
3476     Если (DependencyName.IsEmpty())
3478       Вызывает UE_LOGFMT(LogGameFeatures, Error, "Error parsing dependency name in {ErrorContext}! Invalid JSON data!", ErrorContext)
3479       Переходит к следующей итерации — continue;
3482     Объявляет — bool bElementEnabled = false;
3483     Вызывает ElementObject->TryGetBoolField(EnabledField, bElementEnabled)
3484     Если (!bElementEnabled)
3486       Вызывает UE_LOGFMT(LogGameFeatures, VeryVerbose, "Skipping adding dependency {DependencyName} in {ErrorContext}. Plugin is disabled.", DependencyName, ErrorContext)
3487       Переходит к следующей итерации — continue;
3491     Объявляет — bool bElementActivate = false;
3492     Вызывает ElementObject->TryGetBoolField(ActivateField, bElementActivate)
3494     Объявляет — FGameFeaturePluginReferenceDetails& RefDetails = PluginDetails.PluginDependencies.Emplace_GetRef();
3495     Записывает в RefDetails.PluginName значение TO_PLUGIN_STRING(DependencyName)
3496     Записывает в RefDetails.bShouldActivate значение bElementActivate
3500 Возвращает MakeShared<FGameFeaturePluginDetails>(MoveTemp(PluginDetails))
```

<a id="sym-611612"></a>

## UGameFeaturesSubsystem::PruneCachedGameFeaturePluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3503 · function

```
void UGameFeaturesSubsystem::PruneCachedGameFeaturePluginDetails(const FString & PluginURL,const FString & PluginDescriptorFilename) const
```

AST · строки 3503–3507

```
3505 Объявляет — UE::TWriteScopeLock WriteLock(CachedGameFeaturePluginDetailsLock);
3506 Вызывает CachedPluginDetailsByFilename.Remove(PluginDescriptorFilename)
```

<a id="sym-611613"></a>

## FGameFeaturePluginPredownloadContext::~FGameFeaturePluginPredownloadContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3548 · function

```
FGameFeaturePluginPredownloadContext::~FGameFeaturePluginPredownloadContext()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3548–3551

```
3550 Вызывает Cleanup()
```

<a id="sym-611614"></a>

## FGameFeaturePluginPredownloadContext::IsComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3553 · function

```
bool FGameFeaturePluginPredownloadContext::IsComplete() const
```

AST · строки 3553–3556

```
3555 Возвращает bIsComplete
```

<a id="sym-611615"></a>

## FGameFeaturePluginPredownloadContext::GetResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3558 · function

```
const UE::GameFeatures::FResult & FGameFeaturePluginPredownloadContext::GetResult() const
```

Границы Ctags · строки 3558–3561

```
3560 Возвращает Result
```

<a id="sym-611616"></a>

## FGameFeaturePluginPredownloadContext::GetProgress

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3563 · function

```
float FGameFeaturePluginPredownloadContext::GetProgress() const
```

AST · строки 3563–3566

```
3565 Возвращает Progress
```

<a id="sym-611617"></a>

## FGameFeaturePluginPredownloadContext::Cancel

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3568 · function

```
void FGameFeaturePluginPredownloadContext::Cancel()
```

AST · строки 3568–3583

```
3570 Записывает в bCanceled значение true
3572 Если (PendingBundleDownloads.Num() > 0)
3574   Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
3575   Если (BundleManager)
3577     Вызывает BundleManager->CancelUpdateContent(PendingBundleDownloads)
3581 Объявляет — UE::TUniqueLock Lock(IoStoreMutex);
3582 Вызывает CancelIoStoreRequests()
```

<a id="sym-611618"></a>

## FGameFeaturePluginPredownloadContext::Tick

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3585 · function

```
bool FGameFeaturePluginPredownloadContext::Tick(float)
```

AST · строки 3585–3590

```
3587 Вызывает UpdateProgress()
3589 Возвращает true
```

<a id="sym-611619"></a>

## FGameFeaturePluginPredownloadContext::Cleanup

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3592 · function

```
void FGameFeaturePluginPredownloadContext::Cleanup()
```

AST · строки 3592–3605

```
3594 Если (TickHandle.IsValid())
3596   Вызывает FTSTicker::RemoveTicker(TickHandle)
3598 Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.RemoveAll(this)
3599 Вызывает IInstallBundleManager::PausedBundleDelegate.RemoveAll(this)
3600 Если (bWaitForBundlesToRelease && PendingBundleReleases.Num() == 0)
3603   Вызывает IInstallBundleManager::ReleasedDelegate.RemoveAll(this)
```

<a id="sym-611620"></a>

## FGameFeaturePluginPredownloadContext::FinishComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3607 · function

```
void FGameFeaturePluginPredownloadContext::FinishComplete()
```

AST · строки 3607–3614

```
3609 Записывает в bIsComplete значение true
3610 Если (OnComplete)
3612   Вызывает OnComplete(Result)
```

<a id="sym-611621"></a>

## FGameFeaturePluginPredownloadContext::SetComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3616 · function

```
void FGameFeaturePluginPredownloadContext::SetComplete()
```

AST · строки 3616–3624

```
3618 Вызывает ReleaseBundlesIfPossible()
3620 Если (PendingBundleReleases.Num() == 0)
3622   Вызывает FinishComplete()
```

<a id="sym-611622"></a>

## FGameFeaturePluginPredownloadContext::SetComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3626 · function

```
void FGameFeaturePluginPredownloadContext::SetComplete(UE::GameFeatures::FResult && InResult)
```

AST · строки 3626–3635

```
3628 Вызывает ReleaseBundlesIfPossible()
3630 Записывает в Result значение MoveTemp(InResult)
3631 Если (PendingBundleReleases.Num() == 0)
3633   Вызывает FinishComplete()
```

<a id="sym-611623"></a>

## FGameFeaturePluginPredownloadContext::SetCompleteCanceled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3637 · function

```
void FGameFeaturePluginPredownloadContext::SetCompleteCanceled()
```

AST · строки 3637–3648

```
3639 Вызывает ReleaseBundlesIfPossible()
3641 Записывает в Result значение MakeError(FString::Printf(TEXT("%.*s%s"), PredownloadErrorNamespace.Len(), PredownloadErrorNamespace.GetData(), TEXT("Canceled")))
3644 Если (PendingBundleReleases.Num() == 0)
3646   Вызывает FinishComplete()
```

<a id="sym-611624"></a>

## FGameFeaturePluginPredownloadContext::Start

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3650 · function

```
void FGameFeaturePluginPredownloadContext::Start(TConstArrayView<FString> PluginURLs)
```

AST · строки 3650–3796

```
3652 Если (bCanceled)
3654   Вызывает SetCompleteCanceled()
3655   Завершает вызов без значения
3658 Перебор — for (const FString& URL : PluginURLs)
3660   Если (UGameFeaturesSubsystem::GetPluginURLProtocol(URL) != EGameFeaturePluginProtocol::InstallBundle)
3663     Переходит к следующей итерации — continue;
3666   Объявляет — TValueOrError<FInstallBundlePluginProtocolMetaData, FString> MaybeInstallBundleOptions = FInstallBundlePluginProtocolMetaData::FromString(URL);
3667   Если (MaybeInstallBundleOptions.HasError())
3669     Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP Predownload failed to parse URL {URL}", ("URL", URL))
3670     Объявляет — UE::GameFeatures::FResult ErrorResult = MakeError(FString::Printf(TEXT("%.*s%s"), PredownloadErrorNamespace.Len(), PredownloadErrorNamespace.GetData(), *MaybeInstallBundleOptions.GetError()));
3673     Вызывает SetComplete(MoveTemp(ErrorResult))
3674     Завершает вызов без значения
3677   Вызывает GFPs.Emplace(URL, MaybeInstallBundleOptions.StealValue())
3680 Если (GFPs.Num() == 0)
3682   Вызывает SetComplete(MakeValue())
3683   Завершает вызов без значения
3686 Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
3687 Если (!BundleManager)
3689   Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP Predownload failed, no Install Bundle Manager found.")
3690   Объявляет — UE::GameFeatures::FResult ErrorResult = MakeError(FString::Printf(TEXT("%.*s%s"), PredownloadErrorNamespace.Len(), PredownloadErrorNamespace.GetData(), TEXT("BundleManager_Null")));
3693   Вызывает SetComplete(MoveTemp(ErrorResult))
3694   Завершает вызов без значения
3697 Объявляет — UGameFeaturesSubsystem& GFPSubSys = UGameFeaturesSubsystem::Get();
3699 Объявляет — bool bAllBundlesUpToDate = true;
3700 Объявляет — TArray<FName> BundlesToInstall;
3701 Перебор — for (TPair<FGameFeaturePluginIdentifier, FGFPData>& Pair : GFPs)
3703   Объявляет — const FGameFeaturePluginIdentifier& GFPIdentifier = Pair.Key;
3704   Объявляет — FGFPData& GFPData = Pair.Value;
3706   Объявляет — UGameFeaturePluginStateMachine* Machine = GFPSubSys.FindGameFeaturePluginStateMachine(GFPIdentifier);
3707   Если (Machine && GFPSubSys.GetDestination(Machine) < EGameFeaturePluginState::Installed)
3710     Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP Predownload failed because a GFP is unloading, GFP: {GFP}", ("GFP", GFPSubSys.GetPluginName(Machine)))
3711     Объявляет — UE::GameFeatures::FResult ErrorResult = MakeError(FString::Printf(TEXT("%.*s%s"), PredownloadErrorNamespace.Len(), PredownloadErrorNamespace.GetData(), TEXT("GFPUnloading")));
3714     Вызывает SetComplete(MoveTemp(ErrorResult))
3715     Завершает вызов без значения
3718   Вызывает GFPSubSys.OnGameFeaturePredownloading(FString(GFPIdentifier.GetPluginName()), GFPIdentifier)
3720   Объявляет — const bool bAddDependencies = true;
3721   Объявляет — TValueOrError<FInstallBundleCombinedInstallState, EInstallBundleResult> MaybeInstallState = BundleManager->GetInstallStateSynchronous(GFPData.ProtocolMetadata.InstallBundles, bAddDependencies);
3723   Если (MaybeInstallState.HasError())
3725     Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP Predownload failed, failed to get install state for {GFP}", ("GFP", GFPIdentifier.GetPluginName()))
3726     Объявляет — UE::GameFeatures::FResult ErrorResult = MakeError(FString::Printf(TEXT("%.*s%s"), PredownloadErrorNamespace.Len(), PredownloadErrorNamespace.GetData(), LexToString(MaybeInstallState.GetError())));
3729     Вызывает SetComplete(MoveTemp(ErrorResult))
3730     Завершает вызов без значения
3733   Объявляет — const FInstallBundleCombinedInstallState& InstallState = MaybeInstallState.GetValue();
3734   Объявляет — const bool bIsAvailable = Algo::AllOf(GFPData.ProtocolMetadata.InstallBundles, [&InstallState](FName BundleName) { return InstallState.IndividualBundleStates.Contains(BundleName); });
3737   Если (!bIsAvailable)
3739     Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP Predownload failed, unvailable {GFP}", ("GFP", GFPIdentifier.GetPluginName()))
3740     Объявляет — UE::GameFeatures::FResult ErrorResult = MakeError(FString::Printf(TEXT("%.*s%s"), PredownloadErrorNamespace.Len(), PredownloadErrorNamespace.GetData(), TEXT("Plugin_Unavailable")));
3743     Вызывает SetComplete(MoveTemp(ErrorResult))
3744     Завершает вызов без значения
3747   Записывает в GFPData.ProtocolMetadata.InstallBundlesWithAssetDependencies значение InstallState.BundlesWithIoStoreOnDemand.Array()
3748   Если (!GFPData.ProtocolMetadata.InstallBundlesWithAssetDependencies.IsEmpty())
3750     Объявляет — TValueOrError<TArray<EStreamingAssetInstallMode>, FString> MaybeInstallModes = UGameFeaturesSubsystem::Get().GetPolicy().GetStreamingAssetInstallModes( GFPIdentifier.GetFullPluginURL(), GFPData.ProtocolMetadata.InstallBundlesWithAssetDependencies);
3754     Если (MaybeInstallModes.HasError())
3756       Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP Predownload failed, no install modes for {GFP}", ("GFP", GFPIdentifier.GetPluginName()))
3757       Объявляет — UE::GameFeatures::FResult ErrorResult = MakeError(FString::Printf(TEXT("%.*s%s"), PredownloadErrorNamespace.Len(), PredownloadErrorNamespace.GetData(), *MaybeInstallModes.GetError()));
3760       Вызывает SetComplete(MoveTemp(ErrorResult))
3761       Завершает вызов без значения
3764     Записывает в GFPData.BundleInstallModes значение MaybeInstallModes.StealValue()
3765     Вызывает check(GFPData.BundleInstallModes.Num() == GFPData.ProtocolMetadata.InstallBundlesWithAssetDependencies.Num())
3768   Записывает в bHasAssetDependencies значение bHasAssetDependencies || !InstallState.BundlesWithIoStoreOnDemand.IsEmpty()
3770   Записывает в bAllBundlesUpToDate значение bAllBundlesUpToDate && InstallState.BundlesWithIoStoreOnDemand.IsEmpty() && // For now, just assume that any IAD data is not up to date InstallState.GetAllBundlesHaveState(EInstallBundleInstallState::UpToDate)
3776   Вызывает GFPData.ProtocolMetadata.InstallBundles.Empty(InstallState.IndividualBundleStates.Num())
3777   Вызывает InstallState.IndividualBundleStates.GetKeys(GFPData.ProtocolMetadata.InstallBundles)
3780   Вызывает BundlesToInstall.Append(GFPData.ProtocolMetadata.InstallBundles)
3784 Если (bAllBundlesUpToDate)
3786   Вызывает SetComplete(MakeValue())
3787   Завершает вызов без значения
3790 Вызывает BundleManager->GetContentState(BundlesToInstall, EInstallBundleGetContentStateFlags::None, false, FInstallBundleGetContentStateDelegate::CreateLambda( [Context = SharedThis(this)](FInstallBundleCombinedContentState BundleContentState) { Context->OnGotContentState(MoveTemp(BundleContentState)); } ) )
```

<a id="sym-611625"></a>

## FGameFeaturePluginPredownloadContext::Start::__anonfd85459c2d02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3735 · function

```
FGameFeaturePluginPredownloadContext::Start::__anonfd85459c2d02(FName BundleName)
```

Лямбда AST · строки 3735–3735

```
3735 Захват лямбды — [&InstallState]
3735 Возвращает InstallState.IndividualBundleStates.Contains(BundleName)
```

<a id="sym-611626"></a>

## FGameFeaturePluginPredownloadContext::Start::__anonfd85459c2e02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3793 · function

```
FGameFeaturePluginPredownloadContext::Start::__anonfd85459c2e02(FInstallBundleCombinedContentState BundleContentState)
```

Лямбда AST · строки 3793–3793

```
3792 Захват лямбды — [Context = SharedThis(this)]
3793 Вызывает Context->OnGotContentState(MoveTemp(BundleContentState))
```

<a id="sym-611627"></a>

## FGameFeaturePluginPredownloadContext::OnGotContentState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3798 · function

```
void FGameFeaturePluginPredownloadContext::OnGotContentState(FInstallBundleCombinedContentState BundleContentState)
```

AST · строки 3798–3853

```
3800 Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
3802 Если (BundleContentState.GetAllBundlesHaveState(EInstallBundleInstallState::UpToDate))
3804   Вызывает OnAllInstallBundlesCompleted()
3805   Завершает вызов без значения
3808 Если (bCanceled)
3810   Вызывает SetCompleteCanceled()
3811   Завершает вызов без значения
3814 Объявляет — TArray<FName> BundlesToInstall;
3815 Перебор — for (const TPair<FGameFeaturePluginIdentifier, FGFPData>& Pair : GFPs)
3817   Объявляет — const FGFPData& GFPData = Pair.Value;
3818   Вызывает BundlesToInstall.Append(GFPData.ProtocolMetadata.InstallBundles)
3821 Объявляет — EInstallBundleRequestFlags InstallFlags = EInstallBundleRequestFlags::Defaults | EInstallBundleRequestFlags::SkipMount;
3822 Объявляет — TValueOrError<FInstallBundleRequestInfo, EInstallBundleResult> MaybeRequestInfo = BundleManager->RequestUpdateContent(BundlesToInstall, InstallFlags);
3824 Если (MaybeRequestInfo.HasError())
3826   Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP Predownload failed to request content, Error: {Error}", ("Error", LexToString(MaybeRequestInfo.GetError())))
3827   Объявляет — UE::GameFeatures::FResult ErrorResult = MakeError(FString::Printf(TEXT("%.*s%s"), PredownloadErrorNamespace.Len(), PredownloadErrorNamespace.GetData(), LexToString(MaybeRequestInfo.GetError())));
3830   Вызывает SetComplete(MoveTemp(ErrorResult))
3831   Завершает вызов без значения
3834 Объявляет — FInstallBundleRequestInfo RequestInfo = MaybeRequestInfo.StealValue();
3835 Если (RequestInfo.BundlesEnqueued.Num() == 0)
3837   Вызывает OnAllInstallBundlesCompleted()
3838   Завершает вызов без значения
3841 Записывает в PendingBundleDownloads значение MoveTemp(RequestInfo.BundlesEnqueued)
3843 Вызывает ProgressTracker.SetBundlesToTrackFromContentState(BundleContentState, PendingBundleDownloads)
3846 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateSP(this, &FGameFeaturePluginPredownloadContext::Tick))
3848 Вызывает IInstallBundleManager::InstallBundleCompleteDelegate.AddSPLambda(this, [Context = SharedThis(this)](FInstallBundleRequestResultInfo BundleResult) { Context->OnInstallBundleCompleted(MoveTemp(BundleResult)); })
```

<a id="sym-611628"></a>

## FGameFeaturePluginPredownloadContext::OnGotContentState::__anonfd85459c2f02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3850 · function

```
FGameFeaturePluginPredownloadContext::OnGotContentState::__anonfd85459c2f02(FInstallBundleRequestResultInfo BundleResult)
```

Лямбда AST · строки 3850–3850

```
3849 Захват лямбды — [Context = SharedThis(this)]
3850 Вызывает Context->OnInstallBundleCompleted(MoveTemp(BundleResult))
```

<a id="sym-611629"></a>

## FGameFeaturePluginPredownloadContext::OnInstallBundleCompleted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3855 · function

```
void FGameFeaturePluginPredownloadContext::OnInstallBundleCompleted(FInstallBundleRequestResultInfo BundleResult)
```

AST · строки 3855–3903

```
3857 Если (!PendingBundleDownloads.Contains(BundleResult.BundleName))
3859   Завершает вызов без значения
3862 Вызывает PendingBundleDownloads.RemoveSwap(BundleResult.BundleName)
3864 Если (Result.HasValue() && BundleResult.Result != EInstallBundleResult::OK)
3866   Если (BundleResult.OptionalErrorCode.IsEmpty())
3868     Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP Predownload failed to install {Bundle}, Error: {Error}", ("Bundle", BundleResult.BundleName), ("Error", LexToString(BundleResult.Result)))
3871   Иначе
3873     Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP Predownload failed to install {Bundle}, Error: {Error}", ("Bundle", BundleResult.BundleName), ("Error", BundleResult.OptionalErrorCode))
3878   Объявляет — const FString ErrorCodeEnding = (BundleResult.OptionalErrorCode.IsEmpty()) ? LexToString(BundleResult.Result) : BundleResult.OptionalErrorCode;
3879   Объявляет — FText ErrorText = BundleResult.OptionalErrorCode.IsEmpty() ? UE::GameFeatures::CommonErrorCodes::GetErrorTextForBundleResult(BundleResult.Result) : BundleResult.OptionalErrorText;
3880   Записывает в Result значение UE::GameFeatures::FResult( MakeError(FString::Printf(TEXT("%.*s%s"), PredownloadErrorNamespace.Len(), PredownloadErrorNamespace.GetData(), *ErrorCodeEnding)), MoveTemp(ErrorText) )
3886   Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
3887   Вызывает BundleManager->CancelUpdateContent(PendingBundleDownloads)
3890 Если (PendingBundleDownloads.Num() > 0)
3892   Завершает вызов без значения
3896 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([Context = SharedThis(this)](float) { Context->OnAllInstallBundlesCompleted(); return false; }) )
```

<a id="sym-611630"></a>

## FGameFeaturePluginPredownloadContext::OnInstallBundleCompleted::__anonfd85459c3002

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3898 · function

```
FGameFeaturePluginPredownloadContext::OnInstallBundleCompleted::__anonfd85459c3002(float)
```

Лямбда AST · строки 3898–3901

```
3897 Захват лямбды — [Context = SharedThis(this)]
3899 Вызывает Context->OnAllInstallBundlesCompleted()
3900 Возвращает false
```

<a id="sym-611631"></a>

## FGameFeaturePluginPredownloadContext::OnBundleReleaseCompleted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3905 · function

```
void FGameFeaturePluginPredownloadContext::OnBundleReleaseCompleted(FInstallBundleReleaseRequestResultInfo ResultInfo)
```

AST · строки 3905–3926

```
3909 Если (PendingBundleReleases.Num() > 0)
3911   Вызывает PendingBundleReleases.Remove(ResultInfo.BundleName)
3913   Если (PendingBundleReleases.Num() == 0)
3915     Вызывает UE_LOGFMT(LogGameFeatures, Display, "GFP Predownload has finished releasing all bundles. Completed.")
3916     Вызывает FinishComplete()
3919     Вызывает IInstallBundleManager::ReleasedDelegate.RemoveAll(this)
3923     Завершает вызов без значения
```

<a id="sym-611632"></a>

## FGameFeaturePluginPredownloadContext::OnAllInstallBundlesCompleted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 3928 · function

```
void FGameFeaturePluginPredownloadContext::OnAllInstallBundlesCompleted()
```

AST · строки 3928–4030

```
3930 Если (Result.HasError() || !bHasAssetDependencies)
3932   Вызывает SetComplete()
3933   Вызывает Cleanup()
3934   Завершает вызов без значения
3937 Объявляет — UE::IoStore::IOnDemandIoStore* IoStore = UE::IoStore::TryGetOnDemandIoStore();
3938 Если (!IoStore)
3940   Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP Predownload failed to get IoStoreOnDemand module!")
3941   Объявляет — UE::GameFeatures::FResult ErrorResult = MakeError(FString::Printf(TEXT("%.*s%s"), PredownloadErrorNamespace.Len(), PredownloadErrorNamespace.GetData(), TEXT("IoStoreOnDemand.ModuleNotFound")));
3944   Вызывает SetComplete(MoveTemp(ErrorResult))
3945   Вызывает Cleanup()
3946   Завершает вызов без значения
3950 Объявляет — TMap<FName, EStreamingAssetInstallMode> InstallBundlesWithAssetDependencies;
3951 Перебор — for (TPair<FGameFeaturePluginIdentifier, FGFPData>& Pair : GFPs)
3953   Объявляет — FGFPData& GFPData = Pair.Value;
3955   Перебор — for (int i = 0; const FName BundleName : GFPData.ProtocolMetadata.InstallBundlesWithAssetDependencies)
3957     Объявляет — const EStreamingAssetInstallMode GfpInstallMode = GFPData.BundleInstallModes[i++];
3960     Объявляет — EStreamingAssetInstallMode& BundleInstallMode = InstallBundlesWithAssetDependencies.FindOrAdd(BundleName, GfpInstallMode);
3962     Если (BundleInstallMode == EStreamingAssetInstallMode::GfpRequiredOnly && GfpInstallMode == EStreamingAssetInstallMode::Full)
3964       Записывает в BundleInstallMode значение EStreamingAssetInstallMode::Full
3969 Записывает в IoStorePendingInstalls значение InstallBundlesWithAssetDependencies.Num()
3970 Вызывает IoStoreContentHandles.SetNum(IoStorePendingInstalls)
3971 Вызывает IoStoreInstallRequests.SetNum(IoStorePendingInstalls)
3972 Вызывает IoStoreProgress.SetNum(IoStorePendingInstalls)
3973 Перебор — for (int i = 0; const TPair<FName, EStreamingAssetInstallMode>& Pair : InstallBundlesWithAssetDependencies)
3975   Объявляет — const FName InstallBundle = Pair.Key;
3976   Объявляет — const EStreamingAssetInstallMode InstallMode = Pair.Value;
3978   Объявляет — FNameBuilder Debugname(InstallBundle);
3979   Вызывает Debugname.Append(TEXTVIEW("/deps"))
3980   Записывает в IoStoreContentHandles[i] значение UE::IoStore::FOnDemandContentHandle::Create(Debugname)
3982   Объявляет — UE::IoStore::FOnDemandInstallArgs InstallArgs;
3983   Записывает в InstallArgs.MountId значение InstallBundle.ToString()
3984   Если (InstallMode == EStreamingAssetInstallMode::GfpRequiredOnly)
3986     Вызывает InstallArgs.TagSets.Emplace(TEXTVIEW("required"))
3988   Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::InstallSoftReferences
3989   Если (UE::GameFeatures::CVarAllowMissingOnDemandDependencies.GetValueOnGameThread())
3991     Обновляет InstallArgs.Options операцией |= с UE::IoStore::EOnDemandInstallOptions::AllowMissingDependencies
3994   Записывает в InstallArgs.ContentHandle значение IoStoreContentHandles[i]
3996   Объявляет — UE::TUniqueLock Lock(IoStoreMutex);
3998   Записывает в IoStoreInstallRequests[i] значение IoStore->Install(MoveTemp(InstallArgs), // On Complete [this, Context = SharedThis(this), i](UE::IoStore::FOnDemandInstallResult&& OnDemandInstallResult) { UE::TUniqueLock Lock(IoStoreMutex); if (!OnDemandInstallResult.IsOk() && !IoStoreError.IsSet()) { IoStoreError = MoveTemp(OnDemandInstallResult.Error); CancelIoStoreRequests(); } --IoStorePendingInstalls; if (IoStorePendingInstalls == 0) { ExecuteOnGameThread(UE_SOURCE_LOCATION, [Context] { Context->OnAllIoStoreRequestsCompleted(); }); } }, // On Progress [this, Context = SharedThis(this), i](const UE::IoStore::FOnDemandInstallProgress& InProgress) { UE::TUniqueLock Lock(IoStoreMutex); IoStoreProgress[i] = InProgress; } )
4027   Операция — ++i
```

<a id="sym-611633"></a>

## FGameFeaturePluginPredownloadContext::OnAllInstallBundlesCompleted::__anonfd85459c3102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4001 · function

```
FGameFeaturePluginPredownloadContext::OnAllInstallBundlesCompleted::__anonfd85459c3102(UE::IoStore::FOnDemandInstallResult&& OnDemandInstallResult)
```

Лямбда AST · строки 4001–4018

```
4000 Захват лямбды — [this, Context = SharedThis(this), i]
4002 Объявляет — UE::TUniqueLock Lock(IoStoreMutex);
4004 Если (!OnDemandInstallResult.IsOk() && !IoStoreError.IsSet())
4006   Записывает в IoStoreError значение MoveTemp(OnDemandInstallResult.Error)
4007   Вызывает CancelIoStoreRequests()
4010 Операция — --IoStorePendingInstalls
4011 Если (IoStorePendingInstalls == 0)
4013   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [Context] { Context->OnAllIoStoreRequestsCompleted(); })
```

<a id="sym-611634"></a>

## FGameFeaturePluginPredownloadContext::OnAllInstallBundlesCompleted::__anonfd85459c3102::__anonfd85459c3202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4014 · function

```
FGameFeaturePluginPredownloadContext::OnAllInstallBundlesCompleted::__anonfd85459c3102::__anonfd85459c3202
```

Лямбда AST · строки 4014–4016

```
4013 Захват лямбды — [Context]
4015 Вызывает Context->OnAllIoStoreRequestsCompleted()
```

<a id="sym-611635"></a>

## FGameFeaturePluginPredownloadContext::OnAllInstallBundlesCompleted::__anonfd85459c3302

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4021 · function

```
FGameFeaturePluginPredownloadContext::OnAllInstallBundlesCompleted::__anonfd85459c3302(const UE::IoStore::FOnDemandInstallProgress& InProgress)
```

Лямбда AST · строки 4021–4024

```
4020 Захват лямбды — [this, Context = SharedThis(this), i]
4022 Объявляет — UE::TUniqueLock Lock(IoStoreMutex);
4023 Записывает в IoStoreProgress[i] значение InProgress
```

<a id="sym-611636"></a>

## FGameFeaturePluginPredownloadContext::OnAllIoStoreRequestsCompleted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4032 · function

```
void FGameFeaturePluginPredownloadContext::OnAllIoStoreRequestsCompleted()
```

AST · строки 4032–4059

```
4036 Если (bCanceled)
4038   Вызывает SetCompleteCanceled()
4040 Иначе
4040   Если (IoStoreError.IsSet())
4042     Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP Predownload failed to install iostore on demand assets, Error: {Error}", IoStoreError.GetValue())
4044     Объявляет — const FText ErrorMessage = IoStoreError.GetValue().GetErrorMessage();
4045     Объявляет — FString ErrorCode = FString(IoStoreError.GetValue().GetModuleIdAndErrorCodeString());
4047     Вызывает ErrorCode.ReplaceCharInline(TEXT(' '), TEXT('_'), ESearchCase::CaseSensitive)
4048     Объявляет — UE::GameFeatures::FResult ErrorResult(MakeError( FString::Printf(TEXT("%.*s%s"), PredownloadErrorNamespace.Len(), PredownloadErrorNamespace.GetData(), *ErrorCode)), ErrorMessage);
4051     Вызывает SetComplete(MoveTemp(ErrorResult))
4053   Иначе
4055     Вызывает SetComplete()
4058 Вызывает Cleanup()
```

<a id="sym-611637"></a>

## FGameFeaturePluginPredownloadContext::UpdateProgress

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4061 · function

```
void FGameFeaturePluginPredownloadContext::UpdateProgress()
```

AST · строки 4061–4106

```
4063 Вызывает ProgressTracker.ForceTick()
4064 Объявляет — const float InstallBundleProgress = ProgressTracker.GetCurrentCombinedProgress().ProgressPercent;
4066 Если (!bHasAssetDependencies)
4068   Записывает в Progress значение InstallBundleProgress
4069   Если (OnProgress)
4071     Вызывает OnProgress(Progress)
4073   Завершает вызов без значения
4076 Объявляет — float IoStoreRelativeProgress;
4078 Объявляет — UE::TUniqueLock Lock(IoStoreMutex);
4080 Ветка препроцессора — #if 0
4083   Объявляет — const UE::IoStore::FOnDemandInstallProgress SumIoStoreProgress = Algo::Accumulate( IoStoreProgress, UE::IoStore::FOnDemandInstallProgress(), &UE::IoStore::FOnDemandInstallProgress::Combine);
4088   Записывает в IoStoreRelativeProgress значение SumIoStoreProgress.GetRelativeProgress()
4089   Ветка препроцессора — #else
4091     Объявляет — const float SumIoStoreProgress = Algo::TransformAccumulate( IoStoreProgress, &UE::IoStore::FOnDemandInstallProgress::GetRelativeProgress, 0.0f);
4096     Записывает в IoStoreRelativeProgress значение IoStoreProgress.IsEmpty() ? 0.0f : (SumIoStoreProgress / IoStoreProgress.Num())
4100 Записывает в Progress значение UE::GameFeatures::CombineInstallProgress(InstallBundleProgress, IoStoreRelativeProgress)
4102 Если (OnProgress)
4104   Вызывает OnProgress(Progress)
```

<a id="sym-611638"></a>

## FGameFeaturePluginPredownloadContext::CancelIoStoreRequests

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4108 · function

```
void FGameFeaturePluginPredownloadContext::CancelIoStoreRequests()
```

AST · строки 4108–4114

```
4110 Перебор — for (UE::IoStore::FOnDemandInstallRequest& InstallRequest : IoStoreInstallRequests)
4112   Вызывает InstallRequest.Cancel()
```

<a id="sym-611639"></a>

## FGameFeaturePluginPredownloadContext::ReleaseBundlesIfPossible

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4117 · function

```
void FGameFeaturePluginPredownloadContext::ReleaseBundlesIfPossible()
```

AST · строки 4117–4180

```
4120 Вызывает IoStoreContentHandles.Empty()
4122 Объявляет — UGameFeaturesSubsystem& GFPSubSys = UGameFeaturesSubsystem::Get();
4123 Объявляет — TSharedPtr<IInstallBundleManager> BundleManager = IInstallBundleManager::GetPlatformInstallBundleManager();
4125 Объявляет — TArray<FName> ReleaseList;
4126 Объявляет — TSet<FName> KeepList;
4127 Перебор — for (const TPair<int64, TObjectPtr<UGameFeaturePluginStateMachine>>& Pair : GFPSubSys.GameFeaturePluginStateMachines)
4129   Объявляет — UGameFeaturePluginStateMachine* Machine = Pair.Value;
4130   Если (Machine && GFPSubSys.GetCurrentState(Machine) > EGameFeaturePluginState::StatusKnown && GFPSubSys.GetCurrentState(Machine) != EGameFeaturePluginState::Releasing)
4134     Объявляет — const FGameFeatureProtocolMetadata& ProtocolMetaData = GFPSubSys.GetProtocolMetadata(Machine);
4135     Если (ProtocolMetaData.HasSubtype<FInstallBundlePluginProtocolMetaData>())
4137       Объявляет — const FInstallBundlePluginProtocolMetaData& ProtocolData = ProtocolMetaData.GetSubtype<FInstallBundlePluginProtocolMetaData>();
4138       Вызывает KeepList.Append(ProtocolData.InstallBundles)
4143 Перебор — for (const TPair<FGameFeaturePluginIdentifier, FGFPData>& Pair : GFPs)
4145   Объявляет — const FGameFeaturePluginIdentifier& GFPIdentifier = Pair.Key;
4146   Объявляет — const FGFPData& GFPData = Pair.Value;
4148   Объявляет — UGameFeaturePluginStateMachine* Machine = GFPSubSys.FindGameFeaturePluginStateMachine(GFPIdentifier);
4149   Если (Machine && GFPSubSys.GetCurrentState(Machine) > EGameFeaturePluginState::StatusKnown && GFPSubSys.GetCurrentState(Machine) != EGameFeaturePluginState::Releasing)
4154     Вызывает KeepList.Append(GFPData.ProtocolMetadata.InstallBundles)
4155     Переходит к следующей итерации — continue;
4159   Вызывает GFPSubSys.OnGameFeaturePostPredownloading(FString(GFPIdentifier.GetPluginName()), GFPIdentifier)
4161   Вызывает ReleaseList.Append(GFPData.ProtocolMetadata.InstallBundles)
4164 Если (bWaitForBundlesToRelease && ReleaseList.Num() > 0)
4166   Объявляет — FString BundlesStr = ReleaseList[0].ToString();
4167   Цикл — for (int32 BundleIdx = 1; BundleIdx < ReleaseList.Num(); ++BundleIdx)
4169     Обновляет BundlesStr операцией += с TEXT(",") + ReleaseList[BundleIdx].ToString()
4171   Вызывает UE_LOGFMT(LogGameFeatures, Display, "GFP Predownload is waiting to release bundles before completing. Bundles: {Bundles}", ("Bundles", BundlesStr))
4172   Записывает в PendingBundleReleases значение ReleaseList
4174   Вызывает IInstallBundleManager::ReleasedDelegate.AddSPLambda(this, [Context = SharedThis(this)](FInstallBundleReleaseRequestResultInfo ResultInfo) { Context->OnBundleReleaseCompleted(MoveTemp(ResultInfo)); })
4179 Вызывает BundleManager->RequestReleaseContent(ReleaseList, EInstallBundleReleaseRequestFlags::None, KeepList.Array())
```

<a id="sym-611640"></a>

## FGameFeaturePluginPredownloadContext::ReleaseBundlesIfPossible::__anonfd85459c3402

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4176 · function

```
FGameFeaturePluginPredownloadContext::ReleaseBundlesIfPossible::__anonfd85459c3402(FInstallBundleReleaseRequestResultInfo ResultInfo)
```

Лямбда AST · строки 4176–4176

```
4175 Захват лямбды — [Context = SharedThis(this)]
4176 Вызывает Context->OnBundleReleaseCompleted(MoveTemp(ResultInfo))
```

<a id="sym-611641"></a>

## UGameFeaturesSubsystem::PredownloadGameFeaturePlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4183 · function

```
TSharedRef<FGameFeaturePluginPredownloadHandle> UGameFeaturesSubsystem::PredownloadGameFeaturePlugins(TConstArrayView<FString> PluginURLs,TUniqueFunction<void (const UE::GameFeatures::FResult &)> OnComplete,TUniqueFunction<void (float)> OnProgress,bool bWaitForBundlesToRelease)
```

AST · строки 4183–4192

```
4185 Объявляет — TSharedRef<FGameFeaturePluginPredownloadContext> Context = MakeShared<FGameFeaturePluginPredownloadContext>();
4186 Записывает в Context->OnComplete значение MoveTemp(OnComplete)
4187 Записывает в Context->OnProgress значение MoveTemp(OnProgress)
4188 Записывает в Context->bWaitForBundlesToRelease значение bWaitForBundlesToRelease
4189 Вызывает Context->Start(PluginURLs)
4191 Возвращает Context
```

<a id="sym-611642"></a>

## UGameFeaturesSubsystem::FindGameFeaturePluginStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4194 · function

```
UGameFeaturePluginStateMachine * UGameFeaturesSubsystem::FindGameFeaturePluginStateMachine(const FString & PluginURL) const
```

AST · строки 4194–4198

```
4196 Объявляет — FGameFeaturePluginIdentifier FindPluginIdentifier(PluginURL);
4197 Возвращает FindGameFeaturePluginStateMachine(FindPluginIdentifier)
```

<a id="sym-611643"></a>

## UGameFeaturesSubsystem::FindGameFeaturePluginStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4200 · function

```
UGameFeaturePluginStateMachine * UGameFeaturesSubsystem::FindGameFeaturePluginStateMachine(const FGameFeaturePluginIdentifier & PluginIdentifier) const
```

AST · строки 4200–4218

```
4202 Объявляет — const FStringView ShortUrl = PluginIdentifier.GetIdentifyingString();
4204 Объявляет — TObjectPtr<UGameFeaturePluginStateMachine> const* ExistingStateMachine = GameFeaturesByIdentifier.FindByHash(GetTypeHash(PluginIdentifier.GetIdentifyingString()), PluginIdentifier.GetIdentifyingString());
4206 Если (ExistingStateMachine)
4208   Объявляет — EGameFeaturePluginProtocol ExpectedProtocol = GetPluginIdentifier(*ExistingStateMachine).GetPluginProtocol();
4209   Если (ensureMsgf(ExpectedProtocol == PluginIdentifier.GetPluginProtocol(), TEXT("Expected protocol %s for %.*s"), UE::GameFeatures::GameFeaturePluginProtocolPrefix(ExpectedProtocol), ShortUrl.Len(), ShortUrl.GetData()))
4211     Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "FOUND GameFeaturePlugin using PluginIdentifier:%.*ls for PluginURL:%ls", ShortUrl.Len(), ShortUrl.GetData(), *PluginIdentifier.GetFullPluginURL())
4212     Возвращает *ExistingStateMachine
4215 Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "NOT FOUND GameFeaturePlugin using PluginIdentifier:%.*ls for PluginURL:%ls", ShortUrl.Len(), ShortUrl.GetData(), *PluginIdentifier.GetFullPluginURL())
4217 Возвращает nullptr
```

<a id="sym-611644"></a>

## UGameFeaturesSubsystem::FindOrCreateGameFeaturePluginStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4222 · function

```
UGameFeaturePluginStateMachine * UGameFeaturesSubsystem::FindOrCreateGameFeaturePluginStateMachine(const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,bool * bOutFoundExisting)
```

AST · строки 4222–4262

```
4224 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_FindOrCreateStateMachine)
4225 Объявляет — FGameFeaturePluginIdentifier PluginIdentifier(PluginURL);
4226 Объявляет — TObjectPtr<UGameFeaturePluginStateMachine> const* ExistingStateMachine = GameFeaturesByIdentifier.FindByHash(GetTypeHash(PluginIdentifier.GetIdentifyingString()), PluginIdentifier.GetIdentifyingString());
4229 Если (bOutFoundExisting)
4231   Записывает в *bOutFoundExisting значение !!ExistingStateMachine
4234 Если (ExistingStateMachine)
4238   Объявляет — EGameFeaturePluginProtocol ExpectedProtocol = GetPluginIdentifier(*ExistingStateMachine).GetPluginProtocol();
4239   Вызывает ensureMsgf(ExpectedProtocol == PluginIdentifier.GetPluginProtocol(), TEXT("Expected protocol %s for %.*s"), UE::GameFeatures::GameFeaturePluginProtocolPrefix(ExpectedProtocol), PluginIdentifier.GetIdentifyingString().Len(), PluginIdentifier.GetIdentifyingString().GetData())
4241   Вызывает UE_LOGF(LogGameFeatures, VeryVerbose, "Found GameFeaturePlugin StateMachine using Identifier:%.*ls from PluginURL:%ls", PluginIdentifier.GetIdentifyingString().Len(), PluginIdentifier.GetIdentifyingString().GetData(), *PluginURL)
4242   Возвращает *ExistingStateMachine
4245 Вызывает UE_LOGF(LogGameFeatures, Verbose, "Creating GameFeaturePlugin StateMachine using Identifier:%.*ls from PluginURL:%ls", PluginIdentifier.GetIdentifyingString().Len(), PluginIdentifier.GetIdentifyingString().GetData(), *PluginURL)
4247 Ветка препроцессора — #if UE_WITH_PACKAGE_ACCESS_TRACKING
4248   Если (PackageLoadTracker)
4250     Объявляет — FName PluginName = FName(PluginIdentifier.GetPluginName());
4251     Вызывает PackageLoadTracker->AddRoot(PluginName)
4255 Объявляет — UGameFeaturePluginStateMachine* NewStateMachine = NewObject<UGameFeaturePluginStateMachine>(this);
4256 Объявляет — const int64 Id = NextInstanceId++;
4257 Вызывает GameFeaturePluginStateMachines.Add(Id, NewStateMachine)
4258 Вызывает GameFeaturesByIdentifier.Add(FString(PluginIdentifier.GetIdentifyingString()), NewStateMachine)
4259 Вызывает InitStateMachine(NewStateMachine, Id, MoveTemp(PluginIdentifier), ProtocolOptions)
4261 Возвращает NewStateMachine
```

<a id="sym-611645"></a>

## UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4264 · function

```
void UGameFeaturesSubsystem::LoadBuiltInGameFeaturePluginComplete(const UE::GameFeatures::FResult & Result,UGameFeaturePluginStateMachine * Machine,FGameFeaturePluginStateRange RequestedDestination)
```

AST · строки 4264–4279

```
4266 Вызывает check(Machine)
4267 Если (Result.HasValue())
4269   Вызывает checkf(RequestedDestination.Contains(GetCurrentState(Machine)), TEXT("Game feature '%s': Ending state %s is not in expected range [%s, %s]"), *GetGameFeatureName(Machine), *UE::GameFeatures::ToString(GetCurrentState(Machine)), *UE::GameFeatures::ToString(RequestedDestination.MinState), *UE::GameFeatures::ToString(RequestedDestination.MaxState))
4275 Иначе
4277   Вызывает SetExplanationForNotMountingPlugin(GetPluginURL(Machine), UE::GameFeatures::ToString(Result))
```

<a id="sym-611646"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureDestination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4281 · function

```
void UGameFeaturesSubsystem::ChangeGameFeatureDestination(UGameFeaturePluginStateMachine * Machine,const FGameFeaturePluginStateRange & StateRange,FGameFeaturePluginChangeStateComplete CompleteDelegate)
```

AST · строки 4281–4284

```
4283 Вызывает ChangeGameFeatureDestination(Machine, FGameFeatureProtocolOptions(), StateRange, CompleteDelegate)
```

<a id="sym-611647"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureDestination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4286 · function

```
void UGameFeaturesSubsystem::ChangeGameFeatureDestination(UGameFeaturePluginStateMachine * Machine,const FGameFeatureProtocolOptions & InProtocolOptions,const FGameFeaturePluginStateRange & InStateRange,FGameFeaturePluginChangeStateComplete CompleteDelegate)
```

AST · строки 4286–4350

```
4289 Если (InStateRange.MinState > Machine->StateProperties.MaximumState)
4291   Вызывает UE_LOGFMT(LogGameFeatures, Warning, "Ignoring request to change game feature {PluginName} destination to {DestinationRange} because maximum state is {MaximumState}", GetGameFeatureName(Machine), InStateRange, Machine->StateProperties.MaximumState)
4293   Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::UnreachableState)))
4294   Завершает вызов без значения
4297 Объявляет — FGameFeaturePluginStateRange StateRange{ InStateRange.MinState, FMath::Min(Machine->StateProperties.MaximumState, InStateRange.MaxState)};
4298 Вызывает UE_CLOGFMT(StateRange != InStateRange, LogGameFeatures, Log, "Limited state transition for GFP {Name} to maximum state {MaximumState}", GetGameFeatureName(Machine), Machine->StateProperties.MaximumState)
4300 Объявляет — const bool bSetDestination = SetDestination(Machine, StateRange, FGameFeatureStateTransitionComplete::CreateUObject(this, &ThisClass::ChangeGameFeatureTargetStateComplete, CompleteDelegate));
4303 Если (bSetDestination)
4305   Вызывает UE_LOGF(LogGameFeatures, Verbose, "ChangeGameFeatureDestination: Set Game Feature %ls Destination State to [%ls, %ls]", *GetGameFeatureName(Machine), *UE::GameFeatures::ToString(StateRange.MinState), *UE::GameFeatures::ToString(StateRange.MaxState))
4307 Иначе
4309   Объявляет — FGameFeaturePluginStateRange CurrDestination = GetDestination(Machine);
4310   Вызывает UE_LOGF(LogGameFeatures, Display, "ChangeGameFeatureDestination: Attempting to cancel transition for Game Feature %ls. Desired [%ls, %ls]. Current [%ls, %ls]", *GetGameFeatureName(Machine), *UE::GameFeatures::ToString(StateRange.MinState), *UE::GameFeatures::ToString(StateRange.MaxState), *UE::GameFeatures::ToString(CurrDestination.MinState), *UE::GameFeatures::ToString(CurrDestination.MaxState))
4316   Объявляет — auto OnCanceled = [this, InProtocolOptions, StateRange, CompleteDelegate](UGameFeaturePluginStateMachine* Machine) mutable { // Special case for terminal state since it cannot be exited, we need to make a new machine if (GetCurrentState(Machine) == EGameFeaturePluginState::Terminal) { UGameFeaturePluginStateMachine* NewMachine = FindOrCreateGameFeaturePluginStateMachine(GetPluginURL(Machine), InProtocolOptions); checkf(NewMachine != Machine, TEXT("Game Feature Plugin %s should have already been removed from subsystem!"), *GetPluginURL(Machine)); Machine = NewMachine; } // Now that the transition has been canceled, retry reaching the desired destination const bool bSetDestination = SetDestination(Machine, StateRange, FGameFeatureStateTransitionComplete::CreateUObject(this, &ThisClass::ChangeGameFeatureTargetStateComplete, CompleteDelegate)); if (!ensure(bSetDestination)) { UE_LOGF(LogGameFeatures, Warning, "ChangeGameFeatureDestination: Failed to set Game Feature %ls Destination State to [%ls, %ls]", *GetGameFeatureName(Machine), *UE::GameFeatures::ToString(StateRange.MinState), *UE::GameFeatures::ToString(StateRange.MaxState)); CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::UnreachableState))); } else { UE_LOGF(LogGameFeatures, Display, "ChangeGameFeatureDestination: OnCanceled, set Game Feature %ls Destination State to [%ls, %ls]", *GetGameFeatureName(Machine), *UE::GameFeatures::ToString(StateRange.MinState), *UE::GameFeatures::ToString(StateRange.MaxState)); } };
4342   Объявляет — const bool bCancelPending = TryCancel(Machine, FGameFeatureStateTransitionCanceled::CreateWeakLambda(this, MoveTemp(OnCanceled)));
4343   Если (!ensure(bCancelPending))
4345     Вызывает UE_LOGF(LogGameFeatures, Warning, "ChangeGameFeatureDestination: Failed to cancel Game Feature %ls", *GetGameFeatureName(Machine))
4347     Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::UnreachableState + UE::GameFeatures::CommonErrorCodes::CancelAddonCode)))
```

<a id="sym-611648"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureDestination::__anonfd85459c3502

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4317 · function

```
UGameFeaturesSubsystem::ChangeGameFeatureDestination::__anonfd85459c3502(UGameFeaturePluginStateMachine* Machine)
```

Лямбда AST · строки 4317–4340

```
4316 Захват лямбды — [this, InProtocolOptions, StateRange, CompleteDelegate]
4319 Если (GetCurrentState(Machine) == EGameFeaturePluginState::Terminal)
4321   Объявляет — UGameFeaturePluginStateMachine* NewMachine = FindOrCreateGameFeaturePluginStateMachine(GetPluginURL(Machine), InProtocolOptions);
4322   Вызывает checkf(NewMachine != Machine, TEXT("Game Feature Plugin %s should have already been removed from subsystem!"), *GetPluginURL(Machine))
4323   Записывает в Machine значение NewMachine
4327 Объявляет — const bool bSetDestination = SetDestination(Machine, StateRange, FGameFeatureStateTransitionComplete::CreateUObject(this, &ThisClass::ChangeGameFeatureTargetStateComplete, CompleteDelegate));
4330 Если (!ensure(bSetDestination))
4332   Вызывает UE_LOGF(LogGameFeatures, Warning, "ChangeGameFeatureDestination: Failed to set Game Feature %ls Destination State to [%ls, %ls]", *GetGameFeatureName(Machine), *UE::GameFeatures::ToString(StateRange.MinState), *UE::GameFeatures::ToString(StateRange.MaxState))
4334   Вызывает CompleteDelegate.ExecuteIfBound(UE::GameFeatures::FResult(MakeError(UE::GameFeatures::SubsystemErrorNamespace + UE::GameFeatures::CommonErrorCodes::UnreachableState)))
4336 Иначе
4338   Вызывает UE_LOGF(LogGameFeatures, Display, "ChangeGameFeatureDestination: OnCanceled, set Game Feature %ls Destination State to [%ls, %ls]", *GetGameFeatureName(Machine), *UE::GameFeatures::ToString(StateRange.MinState), *UE::GameFeatures::ToString(StateRange.MaxState))
```

<a id="sym-611649"></a>

## UGameFeaturesSubsystem::ChangeGameFeatureTargetStateComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4352 · function

```
void UGameFeaturesSubsystem::ChangeGameFeatureTargetStateComplete(UGameFeaturePluginStateMachine * Machine,const UE::GameFeatures::FResult & Result,FGameFeaturePluginChangeStateComplete CompleteDelegate)
```

AST · строки 4352–4361

```
4354 Ветка препроцессора — #if WITH_EDITOR
4355   Если (!Result.HasError() && GetCurrentState(Machine) > EGameFeaturePluginState::Mounting)
4357     Вызывает UnmountedPluginNameToExplanation.Remove(GetPluginName(Machine))
4360 Вызывает CompleteDelegate.ExecuteIfBound(Result)
```

<a id="sym-611650"></a>

## UGameFeaturesSubsystem::BeginTermination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4363 · function

```
void UGameFeaturesSubsystem::BeginTermination(UGameFeaturePluginStateMachine * Machine)
```

AST · строки 4363–4374

```
4365 Вызывает check(IsValid(Machine))
4366 Вызывает check(GetCurrentState(Machine) == EGameFeaturePluginState::Terminal)
4368 Объявляет — FStringView Identifer = GetPluginIdentifier(Machine).GetIdentifyingString();
4370 Вызывает UE_LOGF(LogGameFeatures, Verbose, "BeginTermination of GameFeaturePlugin. Identifier:%.*ls URL:%ls", Identifer.Len(), Identifer.GetData(), *GetPluginURL(Machine))
4371 Вызывает GameFeaturePluginStateMachines.Remove(Machine->StateProperties.Id)
4372 Вызывает GameFeaturesByIdentifier.RemoveByHash(GetTypeHash(Identifer), Identifer)
4373 Вызывает TerminalGameFeaturePluginStateMachines.Add(Machine)
```

<a id="sym-611651"></a>

## UGameFeaturesSubsystem::FinishTermination

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4376 · function

```
void UGameFeaturesSubsystem::FinishTermination(UGameFeaturePluginStateMachine * Machine)
```

AST · строки 4376–4381

```
4378 Вызывает UE_LOGF(LogGameFeatures, Verbose, "FinishTermination of GameFeaturePlugin. Identifier:%.*ls URL:%ls", GetPluginIdentifier(Machine).GetIdentifyingString().Len(), GetPluginIdentifier(Machine).GetIdentifyingString().GetData(), *GetPluginURL(Machine))
4379 Вызывает TerminalGameFeaturePluginStateMachines.RemoveSwap(Machine)
4380 Записывает в Machine->Executor значение nullptr
```

<a id="sym-611652"></a>

## UGameFeaturesSubsystem::FindOrCreatePluginDependencyStateMachines

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4383 · function

```
bool UGameFeaturesSubsystem::FindOrCreatePluginDependencyStateMachines(const FString & PluginURL,const FGameFeaturePluginStateMachineProperties & InStateProperties,TArray<UGameFeaturePluginStateMachine * > & OutDependencyMachines)
```

AST · строки 4383–4502

```
4385 Объявляет — const FString& PluginFilename = InStateProperties.PluginInstalledFilename;
4386 Объявляет — const FGameFeatureProtocolOptions InDepProtocolOptions = InStateProperties.RecycleProtocolOptions();
4387 Объявляет — const EGameFeaturePluginProtocol InProtocol = UGameFeaturesSubsystem::GetPluginURLProtocol(PluginURL);
4388 Объявляет — const bool bWarnOnDepCreation = InStateProperties.ProtocolOptions.bLogWarningOnForcedDependencyCreation;
4389 Объявляет — const bool bErrorOnDepCreation = InStateProperties.ProtocolOptions.bLogErrorOnForcedDependencyCreation;
4391 Объявляет — TSharedPtr<const FGameFeaturePluginDetails> Details = GetGameFeaturePluginDetailsInternal(PluginFilename);
4392 Если (Details)
4394   Объявляет — FString DependencyName;
4395   Перебор — for (const FGameFeaturePluginReferenceDetails& PluginDependency : Details->PluginDependencies)
4397     Записывает в DependencyName значение FString(PluginDependency.PluginName)
4398     Объявляет — FPluginDependencyDetails DependencyDetails;
4399     Объявляет — TValueOrError<FString, FString> DependencyURLInfo = GameSpecificPolicies->ResolvePluginDependency(PluginURL, DependencyName, DependencyDetails);
4400     Если (DependencyURLInfo.HasError())
4402       Объявляет — FString ErrorMessage = FString::Printf(TEXT("Game feature plugin '%s' has unknown dependency '%s' [%s]."), *PluginFilename, *DependencyName, *DependencyURLInfo.GetError());
4404       Вызывает SetExplanationForNotMountingPlugin(PluginURL, ErrorMessage)
4406       Если (DependencyDetails.bFailIfNotFound)
4409         Вызывает UE_LOGF(LogGameFeatures, Error, "%ls", *ErrorMessage)
4410         Возвращает false
4412       Иначе
4417         Вызывает UE_LOGF(LogGameFeatures, Log, "%ls", *ErrorMessage)
4418         Переходит к следующей итерации — continue;
4422     Объявляет — const FString& DependencyURL = DependencyURLInfo.GetValue();
4425     Если (DependencyURL.IsEmpty())
4427       Вызывает UE_LOGFMT(LogGameFeatures, Verbose, "Skipping dependency {DependencyName} of plugin {Plugin} as it is not a GFP/has no URL", PluginDependency.PluginName, InStateProperties.PluginName)
4428       Переходит к следующей итерации — continue;
4432     Объявляет — FGameFeatureProtocolOptions DepProtocolOptions;
4433     Объявляет — EGameFeaturePluginProtocol DepProtocol = UGameFeaturesSubsystem::GetPluginURLProtocol(DependencyURL);
4434     Если (DepProtocol == EGameFeaturePluginProtocol::InstallBundle)
4436       Если (InDepProtocolOptions.HasSubtype<FInstallBundlePluginProtocolOptions>())
4438         Записывает в DepProtocolOptions значение InDepProtocolOptions
4440       Иначе
4440         Если (InProtocol == EGameFeaturePluginProtocol::File)
4442           Объявляет — FInstallBundlePluginProtocolOptions InstallBundleOptions;
4443           Записывает в InstallBundleOptions.bAllowIniLoading значение true
4444           Записывает в DepProtocolOptions значение FGameFeatureProtocolOptions(InstallBundleOptions)
4448     Записывает в DepProtocolOptions.bForceSyncLoading значение InDepProtocolOptions.bForceSyncLoading
4449     Записывает в DepProtocolOptions.bLogWarningOnForcedDependencyCreation значение InDepProtocolOptions.bLogWarningOnForcedDependencyCreation
4450     Записывает в DepProtocolOptions.bLogErrorOnForcedDependencyCreation значение InDepProtocolOptions.bLogErrorOnForcedDependencyCreation
4452     Объявляет — bool bFoundExisting = false;
4453     Объявляет — UGameFeaturePluginStateMachine* ResolvedDependency = FindOrCreateGameFeaturePluginStateMachine(DependencyURL, DepProtocolOptions, &bFoundExisting);
4454     Вызывает check(ResolvedDependency)
4456     Если (!bFoundExisting)
4459       Если (InStateProperties.bWasLoadedAsBuiltInGameFeaturePlugin)
4461         Вызывает SetWasLoadedAsBuiltIn(ResolvedDependency)
4465       Если (bWarnOnDepCreation)
4467         Если (InStateProperties.bWasLoadedAsBuiltInGameFeaturePlugin)
4469           Вызывает UE_LOGFMT(LogGameFeatures, Warning, "GFP dependency {Dep} was forcibly created by {Parent}, Game specific policies may be incorrectly filtering this dependency.", ("Dep", GetPluginIdentifier(ResolvedDependency).GetIdentifyingString()), ("Parent", InStateProperties.PluginIdentifier.GetIdentifyingString()))
4472         Иначе
4474           Вызывает UE_LOGFMT(LogGameFeatures, Warning, "GFP dependency {Dep} was unexpectedly forcibly created by {Parent}", ("Dep", GetPluginIdentifier(ResolvedDependency).GetIdentifyingString()), ("Parent", InStateProperties.PluginIdentifier.GetIdentifyingString()))
4478       Иначе
4478         Если (bErrorOnDepCreation)
4480           Если (InStateProperties.bWasLoadedAsBuiltInGameFeaturePlugin)
4482             Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP dependency {Dep} was forcibly created by {Parent}, Game specific policies may be incorrectly filtering this dependency.", ("Dep", GetPluginIdentifier(ResolvedDependency).GetIdentifyingString()), ("Parent", InStateProperties.PluginIdentifier.GetIdentifyingString()))
4485           Иначе
4487             Вызывает UE_LOGFMT(LogGameFeatures, Error, "GFP dependency {Dep} was unexpectedly forcibly created by {Parent}", ("Dep", GetPluginIdentifier(ResolvedDependency).GetIdentifyingString()), ("Parent", InStateProperties.PluginIdentifier.GetIdentifyingString()))
4493     Вызывает OutDependencyMachines.Add(ResolvedDependency)
4496   Вызывает Algo::Sort(OutDependencyMachines)
4497   Вызывает OutDependencyMachines.SetNum(Algo::Unique(OutDependencyMachines))
4498   Возвращает true
4501 Возвращает false
```

<a id="sym-611653"></a>

## UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToActivate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4504 · function

```
bool UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToActivate(const FString & PluginURL,const FString & PluginFilename,TArray<UGameFeaturePluginStateMachine * > & OutDependencyMachines) const
```

AST · строки 4504–4524

```
4506 Объявляет — const bool bResult = EnumeratePluginDependenciesWithShouldActivate(PluginURL, PluginFilename, [this, &OutDependencyMachines](const FString& DependencyName, const FString& DependencyURL) { UGameFeaturePluginStateMachine* Dependency = FindGameFeaturePluginStateMachine(DependencyURL); if (Dependency) { OutDependencyMachines.Add(Dependency); return true; } //Expect to find all valid dependencies and activate them, so error if not found else { UE_LOGF(LogGameFeatures, Error, "FindPluginDependencyStateMachinesToActivate failed to find plugin state machine for %ls using URL %ls", *DependencyName, *DependencyURL); return false; } });
4520 Вызывает Algo::Sort(OutDependencyMachines)
4521 Вызывает OutDependencyMachines.SetNum(Algo::Unique(OutDependencyMachines))
4523 Возвращает bResult
```

<a id="sym-611654"></a>

## UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToActivate::__anonfd85459c3602

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4506 · function

```
UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToActivate::__anonfd85459c3602(const FString& DependencyName, const FString& DependencyURL)
```

Лямбда AST · строки 4506–4519

```
4506 Захват лямбды — [this, &OutDependencyMachines]
4507 Объявляет — UGameFeaturePluginStateMachine* Dependency = FindGameFeaturePluginStateMachine(DependencyURL);
4508 Если (Dependency)
4510   Вызывает OutDependencyMachines.Add(Dependency)
4511   Возвращает true
4514 Иначе
4516   Вызывает UE_LOGF(LogGameFeatures, Error, "FindPluginDependencyStateMachinesToActivate failed to find plugin state machine for %ls using URL %ls", *DependencyName, *DependencyURL)
4517   Возвращает false
```

<a id="sym-611655"></a>

## UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToDeactivate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4526 · function

```
bool UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToDeactivate(const FString & PluginURL,const FString & PluginFilename,TArray<UGameFeaturePluginStateMachine * > & OutDependencyMachines) const
```

AST · строки 4526–4569

```
4528 Объявляет — const bool bResult = EnumeratePluginDependenciesWithShouldActivate(PluginURL, PluginFilename, [this, &OutDependencyMachines](const FString& DependencyName, const FString& DependencyURL) { FStringView PluginPath; if (UGameFeaturesSubsystem::ParsePluginURL(DependencyURL, nullptr, &PluginPath)) { if (TSharedPtr<const FGameFeaturePluginDetails> Details = GetGameFeaturePluginDetailsInternal(FString(PluginPath))) { if (Details->BuiltInAutoState >= EBuiltInAutoState::Active) // if our builtin state is active dont deactivate these { return true; } } } UGameFeaturePluginStateMachine* Dependency = FindGameFeaturePluginStateMachine(DependencyURL); if (Dependency) { // deactivate by default will mean loaded, so make that our default state as we check our min required from the StateHandle, if there is a ref count EGameFeaturePluginState MinRequiredState = EGameFeaturePluginState::Loaded; FGameFeatureStateHandleReferenceController::Get().GetMinimumRequiredStateForGameFeaturePlugin(DependencyURL, MinRequiredState); // only if our min required state is less then active should allow these to deactivate, otherwise something still has a ref count on this depends being active if (MinRequiredState <= EGameFeaturePluginState::Loaded) { OutDependencyMachines.Add(Dependency); } else { UE_LOGF(LogGameFeatures, Verbose, "FindPluginDependencyStateMachinesToDeactivate skipped '%ls' as it still has an 'Active' minimum reuqired state", *DependencyName); } } else { // Depenedency may have been fully terminated which is considered deactivated already. UE_LOGF(LogGameFeatures, Log, "FindPluginDependencyStateMachinesToDeactivate unable to find plugin state machine for %ls using URL %ls", *DependencyName, *DependencyURL); } return true; });
4565 Вызывает Algo::Sort(OutDependencyMachines)
4566 Вызывает OutDependencyMachines.SetNum(Algo::Unique(OutDependencyMachines))
4568 Возвращает bResult
```

<a id="sym-611656"></a>

## UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToDeactivate::__anonfd85459c3702

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4528 · function

```
UGameFeaturesSubsystem::FindPluginDependencyStateMachinesToDeactivate::__anonfd85459c3702(const FString& DependencyName, const FString& DependencyURL)
```

Лямбда AST · строки 4528–4564

```
4528 Захват лямбды — [this, &OutDependencyMachines]
4529 Объявляет — FStringView PluginPath;
4530 Если (UGameFeaturesSubsystem::ParsePluginURL(DependencyURL, nullptr, &PluginPath))
4532   Если (TSharedPtr<const FGameFeaturePluginDetails> Details = GetGameFeaturePluginDetailsInternal(FString(PluginPath)))
4534     Если (Details->BuiltInAutoState >= EBuiltInAutoState::Active)
4536       Возвращает true
4541 Объявляет — UGameFeaturePluginStateMachine* Dependency = FindGameFeaturePluginStateMachine(DependencyURL);
4542 Если (Dependency)
4545   Объявляет — EGameFeaturePluginState MinRequiredState = EGameFeaturePluginState::Loaded;
4546   Вызывает FGameFeatureStateHandleReferenceController::Get().GetMinimumRequiredStateForGameFeaturePlugin(DependencyURL, MinRequiredState)
4549   Если (MinRequiredState <= EGameFeaturePluginState::Loaded)
4551     Вызывает OutDependencyMachines.Add(Dependency)
4553   Иначе
4555     Вызывает UE_LOGF(LogGameFeatures, Verbose, "FindPluginDependencyStateMachinesToDeactivate skipped '%ls' as it still has an 'Active' minimum reuqired state", *DependencyName)
4558 Иначе
4561   Вызывает UE_LOGF(LogGameFeatures, Log, "FindPluginDependencyStateMachinesToDeactivate unable to find plugin state machine for %ls using URL %ls", *DependencyName, *DependencyURL)
4563 Возвращает true
```

<a id="sym-611657"></a>

## UGameFeaturesSubsystem::EnumeratePluginDependenciesWithShouldActivate

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4572 · function

```
bool UGameFeaturesSubsystem::EnumeratePluginDependenciesWithShouldActivate(const FString & PluginURL,const FString & PluginFilename,CallableT Callable) const
```

AST · строки 4572–4610

```
4574 Объявляет — TSharedPtr<const FGameFeaturePluginDetails> Details = GetGameFeaturePluginDetailsInternal(PluginFilename);
4575 Если (Details)
4577   Объявляет — FString DependencyName;
4578   Перебор — for (const FGameFeaturePluginReferenceDetails& PluginDependency : Details->PluginDependencies)
4580     Если (PluginDependency.bShouldActivate)
4582       Записывает в DependencyName значение FString(PluginDependency.PluginName)
4583       Объявляет — TValueOrError<FString, FString> DependencyURLInfo = GameSpecificPolicies->ResolvePluginDependency(PluginURL, DependencyName);
4584       Если (DependencyURLInfo.HasError())
4586         Вызывает UE_LOGF(LogGameFeatures, Error, "Failure to resolve dependency %ls [%ls] for parent plugin url: %ls", *DependencyName, *DependencyURLInfo.GetError(), *PluginURL)
4587         Возвращает false
4590       Объявляет — const FString& DependencyURL = DependencyURLInfo.GetValue();
4593       Если (DependencyURL.IsEmpty())
4595         Переходит к следующей итерации — continue;
4598       Если (!Callable(DependencyName, DependencyURL))
4600         Возвращает false
4604   Возвращает true
4606 Иначе
4608   Возвращает false
```

<a id="sym-611658"></a>

## UGameFeaturesSubsystem::ListGameFeaturePlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4612 · function

```
void UGameFeaturesSubsystem::ListGameFeaturePlugins(const TArray<FString> & Args,UWorld * InWorld,FOutputDevice & Ar)
```

AST · строки 4612–4656

```
4614 Объявляет — const bool bActiveOnly = Args.ContainsByPredicate([](const FString& Arg) { return Arg.Compare(TEXT("-ACTIVEONLY"), ESearchCase::IgnoreCase) == 0; });
4615 Объявляет — const bool bCsv = Args.ContainsByPredicate([](const FString& Arg) { return Arg.Compare(TEXT("-CSV"), ESearchCase::IgnoreCase) == 0; });
4617 Объявляет — FString PlatformName = FPlatformMisc::GetCPUBrand().TrimStartAndEnd();
4618 Вызывает Ar.Logf(TEXT("Listing Game Feature Plugins...(%s)"), *PlatformName)
4619 Если (bCsv)
4621   Вызывает Ar.Logf(TEXT(",Plugin,State"))
4625 Объявляет — TArray<typename decltype(GameFeaturePluginStateMachines)::ValueType> StateMachines;
4626 Вызывает GameFeaturePluginStateMachines.GenerateValueArray(StateMachines)
4629 Вызывает StateMachines.Sort([this](const UGameFeaturePluginStateMachine& A, const UGameFeaturePluginStateMachine& B) { return GetGameFeatureName(&A).Compare(GetGameFeatureName(&B)) < 0; })
4631 Объявляет — int32 PluginCount = 0;
4632 Перебор — for (UGameFeaturePluginStateMachine* GFSM : StateMachines)
4634   Если (!GFSM)
4636     Переходит к следующей итерации — continue;
4639   Если (bActiveOnly && GetCurrentState(GFSM) != EGameFeaturePluginState::Active)
4641     Переходит к следующей итерации — continue;
4644   Если (bCsv)
4646     Вызывает Ar.Logf(TEXT(",%s,%s"), *GetGameFeatureName(GFSM), *UE::GameFeatures::ToString(GetCurrentState(GFSM)))
4648   Иначе
4650     Вызывает Ar.Logf(TEXT("%s (%s)"), *GetGameFeatureName(GFSM), *UE::GameFeatures::ToString(GetCurrentState(GFSM)))
4652   Операция — ++PluginCount
4655 Вызывает Ar.Logf(TEXT("Total Game Feature Plugins: %d"), PluginCount)
```

<a id="sym-611659"></a>

## UGameFeaturesSubsystem::ListGameFeaturePlugins::__anonfd85459c3802

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4614 · function

```
UGameFeaturesSubsystem::ListGameFeaturePlugins::__anonfd85459c3802(const FString& Arg)
```

Лямбда AST · строки 4614–4614

```
4614 Захват лямбды — []
4614 Возвращает Arg.Compare(TEXT("-ACTIVEONLY"), ESearchCase::IgnoreCase) == 0
```

<a id="sym-611660"></a>

## UGameFeaturesSubsystem::ListGameFeaturePlugins::__anonfd85459c3902

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4615 · function

```
UGameFeaturesSubsystem::ListGameFeaturePlugins::__anonfd85459c3902(const FString& Arg)
```

Лямбда AST · строки 4615–4615

```
4615 Захват лямбды — []
4615 Возвращает Arg.Compare(TEXT("-CSV"), ESearchCase::IgnoreCase) == 0
```

<a id="sym-611661"></a>

## UGameFeaturesSubsystem::ListGameFeaturePlugins::__anonfd85459c3a02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4629 · function

```
UGameFeaturesSubsystem::ListGameFeaturePlugins::__anonfd85459c3a02(const UGameFeaturePluginStateMachine& A, const UGameFeaturePluginStateMachine& B)
```

Лямбда AST · строки 4629–4629

```
4629 Захват лямбды — [this]
4629 Возвращает GetGameFeatureName(&A).Compare(GetGameFeatureName(&B)) < 0
```

<a id="sym-611662"></a>

## UGameFeaturesSubsystem::CallbackObservers

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4658 · function

```
void UGameFeaturesSubsystem::CallbackObservers(EObserverCallback CallbackType,const FGameFeaturePluginIdentifier & PluginIdentifier,const FString * PluginName,const UGameFeatureData * GameFeatureData,FGameFeatureStateChangeContext * StateChangeContext)
```

AST · строки 4658–4840

```
4663 Операция — static_assert(std::underlying_type<EObserverCallback>::type(EObserverCallback::Count) == 16, "Update UGameFeaturesSubsystem::CallbackObservers to handle added EObserverCallback");
4666 Объявляет — TArray<UObject*> LocalObservers(Observers);
4668 Выбор ветви — switch (CallbackType)
4670   Ветка EObserverCallback::CheckingStatus
4672     Перебор — for (UObject* Observer : LocalObservers)
4674       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureCheckingStatus(PluginIdentifier.GetFullPluginURL())
4676     Выходит из ближайшего цикла или switch — break;
4678   Ветка EObserverCallback::Terminating
4680     Перебор — for (UObject* Observer : LocalObservers)
4682       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureTerminating(PluginIdentifier.GetFullPluginURL())
4684     Выходит из ближайшего цикла или switch — break;
4686   Ветка EObserverCallback::Predownloading
4688     Вызывает check(PluginName)
4689     Перебор — for (UObject* Observer : LocalObservers)
4691       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeaturePredownloading(*PluginName, PluginIdentifier)
4693     Выходит из ближайшего цикла или switch — break;
4695   Ветка EObserverCallback::PostPredownloading
4697     Вызывает check(PluginName)
4698     Перебор — for (UObject* Observer : LocalObservers)
4700       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeaturePostPredownloading(*PluginName, PluginIdentifier)
4702     Выходит из ближайшего цикла или switch — break;
4704   Ветка EObserverCallback::Downloading
4706     Вызывает check(PluginName)
4707     Перебор — for (UObject* Observer : LocalObservers)
4709       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureDownloading(*PluginName, PluginIdentifier)
4711     Выходит из ближайшего цикла или switch — break;
4713   Ветка EObserverCallback::Releasing
4715     Вызывает check(PluginName)
4716     Перебор — for (UObject* Observer : LocalObservers)
4718       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureReleasing(*PluginName, PluginIdentifier)
4720     Выходит из ближайшего цикла или switch — break;
4722   Ветка EObserverCallback::PreMounting
4724     Вызывает check(PluginName)
4725     Вызывает check(StateChangeContext)
4726     Объявляет — FGameFeaturePreMountingContext* PreMountingContext = static_cast<FGameFeaturePreMountingContext*>(StateChangeContext);
4727     Перебор — for (UObject* Observer : LocalObservers)
4729       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeaturePreMounting(*PluginName, PluginIdentifier, *PreMountingContext)
4731     Выходит из ближайшего цикла или switch — break;
4733   Ветка EObserverCallback::PostMounting
4735     Вызывает check(PluginName)
4736     Вызывает check(StateChangeContext)
4737     Объявляет — FGameFeaturePostMountingContext* PostMountingContext = static_cast<FGameFeaturePostMountingContext*>(StateChangeContext);
4738     Перебор — for (UObject* Observer : LocalObservers)
4740       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeaturePostMounting(*PluginName, PluginIdentifier, *PostMountingContext)
4742     Выходит из ближайшего цикла или switch — break;
4744   Ветка EObserverCallback::Registering
4746     Вызывает check(PluginName)
4747     Вызывает check(GameFeatureData)
4748     Перебор — for (UObject* Observer : LocalObservers)
4750       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureRegistering(GameFeatureData, *PluginName, PluginIdentifier.GetFullPluginURL())
4752     Выходит из ближайшего цикла или switch — break;
4754   Ветка EObserverCallback::Unregistering
4756     Вызывает check(PluginName)
4757     Ветка препроцессора — #if !WITH_EDITOR
4759       Вызывает check(GameFeatureData)
4761     Перебор — for (UObject* Observer : LocalObservers)
4763       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureUnregistering(GameFeatureData, *PluginName, PluginIdentifier.GetFullPluginURL())
4765     Выходит из ближайшего цикла или switch — break;
4767   Ветка EObserverCallback::Loading
4769     Вызывает check(GameFeatureData)
4770     Перебор — for (UObject* Observer : LocalObservers)
4772       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureLoading(GameFeatureData, PluginIdentifier.GetFullPluginURL())
4774     Выходит из ближайшего цикла или switch — break;
4776   Ветка EObserverCallback::Unloading
4778     Ветка препроцессора — #if !WITH_EDITOR
4780       Вызывает check(GameFeatureData)
4782     Перебор — for (UObject* Observer : LocalObservers)
4784       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureUnloading(GameFeatureData, PluginIdentifier.GetFullPluginURL())
4786     Выходит из ближайшего цикла или switch — break;
4788   Ветка EObserverCallback::Activating
4790     Вызывает check(GameFeatureData)
4791     Перебор — for (UObject* Observer : LocalObservers)
4793       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureActivating(GameFeatureData, PluginIdentifier.GetFullPluginURL())
4795     Выходит из ближайшего цикла или switch — break;
4797   Ветка EObserverCallback::Activated
4799     Вызывает check(GameFeatureData)
4800     Перебор — for (UObject* Observer : LocalObservers)
4802       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureActivated(GameFeatureData, PluginIdentifier.GetFullPluginURL())
4804     Выходит из ближайшего цикла или switch — break;
4806   Ветка EObserverCallback::Deactivating
4808     Ветка препроцессора — #if !WITH_EDITOR
4810       Вызывает check(GameFeatureData)
4812     Вызывает check(StateChangeContext)
4813     Объявляет — FGameFeatureDeactivatingContext* DeactivatingContext = static_cast<FGameFeatureDeactivatingContext*>(StateChangeContext);
4814     Если (ensureAlwaysMsgf(DeactivatingContext, TEXT("Invalid StateChangeContext supplied! Could not cast to FGameFeaturePauseStateChangeContext*!")))
4816       Перебор — for (UObject* Observer : LocalObservers)
4818         Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureDeactivating(GameFeatureData, *DeactivatingContext, PluginIdentifier.GetFullPluginURL())
4821     Выходит из ближайшего цикла или switch — break;
4823   Ветка EObserverCallback::PauseChanged
4825     Вызывает check(PluginName)
4826     Вызывает check(StateChangeContext)
4827     Объявляет — FGameFeaturePauseStateChangeContext* PauseChangeContext = static_cast<FGameFeaturePauseStateChangeContext*>(StateChangeContext);
4828     Если (ensureAlwaysMsgf(PauseChangeContext, TEXT("Invalid StateChangeContext supplied! Could not cast to FGameFeaturePauseStateChangeContext*!")))
4830       Перебор — for (UObject* Observer : LocalObservers)
4832         Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeaturePauseChange(PluginIdentifier.GetFullPluginURL(), *PluginName, *PauseChangeContext)
4835     Выходит из ближайшего цикла или switch — break;
4837   Ветка default
4838     Вызывает UE_LOGF(LogGameFeatures, Fatal, "Unkown EObserverCallback!")
```

<a id="sym-611663"></a>

## UGameFeaturesSubsystem::BatchCallbackObservers

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4842 · function

```
void UGameFeaturesSubsystem::BatchCallbackObservers(EBatchObserverCallback BatchCallbackType)
```

AST · строки 4842–4866

```
4845 Объявляет — TArray<UObject*> LocalObservers(Observers);
4847 Выбор ветви — switch (BatchCallbackType)
4849   Ветка EBatchObserverCallback::BatchOperationStarted
4851     Перебор — for (UObject* Observer : LocalObservers)
4853       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureBatchOperationStarted()
4855     Выходит из ближайшего цикла или switch — break;
4857   Ветка EBatchObserverCallback::BatchOperationComplete
4859     Перебор — for (UObject* Observer : LocalObservers)
4861       Вызывает CastChecked<IGameFeatureStateChangeObserver>(Observer)->OnGameFeatureBatchOperationComplete()
4863     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-611664"></a>

## UGameFeaturesSubsystem::RegisterRunningStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4868 · function

```
void UGameFeaturesSubsystem::RegisterRunningStateMachine(UGameFeaturePluginStateMachine * GFPSM)
```

AST · строки 4868–4872

```
4870 Вызывает check(!RunningStateMachines.Contains(GFPSM))
4871 Вызывает RunningStateMachines.Add(GFPSM)
```

<a id="sym-611665"></a>

## UGameFeaturesSubsystem::UnregisterRunningStateMachine

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4874 · function

```
void UGameFeaturesSubsystem::UnregisterRunningStateMachine(UGameFeaturePluginStateMachine * GFPSM)
```

AST · строки 4874–4877

```
4876 Вызывает verify(RunningStateMachines.Remove(GFPSM) == 1)
```

<a id="sym-611666"></a>

## UGameFeaturesSubsystem::AddBatchingRequest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4879 · function

```
FDelegateHandle UGameFeaturesSubsystem::AddBatchingRequest(EGameFeaturePluginState State,FGameFeaturePluginRequestUpdateStateMachine UpdateDelegate)
```

AST · строки 4879–4889

```
4882 Если (BatchProcessingFences.IsEmpty())
4884   Вызывает EnableTick()
4887 Объявляет — FGameFeatureBatchProcessingFence& Fence = BatchProcessingFences.FindOrAdd(State);
4888 Возвращает Fence.NotifyUpdateStateMachines.Add(UpdateDelegate)
```

<a id="sym-611667"></a>

## UGameFeaturesSubsystem::CancelBatchingRequest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4891 · function

```
void UGameFeaturesSubsystem::CancelBatchingRequest(EGameFeaturePluginState State,FDelegateHandle DelegateHandle)
```

AST · строки 4891–4895

```
4893 Объявляет — FGameFeatureBatchProcessingFence& Fence = BatchProcessingFences[State];
4894 Вызывает Fence.NotifyUpdateStateMachines.Remove(DelegateHandle)
```

<a id="sym-611668"></a>

## UGameFeaturesSubsystem::EnableTick

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4897 · function

```
void UGameFeaturesSubsystem::EnableTick()
```

AST · строки 4897–4904

```
4899 Если (!TickHandle.IsValid())
4901   Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UGameFeaturesSubsystem::Tick))
4902   Вызывает UE_LOGF(LogGameFeatures, Verbose, "UGameFeaturesSubsystem enabled tick [InFlightTransitions:%d]", RunningStateMachines.Num())
```

<a id="sym-611669"></a>

## UGameFeaturesSubsystem::DisableTick

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4906 · function

```
void UGameFeaturesSubsystem::DisableTick()
```

AST · строки 4906–4913

```
4908 Если (TickHandle.IsValid())
4910   Вызывает TickHandle.Reset()
4911   Вызывает UE_LOGF(LogGameFeatures, Verbose, "UGameFeaturesSubsystem disabled tick [InFlightTransitions:%d]", RunningStateMachines.Num())
```

<a id="sym-611670"></a>

## UGameFeaturesSubsystem::Tick

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4915 · function

```
bool UGameFeaturesSubsystem::Tick(float DeltaTime)
```

AST · строки 4915–4932

```
4917 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_GameFeaturesSubsystem_Tick)
4919 Объявляет — bool bContinueTicking = TickBatchProcessing();
4920 Если (StateMachineExecutor)
4922   Записывает в bContinueTicking значение StateMachineExecutor->UpdateStateMachines(DeltaTime) || bContinueTicking
4925 Если (!bContinueTicking)
4927   Вызывает DisableTick()
4928   Возвращает false
4931 Возвращает true
```

<a id="sym-611671"></a>

## UGameFeaturesSubsystem::TickBatchProcessing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4934 · function

```
bool UGameFeaturesSubsystem::TickBatchProcessing()
```

AST · строки 4934–4992

```
4936 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_GameFeaturesSubsystem_TickFences)
4939 Если (BatchProcessingFences.IsEmpty())
4941   Возвращает false
4945 Объявляет — EGameFeaturePluginState CurrentFence = EGameFeaturePluginState::MAX;
4946 Цикл — for (std::underlying_type<EGameFeaturePluginState>::type iState = 0; iState < EGameFeaturePluginState::MAX; ++iState)
4950   Если (BatchProcessingFences.Contains((EGameFeaturePluginState)iState))
4952     Записывает в CurrentFence значение (EGameFeaturePluginState)(iState)
4953     Выходит из ближайшего цикла или switch — break;
4957 Вызывает check(CurrentFence != EGameFeaturePluginState::MAX)
4960 Объявляет — TArray<UGameFeaturePluginStateMachine*> AtFence;
4961 Вызывает AtFence.Reserve(RunningStateMachines.Num())
4962 Объявляет — bool bAreAnyGFPSMsPendingAtFence = false;
4963 Перебор — for (UGameFeaturePluginStateMachine* GFPSM : RunningStateMachines)
4965   Если (GetProperties(GFPSM).IsWaitingForBatchProcessing() && GetCurrentState(GFPSM) == CurrentFence)
4967     Вызывает AtFence.Add(GFPSM)
4969   Если (GetDestination(GFPSM).MinState >= CurrentFence && GetCurrentState(GFPSM) < CurrentFence)
4971     Записывает в bAreAnyGFPSMsPendingAtFence значение true
4972     Выходит из ближайшего цикла или switch — break;
4976 Если (!bAreAnyGFPSMsPendingAtFence)
4978   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(GFP_GameFeaturesSubsystem_FenceComplete)
4980   Объявляет — FGameFeatureBatchProcessingFence& Fence = BatchProcessingFences[CurrentFence];
4982   Вызывает BatchProcess(CurrentFence, AtFence)
4984   Вызывает Fence.NotifyUpdateStateMachines.Broadcast()
4986   Вызывает BatchProcessingFences.Remove(CurrentFence)
4988   Возвращает BatchProcessingFences.IsEmpty()
4991 Возвращает true
```

<a id="sym-611672"></a>

## UGameFeaturesSubsystem::GetActivePluginNames

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 4994 · function

```
TSet<FString> UGameFeaturesSubsystem::GetActivePluginNames() const
```

AST · строки 4994–5009

```
4996 Объявляет — TSet<FString> ActivePluginNames;
4998 Перебор — for (const TPair<int64, TObjectPtr<UGameFeaturePluginStateMachine>>& Pair : GameFeaturePluginStateMachines)
5000   Объявляет — UGameFeaturePluginStateMachine* StateMachine = Pair.Value;
5001   Если (GetCurrentState(StateMachine) == EGameFeaturePluginState::Active && GetDestination(StateMachine).Contains(EGameFeaturePluginState::Active))
5004     Вызывает ActivePluginNames.Add(GetPluginName(StateMachine))
5008 Возвращает ActivePluginNames
```

<a id="sym-611673"></a>

## GameFeaturesSubsystem::IsContentWithinActivePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5013 · function

```
bool GameFeaturesSubsystem::IsContentWithinActivePlugin(const FString & InObjectOrPackagePath,const TSet<FString> & ActivePluginNames)
```

AST · строки 5013–5026

```
5016 Объявляет — const int32 RootEndIndex = InObjectOrPackagePath.Find(TEXT("/"), ESearchCase::IgnoreCase, ESearchDir::FromStart, 1);
5018 Объявляет — const FString ObjectPathRootName = InObjectOrPackagePath.Mid(1, RootEndIndex - 1);
5020 Если (ActivePluginNames.Contains(ObjectPathRootName))
5022   Возвращает true
5025 Возвращает false
```

<a id="sym-611674"></a>

## UGameFeaturesSubsystem::FilterInactivePluginAssets

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5029 · function

```
void UGameFeaturesSubsystem::FilterInactivePluginAssets(TArray<FAssetIdentifier> & AssetsToFilter) const
```

AST · строки 5029–5035

```
5031 Вызывает AssetsToFilter.RemoveAllSwap([ActivePluginNames = GetActivePluginNames()](const FAssetIdentifier& Asset) { return !GameFeaturesSubsystem::IsContentWithinActivePlugin(Asset.PackageName.ToString(), ActivePluginNames); })
```

<a id="sym-611675"></a>

## UGameFeaturesSubsystem::FilterInactivePluginAssets::__anonfd85459c3b02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5032 · function

```
UGameFeaturesSubsystem::FilterInactivePluginAssets::__anonfd85459c3b02(const FAssetIdentifier& Asset)
```

Лямбда AST · строки 5032–5034

```
5031 Захват лямбды — [ActivePluginNames = GetActivePluginNames()]
5033 Возвращает !GameFeaturesSubsystem::IsContentWithinActivePlugin(Asset.PackageName.ToString(), ActivePluginNames)
```

<a id="sym-611676"></a>

## UGameFeaturesSubsystem::FilterInactivePluginAssets

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5037 · function

```
void UGameFeaturesSubsystem::FilterInactivePluginAssets(TArray<FAssetData> & AssetsToFilter) const
```

AST · строки 5037–5043

```
5039 Вызывает AssetsToFilter.RemoveAllSwap([ActivePluginNames = GetActivePluginNames()](const FAssetData& Asset) { return !GameFeaturesSubsystem::IsContentWithinActivePlugin(Asset.GetObjectPathString(), ActivePluginNames); })
```

<a id="sym-611677"></a>

## UGameFeaturesSubsystem::FilterInactivePluginAssets::__anonfd85459c3c02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5040 · function

```
UGameFeaturesSubsystem::FilterInactivePluginAssets::__anonfd85459c3c02(const FAssetData& Asset)
```

Лямбда AST · строки 5040–5042

```
5039 Захват лямбды — [ActivePluginNames = GetActivePluginNames()]
5041 Возвращает !GameFeaturesSubsystem::IsContentWithinActivePlugin(Asset.GetObjectPathString(), ActivePluginNames)
```

<a id="sym-611678"></a>

## UGameFeaturesSubsystem::DetermineBuiltInInitialFeatureState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5045 · function

```
EBuiltInAutoState UGameFeaturesSubsystem::DetermineBuiltInInitialFeatureState(TSharedPtr<FJsonObject> Descriptor,const FString & ErrorContext)
```

AST · строки 5045–5117

```
5047 Объявляет — EBuiltInAutoState InitialState = EBuiltInAutoState::Invalid;
5049 Объявляет — FString InitialFeatureStateStr;
5050 Если (Descriptor->TryGetStringField(TEXT("BuiltInInitialFeatureState"), InitialFeatureStateStr))
5052   Если (InitialFeatureStateStr == TEXT("Installed"))
5054     Записывает в InitialState значение EBuiltInAutoState::Installed
5056   Иначе
5056     Если (InitialFeatureStateStr == TEXT("Registered"))
5058       Записывает в InitialState значение EBuiltInAutoState::Registered
5060     Иначе
5060       Если (InitialFeatureStateStr == TEXT("Loaded"))
5062         Записывает в InitialState значение EBuiltInAutoState::Loaded
5064       Иначе
5064         Если (InitialFeatureStateStr == TEXT("Active"))
5066           Записывает в InitialState значение EBuiltInAutoState::Active
5068         Иначе
5070           Если (!ErrorContext.IsEmpty())
5072             Вызывает UE_LOGF(LogGameFeatures, Error, "Game feature '%ls' has an unknown value '%ls' for BuiltInInitialFeatureState (expected Installed, Registered, Loaded, or Active); defaulting to Active.", *ErrorContext, *InitialFeatureStateStr)
5074           Записывает в InitialState значение EBuiltInAutoState::Active
5077 Иначе
5080   Объявляет — bool bBuiltInAutoRegister = true;
5081   Вызывает Descriptor->TryGetBoolField(TEXT("BuiltInAutoRegister"), bBuiltInAutoRegister)
5084   Объявляет — bool bBuiltInAutoLoad = true;
5085   Вызывает Descriptor->TryGetBoolField(TEXT("BuiltInAutoLoad"), bBuiltInAutoLoad)
5088   Объявляет — bool bBuiltInAutoActivate = true;
5089   Вызывает Descriptor->TryGetBoolField(TEXT("BuiltInAutoActivate"), bBuiltInAutoActivate)
5091   Записывает в InitialState значение EBuiltInAutoState::Installed
5092   Если (bBuiltInAutoRegister)
5094     Записывает в InitialState значение EBuiltInAutoState::Registered
5095     Если (bBuiltInAutoLoad)
5097       Записывает в InitialState значение EBuiltInAutoState::Loaded
5098       Если (bBuiltInAutoActivate)
5100         Записывает в InitialState значение EBuiltInAutoState::Active
5105   Если (!ErrorContext.IsEmpty())
5108     Вызывает UE_LOGF(LogGameFeatures, Log, "Game feature '%ls' has no BuiltInInitialFeatureState key, using legacy BuiltInAutoRegister(%d)/BuiltInAutoLoad(%d)/BuiltInAutoActivate(%d) values to arrive at initial state.", *ErrorContext, bBuiltInAutoRegister ? 1 : 0, bBuiltInAutoLoad ? 1 : 0, bBuiltInAutoActivate ? 1 : 0)
5116 Возвращает InitialState
```

<a id="sym-611679"></a>

## UGameFeaturesSubsystem::DetermineBuiltInInitialFeatureState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5119 · function

```
EBuiltInAutoState UGameFeaturesSubsystem::DetermineBuiltInInitialFeatureState(UE::Json::FConstObject Descriptor,const FString & ErrorContext)
```

AST · строки 5119–5191

```
5121 Объявляет — EBuiltInAutoState InitialState = EBuiltInAutoState::Invalid;
5123 Если (TOptional<FStringView> InitialFeatureStateStr = UE::Json::GetStringField(Descriptor, TEXT("BuiltInInitialFeatureState")).Get({}))
5125   Если (*InitialFeatureStateStr == TEXT("Installed"))
5127     Записывает в InitialState значение EBuiltInAutoState::Installed
5129   Иначе
5129     Если (*InitialFeatureStateStr == TEXT("Registered"))
5131       Записывает в InitialState значение EBuiltInAutoState::Registered
5133     Иначе
5133       Если (*InitialFeatureStateStr == TEXT("Loaded"))
5135         Записывает в InitialState значение EBuiltInAutoState::Loaded
5137       Иначе
5137         Если (*InitialFeatureStateStr == TEXT("Active"))
5139           Записывает в InitialState значение EBuiltInAutoState::Active
5141         Иначе
5143           Если (!ErrorContext.IsEmpty())
5145             Вызывает UE_LOGFMT(LogGameFeatures, Error, "Game feature '{ErrorContext}' has an unknown value '{ValueString}' for BuiltInInitialFeatureState" " (expected Installed, Registered, Loaded, or Active); defaulting to Active.", ErrorContext, *InitialFeatureStateStr)
5149           Записывает в InitialState значение EBuiltInAutoState::Active
5152 Иначе
5155   Объявляет — bool bBuiltInAutoRegister = UE::Json::GetBoolField(Descriptor, TEXT("BuiltInAutoRegister")).Get(true);
5158   Объявляет — bool bBuiltInAutoLoad = UE::Json::GetBoolField(Descriptor, TEXT("BuiltInAutoLoad")).Get(true);
5161   Объявляет — bool bBuiltInAutoActivate = UE::Json::GetBoolField(Descriptor, TEXT("BuiltInAutoActivate")).Get(true);
5163   Записывает в InitialState значение EBuiltInAutoState::Installed
5164   Если (bBuiltInAutoRegister)
5166     Записывает в InitialState значение EBuiltInAutoState::Registered
5167     Если (bBuiltInAutoLoad)
5169       Записывает в InitialState значение EBuiltInAutoState::Loaded
5170       Если (bBuiltInAutoActivate)
5172         Записывает в InitialState значение EBuiltInAutoState::Active
5177   Если (!ErrorContext.IsEmpty())
5180     Вызывает UE_LOGFMT(LogGameFeatures, Log, "Game feature '{ErrorContext}' has no BuiltInInitialFeatureState key," " using legacy BuiltInAutoRegister({BuiltInAutoRegister})/BuiltInAutoLoad({BuiltInAutoLoad})/BuiltInAutoActivate({BuiltInAutoActivate})" " values to arrive at initial state.", ErrorContext, bBuiltInAutoRegister, bBuiltInAutoLoad, bBuiltInAutoActivate)
5190 Возвращает InitialState
```

<a id="sym-611680"></a>

## UGameFeaturesSubsystem::ConvertInitialFeatureStateToTargetState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5193 · function

```
EGameFeaturePluginState UGameFeaturesSubsystem::ConvertInitialFeatureStateToTargetState(EBuiltInAutoState AutoState)
```

AST · строки 5193–5216

```
5195 Объявляет — EGameFeaturePluginState InitialState;
5196 Выбор ветви — switch (AutoState)
5198   Ветка default
5199   Ветка EBuiltInAutoState::Invalid
5200     Записывает в InitialState значение EGameFeaturePluginState::UnknownStatus
5201     Выходит из ближайшего цикла или switch — break;
5202   Ветка EBuiltInAutoState::Installed
5203     Записывает в InitialState значение EGameFeaturePluginState::Installed
5204     Выходит из ближайшего цикла или switch — break;
5205   Ветка EBuiltInAutoState::Registered
5206     Записывает в InitialState значение EGameFeaturePluginState::Registered
5207     Выходит из ближайшего цикла или switch — break;
5208   Ветка EBuiltInAutoState::Loaded
5209     Записывает в InitialState значение EGameFeaturePluginState::Loaded
5210     Выходит из ближайшего цикла или switch — break;
5211   Ветка EBuiltInAutoState::Active
5212     Записывает в InitialState значение EGameFeaturePluginState::Active
5213     Выходит из ближайшего цикла или switch — break;
5215 Возвращает InitialState
```

<a id="sym-611681"></a>

## UGameFeaturesSubsystem::GetPluginsToCook

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5218 · function

```
void UGameFeaturesSubsystem::GetPluginsToCook(TSet<FString> & OutPlugins)
```

AST · строки 5218–5251

```
5221 Объявляет — static TArray<FString> PluginsList = []() { TArray<FString> ReturnList; FString CookPluginsStr; if (FParse::Value(FCommandLine::Get(), TEXT("CookPlugins="), CookPluginsStr, false)) { // check if it's a filename if (CookPluginsStr.EndsWith(".txt")) { const bool bSuccess = FFileHelper::LoadFileToStringWithLineVisitor(*CookPluginsStr, [&ReturnList](FStringView Line) { ReturnList.Add(FString(Line)); }); ensureMsgf(bSuccess, TEXT("Failed to read - %s"), *CookPluginsStr); } else { CookPluginsStr.ParseIntoArray(ReturnList, TEXT(",")); } } if (IsRunningDLCCookCommandlet()) { DlcPlugins.Append(ReturnList); } return ReturnList; }();
5250 Вызывает OutPlugins.Append(PluginsList)
```

<a id="sym-611682"></a>

## UGameFeaturesSubsystem::GetPluginsToCook::__anonfd85459c3d02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5222 · function

```
UGameFeaturesSubsystem::GetPluginsToCook::__anonfd85459c3d02()
```

Лямбда AST · строки 5222–5248

```
5221 Захват лямбды — []
5223 Объявляет — TArray<FString> ReturnList;
5224 Объявляет — FString CookPluginsStr;
5225 Если (FParse::Value(FCommandLine::Get(), TEXT("CookPlugins="), CookPluginsStr, false))
5228   Если (CookPluginsStr.EndsWith(".txt"))
5230     Объявляет — const bool bSuccess = FFileHelper::LoadFileToStringWithLineVisitor(*CookPluginsStr, [&ReturnList](FStringView Line) { ReturnList.Add(FString(Line)); });
5234     Вызывает ensureMsgf(bSuccess, TEXT("Failed to read - %s"), *CookPluginsStr)
5236   Иначе
5238     Вызывает CookPluginsStr.ParseIntoArray(ReturnList, TEXT(","))
5242 Если (IsRunningDLCCookCommandlet())
5244   Вызывает DlcPlugins.Append(ReturnList)
5247 Возвращает ReturnList
```

<a id="sym-611683"></a>

## UGameFeaturesSubsystem::GetPluginsToCook::__anonfd85459c3d02::__anonfd85459c3e02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5231 · function

```
UGameFeaturesSubsystem::GetPluginsToCook::__anonfd85459c3d02::__anonfd85459c3e02(FStringView Line)
```

Лямбда AST · строки 5231–5233

```
5230 Захват лямбды — [&ReturnList]
5232 Вызывает ReturnList.Add(FString(Line))
```

<a id="sym-611684"></a>

## UGameFeaturesSubsystem::GetDlcPlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5253 · function

```
const TSet<FString> & UGameFeaturesSubsystem::GetDlcPlugins()
```

Границы Ctags · строки 5253–5256

```
5255 Возвращает DlcPlugins
```

<a id="sym-611685"></a>

## UGameFeaturesSubsystem::IsGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5258 · function

```
bool UGameFeaturesSubsystem::IsGameFeaturePlugin(const TSharedPtr<IPlugin> & InPlugin)
```

AST · строки 5258–5272

```
5260 Объявляет — const FString PluginsFolderRoot = (InPlugin->GetLoadedFrom() == EPluginLoadedFrom::Project) ? FPaths::ProjectPluginsDir() : FPaths::EnginePluginsDir();
5261 Объявляет — FString PluginPathRelativeToDomain = InPlugin->GetBaseDir();
5262 Если (FPaths::MakePathRelativeTo(PluginPathRelativeToDomain, *PluginsFolderRoot))
5264   Записывает в PluginPathRelativeToDomain значение TEXT("/") + PluginPathRelativeToDomain + TEXT("/")
5266 Иначе
5268   Записывает в PluginPathRelativeToDomain значение FString()
5271 Возвращает PluginPathRelativeToDomain.StartsWith(TEXT("/GameFeatures/"))
```

<a id="sym-611686"></a>

## UGameFeaturesSubsystem::GetPluginDebugStateEnabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5274 · function

```
bool UGameFeaturesSubsystem::GetPluginDebugStateEnabled(const FString & PluginUrl) const
```

AST · строки 5274–5281

```
5276 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5277   Возвращает DebugStateChangedForPlugins.Contains(PluginUrl)
5278   Ветка препроцессора — #else
5279     Возвращает false
```

<a id="sym-611687"></a>

## UGameFeaturesSubsystem::SetPluginDebugStateEnabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5282 · function

```
void UGameFeaturesSubsystem::SetPluginDebugStateEnabled(const FString & PluginUrl,bool bEnabled)
```

AST · строки 5282–5294

```
5284 Ветка препроцессора — #if !UE_BUILD_SHIPPING
5285   Если (bEnabled)
5287     Вызывает DebugStateChangedForPlugins.Add(PluginUrl)
5289   Иначе
5291     Вызывает DebugStateChangedForPlugins.Remove(PluginUrl)
```

<a id="sym-611688"></a>

## UGameFeaturesSubsystem::GetInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5296 · function

```
FString UGameFeaturesSubsystem::GetInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist)
```

AST · строки 5296–5303

```
5298 Если (GameSpecificPolicies)
5300   Возвращает GameSpecificPolicies->GetInstallBundleName(PluginName, bEvenIfDoesntExist)
5302 Возвращает UGameFeatureData::GetInstallBundleName(PluginName, bEvenIfDoesntExist)
```

<a id="sym-611689"></a>

## UGameFeaturesSubsystem::GetOptionalInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5305 · function

```
FString UGameFeaturesSubsystem::GetOptionalInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist)
```

AST · строки 5305–5312

```
5307 Если (GameSpecificPolicies)
5309   Возвращает GameSpecificPolicies->GetOptionalInstallBundleName(PluginName, bEvenIfDoesntExist)
5311 Возвращает UGameFeatureData::GetOptionalInstallBundleName(PluginName, bEvenIfDoesntExist)
```

<a id="sym-611690"></a>

## UGameFeaturesSubsystem::GetBundlesForPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5314 · function

```
bool UGameFeaturesSubsystem::GetBundlesForPlugin(FStringView PluginName,TArray<FName> & OutBundles)
```

AST · строки 5314–5322

```
5316 Объявляет — FString PluginURL;
5317 Если (UGameFeaturesSubsystem::Get().GetPluginURLByName(PluginName, PluginURL))
5319   Возвращает GetBundlesForPluginURL(PluginURL, OutBundles)
5321 Возвращает false
```

<a id="sym-611691"></a>

## UGameFeaturesSubsystem::GetBundlesForPluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5324 · function

```
bool UGameFeaturesSubsystem::GetBundlesForPluginURL(FStringView PluginURL,TArray<FName> & OutBundles)
```

AST · строки 5324–5337

```
5326 Если (const UGameFeaturePluginStateMachine* GFSM = FindGameFeaturePluginStateMachine(FString(PluginURL)))
5328   Объявляет — const FGameFeatureProtocolMetadata& ProtocolMetadata = GetProtocolMetadata(GFSM);
5329   Если (ProtocolMetadata.HasSubtype<FInstallBundlePluginProtocolMetaData>())
5331     Объявляет — const FInstallBundlePluginProtocolMetaData& ProtocolData = ProtocolMetadata.GetSubtype<FInstallBundlePluginProtocolMetaData>();
5332     Вызывает OutBundles.Append(ProtocolData.InstallBundles)
5333     Возвращает true
5336 Возвращает false
```

<a id="sym-611692"></a>

## UGameFeaturesSubsystem::SetExplanationForNotMountingPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5339 · function

```
void UGameFeaturesSubsystem::SetExplanationForNotMountingPlugin(const FString & PluginURL,const FString & Explanation)
```

AST · строки 5339–5349

```
5341 Ветка препроцессора — #if WITH_EDITOR
5342   Объявляет — FGameFeaturePluginIdentifier Identifier(PluginURL);
5343   Объявляет — FStringView PluginName = Identifier.GetPluginName();
5344   Если (!PluginName.IsEmpty())
5346     Записывает в UnmountedPluginNameToExplanation.FindOrAdd(FString(PluginName)) значение Explanation
```

<a id="sym-611693"></a>

## UGameFeaturesSubsystem::FAmmortizedLoadContext::FAmmortizedLoadContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5351 · function

```
UGameFeaturesSubsystem::FAmmortizedLoadContext::FAmmortizedLoadContext()
```

Границы Ctags · строки 5351–5363

```
5353 Если (UAssetManager* AssetManager = UAssetManager::GetIfInitialized())
5355   Вызывает AssetManager->PushBulkScanning()
5356   Записывает в bPushedAssetBulkScanning значение true
5358 Если (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated())
5360   Вызывает TagsManager->PushDeferOnGameplayTagTreeChangedBroadcast()
5361   Записывает в bPushedTagsBroadcast значение true
```

<a id="sym-611694"></a>

## UGameFeaturesSubsystem::FAmmortizedLoadContext::~FAmmortizedLoadContext

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystem.cpp, строка 5365 · function

```
UGameFeaturesSubsystem::FAmmortizedLoadContext::~FAmmortizedLoadContext()
```

Границы Ctags · строки 5365–5388

```
5367 Если (bPushedTagsBroadcast)
5369   Если (UGameplayTagsManager* TagsManager = UGameplayTagsManager::GetIfAllocated())
5371     Вызывает TagsManager->PopDeferOnGameplayTagTreeChangedBroadcast()
5374 Если (bPushedAssetBulkScanning)
5376   Если (UAssetManager* AssetManager = UAssetManager::GetIfInitialized())
5378     Вызывает AssetManager->PopBulkScanning()
5383 Если (!IsEngineExitRequested())
5385   Вызывает CompleteDelegate.ExecuteIfBound(Results)
5386   Вызывает UGameFeaturesSubsystem::Get().ActiveAmmoritzedLoads.Remove(GUID)
```

<a id="sym-611695"></a>

## UGameFeaturesSubsystemSettings::UGameFeaturesSubsystemSettings

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystemSettings.cpp, строка 14 · function

```
UGameFeaturesSubsystemSettings::UGameFeaturesSubsystemSettings()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-611696"></a>

## UGameFeaturesSubsystemSettings::IsValidGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystemSettings.cpp, строка 18 · function

```
bool UGameFeaturesSubsystemSettings::IsValidGameFeaturePlugin(const FString & PluginDescriptorFilename) const
```

AST · строки 18–21

```
20 Возвращает IsValidGameFeaturePlugin(FStringView(PluginDescriptorFilename))
```

<a id="sym-611697"></a>

## UGameFeaturesSubsystemSettings::IsValidGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystemSettings.cpp, строка 23 · function

```
bool UGameFeaturesSubsystemSettings::IsValidGameFeaturePlugin(FStringView PluginDescriptorFilename) const
```

AST · строки 23–81

```
26 Объявляет — static struct FBuiltInGameFeaturePluginsFolders { FBuiltInGameFeaturePluginsFolders() { const FPaths::EGetExtensionDirsFlags ExtensionFlags = FPaths::EGetExtensionDirsFlags::WithBase | FPaths::EGetExtensionDirsFlags::WithRestricted; // Get all the existing game feature paths TArray<FString> PluginPaths = FPaths::GetExtensionDirs( FPaths::ProjectDir(), FPaths::Combine(TEXT("Plugins"), TEXT("GameFeatures")), ExtensionFlags); // The base directory may not exist yet, add it if empty if (PluginPaths.IsEmpty()) { PluginPaths.Add(FPaths::Combine(FPaths::ProjectDir(), TEXT("Plugins"), TEXT("GameFeatures"))); } // Add any additional plugin directories from the project const FProjectDescriptor* Project = IProjectManager::Get().GetCurrentProject(); if (Project != nullptr) { for (const FString& Dir : Project->GetAdditionalPluginDirectories()) { PluginPaths.Add(FPaths::Combine(Dir, TEXT("GameFeatures"))); } } BuiltInGameFeaturePluginsFolders.Reserve(2 * PluginPaths.Num()); for (FString& BuiltInFolder : PluginPaths) { BuiltInFolder /= TEXT(""); // Add trailing slash if needed // if the path was absolute, no need to do this if (FPaths::IsRelative(BuiltInFolder)) { BuiltInGameFeaturePluginsFolders.Add(FPaths::ConvertRelativePathToFull(BuiltInFolder)); } BuiltInGameFeaturePluginsFolders.Add(MoveTemp(BuiltInFolder)); } BuiltInGameFeaturePluginsFolders.Shrink(); } TArray<FString> BuiltInGameFeaturePluginsFolders; } Lazy;
72 Перебор — for (const FString& BuiltInFolder : Lazy.BuiltInGameFeaturePluginsFolders)
74   Если (FPathViews::IsParentPathOf(BuiltInFolder, PluginDescriptorFilename))
76     Возвращает true
80 Возвращает false
```

<a id="sym-611698"></a>

## UGameFeaturesSubsystemSettings::IsValidGameFeaturePlugin::FBuiltInGameFeaturePluginsFolders::FBuiltInGameFeaturePluginsFolders

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/GameFeaturesSubsystemSettings.cpp, строка 28 · function

```
UGameFeaturesSubsystemSettings::IsValidGameFeaturePlugin::FBuiltInGameFeaturePluginsFolders::FBuiltInGameFeaturePluginsFolders()
```

AST · строки 28–66

```
30 Объявляет — const FPaths::EGetExtensionDirsFlags ExtensionFlags = FPaths::EGetExtensionDirsFlags::WithBase | FPaths::EGetExtensionDirsFlags::WithRestricted;
35 Объявляет — TArray<FString> PluginPaths = FPaths::GetExtensionDirs( FPaths::ProjectDir(), FPaths::Combine(TEXT("Plugins"), TEXT("GameFeatures")), ExtensionFlags);
39 Если (PluginPaths.IsEmpty())
41   Вызывает PluginPaths.Add(FPaths::Combine(FPaths::ProjectDir(), TEXT("Plugins"), TEXT("GameFeatures")))
45 Объявляет — const FProjectDescriptor* Project = IProjectManager::Get().GetCurrentProject();
46 Если (Project != nullptr)
48   Перебор — for (const FString& Dir : Project->GetAdditionalPluginDirectories())
50     Вызывает PluginPaths.Add(FPaths::Combine(Dir, TEXT("GameFeatures")))
54 Вызывает BuiltInGameFeaturePluginsFolders.Reserve(2 * PluginPaths.Num())
55 Перебор — for (FString& BuiltInFolder : PluginPaths)
57   Обновляет BuiltInFolder операцией /= с TEXT("")
59   Если (FPaths::IsRelative(BuiltInFolder))
61     Вызывает BuiltInGameFeaturePluginsFolders.Add(FPaths::ConvertRelativePathToFull(BuiltInFolder))
63   Вызывает BuiltInGameFeaturePluginsFolders.Add(MoveTemp(BuiltInFolder))
65 Вызывает BuiltInGameFeaturePluginsFolders.Shrink()
```

<a id="sym-611699"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/IrisFilterGameFeatureAction.cpp, строка 13 · function

```
DEFINE_LOG_CATEGORY_STATIC(LogIrisFilterGameFeatureAction,Log,Verbose)
```

Границы Ctags · строки 13–28

```
17 Вызывает Super::OnGameFeatureActivating(ChangeContext)
19 Ветка препроцессора — #if WITH_SERVER_CODE
20   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
22     Если (ShouldApplyToWorld(ChangeContext, WorldContext))
24       Вызывает AddFilterToWorld(WorldContext.World())
```

<a id="sym-611700"></a>

## UIrisFilterGameFeatureAction::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/IrisFilterGameFeatureAction.cpp, строка 30 · function

```
void UIrisFilterGameFeatureAction::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & ChangeContext)
```

AST с фрагментами · строки 30–43

```
32 Операция — ON_SCOPE_EXIT{ Super::OnGameFeatureDeactivating(ChangeContext); }
34 Ветка препроцессора — #if WITH_SERVER_CODE
35   Перебор — for (const FWorldContext& WorldContext : GEngine->GetWorldContexts())
37     Если (ShouldApplyToWorld(ChangeContext, WorldContext))
39       Вызывает RemoveFilterFromWorld(WorldContext.World())
```

<a id="sym-611701"></a>

## UIrisFilterGameFeatureAction::ShouldApplyToWorld

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/IrisFilterGameFeatureAction.cpp, строка 45 · function

```
bool UIrisFilterGameFeatureAction::ShouldApplyToWorld(const FGameFeatureStateChangeContext & ChangeContext,const FWorldContext & WorldContext) const
```

AST · строки 45–63

```
47 Ветка препроцессора — #if WITH_SERVER_CODE
48   Если (!ChangeContext.ShouldApplyToWorldContext(WorldContext))
50     Возвращает false
53   Объявляет — UWorld* World = WorldContext.World();
54   Если (!World)
56     Возвращает false
59   Возвращает World->GetNetMode() < NM_Client
60   Ветка препроцессора — #else // !WITH_SERVER_CODE
61     Возвращает false
```

<a id="sym-611702"></a>

## UIrisFilterGameFeatureAction::AddFilterToWorld

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/IrisFilterGameFeatureAction.cpp, строка 65 · function

```
void UIrisFilterGameFeatureAction::AddFilterToWorld(UWorld * World)
```

AST · строки 65–100

```
67 Ветка препроцессора — #if WITH_SERVER_CODE
68   Если (!World)
70     Завершает вызов без значения
73   Объявляет — UReplicationSystem* ReplicationSystem = UE::Net::FReplicationSystemUtil::GetReplicationSystem(World);
74   Если (!ReplicationSystem)
76     Завершает вызов без значения
79   Если (!ReplicationSystem->CreateFilter(FilterDefinition).IsValid())
81     Вызывает UE_LOGF(LogIrisFilterGameFeatureAction, Warning, "Failed to create filter %ls", *FilterDefinition.FilterName.ToString())
82     Завершает вызов без значения
85   Вызывает UE_LOGF( LogIrisFilterGameFeatureAction, Verbose, "Created filter %ls in world %ls", *FilterDefinition.FilterName.ToString(), *World->GetName())
92   Вызывает AddedToWorlds.Emplace(World)
94   Если (UObjectReplicationBridge* ReplicationBridge = ReplicationSystem->GetReplicationBridge())
97     Вызывает ReplicationBridge->ReloadConfig()
```

<a id="sym-611703"></a>

## UIrisFilterGameFeatureAction::RemoveFilterFromWorld

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/IrisFilterGameFeatureAction.cpp, строка 102 · function

```
void UIrisFilterGameFeatureAction::RemoveFilterFromWorld(UWorld * World)
```

AST · строки 102–120

```
104 Ветка препроцессора — #if WITH_SERVER_CODE
105   Если (AddedToWorlds.Contains(World))
107     Если (UReplicationSystem* ReplicationSystem = UE::Net::FReplicationSystemUtil::GetReplicationSystem(World))
109       Вызывает ReplicationSystem->DestroyFilter(FilterDefinition.FilterName)
111       Если (UObjectReplicationBridge* ReplicationBridge = ReplicationSystem->GetReplicationBridge())
113         Вызывает ReplicationBridge->ReloadConfig()
117     Вызывает AddedToWorlds.Remove(World)
```

<a id="sym-611704"></a>

## GeneratePluginString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTestHelper.cpp, строка 11 · function

```
FString GeneratePluginString(const TArray<FGameFeatureDependsProperties> & Depends)
```

AST · строки 11–28

```
13 Объявляет — TStringBuilder<512> Out;
14 Перебор — for (const FGameFeatureDependsProperties& Depend : Depends)
16   Обновляет Out операцией += с FString::Printf(TEXT(R"(
		{
			"Name": "%s",
			"Enabled": true,
			"Activate": %s,
			"Optional": true
		},

		)"), *Depend.PluginName, Depend.ShouldActivate == EShouldActivate::No ? TEXT("false") : TEXT("true"))
27 Возвращает *Out
```

<a id="sym-611705"></a>

## CreateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTestHelper.cpp, строка 30 · function

```
bool CreateGameFeaturePlugin(FGameFeatureProperties Properties,FString & OutPluginURL)
```

AST · строки 30–71

```
32 Объявляет — FString PluginPath = FPaths::ProjectPluginsDir() / TEXT("GameFeatures") / Properties.PluginName;
33 Объявляет — FString UPluginPath = PluginPath / (Properties.PluginName + TEXT(".uplugin"));
36 Если (FPaths::DirectoryExists(PluginPath))
38   Вызывает IFileManager::Get().DeleteDirectory(*PluginPath, /* bEnsureExists */ false, /* bDeleteEntireTree */ true)
41 Вызывает IFileManager::Get().MakeDirectory(*PluginPath, /* bCreateTree */ true)
43 Объявляет — FString PluginDependsString = GeneratePluginString(Properties.Depends);
44 Объявляет — FString PluginDetials = FString::Printf(TEXT(R"(
	{
		"FileVersion": 3,
		"Version": 1,
		"VersionName": "1.0",
		"FriendlyName": "%s",
		"Description": "Generated GFP for Testing",
		"Category": "GFPTesting",
		"CreatedBy": "Automated",
		"CreatedByURL": "",
		"DocsURL": "",
		"MarketplaceURL": "",
		"SupportURL": "",
		"EnabledByDefault": false,
		"CanContainContent": false,
		"IsBetaVersion": false,
		"IsExperimentalVersion": false,
		"Installed": false,
		"ExplicitlyLoaded": true,
		"BuiltInInitialFeatureState": "%s",
		"Plugins": [%s]
	})"), *Properties.PluginName, *LexToString(Properties.BuiltinAutoState), *PluginDependsString);
67 Объявляет — bool bSavedFile = FFileHelper::SaveStringToFile(PluginDetials, *UPluginPath);
69 Записывает в OutPluginURL значение UGameFeaturesSubsystem::GetPluginURL_FileProtocol(IFileManager::Get().ConvertToRelativePath(*UPluginPath))
70 Возвращает bSavedFile
```

<a id="sym-611706"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 16 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FWaitForTrue,bool *,bVariableToWaitFor)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-611707"></a>

## FWaitForTrue::Update

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 17 · function

```
bool FWaitForTrue::Update()
```

AST · строки 17–20

```
19 Возвращает *bVariableToWaitFor
```

<a id="sym-611708"></a>

## DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 22 · prototype

```
DEFINE_LATENT_AUTOMATION_COMMAND_ONE_PARAMETER(FExecuteFunction,TFunction<bool ()>,Function)
```

[Одноимённые определения макроса](macros.md#macro-418)

<a id="sym-611709"></a>

## FExecuteFunction::Update

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 23 · function

```
bool FExecuteFunction::Update()
```

Возвращает результат Function без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает Function()
```

<a id="sym-611710"></a>

## ConvertTargetStateToPluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 28 · function

```
EGameFeaturePluginState ConvertTargetStateToPluginState(const EGameFeatureTargetState TargetState)
```

AST · строки 28–45

```
30 Выбор ветви — switch (TargetState)
32   Ветка EGameFeatureTargetState::Installed
33     Возвращает EGameFeaturePluginState::Installed
34   Ветка EGameFeatureTargetState::Registered
35     Возвращает EGameFeaturePluginState::Registered
36   Ветка EGameFeatureTargetState::Loaded
37     Возвращает EGameFeaturePluginState::Loaded
38   Ветка EGameFeatureTargetState::Active
39     Возвращает EGameFeaturePluginState::Active
40   Ветка default
41     Выходит из ближайшего цикла или switch — break;
44 Возвращает EGameFeaturePluginState::MAX
```

<a id="sym-611711"></a>

## FTestGameFeaturePluginBase::FTestGameFeaturePluginBase

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 50 · function

```
FTestGameFeaturePluginBase::FTestGameFeaturePluginBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 50–53

```
51 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
52 Пустое тело функции.
```

<a id="sym-611712"></a>

## FTestGameFeaturePluginBase::~FTestGameFeaturePluginBase

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 55 · function

```
FTestGameFeaturePluginBase::~FTestGameFeaturePluginBase()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-611713"></a>

## FTestGameFeaturePluginBase::IsPluginInPluginStateRange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 59 · function

```
bool FTestGameFeaturePluginBase::IsPluginInPluginStateRange(const FGameFeaturePluginStateRange PluginStateRange,const FString & PluginURL)
```

AST · строки 59–64

```
61 Объявляет — EGameFeaturePluginState CurrentPluginState = UGameFeaturesSubsystem::Get().GetPluginState(PluginURL);
63 Возвращает PluginStateRange.Contains(CurrentPluginState)
```

<a id="sym-611714"></a>

## FTestGameFeaturePluginBase::LatentTestPluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 66 · function

```
void FTestGameFeaturePluginBase::LatentTestPluginState(const EGameFeatureTargetState PluginTargetState,const FString & PluginURL)
```

AST · строки 66–69

```
68 Вызывает LatentTestPluginState(FGameFeaturePluginStateRange(ConvertTargetStateToPluginState(PluginTargetState)), PluginURL)
```

<a id="sym-611715"></a>

## FTestGameFeaturePluginBase::LatentTestPluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 71 · function

```
void FTestGameFeaturePluginBase::LatentTestPluginState(const FGameFeaturePluginStateRange PluginStateRange,const FString & PluginURL)
```

AST · строки 71–81

```
73 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteFunction([this, PluginStateRange, PluginURL] { TestTrue(FString::Printf(TEXT("Plugin %s in %s state, expected plugin state in range (%s, %s)"), *PluginURL, *UE::GameFeatures::ToString(UGameFeaturesSubsystem::Get().GetPluginState(PluginURL)), *UE::GameFeatures::ToString(PluginStateRange.MinState), *UE::GameFeatures::ToString(PluginStateRange.MaxState)), IsPluginInPluginStateRange(PluginStateRange, PluginURL)); return true; }))
```

<a id="sym-611716"></a>

## FTestGameFeaturePluginBase::LatentTestPluginState::__anon7278655e0102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 74 · function

```
FTestGameFeaturePluginBase::LatentTestPluginState::__anon7278655e0102
```

Лямбда AST · строки 74–80

```
73 Захват лямбды — [this, PluginStateRange, PluginURL]
75 Вызывает TestTrue(FString::Printf(TEXT("Plugin %s in %s state, expected plugin state in range (%s, %s)"), *PluginURL, *UE::GameFeatures::ToString(UGameFeaturesSubsystem::Get().GetPluginState(PluginURL)), *UE::GameFeatures::ToString(PluginStateRange.MinState), *UE::GameFeatures::ToString(PluginStateRange.MaxState)), IsPluginInPluginStateRange(PluginStateRange, PluginURL))
79 Возвращает true
```

<a id="sym-611717"></a>

## FTestGameFeaturePluginBase::LatentTestTransitionGFP

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 83 · function

```
void FTestGameFeaturePluginBase::LatentTestTransitionGFP(const EGameFeatureTargetState TargetState,const FString & PluginURL)
```

AST · строки 83–104

```
85 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteFunction([this, TargetState, PluginURL] { *bAsyncCommandComplete = false; UGameFeaturesSubsystem::Get().ChangeGameFeatureTargetState(PluginURL, TargetState, FGameFeaturePluginChangeStateComplete::CreateLambda([this, TargetState, PluginURL](const UE::GameFeatures::FResult& Result) { *bAsyncCommandComplete = true; TestFalse(FString::Printf(TEXT("Failed to transition to %s: error: %s"), *LexToString(TargetState), *UE::GameFeatures::ToString(Result)), Result.HasError()); } )); return true; }))
101 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForTrue(&*bAsyncCommandComplete))
103 Вызывает LatentTestPluginState(TargetState, PluginURL)
```

<a id="sym-611718"></a>

## FTestGameFeaturePluginBase::LatentTestTransitionGFP::__anon7278655e0202

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 86 · function

```
FTestGameFeaturePluginBase::LatentTestTransitionGFP::__anon7278655e0202
```

Лямбда AST · строки 86–99

```
85 Захват лямбды — [this, TargetState, PluginURL]
87 Записывает в *bAsyncCommandComplete значение false
89 Вызывает UGameFeaturesSubsystem::Get().ChangeGameFeatureTargetState(PluginURL, TargetState, FGameFeaturePluginChangeStateComplete::CreateLambda([this, TargetState, PluginURL](const UE::GameFeatures::FResult& Result) { *bAsyncCommandComplete = true; TestFalse(FString::Printf(TEXT("Failed to transition to %s: error: %s"), *LexToString(TargetState), *UE::GameFeatures::ToString(Result)), Result.HasError()); } ))
98 Возвращает true
```

<a id="sym-611719"></a>

## FTestGameFeaturePluginBase::LatentTestTransitionGFP::__anon7278655e0202::__anon7278655e0302

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 91 · function

```
FTestGameFeaturePluginBase::LatentTestTransitionGFP::__anon7278655e0202::__anon7278655e0302(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 91–95

```
90 Захват лямбды — [this, TargetState, PluginURL]
92 Записывает в *bAsyncCommandComplete значение true
93 Вызывает TestFalse(FString::Printf(TEXT("Failed to transition to %s: error: %s"), *LexToString(TargetState), *UE::GameFeatures::ToString(Result)), Result.HasError())
```

<a id="sym-611720"></a>

## FTestGameFeaturePluginBase::LatentCheckInitialPluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 106 · function

```
void FTestGameFeaturePluginBase::LatentCheckInitialPluginState()
```

AST · строки 106–111

```
110 Вызывает LatentTestPluginState(FGameFeaturePluginStateRange(EGameFeaturePluginState::Uninitialized, EGameFeaturePluginState::Uninstalled), GFPFileURL)
```

<a id="sym-611721"></a>

## FTestGameFeaturePluginBase::LatentRestorePluginState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 113 · function

```
void FTestGameFeaturePluginBase::LatentRestorePluginState()
```

AST · строки 113–162

```
115 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteFunction([this] { *bAsyncCommandComplete = false; // We are in an uninstalled/terminal/not setup state. Dont try to Deactivate/Terminate when we are not Activated/Installed if (IsPluginInPluginStateRange(FGameFeaturePluginStateRange(EGameFeaturePluginState::Uninitialized, EGameFeaturePluginState::Uninstalled), GFPFileURL)) { *bAsyncCommandComplete = true; return true; } UGameFeaturesSubsystem::Get().DeactivateGameFeaturePlugin(GFPFileURL, FGameFeaturePluginReleaseComplete::CreateLambda([this](const UE::GameFeatures::FResult& Result) { *bAsyncCommandComplete = true; TestFalse(FString::Printf(TEXT("Failed to deactivate plugin, error: %s"), *UE::GameFeatures::ToString(Result)), Result.HasError()); } )); return true; }))
137 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForTrue(&*bAsyncCommandComplete))
139 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteFunction([this] { *bAsyncCommandComplete = false; // We are in an uninstalled/terminal/not setup state. Dont try to Deactivate/Terminate when we are not Activated/Installed if (IsPluginInPluginStateRange(FGameFeaturePluginStateRange(EGameFeaturePluginState::Uninitialized, EGameFeaturePluginState::Uninstalled), GFPFileURL)) { *bAsyncCommandComplete = true; return true; } UGameFeaturesSubsystem::Get().TerminateGameFeaturePlugin(GFPFileURL, FGameFeaturePluginReleaseComplete::CreateLambda([this](const UE::GameFeatures::FResult& Result) { *bAsyncCommandComplete = true; TestFalse(FString::Printf(TEXT("Failed to terminate plugin, error: %s"), *UE::GameFeatures::ToString(Result)), Result.HasError()); } )); return true; }))
161 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForTrue(&*bAsyncCommandComplete))
```

<a id="sym-611722"></a>

## FTestGameFeaturePluginBase::LatentRestorePluginState::__anon7278655e0402

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 116 · function

```
FTestGameFeaturePluginBase::LatentRestorePluginState::__anon7278655e0402
```

Лямбда AST · строки 116–136

```
115 Захват лямбды — [this]
117 Записывает в *bAsyncCommandComplete значение false
120 Если (IsPluginInPluginStateRange(FGameFeaturePluginStateRange(EGameFeaturePluginState::Uninitialized, EGameFeaturePluginState::Uninstalled), GFPFileURL))
122   Записывает в *bAsyncCommandComplete значение true
123   Возвращает true
126 Вызывает UGameFeaturesSubsystem::Get().DeactivateGameFeaturePlugin(GFPFileURL, FGameFeaturePluginReleaseComplete::CreateLambda([this](const UE::GameFeatures::FResult& Result) { *bAsyncCommandComplete = true; TestFalse(FString::Printf(TEXT("Failed to deactivate plugin, error: %s"), *UE::GameFeatures::ToString(Result)), Result.HasError()); } ))
135 Возвращает true
```

<a id="sym-611723"></a>

## FTestGameFeaturePluginBase::LatentRestorePluginState::__anon7278655e0402::__anon7278655e0502

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 128 · function

```
FTestGameFeaturePluginBase::LatentRestorePluginState::__anon7278655e0402::__anon7278655e0502(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 128–132

```
127 Захват лямбды — [this]
129 Записывает в *bAsyncCommandComplete значение true
130 Вызывает TestFalse(FString::Printf(TEXT("Failed to deactivate plugin, error: %s"), *UE::GameFeatures::ToString(Result)), Result.HasError())
```

<a id="sym-611724"></a>

## FTestGameFeaturePluginBase::LatentRestorePluginState::__anon7278655e0602

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 140 · function

```
FTestGameFeaturePluginBase::LatentRestorePluginState::__anon7278655e0602
```

Лямбда AST · строки 140–160

```
139 Захват лямбды — [this]
141 Записывает в *bAsyncCommandComplete значение false
144 Если (IsPluginInPluginStateRange(FGameFeaturePluginStateRange(EGameFeaturePluginState::Uninitialized, EGameFeaturePluginState::Uninstalled), GFPFileURL))
146   Записывает в *bAsyncCommandComplete значение true
147   Возвращает true
150 Вызывает UGameFeaturesSubsystem::Get().TerminateGameFeaturePlugin(GFPFileURL, FGameFeaturePluginReleaseComplete::CreateLambda([this](const UE::GameFeatures::FResult& Result) { *bAsyncCommandComplete = true; TestFalse(FString::Printf(TEXT("Failed to terminate plugin, error: %s"), *UE::GameFeatures::ToString(Result)), Result.HasError()); } ))
159 Возвращает true
```

<a id="sym-611725"></a>

## FTestGameFeaturePluginBase::LatentRestorePluginState::__anon7278655e0602::__anon7278655e0702

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 152 · function

```
FTestGameFeaturePluginBase::LatentRestorePluginState::__anon7278655e0602::__anon7278655e0702(const UE::GameFeatures::FResult& Result)
```

Лямбда AST · строки 152–156

```
151 Захват лямбды — [this]
153 Записывает в *bAsyncCommandComplete значение true
154 Вызывает TestFalse(FString::Printf(TEXT("Failed to terminate plugin, error: %s"), *UE::GameFeatures::ToString(Result)), Result.HasError())
```

<a id="sym-611726"></a>

## FGameFeatureSubsystemTestChangeState::RunTest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 171 · function

```
bool FGameFeatureSubsystemTestChangeState::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 171–187

```
174 Вызывает LatentRestorePluginState()
175 Вызывает LatentCheckInitialPluginState()
176 Операция — ON_SCOPE_EXIT { LatentRestorePluginState(); }
181 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Installed, GFPFileURL)
182 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Registered, GFPFileURL)
183 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Loaded, GFPFileURL)
184 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Active, GFPFileURL)
186 Возвращает true
```

<a id="sym-611727"></a>

## FGameFeatureSubsystemTestUninstall::RunTest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 190 · function

```
bool FGameFeatureSubsystemTestUninstall::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 190–242

```
193 Вызывает LatentRestorePluginState()
194 Вызывает LatentCheckInitialPluginState()
195 Операция — ON_SCOPE_EXIT { LatentRestorePluginState(); }
201 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Installed, GFPFileURL)
203 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteFunction([this] { EGameFeaturePluginProtocol FilePluginProtocol = UGameFeaturesSubsystem::Get().GetPluginURLProtocol(GFPFileURL); if (!TestEqual(FString::Printf(TEXT("Expected PluginProtocol to be File but was %i"), (int)FilePluginProtocol), FilePluginProtocol, EGameFeaturePluginProtocol::File)) { return true; } if (!TestTrue(TEXT("Expected PluginProtocol to be File but was not"), UGameFeaturesSubsystem::Get().IsPluginURLProtocol(GFPFileURL, EGameFeaturePluginProtocol::File))) { return true; } EGameFeaturePluginProtocol PluginProtocol; FStringView PluginPath; if (!TestTrue(TEXT("Failed to parse plugin URL"), UGameFeaturesSubsystem::Get().ParsePluginURL(GFPFileURL, &PluginProtocol, &PluginPath))) { return true; } if (!TestEqual(FString::Printf(TEXT("Expected PluginProtocol to be File but was %i"), (int)PluginProtocol), PluginProtocol, EGameFeaturePluginProtocol::File)) { return true; } if (!TestEqual(FString::Printf(TEXT("Expected parsed PluginPath %s to equal %s"), PluginPath.GetData(), *GFPPluginPath), PluginPath, GFPPluginPath)) { return true; } return true; }))
241 Возвращает true
```

<a id="sym-611728"></a>

## FGameFeatureSubsystemTestUninstall::RunTest::__anon7278655e0802

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 204 · function

```
FGameFeatureSubsystemTestUninstall::RunTest::__anon7278655e0802
```

Лямбда AST · строки 204–239

```
203 Захват лямбды — [this]
205 Объявляет — EGameFeaturePluginProtocol FilePluginProtocol = UGameFeaturesSubsystem::Get().GetPluginURLProtocol(GFPFileURL);
206 Если (!TestEqual(FString::Printf(TEXT("Expected PluginProtocol to be File but was %i"), (int)FilePluginProtocol), FilePluginProtocol, EGameFeaturePluginProtocol::File))
209   Возвращает true
212 Если (!TestTrue(TEXT("Expected PluginProtocol to be File but was not"), UGameFeaturesSubsystem::Get().IsPluginURLProtocol(GFPFileURL, EGameFeaturePluginProtocol::File)))
215   Возвращает true
218 Объявляет — EGameFeaturePluginProtocol PluginProtocol;
219 Объявляет — FStringView PluginPath;
220 Если (!TestTrue(TEXT("Failed to parse plugin URL"), UGameFeaturesSubsystem::Get().ParsePluginURL(GFPFileURL, &PluginProtocol, &PluginPath)))
223   Возвращает true
226 Если (!TestEqual(FString::Printf(TEXT("Expected PluginProtocol to be File but was %i"), (int)PluginProtocol), PluginProtocol, EGameFeaturePluginProtocol::File))
229   Возвращает true
232 Если (!TestEqual(FString::Printf(TEXT("Expected parsed PluginPath %s to equal %s"), PluginPath.GetData(), *GFPPluginPath), PluginPath, GFPPluginPath))
235   Возвращает true
238 Возвращает true
```

<a id="sym-611729"></a>

## FGameFeatureSubsystemTestGetGameFeatureData::RunTest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 245 · function

```
bool FGameFeatureSubsystemTestGetGameFeatureData::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 245–286

```
248 Вызывает LatentRestorePluginState()
249 Вызывает LatentCheckInitialPluginState()
250 Операция — ON_SCOPE_EXIT { LatentRestorePluginState(); }
255 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Installed, GFPFileURL)
257 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteFunction([this] { const UGameFeatureData* GameFeatureData = UGameFeaturesSubsystem::Get().GetGameFeatureDataForRegisteredPluginByURL(GFPFileURL); TestNull(TEXT("GameFeatureData is not NULL, GFP is only in the Installed state and should not have any GameFeatureData"), GameFeatureData); return true; }))
265 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Registered, GFPFileURL)
267 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteFunction([this] { const UGameFeatureData* GameFeatureData = UGameFeaturesSubsystem::Get().GetGameFeatureDataForRegisteredPluginByURL(GFPFileURL); TestNotNull(TEXT("GameFeatureData is NULL, but the GFP should have a valid GameFeatureData"), GameFeatureData); return true; }))
275 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Active, GFPFileURL)
277 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteFunction([this] { const UGameFeatureData* GameFeatureData = UGameFeaturesSubsystem::Get().GetGameFeatureDataForActivePluginByURL(GFPFileURL); TestNotNull(TEXT("GameFeatureData is NULL, but the GFP should have a valid GameFeatureData"), GameFeatureData); return true; }))
285 Возвращает true
```

<a id="sym-611730"></a>

## FGameFeatureSubsystemTestGetGameFeatureData::RunTest::__anon7278655e0902

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 258 · function

```
FGameFeatureSubsystemTestGetGameFeatureData::RunTest::__anon7278655e0902
```

Лямбда AST · строки 258–263

```
257 Захват лямбды — [this]
259 Объявляет — const UGameFeatureData* GameFeatureData = UGameFeaturesSubsystem::Get().GetGameFeatureDataForRegisteredPluginByURL(GFPFileURL);
260 Вызывает TestNull(TEXT("GameFeatureData is not NULL, GFP is only in the Installed state and should not have any GameFeatureData"), GameFeatureData)
262 Возвращает true
```

<a id="sym-611731"></a>

## FGameFeatureSubsystemTestGetGameFeatureData::RunTest::__anon7278655e0a02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 268 · function

```
FGameFeatureSubsystemTestGetGameFeatureData::RunTest::__anon7278655e0a02
```

Лямбда AST · строки 268–273

```
267 Захват лямбды — [this]
269 Объявляет — const UGameFeatureData* GameFeatureData = UGameFeaturesSubsystem::Get().GetGameFeatureDataForRegisteredPluginByURL(GFPFileURL);
270 Вызывает TestNotNull(TEXT("GameFeatureData is NULL, but the GFP should have a valid GameFeatureData"), GameFeatureData)
272 Возвращает true
```

<a id="sym-611732"></a>

## FGameFeatureSubsystemTestGetGameFeatureData::RunTest::__anon7278655e0b02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 278 · function

```
FGameFeatureSubsystemTestGetGameFeatureData::RunTest::__anon7278655e0b02
```

Лямбда AST · строки 278–283

```
277 Захват лямбды — [this]
279 Объявляет — const UGameFeatureData* GameFeatureData = UGameFeaturesSubsystem::Get().GetGameFeatureDataForActivePluginByURL(GFPFileURL);
280 Вызывает TestNotNull(TEXT("GameFeatureData is NULL, but the GFP should have a valid GameFeatureData"), GameFeatureData)
282 Возвращает true
```

<a id="sym-611733"></a>

## FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 291 · function

```
bool FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 291–345

```
294 Вызывает LatentRestorePluginState()
295 Вызывает LatentCheckInitialPluginState()
296 Операция — ON_SCOPE_EXIT { LatentRestorePluginState(); }
301 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Installed, GFPFileURL)
302 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Registered, GFPFileURL)
305 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteFunction([this] { TestFalse(FString::Printf(TEXT("WasGameFeaturePluginLoadedAsBuiltIn on GFP %s to be false but was true"), *GFPFileURL), UGameFeaturesSubsystem::Get().WasGameFeaturePluginLoadedAsBuiltIn(GFPFileURL)); return true; }))
312 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteFunction([this] { *bAsyncCommandComplete = false; auto AdditionalFilter = [&](const FString& PluginFilename, const FGameFeaturePluginDetails& PluginDetails, FBuiltInGameFeaturePluginBehaviorOptions& OutOptions) -> bool { return true; }; UGameFeaturesSubsystem::Get().LoadBuiltInGameFeaturePlugins(AdditionalFilter, FBuiltInGameFeaturePluginsLoaded::CreateLambda([this](const TMap<FString, UE::GameFeatures::FResult>& Results) { *bAsyncCommandComplete = true; for (const TPair<FString, UE::GameFeatures::FResult>& Result : Results) { TestFalse(FString::Printf(TEXT("Failed to LoadBuiltInGameFeaturePlugins on %s error: %s"), *Result.Get<0>(), *UE::GameFeatures::ToString(Result.Get<1>())), Result.Get<1>().HasError()); } } )); return true; }))
335 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FWaitForTrue(&*bAsyncCommandComplete))
337 Вызывает ADD_LATENT_AUTOMATION_COMMAND(FExecuteFunction([this] { TestFalse(FString::Printf(TEXT("WasGameFeaturePluginLoadedAsBuiltIn on GFP %s to be false but was true"), *GFPFileURL), UGameFeaturesSubsystem::Get().WasGameFeaturePluginLoadedAsBuiltIn(GFPFileURL)); return true; }))
344 Возвращает true
```

<a id="sym-611734"></a>

## FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest::__anon7278655e0c02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 306 · function

```
FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest::__anon7278655e0c02
```

Лямбда AST · строки 306–310

```
305 Захват лямбды — [this]
307 Вызывает TestFalse(FString::Printf(TEXT("WasGameFeaturePluginLoadedAsBuiltIn on GFP %s to be false but was true"), *GFPFileURL), UGameFeaturesSubsystem::Get().WasGameFeaturePluginLoadedAsBuiltIn(GFPFileURL))
309 Возвращает true
```

<a id="sym-611735"></a>

## FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest::__anon7278655e0d02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 313 · function

```
FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest::__anon7278655e0d02
```

Лямбда AST · строки 313–334

```
312 Захват лямбды — [this]
314 Записывает в *bAsyncCommandComplete значение false
316 Объявляет — auto AdditionalFilter = [&](const FString& PluginFilename, const FGameFeaturePluginDetails& PluginDetails, FBuiltInGameFeaturePluginBehaviorOptions& OutOptions) -> bool { return true; };
321 Вызывает UGameFeaturesSubsystem::Get().LoadBuiltInGameFeaturePlugins(AdditionalFilter, FBuiltInGameFeaturePluginsLoaded::CreateLambda([this](const TMap<FString, UE::GameFeatures::FResult>& Results) { *bAsyncCommandComplete = true; for (const TPair<FString, UE::GameFeatures::FResult>& Result : Results) { TestFalse(FString::Printf(TEXT("Failed to LoadBuiltInGameFeaturePlugins on %s error: %s"), *Result.Get<0>(), *UE::GameFeatures::ToString(Result.Get<1>())), Result.Get<1>().HasError()); } } ))
333 Возвращает true
```

<a id="sym-611736"></a>

## FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest::__anon7278655e0d02::__anon7278655e0e02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 317 · function

```
bool FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest::__anon7278655e0d02::__anon7278655e0e02(const FString& PluginFilename, const FGameFeaturePluginDetails& PluginDetails, FBuiltInGameFeaturePluginBehaviorOptions& OutOptions)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [&]
318 Возвращает true
```

<a id="sym-611737"></a>

## FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest::__anon7278655e0d02::__anon7278655e0f02

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 323 · function

```
FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest::__anon7278655e0d02::__anon7278655e0f02(const TMap<FString, UE::GameFeatures::FResult>& Results)
```

Лямбда AST · строки 323–330

```
322 Захват лямбды — [this]
324 Записывает в *bAsyncCommandComplete значение true
325 Перебор — for (const TPair<FString, UE::GameFeatures::FResult>& Result : Results)
327   Вызывает TestFalse(FString::Printf(TEXT("Failed to LoadBuiltInGameFeaturePlugins on %s error: %s"), *Result.Get<0>(), *UE::GameFeatures::ToString(Result.Get<1>())), Result.Get<1>().HasError())
```

<a id="sym-611738"></a>

## FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest::__anon7278655e1002

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 338 · function

```
FGameFeatureSubsystemTestNonBuiltinPluginDoesntConvertToBuiltinPlugin::RunTest::__anon7278655e1002
```

Лямбда AST · строки 338–342

```
337 Захват лямбды — [this]
339 Вызывает TestFalse(FString::Printf(TEXT("WasGameFeaturePluginLoadedAsBuiltIn on GFP %s to be false but was true"), *GFPFileURL), UGameFeaturesSubsystem::Get().WasGameFeaturePluginLoadedAsBuiltIn(GFPFileURL))
341 Возвращает true
```

<a id="sym-611739"></a>

## FGameFeatureSubsystemTestCreatePlugin::RunTest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTests.cpp, строка 360 · function

```
bool FGameFeatureSubsystemTestCreatePlugin::RunTest(const FString & Parameters)
```

AST · строки 360–419

```
362 Объявляет — FGameFeatureProperties PropertiesA;
363 Записывает в PropertiesA.PluginName значение TEXT("TestingA")
364 Записывает в PropertiesA.BuiltinAutoState значение EGameFeatureTargetState::Installed
365 Записывает в PropertiesA.Depends значение { FGameFeatureDependsProperties{ TEXT("TestingD"), EShouldActivate::Yes }, FGameFeatureDependsProperties{ TEXT("TestingC"), EShouldActivate::Yes } }
367 Объявляет — FString PluginAURL;
368 Вызывает CreateGameFeaturePlugin(PropertiesA, PluginAURL)
370 Объявляет — FGameFeatureProperties PropertiesB;
371 Записывает в PropertiesB.PluginName значение TEXT("TestingB")
372 Записывает в PropertiesB.BuiltinAutoState значение EGameFeatureTargetState::Installed
373 Записывает в PropertiesB.Depends значение { FGameFeatureDependsProperties{ TEXT("TestingD"), EShouldActivate::Yes }, FGameFeatureDependsProperties{ TEXT("TestingC"), EShouldActivate::Yes } }
375 Объявляет — FString PluginBURL;
376 Вызывает CreateGameFeaturePlugin(PropertiesB, PluginBURL)
378 Объявляет — FGameFeatureProperties PropertiesC;
379 Записывает в PropertiesC.PluginName значение TEXT("TestingC")
380 Записывает в PropertiesC.BuiltinAutoState значение EGameFeatureTargetState::Installed
382 Объявляет — FString PluginCURL;
383 Вызывает CreateGameFeaturePlugin(PropertiesC, PluginCURL)
385 Объявляет — FGameFeatureProperties PropertiesD;
386 Записывает в PropertiesD.PluginName значение TEXT("TestingD")
387 Записывает в PropertiesD.BuiltinAutoState значение EGameFeatureTargetState::Installed
389 Объявляет — FString PluginDURL;
390 Вызывает CreateGameFeaturePlugin(PropertiesD, PluginDURL)
393 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Installed, PluginCURL)
394 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Installed, PluginDURL)
395 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Installed, PluginAURL)
396 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Installed, PluginBURL)
399 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Registered, PluginAURL)
400 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Registered, PluginBURL)
401 Вызывает LatentTestPluginState(EGameFeatureTargetState::Registered, PluginCURL)
402 Вызывает LatentTestPluginState(EGameFeatureTargetState::Registered, PluginDURL)
405 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Active, PluginAURL)
406 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Active, PluginBURL)
407 Вызывает LatentTestPluginState(EGameFeatureTargetState::Active, PluginCURL)
408 Вызывает LatentTestPluginState(EGameFeatureTargetState::Active, PluginDURL)
411 Вызывает LatentTestTransitionGFP(EGameFeatureTargetState::Registered, PluginAURL)
418 Возвращает true
```

<a id="sym-611740"></a>

## CreateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Private/Tests/GameFeaturePluginTestsHelper.h, строка 26 · prototype

```
bool CreateGameFeaturePlugin(FGameFeatureProperties Properties,FString & OutPluginURL)
```

[Разбор связанной реализации](symbols-0612.md#sym-611705)

<a id="sym-611741"></a>

## UGameFeatureAction::GetGameFeatureData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 21 · prototype

```
UE_API UGameFeatureData * UGameFeatureAction::GetGameFeatureData() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610709)

<a id="sym-611742"></a>

## UGameFeatureAction::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 24 · function

```
void UGameFeatureAction::OnGameFeatureRegistering()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-611743"></a>

## UGameFeatureAction::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 27 · function

```
void UGameFeatureAction::OnGameFeatureUnregistering()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-611744"></a>

## UGameFeatureAction::OnGameFeatureLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 30 · function

```
void UGameFeatureAction::OnGameFeatureLoading()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-611745"></a>

## UGameFeatureAction::OnGameFeatureUnloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 33 · function

```
void UGameFeatureAction::OnGameFeatureUnloading()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-611746"></a>

## UGameFeatureAction::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 36 · prototype

```
UE_API void UGameFeatureAction::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610710)

Комментарий исходника

```
Called when the feature is actually applied
```

<a id="sym-611747"></a>

## UGameFeatureAction::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 39 · function

```
void UGameFeatureAction::OnGameFeatureActivating()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-611748"></a>

## UGameFeatureAction::OnGameFeatureActivated

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 42 · function

```
void UGameFeatureAction::OnGameFeatureActivated()
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-611749"></a>

## UGameFeatureAction::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 45 · function

```
void UGameFeatureAction::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-611750"></a>

## UGameFeatureAction::IsGameFeaturePluginRegistered

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 48 · prototype

```
UE_API bool UGameFeatureAction::IsGameFeaturePluginRegistered(bool bCheckForRegistering=false) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610711)

Комментарий исходника

```
Returns whether the action game feature plugin is registered or not.
```

<a id="sym-611751"></a>

## UGameFeatureAction::IsGameFeaturePluginActive

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 51 · prototype

```
UE_API bool UGameFeatureAction::IsGameFeaturePluginActive(bool bCheckForActivating=false) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610712)

Комментарий исходника

```
Returns whether the action game feature plugin is active or not.
```

<a id="sym-611752"></a>

## UGameFeatureAction::AddAdditionalAssetBundleData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction.h, строка 54 · function

```
void UGameFeatureAction::AddAdditionalAssetBundleData(FAssetBundleData & AssetBundleData)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-611753"></a>

## UGameFeatureAction_AddActorFactory::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddActorFactory.h, строка 25 · prototype

```
void UGameFeatureAction_AddActorFactory::OnGameFeatureRegistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610714)

Комментарий исходника

```
~Start of UGameFeatureAction interface
```

<a id="sym-611754"></a>

## UGameFeatureAction_AddActorFactory::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddActorFactory.h, строка 26 · prototype

```
void UGameFeatureAction_AddActorFactory::OnGameFeatureUnregistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610715)

<a id="sym-611755"></a>

## UGameFeatureAction_AddActorFactory::PostRename

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddActorFactory.h, строка 32 · prototype

```
void UGameFeatureAction_AddActorFactory::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0611.md#sym-610716)

Комментарий исходника

```
UObject overrides
```

<a id="sym-611756"></a>

## UGameFeatureAction_AddActorFactory::PostEditChangeProperty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddActorFactory.h, строка 33 · prototype

```
void UGameFeatureAction_AddActorFactory::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0611.md#sym-610717)

<a id="sym-611757"></a>

## UGameFeatureAction_AddActorFactory::AddActorFactory

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddActorFactory.h, строка 49 · prototype

```
void UGameFeatureAction_AddActorFactory::AddActorFactory()
```

[Разбор связанной реализации](symbols-0611.md#sym-610718)

<a id="sym-611758"></a>

## UGameFeatureAction_AddActorFactory::RemoveActorFactory

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddActorFactory.h, строка 50 · prototype

```
void UGameFeatureAction_AddActorFactory::RemoveActorFactory()
```

[Разбор связанной реализации](symbols-0611.md#sym-610719)

<a id="sym-611759"></a>

## UGameFeatureAction_AddCheats::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddCheats.h, строка 26 · prototype

```
void UGameFeatureAction_AddCheats::OnGameFeatureActivating()
```

[Разбор связанной реализации](symbols-0611.md#sym-610720)

Комментарий исходника

```
~UGameFeatureAction interface
```

<a id="sym-611760"></a>

## UGameFeatureAction_AddCheats::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddCheats.h, строка 27 · prototype

```
void UGameFeatureAction_AddCheats::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610721)

<a id="sym-611761"></a>

## UGameFeatureAction_AddCheats::IsDataValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddCheats.h, строка 32 · prototype

```
EDataValidationResult UGameFeatureAction_AddCheats::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610722)

<a id="sym-611762"></a>

## UGameFeatureAction_AddCheats::OnCheatManagerCreated

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddCheats.h, строка 37 · prototype

```
void UGameFeatureAction_AddCheats::OnCheatManagerCreated(UCheatManager * CheatManager)
```

[Разбор связанной реализации](symbols-0611.md#sym-610723)

<a id="sym-611763"></a>

## UGameFeatureAction_AddCheats::SpawnCheatManagerExtension

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddCheats.h, строка 38 · prototype

```
void UGameFeatureAction_AddCheats::SpawnCheatManagerExtension(UCheatManager * CheatManager,const TSubclassOf<UCheatManagerExtension> & CheatManagerClass)
```

[Разбор связанной реализации](symbols-0611.md#sym-610725)

<a id="sym-611764"></a>

## UGameFeatureAction_AddChunkOverride::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 25 · prototype

```
void UGameFeatureAction_AddChunkOverride::OnGameFeatureRegistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610727)

Комментарий исходника

```
~Start of UGameFeatureAction interface
```

<a id="sym-611765"></a>

## UGameFeatureAction_AddChunkOverride::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 26 · prototype

```
void UGameFeatureAction_AddChunkOverride::OnGameFeatureUnregistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610728)

<a id="sym-611766"></a>

## UGameFeatureAction_AddChunkOverride::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 29 · prototype

```
UGameFeatureAction_AddChunkOverride::DECLARE_DELEGATE_RetVal_OneParam(bool,FShouldAddChunkOverride,const UGameFeatureData *)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldAddChunkOverride,const UGameFeatureData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-611767"></a>

## UGameFeatureAction_AddChunkOverride::GetChunkForPackage

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 45 · prototype

```
TOptional<int32> UGameFeatureAction_AddChunkOverride::GetChunkForPackage(const FString & PackageName)
```

[Разбор связанной реализации](symbols-0611.md#sym-610729)

Комментарий исходника

```
Given the package name will check if this is a package from a GFP that we want to assign a specific chunk to.
returns the override chunk for this package if one is set.

Should be used in combination with overriding UAssetManager::GetPackageChunkIds so that you are able to reassign a startup package.
This can be necessary to reassign startup packages such as the GameFeatureData asset.
```

<a id="sym-611768"></a>

## UGameFeatureAction_AddChunkOverride::GetPluginNameFromChunkID

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 47 · prototype

```
TArray<FString> UGameFeatureAction_AddChunkOverride::GetPluginNameFromChunkID(int32 ChunkID)
```

[Разбор связанной реализации](symbols-0611.md#sym-610730)

<a id="sym-611769"></a>

## UGameFeatureAction_AddChunkOverride::PostRename

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 50 · prototype

```
void UGameFeatureAction_AddChunkOverride::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-0611.md#sym-610731)

Комментарий исходника

```
UObject overrides
```

<a id="sym-611770"></a>

## UGameFeatureAction_AddChunkOverride::PostEditChangeProperty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 51 · prototype

```
void UGameFeatureAction_AddChunkOverride::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0611.md#sym-610732)

<a id="sym-611771"></a>

## UGameFeatureAction_AddChunkOverride::ShouldOverrideChunk

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 54 · function

```
bool UGameFeatureAction_AddChunkOverride::ShouldOverrideChunk() const
```

AST · строки 54–54

```
54 Возвращает bShouldOverrideChunk
```

<a id="sym-611772"></a>

## UGameFeatureAction_AddChunkOverride::GetChunkID

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 56 · function

```
int32 UGameFeatureAction_AddChunkOverride::GetChunkID() const
```

AST · строки 56–56

```
56 Возвращает ChunkId
```

<a id="sym-611773"></a>

## UGameFeatureAction_AddChunkOverride::GetLowestAllowedChunkId

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 58 · prototype

```
int32 UGameFeatureAction_AddChunkOverride::GetLowestAllowedChunkId()
```

[Разбор связанной реализации](symbols-0611.md#sym-610733)

<a id="sym-611774"></a>

## UGameFeatureAction_AddChunkOverride::AddChunkIdOverride

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 90 · prototype

```
void UGameFeatureAction_AddChunkOverride::AddChunkIdOverride()
```

[Разбор связанной реализации](symbols-0611.md#sym-610734)

<a id="sym-611775"></a>

## UGameFeatureAction_AddChunkOverride::RemoveChunkIdOverride

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 91 · prototype

```
void UGameFeatureAction_AddChunkOverride::RemoveChunkIdOverride()
```

[Разбор связанной реализации](symbols-0611.md#sym-610736)

<a id="sym-611776"></a>

## UGameFeatureAction_AddChunkOverride::GenerateUniqueChunkId

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddChunkOverride.h, строка 98 · prototype

```
int32 UGameFeatureAction_AddChunkOverride::GenerateUniqueChunkId() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610737)

Комментарий исходника

```
Attempts to generate a unique int32 id for the given plugin based on the name of the plugin.
returns -1 if a unique name couldn't be generated with consideration to other plugins that have an override id.
```

<a id="sym-611777"></a>

## FGameFeatureComponentEntry::FGameFeatureComponentEntry

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 31 · prototype

```
UE_API FGameFeatureComponentEntry::FGameFeatureComponentEntry()
```

[Разбор связанной реализации](symbols-0611.md#sym-610738)

<a id="sym-611778"></a>

## UGameFeatureAction_AddComponents::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 69 · prototype

```
void UGameFeatureAction_AddComponents::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610739)

Комментарий исходника

```
~UGameFeatureAction interface
```

<a id="sym-611779"></a>

## UGameFeatureAction_AddComponents::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 70 · prototype

```
void UGameFeatureAction_AddComponents::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610740)

<a id="sym-611780"></a>

## UGameFeatureAction_AddComponents::AddAdditionalAssetBundleData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 72 · prototype

```
void UGameFeatureAction_AddComponents::AddAdditionalAssetBundleData(FAssetBundleData & AssetBundleData)
```

[Разбор связанной реализации](symbols-0611.md#sym-610741)

<a id="sym-611781"></a>

## UGameFeatureAction_AddComponents::IsDataValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 78 · prototype

```
EDataValidationResult UGameFeatureAction_AddComponents::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610742)

<a id="sym-611782"></a>

## UGameFeatureAction_AddComponents::AddToWorld

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 109 · prototype

```
void UGameFeatureAction_AddComponents::AddToWorld(const FWorldContext & WorldContext,FContextHandles & Handles)
```

[Разбор связанной реализации](symbols-0611.md#sym-610743)

<a id="sym-611783"></a>

## UGameFeatureAction_AddComponents::HandleGameInstanceStart

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 111 · prototype

```
void UGameFeatureAction_AddComponents::HandleGameInstanceStart(UGameInstance * GameInstance,FGameFeatureStateChangeContext ChangeContext)
```

[Разбор связанной реализации](symbols-0611.md#sym-610744)

<a id="sym-611784"></a>

## UGameFeatureAction_AddComponents::HandleGameInstanceStart_NewWorldTracking

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 113 · prototype

```
void UGameFeatureAction_AddComponents::HandleGameInstanceStart_NewWorldTracking(UGameInstance * GameInstance)
```

[Разбор связанной реализации](symbols-0611.md#sym-610745)

<a id="sym-611785"></a>

## UGameFeatureAction_AddComponents::HandleGameInstanceWorldChanged

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 114 · prototype

```
void UGameFeatureAction_AddComponents::HandleGameInstanceWorldChanged(UGameInstance * GameInstance,UWorld * OldWorld,UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-0611.md#sym-610746)

<a id="sym-611786"></a>

## UGameFeatureAction_AddComponents::AddGameInstanceForActivation

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 115 · prototype

```
void UGameFeatureAction_AddComponents::AddGameInstanceForActivation(TNotNull<UGameInstance * > GameInstance,FActivationContextData & ActivationContextData)
```

[Разбор связанной реализации](symbols-0611.md#sym-610747)

<a id="sym-611787"></a>

## UGameFeatureAction_AddComponents::UpdateComponentsOnManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 116 · prototype

```
void UGameFeatureAction_AddComponents::UpdateComponentsOnManager(TNotNull<UWorld * > World,TNotNull<UGameFrameworkComponentManager * > Manager,FGameInstanceData & ComponentData)
```

[Разбор связанной реализации](symbols-0611.md#sym-610748)

<a id="sym-611788"></a>

## UGameFeatureAction_AddComponents::AddComponentRequest

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddComponents.h, строка 117 · prototype

```
TSharedPtr<FComponentRequestHandle> UGameFeatureAction_AddComponents::AddComponentRequest(TNotNull<UWorld * > World,TNotNull<UGameFrameworkComponentManager * > Manager,const FGameFeatureComponentEntry & Entry)
```

[Разбор связанной реализации](symbols-0611.md#sym-610749)

<a id="sym-611789"></a>

## UGameFeatureAction_AddWPContent::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWPContent.h, строка 26 · prototype

```
UE_API void UGameFeatureAction_AddWPContent::OnGameFeatureRegistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610751)

Комментарий исходника

```
~ Begin UGameFeatureAction interface
```

<a id="sym-611790"></a>

## UGameFeatureAction_AddWPContent::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWPContent.h, строка 27 · prototype

```
UE_API void UGameFeatureAction_AddWPContent::OnGameFeatureUnregistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610752)

<a id="sym-611791"></a>

## UGameFeatureAction_AddWPContent::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWPContent.h, строка 28 · prototype

```
UE_API void UGameFeatureAction_AddWPContent::OnGameFeatureActivating()
```

[Разбор связанной реализации](symbols-0611.md#sym-610753)

<a id="sym-611792"></a>

## UGameFeatureAction_AddWPContent::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWPContent.h, строка 29 · prototype

```
UE_API void UGameFeatureAction_AddWPContent::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610754)

<a id="sym-611793"></a>

## UGameFeatureAction_AddWPContent::GetContentBundleDescriptor

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWPContent.h, строка 32 · function

```
const UContentBundleDescriptor * UGameFeatureAction_AddWPContent::GetContentBundleDescriptor() const
```

AST · строки 32–32

```
32 Возвращает ContentBundleDescriptor
```

<a id="sym-611794"></a>

## UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWorldPartitionContent.h, строка 22 · prototype

```
UE_API void UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureRegistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610756)

Комментарий исходника

```
~ Begin UGameFeatureAction interface
```

<a id="sym-611795"></a>

## UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWorldPartitionContent.h, строка 23 · prototype

```
UE_API void UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureUnregistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610757)

<a id="sym-611796"></a>

## UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWorldPartitionContent.h, строка 24 · prototype

```
UE_API void UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610758)

<a id="sym-611797"></a>

## UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWorldPartitionContent.h, строка 25 · prototype

```
UE_API void UGameFeatureAction_AddWorldPartitionContent::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610759)

<a id="sym-611798"></a>

## UGameFeatureAction_AddWorldPartitionContent::PreEditChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWorldPartitionContent.h, строка 30 · prototype

```
UE_API void UGameFeatureAction_AddWorldPartitionContent::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0611.md#sym-610761)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-611799"></a>

## UGameFeatureAction_AddWorldPartitionContent::PostEditChangeProperty

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWorldPartitionContent.h, строка 31 · prototype

```
UE_API void UGameFeatureAction_AddWorldPartitionContent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0611.md#sym-610762)

<a id="sym-611800"></a>

## UGameFeatureAction_AddWorldPartitionContent::PreEditUndo

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWorldPartitionContent.h, строка 32 · prototype

```
UE_API void UGameFeatureAction_AddWorldPartitionContent::PreEditUndo()
```

[Разбор связанной реализации](symbols-0611.md#sym-610763)

<a id="sym-611801"></a>

## UGameFeatureAction_AddWorldPartitionContent::PostEditUndo

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWorldPartitionContent.h, строка 33 · prototype

```
UE_API void UGameFeatureAction_AddWorldPartitionContent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0611.md#sym-610764)

<a id="sym-611802"></a>

## UGameFeatureAction_AddWorldPartitionContent::GetExternalDataLayerAsset

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWorldPartitionContent.h, строка 36 · function

```
const TObjectPtr<const UExternalDataLayerAsset> & UGameFeatureAction_AddWorldPartitionContent::GetExternalDataLayerAsset() const
```

Границы Ctags · строки 36–36

```
36 Возвращает ExternalDataLayerAsset
```

<a id="sym-611803"></a>

## UGameFeatureAction_AddWorldPartitionContent::ShouldActivateExternalDataLayer

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWorldPartitionContent.h, строка 50 · prototype

```
UE_API bool UGameFeatureAction_AddWorldPartitionContent::ShouldActivateExternalDataLayer() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610760)

Комментарий исходника

```
Returns whether the external data layer should be activated based on RequiredCVarName. Returns true when no CVar is configured.
```

<a id="sym-611804"></a>

## UGameFeatureAction_AddWorldPartitionContent::OnExternalDataLayerAssetChanged

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AddWorldPartitionContent.h, строка 53 · prototype

```
UE_API void UGameFeatureAction_AddWorldPartitionContent::OnExternalDataLayerAssetChanged(const UExternalDataLayerAsset * OldAsset,const UExternalDataLayerAsset * NewAsset)
```

[Разбор связанной реализации](symbols-0611.md#sym-610765)

<a id="sym-611805"></a>

## UGameFeatureAction_AudioActionBase::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AudioActionBase.h, строка 23 · prototype

```
UE_API void UGameFeatureAction_AudioActionBase::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610766)

Комментарий исходника

```
~ Begin of UGameFeatureAction interface
```

<a id="sym-611806"></a>

## UGameFeatureAction_AudioActionBase::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AudioActionBase.h, строка 24 · prototype

```
UE_API void UGameFeatureAction_AudioActionBase::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610768)

<a id="sym-611807"></a>

## UGameFeatureAction_AudioActionBase::OnDeviceCreated

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AudioActionBase.h, строка 32 · prototype

```
UE_API void UGameFeatureAction_AudioActionBase::OnDeviceCreated(Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0611.md#sym-610770)

<a id="sym-611808"></a>

## UGameFeatureAction_AudioActionBase::OnDeviceDestroyed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AudioActionBase.h, строка 33 · prototype

```
UE_API void UGameFeatureAction_AudioActionBase::OnDeviceDestroyed(Audio::FDeviceId InDeviceId)
```

[Разбор связанной реализации](symbols-0611.md#sym-610771)

<a id="sym-611809"></a>

## UGameFeatureAction_AudioActionBase::AddToDevice

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AudioActionBase.h, строка 35 · function

```
void UGameFeatureAction_AudioActionBase::AddToDevice(const FAudioDeviceHandle & AudioDeviceHandle)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-611810"></a>

## UGameFeatureAction_AudioActionBase::RemoveFromDevice

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_AudioActionBase.h, строка 36 · function

```
void UGameFeatureAction_AudioActionBase::RemoveFromDevice(const FAudioDeviceHandle & AudioDeviceHandle)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-611811"></a>

## UGameFeatureAction_DataRegistry::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistry.h, строка 17 · prototype

```
void UGameFeatureAction_DataRegistry::OnGameFeatureRegistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610772)

<a id="sym-611812"></a>

## UGameFeatureAction_DataRegistry::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistry.h, строка 18 · prototype

```
void UGameFeatureAction_DataRegistry::OnGameFeatureUnregistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610774)

<a id="sym-611813"></a>

## UGameFeatureAction_DataRegistry::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistry.h, строка 19 · prototype

```
void UGameFeatureAction_DataRegistry::OnGameFeatureActivating()
```

[Разбор связанной реализации](symbols-0611.md#sym-610773)

<a id="sym-611814"></a>

## UGameFeatureAction_DataRegistry::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistry.h, строка 20 · prototype

```
void UGameFeatureAction_DataRegistry::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610775)

<a id="sym-611815"></a>

## UGameFeatureAction_DataRegistry::ShouldPreloadAtRegistration

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistry.h, строка 23 · prototype

```
bool UGameFeatureAction_DataRegistry::ShouldPreloadAtRegistration()
```

[Разбор связанной реализации](symbols-0611.md#sym-610776)

Комментарий исходника

```
If true, we should load the registry at registration time instead of activation time
```

<a id="sym-611816"></a>

## UGameFeatureAction_DataRegistry::AddAdditionalAssetBundleData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistry.h, строка 26 · prototype

```
void UGameFeatureAction_DataRegistry::AddAdditionalAssetBundleData(FAssetBundleData & AssetBundleData)
```

[Разбор связанной реализации](symbols-0611.md#sym-610777)

<a id="sym-611817"></a>

## UGameFeatureAction_DataRegistry::IsDataValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistry.h, строка 31 · prototype

```
EDataValidationResult UGameFeatureAction_DataRegistry::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610778)

<a id="sym-611818"></a>

## FDataRegistrySourceToAdd::FDataRegistrySourceToAdd

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistrySource.h, строка 17 · function

```
FDataRegistrySourceToAdd::FDataRegistrySourceToAdd()
```

AST · строки 17–21

```
18 Инициализирует — : AssetPriority(0) , bClientSource(false) , bServerSource(false)
21 Пустое тело функции.
```

<a id="sym-611819"></a>

## UGameFeatureAction_DataRegistrySource::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistrySource.h, строка 55 · prototype

```
void UGameFeatureAction_DataRegistrySource::OnGameFeatureRegistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610779)

<a id="sym-611820"></a>

## UGameFeatureAction_DataRegistrySource::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistrySource.h, строка 56 · prototype

```
void UGameFeatureAction_DataRegistrySource::OnGameFeatureUnregistering()
```

[Разбор связанной реализации](symbols-0611.md#sym-610783)

<a id="sym-611821"></a>

## UGameFeatureAction_DataRegistrySource::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistrySource.h, строка 57 · prototype

```
void UGameFeatureAction_DataRegistrySource::OnGameFeatureActivating(FGameFeatureActivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610781)

<a id="sym-611822"></a>

## UGameFeatureAction_DataRegistrySource::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistrySource.h, строка 58 · prototype

```
void UGameFeatureAction_DataRegistrySource::OnGameFeatureDeactivating(FGameFeatureDeactivatingContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610784)

<a id="sym-611823"></a>

## UGameFeatureAction_DataRegistrySource::ShouldPreloadAtRegistration

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistrySource.h, строка 61 · prototype

```
bool UGameFeatureAction_DataRegistrySource::ShouldPreloadAtRegistration()
```

[Разбор связанной реализации](symbols-0611.md#sym-610785)

Комментарий исходника

```
If true, we should load the sources at registration time instead of activation time
```

<a id="sym-611824"></a>

## UGameFeatureAction_DataRegistrySource::AddAdditionalAssetBundleData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistrySource.h, строка 64 · prototype

```
void UGameFeatureAction_DataRegistrySource::AddAdditionalAssetBundleData(FAssetBundleData & AssetBundleData)
```

[Разбор связанной реализации](symbols-0611.md#sym-610786)

<a id="sym-611825"></a>

## UGameFeatureAction_DataRegistrySource::IsDataValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistrySource.h, строка 69 · prototype

```
EDataValidationResult UGameFeatureAction_DataRegistrySource::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610787)

<a id="sym-611826"></a>

## UGameFeatureAction_DataRegistrySource::AddSource

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistrySource.h, строка 75 · prototype

```
void UGameFeatureAction_DataRegistrySource::AddSource(const FDataRegistrySourceToAdd & NewSource)
```

[Разбор связанной реализации](symbols-0611.md#sym-610788)

Комментарий исходника

```
Used by an editor tool to programmatically register a new source
```

<a id="sym-611827"></a>

## UGameFeatureAction_DataRegistrySource::RegisterRuntimeSources

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistrySource.h, строка 79 · prototype

```
void UGameFeatureAction_DataRegistrySource::RegisterRuntimeSources()
```

[Разбор связанной реализации](symbols-0611.md#sym-610780)

<a id="sym-611828"></a>

## UGameFeatureAction_DataRegistrySource::UnregisterSources

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureAction_DataRegistrySource.h, строка 81 · prototype

```
void UGameFeatureAction_DataRegistrySource::UnregisterSources()
```

[Разбор связанной реализации](symbols-0611.md#sym-610782)

<a id="sym-611829"></a>

## FGameFeatureDataExternalAssetsPathCache::FGameFeatureDataExternalAssetsPathCache

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 32 · prototype

```
FGameFeatureDataExternalAssetsPathCache::FGameFeatureDataExternalAssetsPathCache()
```

[Разбор связанной реализации](symbols-0611.md#sym-610819)

<a id="sym-611830"></a>

## FGameFeatureDataExternalAssetsPathCache::~FGameFeatureDataExternalAssetsPathCache

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 33 · prototype

```
FGameFeatureDataExternalAssetsPathCache::~FGameFeatureDataExternalAssetsPathCache()
```

[Разбор связанной реализации](symbols-0611.md#sym-610820)

<a id="sym-611831"></a>

## FGameFeatureDataExternalAssetsPathCache::OnPathsAdded

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 35 · prototype

```
void FGameFeatureDataExternalAssetsPathCache::OnPathsAdded(TConstArrayView<FStringView>)
```

[Разбор связанной реализации](symbols-0611.md#sym-610821)

<a id="sym-611832"></a>

## FGameFeatureDataExternalAssetsPathCache::UpdateCache

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 36 · prototype

```
void FGameFeatureDataExternalAssetsPathCache::UpdateCache(const FUpdateCacheContext & Context)
```

[Разбор связанной реализации](symbols-0611.md#sym-610822)

<a id="sym-611833"></a>

## FGameFeatureDataExternalAssetsPathCache::GetPathsForPackage

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 37 · prototype

```
TArray<FName> FGameFeatureDataExternalAssetsPathCache::GetPathsForPackage(FName LevelPath)
```

[Разбор связанной реализации](symbols-0611.md#sym-610829)

<a id="sym-611834"></a>

## UGameFeatureData::GetPrimaryAssetTypesToScan

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 49 · function

```
const TArray<FPrimaryAssetTypeInfo> & UGameFeatureData::GetPrimaryAssetTypesToScan() const
```

Границы Ctags · строки 49–49

```
49 Возвращает PrimaryAssetTypesToScan
```

<a id="sym-611835"></a>

## UGameFeatureData::GetPrimaryAssetTypesToScan

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 52 · function

```
TArray<FPrimaryAssetTypeInfo> & UGameFeatureData::GetPrimaryAssetTypesToScan()
```

Границы Ctags · строки 52–52

```
52 Возвращает PrimaryAssetTypesToScan
```

<a id="sym-611836"></a>

## UGameFeatureData::GetAssetRegistryTags

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 53 · prototype

```
UE_API void UGameFeatureData::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610811)

<a id="sym-611837"></a>

## UGameFeatureData::GetDependencyDirectoriesFromAssetData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 54 · prototype

```
UE_API void UGameFeatureData::GetDependencyDirectoriesFromAssetData(const FAssetData & AssetData,TArray<FString> & OutDependencyDirectories)
```

[Разбор связанной реализации](symbols-0611.md#sym-610810)

<a id="sym-611838"></a>

## UGameFeatureData::InitializeBasePluginIniFile

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 58 · prototype

```
UE_API void UGameFeatureData::InitializeBasePluginIniFile(const FString & PluginInstalledFilename)
```

[Разбор связанной реализации](symbols-0611.md#sym-610796)

Комментарий исходника

```
Method to process the base ini file for the plugin during loading
```

<a id="sym-611839"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 61 · prototype

```
UE_API void UGameFeatureData::InitializeHierarchicalPluginIniFiles(const FString & PluginInstalledFilename)
```

[Разбор связанной реализации](symbols-0611.md#sym-610797)

Комментарий исходника

```
Method to process ini files for the plugin during activation
```

<a id="sym-611840"></a>

## UGameFeatureData::InitializeHierarchicalPluginIniFiles

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 62 · prototype

```
UE_API void UGameFeatureData::InitializeHierarchicalPluginIniFiles(const TArrayView<FString> & PluginInstalledFilenames)
```

[Разбор связанной реализации](symbols-0611.md#sym-610804)

<a id="sym-611841"></a>

## UGameFeatureData::GetPluginName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 65 · prototype

```
UE_API void UGameFeatureData::GetPluginName(const UGameFeatureData * GFD,FString & PluginName)
```

[Разбор связанной реализации](symbols-0611.md#sym-610816)

<a id="sym-611842"></a>

## UGameFeatureData::GetPluginName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 67 · prototype

```
UE_API void UGameFeatureData::GetPluginName(FString & PluginName) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610815)

<a id="sym-611843"></a>

## UGameFeatureData::IsGameFeaturePluginRegistered

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 70 · prototype

```
UE_API bool UGameFeatureData::IsGameFeaturePluginRegistered(bool bCheckForRegistering=false) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610817)

Комментарий исходника

```
Returns whether the game feature plugin is registered or not.
```

<a id="sym-611844"></a>

## UGameFeatureData::IsGameFeaturePluginActive

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 73 · prototype

```
UE_API bool UGameFeatureData::IsGameFeaturePluginActive(bool bCheckForActivating=false) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610818)

Комментарий исходника

```
Returns whether the game feature plugin is active or not.
```

<a id="sym-611845"></a>

## UGameFeatureData::GetInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 80 · prototype

```
UE_API FString UGameFeatureData::GetInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist=false)
```

[Разбор связанной реализации](symbols-0611.md#sym-610813)

Комментарий исходника

```
Returns the install bundle name if one exists for this plugin.
@param - PluginName - the name of the GameFeaturePlugin we want to get a bundle for. Should be the same name as the .uplugin file
@param - bEvenIfDoesntExist - when true will return the name of bundle we are looking for without checking if it exists or not.
```

<a id="sym-611846"></a>

## UGameFeatureData::GetOptionalInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 87 · prototype

```
UE_API FString UGameFeatureData::GetOptionalInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist=false)
```

[Разбор связанной реализации](symbols-0611.md#sym-610814)

Комментарий исходника

```
Returns the optional install bundle name if one exists for this plugin.
@param - PluginName - the name of the GameFeaturePlugin we want to get a bundle for. Should be the same name as the .uplugin file
@param - bEvenIfDoesntExist - when true will return the name of bundle we are looking for without checking if it exists or not.
```

<a id="sym-611847"></a>

## UGameFeatureData::UpdateAssetBundleData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 92 · prototype

```
UE_API void UGameFeatureData::UpdateAssetBundleData()
```

[Разбор связанной реализации](symbols-0611.md#sym-610789)

<a id="sym-611848"></a>

## UGameFeatureData::IsDataValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 98 · prototype

```
UE_API EDataValidationResult UGameFeatureData::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0611.md#sym-610790)

<a id="sym-611849"></a>

## UGameFeatureData::GetActions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 102 · function

```
const TArray<UGameFeatureAction * > & UGameFeatureData::GetActions() const
```

Границы Ctags · строки 102–102

```
102 Возвращает Actions
```

<a id="sym-611850"></a>

## UGameFeatureData::GetMutableActionsInEditor

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 105 · function

```
TArray<TObjectPtr<UGameFeatureAction>> & UGameFeatureData::GetMutableActionsInEditor()
```

Границы Ctags · строки 105–105

```
105 Возвращает Actions
```

<a id="sym-611851"></a>

## UGameFeatureData::ReloadConfigs

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 110 · prototype

```
UE_API void UGameFeatureData::ReloadConfigs(FConfigFile & PluginConfig)
```

[Разбор связанной реализации](symbols-0611.md#sym-610808)

Комментарий исходника

```
Internal helper function to reload config data on objects as a result of a plugin INI being loaded
```

<a id="sym-611852"></a>

## UGameFeatureData::GetDisallowedActions

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureData.h, строка 115 · prototype

```
UE_API TArray<UClass * > UGameFeatureData::GetDisallowedActions() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610809)

<a id="sym-611853"></a>

## UGameFeatureOptionalContentInstaller::BeginDestroy

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 34 · prototype

```
void UGameFeatureOptionalContentInstaller::BeginDestroy()
```

[Разбор связанной реализации](symbols-0611.md#sym-610835)

<a id="sym-611854"></a>

## UGameFeatureOptionalContentInstaller::__anon4cdbe0720102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 38 · function

```
UGameFeatureOptionalContentInstaller::__anon4cdbe0720102(auto)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Возвращает TArray<FName>{}
```

<a id="sym-611855"></a>

## UGameFeatureOptionalContentInstaller::Init

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 36 · prototype

```
void UGameFeatureOptionalContentInstaller::Init(TUniqueFunction<TArray<FName> (FString)> GetOptionalBundlePredicate,TUniqueFunction<TArray<FName> (FString)> GetOptionalKeepBundlePredicate=[](auto){})
```

[Разбор связанной реализации](symbols-0611.md#sym-610836)

<a id="sym-611856"></a>

## UGameFeatureOptionalContentInstaller::Enable

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 40 · prototype

```
void UGameFeatureOptionalContentInstaller::Enable(bool bEnable)
```

[Разбор связанной реализации](symbols-0611.md#sym-610837)

<a id="sym-611857"></a>

## UGameFeatureOptionalContentInstaller::UninstallContent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 42 · prototype

```
void UGameFeatureOptionalContentInstaller::UninstallContent()
```

[Разбор связанной реализации](symbols-0611.md#sym-610838)

<a id="sym-611858"></a>

## UGameFeatureOptionalContentInstaller::EnableCellularDownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 44 · prototype

```
void UGameFeatureOptionalContentInstaller::EnableCellularDownloading(bool bEnable)
```

[Разбор связанной реализации](symbols-0611.md#sym-610839)

<a id="sym-611859"></a>

## UGameFeatureOptionalContentInstaller::HasOngoingInstalls

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 46 · prototype

```
bool UGameFeatureOptionalContentInstaller::HasOngoingInstalls() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610840)

<a id="sym-611860"></a>

## UGameFeatureOptionalContentInstaller::GetAllInstallsProgress

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 52 · prototype

```
float UGameFeatureOptionalContentInstaller::GetAllInstallsProgress()
```

[Разбор связанной реализации](symbols-0611.md#sym-610841)

Комментарий исходника

```
Returns the total progress (between 0 and 1) of all the optional bundles currently being installed.
Returns 0 while the progress tracker is starting which happens the first time it is called while bundles are being installed.
```

<a id="sym-611861"></a>

## UGameFeatureOptionalContentInstaller::UpdateContent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 55 · prototype

```
bool UGameFeatureOptionalContentInstaller::UpdateContent(const FString & PluginName,bool bIsPredownload)
```

[Разбор связанной реализации](symbols-0611.md#sym-610842)

<a id="sym-611862"></a>

## UGameFeatureOptionalContentInstaller::OnContentInstalled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 57 · prototype

```
void UGameFeatureOptionalContentInstaller::OnContentInstalled(FInstallBundleRequestResultInfo InResult,FString PluginName)
```

[Разбор связанной реализации](symbols-0611.md#sym-610844)

<a id="sym-611863"></a>

## UGameFeatureOptionalContentInstaller::ReleaseContent

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 59 · prototype

```
void UGameFeatureOptionalContentInstaller::ReleaseContent(const FString & PluginName,EInstallBundleReleaseRequestFlags Flags=EInstallBundleReleaseRequestFlags::None)
```

[Разбор связанной реализации](symbols-0611.md#sym-610846)

<a id="sym-611864"></a>

## UGameFeatureOptionalContentInstaller::OnEnabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 61 · prototype

```
void UGameFeatureOptionalContentInstaller::OnEnabled()
```

[Разбор связанной реализации](symbols-0611.md#sym-610847)

<a id="sym-611865"></a>

## UGameFeatureOptionalContentInstaller::OnDisabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 62 · prototype

```
void UGameFeatureOptionalContentInstaller::OnDisabled()
```

[Разбор связанной реализации](symbols-0611.md#sym-610849)

<a id="sym-611866"></a>

## UGameFeatureOptionalContentInstaller::IsEnabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 64 · prototype

```
bool UGameFeatureOptionalContentInstaller::IsEnabled() const
```

[Разбор связанной реализации](symbols-0611.md#sym-610850)

<a id="sym-611867"></a>

## UGameFeatureOptionalContentInstaller::OnCVarsChanged

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 66 · prototype

```
void UGameFeatureOptionalContentInstaller::OnCVarsChanged()
```

[Разбор связанной реализации](symbols-0611.md#sym-610851)

<a id="sym-611868"></a>

## UGameFeatureOptionalContentInstaller::StartTotalProgressTracker

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 68 · prototype

```
void UGameFeatureOptionalContentInstaller::StartTotalProgressTracker()
```

[Разбор связанной реализации](symbols-0611.md#sym-610852)

<a id="sym-611869"></a>

## UGameFeatureOptionalContentInstaller::OnGameFeaturePredownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 71 · prototype

```
void UGameFeatureOptionalContentInstaller::OnGameFeaturePredownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0611.md#sym-610854)

Комментарий исходника

```
IGameFeatureStateChangeObserver Interface
```

<a id="sym-611870"></a>

## UGameFeatureOptionalContentInstaller::OnGameFeatureDownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 72 · prototype

```
void UGameFeatureOptionalContentInstaller::OnGameFeatureDownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0611.md#sym-610855)

<a id="sym-611871"></a>

## UGameFeatureOptionalContentInstaller::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 73 · prototype

```
void UGameFeatureOptionalContentInstaller::OnGameFeatureRegistering(const UGameFeatureData * GameFeatureData,const FString & PluginName,const FString & PluginURL)
```

[Разбор связанной реализации](symbols-0611.md#sym-610856)

<a id="sym-611872"></a>

## UGameFeatureOptionalContentInstaller::OnGameFeatureReleasing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureOptionalContentInstaller.h, строка 74 · prototype

```
void UGameFeatureOptionalContentInstaller::OnGameFeatureReleasing(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

[Разбор связанной реализации](symbols-0611.md#sym-610857)

<a id="sym-611873"></a>

## UE::GameFeatures::FResult::HasValue

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 29 · function

```
bool UE::GameFeatures::FResult::HasValue() const
```

Возвращает результат ErrorCode.HasValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает ErrorCode.HasValue()
```

<a id="sym-611874"></a>

## UE::GameFeatures::FResult::HasError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 30 · function

```
bool UE::GameFeatures::FResult::HasError() const
```

Возвращает результат ErrorCode.HasError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает ErrorCode.HasError()
```

<a id="sym-611875"></a>

## UE::GameFeatures::FResult::GetError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 31 · function

```
FString UE::GameFeatures::FResult::GetError() const
```

Возвращает результат ErrorCode.GetError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает ErrorCode.GetError()
```

<a id="sym-611876"></a>

## UE::GameFeatures::FResult::StealError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 32 · function

```
FString UE::GameFeatures::FResult::StealError()
```

Возвращает результат ErrorCode.StealError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает ErrorCode.StealError()
```

<a id="sym-611877"></a>

## UE::GameFeatures::FResult::FResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 34 · prototype

```
UE_API UE::GameFeatures::FResult::FResult(FErrorCodeType ErrorCodeIn,FText ErrorTextIn)
```

[Разбор связанной реализации](symbols-0611.md#sym-610859)

<a id="sym-611878"></a>

## UE::GameFeatures::FResult::FResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 38 · prototype

```
UE_API UE::GameFeatures::FResult::FResult(FErrorCodeType ErrorCodeIn)
```

[Разбор связанной реализации](symbols-0611.md#sym-610858)

Комментарий исходника

```
Explicit constructor for times we want to create an FResult directly from an FErrorCodeType and not through MakeValue or MakeError.
Explicit to avoid any confusion with the following templated constructors.
```

<a id="sym-611879"></a>

## UE::GameFeatures::FResult::FResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 43 · function

```
UE::GameFeatures::FResult::FResult(TValueOrError_ValueProxy<ArgTypes...> && ValueProxyIn)
```

AST · строки 43–47

```
44 Инициализирует — : ErrorCode(MoveTemp(ValueProxyIn)) , OptionalErrorText()
46 Пустое тело функции.
```

<a id="sym-611880"></a>

## UE::GameFeatures::FResult::FResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 52 · function

```
UE::GameFeatures::FResult::FResult(TValueOrError_ErrorProxy<ArgTypes...> && ErrorProxyIn)
```

AST · строки 52–56

```
53 Инициализирует — : ErrorCode(MoveTemp(ErrorProxyIn)) , OptionalErrorText()
55 Пустое тело функции.
```

<a id="sym-611881"></a>

## UE::GameFeatures::FResult::FResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 61 · prototype

```
UE::GameFeatures::FResult::FResult()
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-611882"></a>

## UE::GameFeatures::ToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 64 · prototype

```
FString UE::GameFeatures::ToString(const FResult & Result)
```

[Разбор связанной реализации](symbols-0611.md#sym-610860)

<a id="sym-611883"></a>

## UE::GameFeatures::CommonErrorCodes::GetErrorTextForBundleResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 68 · prototype

```
const FText & UE::GameFeatures::CommonErrorCodes::GetErrorTextForBundleResult(EInstallBundleResult ErrorResult)
```

[Разбор связанной реализации](symbols-0611.md#sym-610861)

<a id="sym-611884"></a>

## UE::GameFeatures::CommonErrorCodes::GetErrorTextForReleaseResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 69 · prototype

```
const FText & UE::GameFeatures::CommonErrorCodes::GetErrorTextForReleaseResult(EInstallBundleReleaseResult ErrorResult)
```

[Разбор связанной реализации](symbols-0611.md#sym-610862)

<a id="sym-611885"></a>

## UE::GameFeatures::CommonErrorCodes::GetGenericFatalError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 71 · prototype

```
const FText & UE::GameFeatures::CommonErrorCodes::GetGenericFatalError()
```

[Разбор связанной реализации](symbols-0611.md#sym-610863)

<a id="sym-611886"></a>

## UE::GameFeatures::CommonErrorCodes::GetGenericConnectionError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 72 · prototype

```
const FText & UE::GameFeatures::CommonErrorCodes::GetGenericConnectionError()
```

[Разбор связанной реализации](symbols-0611.md#sym-610864)

<a id="sym-611887"></a>

## UE::GameFeatures::CommonErrorCodes::GetGenericMountError

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 73 · prototype

```
const FText & UE::GameFeatures::CommonErrorCodes::GetGenericMountError()
```

[Разбор связанной реализации](symbols-0611.md#sym-610865)

<a id="sym-611888"></a>

## UE::GameFeatures::CommonErrorCodes::GetGenericReleaseResult

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturePluginOperationResult.h, строка 74 · prototype

```
const FText & UE::GameFeatures::CommonErrorCodes::GetGenericReleaseResult()
```

[Разбор связанной реализации](symbols-0611.md#sym-610866)

<a id="sym-611889"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureCheckingStatus

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 38 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureCheckingStatus(const FString & PluginURL)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-611890"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureTerminating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 41 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureTerminating(const FString & PluginURL)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-611891"></a>

## IGameFeatureStateChangeObserver::OnGameFeaturePredownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 44 · function

```
void IGameFeatureStateChangeObserver::OnGameFeaturePredownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-611892"></a>

## IGameFeatureStateChangeObserver::OnGameFeaturePostPredownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 47 · function

```
void IGameFeatureStateChangeObserver::OnGameFeaturePostPredownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-611893"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureDownloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 50 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureDownloading(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-611894"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureReleasing

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 53 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureReleasing(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-611895"></a>

## IGameFeatureStateChangeObserver::OnGameFeaturePreMounting

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 56 · function

```
void IGameFeatureStateChangeObserver::OnGameFeaturePreMounting(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier,FGameFeaturePreMountingContext & Context)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-611896"></a>

## IGameFeatureStateChangeObserver::OnGameFeaturePostMounting

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 59 · function

```
void IGameFeatureStateChangeObserver::OnGameFeaturePostMounting(const FString & PluginName,const FGameFeaturePluginIdentifier & PluginIdentifier,FGameFeaturePostMountingContext & Context)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-611897"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureRegistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 62 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureRegistering(const UGameFeatureData * GameFeatureData,const FString & PluginName,const FString & PluginURL)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-611898"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureUnregistering

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 65 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureUnregistering(const UGameFeatureData * GameFeatureData,const FString & PluginName,const FString & PluginURL)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-611899"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureLoading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 68 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureLoading(const UGameFeatureData * GameFeatureData,const FString & PluginURL)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-611900"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureUnloading

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 71 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureUnloading(const UGameFeatureData * GameFeatureData,const FString & PluginURL)
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-611901"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureActivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 74 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureActivating(const UGameFeatureData * GameFeatureData,const FString & PluginURL)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-611902"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureActivated

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 77 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureActivated(const UGameFeatureData * GameFeatureData,const FString & PluginURL)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-611903"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureDeactivating

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 80 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureDeactivating(const UGameFeatureData * GameFeatureData,FGameFeatureDeactivatingContext & Context,const FString & PluginURL)
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-611904"></a>

## IGameFeatureStateChangeObserver::OnGameFeaturePauseChange

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 85 · function

```
void IGameFeatureStateChangeObserver::OnGameFeaturePauseChange(const FString & PluginURL,const FString & PluginName,FGameFeaturePauseStateChangeContext & Context)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-611905"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureBatchOperationStarted

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 87 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureBatchOperationStarted()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-611906"></a>

## IGameFeatureStateChangeObserver::OnGameFeatureBatchOperationComplete

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateChangeObserver.h, строка 89 · function

```
void IGameFeatureStateChangeObserver::OnGameFeatureBatchOperationComplete()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-611907"></a>

## FGameFeatureStateHandle::FGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 29 · prototype

```
FGameFeatureStateHandle::FGameFeatureStateHandle()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-611908"></a>

## FGameFeatureStateHandle::FGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 30 · prototype

```
UE_API FGameFeatureStateHandle::FGameFeatureStateHandle(const FString & Owner,EGameFeatureStateHandleOptions Options=EGameFeatureStateHandleOptions::TrackDependencies)
```

[Разбор связанной реализации](symbols-0612.md#sym-611237)

<a id="sym-611909"></a>

## FGameFeatureStateHandle::__anon9d737f900102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 33 · function

```
FGameFeatureStateHandle::__anon9d737f900102(bool)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — []
33 Пустое тело функции.
```

<a id="sym-611910"></a>

## FGameFeatureStateHandle::ReleaseAndUnregister

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 33 · prototype

```
UE_API void FGameFeatureStateHandle::ReleaseAndUnregister(TFunction<void (bool)> ResetCompleteCallback=[](bool){})
```

[Разбор связанной реализации](symbols-0612.md#sym-611242)

Комментарий исходника

```
Releases all the ref counts, and if any GFPs need to be downgraded moves them. When done we call the Callback if setup. The Dtor call this
```

<a id="sym-611911"></a>

## FGameFeatureStateHandle::~FGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 34 · prototype

```
UE_API FGameFeatureStateHandle::~FGameFeatureStateHandle()
```

[Разбор связанной реализации](symbols-0612.md#sym-611238)

<a id="sym-611912"></a>

## FGameFeatureStateHandle::FGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 37 · prototype

```
FGameFeatureStateHandle::FGameFeatureStateHandle(const FGameFeatureStateHandle &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-611913"></a>

## FGameFeatureStateHandle::operator =

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 38 · prototype

```
FGameFeatureStateHandle & FGameFeatureStateHandle::operator =(const FGameFeatureStateHandle &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-611914"></a>

## FGameFeatureStateHandle::FGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 40 · prototype

```
UE_API FGameFeatureStateHandle::FGameFeatureStateHandle(FGameFeatureStateHandle &&)
```

[Разбор связанной реализации](symbols-0612.md#sym-611239)

<a id="sym-611915"></a>

## FGameFeatureStateHandle::operator =

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 41 · prototype

```
UE_API FGameFeatureStateHandle & FGameFeatureStateHandle::operator =(FGameFeatureStateHandle &&)
```

[Разбор связанной реализации](symbols-0612.md#sym-611240)

<a id="sym-611916"></a>

## FGameFeatureStateHandle::InitAndRegister

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 44 · prototype

```
UE_API bool FGameFeatureStateHandle::InitAndRegister(const FString & Owner,EGameFeatureStateHandleOptions Options=EGameFeatureStateHandleOptions::TrackDependencies)
```

[Разбор связанной реализации](symbols-0612.md#sym-611241)

Комментарий исходника

```
Init the StateHandle with a unique id, owner, options and registers it with the StateHandleRefController, if this StateHandle already has a valid GUID, we return false
```

<a id="sym-611917"></a>

## FGameFeatureStateHandle::ToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 46 · prototype

```
UE_API FString FGameFeatureStateHandle::ToString() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611245)

<a id="sym-611918"></a>

## FGameFeatureStateHandle::GetUniqueId

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 47 · prototype

```
UE_API FGuid FGameFeatureStateHandle::GetUniqueId() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611243)

<a id="sym-611919"></a>

## FGameFeatureStateHandle::TakeOwnership

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 50 · prototype

```
UE_API void FGameFeatureStateHandle::TakeOwnership(FGameFeatureStateHandle && StateHandle)
```

[Разбор связанной реализации](symbols-0612.md#sym-611244)

Комментарий исходника

```
Takes over the ref counts of the StateHandle and its dtor is called
```

<a id="sym-611920"></a>

## FGameFeatureStateHandle::IsValid

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 52 · prototype

```
UE_API bool FGameFeatureStateHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611246)

<a id="sym-611921"></a>

## FGameFeatureStateHandle::operator ==

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 53 · prototype

```
UE_API bool FGameFeatureStateHandle::operator ==(const FGameFeatureStateHandle & Other) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611248)

<a id="sym-611922"></a>

## FGameFeatureStateHandle::CompareAndLogGameFeatureDifferences

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandle.h, строка 57 · prototype

```
UE_API int32 FGameFeatureStateHandle::CompareAndLogGameFeatureDifferences(const FGameFeatureStateHandle & FinalizedStateHandle)
```

[Разбор связанной реализации](symbols-0612.md#sym-611247)

Комментарий исходника

```
Compare and log differences between two state handle owned GFPs. Note: only compares plugin sets across handles (not target states)
```

<a id="sym-611923"></a>

## FGameFeatureStateHandleReferenceController::Get

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 25 · prototype

```
UE_API FGameFeatureStateHandleReferenceController & FGameFeatureStateHandleReferenceController::Get()
```

[Разбор связанной реализации](symbols-0612.md#sym-611290)

<a id="sym-611924"></a>

## FGameFeatureStateHandleReferenceController::IsLifetimeControlEnabled

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 26 · prototype

```
UE_API bool FGameFeatureStateHandleReferenceController::IsLifetimeControlEnabled()
```

[Разбор связанной реализации](symbols-0612.md#sym-611291)

<a id="sym-611925"></a>

## FGameFeatureStateHandleReferenceController::RegisterNewStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 28 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::RegisterNewStateHandle(const FGameFeatureStateHandle & StateHandle,const FString & Owner,EGameFeatureStateHandleOptions Options)
```

[Разбор связанной реализации](symbols-0612.md#sym-611292)

<a id="sym-611926"></a>

## FGameFeatureStateHandleReferenceController::UnregisterStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 29 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::UnregisterStateHandle(const FGameFeatureStateHandle & StateHandle)
```

[Разбор связанной реализации](symbols-0612.md#sym-611293)

<a id="sym-611927"></a>

## FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 31 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const UGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611303)

<a id="sym-611928"></a>

## FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 32 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::LoadAndActivateGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const TArray<FString> & PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const UMultipleGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611305)

<a id="sym-611929"></a>

## FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 34 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const UGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611307)

<a id="sym-611930"></a>

## FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 35 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::LoadGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const TArray<FString> & PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const UMultipleGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611309)

<a id="sym-611931"></a>

## FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 37 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const FString & PluginURL,const FGameFeatureProtocolOptions & ProtocolOptions,const UGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611311)

<a id="sym-611932"></a>

## FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 38 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::RegisterGameFeaturePlugin(const FGameFeatureStateHandle & StateHandle,const TArray<FString> & PluginURLs,const FGameFeatureProtocolOptions & ProtocolOptions,const UMultipleGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611313)

<a id="sym-611933"></a>

## FGameFeatureStateHandleReferenceController::LoadBuiltInGameFeaturePlugins_Amortized

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 40 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::LoadBuiltInGameFeaturePlugins_Amortized(const FGameFeatureStateHandle & StateHandle,const TArray<TSharedRef<IPlugin>> & Plugins,const UGameFeaturesSubsystem::FBuiltInPluginAdditionalFilters_Copyable & AdditionalFilter,int32 AmortizeRateMS,const UMultipleGameFeatureStateHandleLoadComplete & CompleteDelegate)
```

[Разбор связанной реализации](symbols-0612.md#sym-611315)

<a id="sym-611934"></a>

## FGameFeatureStateHandleReferenceController::__anon5a2d65c30102

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 43 · function

```
FGameFeatureStateHandleReferenceController::__anon5a2d65c30102(bool)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — []
43 Пустое тело функции.
```

<a id="sym-611935"></a>

## FGameFeatureStateHandleReferenceController::ResetGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 43 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::ResetGameFeatureStateHandle(const FGameFeatureStateHandle & StateHandle,TFunction<void (bool)> OnComplete=[](bool){})
```

[Разбор связанной реализации](symbols-0612.md#sym-611317)

Комментарий исходника

```
Removes all the GFPs references held by this list of handles, and will empty out the StateHandle list
```

<a id="sym-611936"></a>

## FGameFeatureStateHandleReferenceController::AddOrUpdateReference

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 46 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::AddOrUpdateReference(const FGameFeatureStateHandle & StateHandle,const FString & GameFeaturePluginURL,EGameFeaturePluginState PluginState,bool bCollectDepends=true)
```

[Разбор связанной реализации](symbols-0612.md#sym-611295)

Комментарий исходника

```
Adds or Updates the GFP URL to the PluginState
```

<a id="sym-611937"></a>

## FGameFeatureStateHandleReferenceController::GetMinimumRequiredStateForGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 49 · prototype

```
UE_API bool FGameFeatureStateHandleReferenceController::GetMinimumRequiredStateForGameFeaturePlugin(const FString & GameFeaturePluginURL,EGameFeaturePluginState & OutPluginState)
```

[Разбор связанной реализации](symbols-0612.md#sym-611297)

Комментарий исходника

```
From the RefCounts gets the lowest GFP state required by a GFP we are tracking into OutPluginState
```

<a id="sym-611938"></a>

## FGameFeatureStateHandleReferenceController::MergeGameFeatureStateHandle

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 52 · prototype

```
UE_API void FGameFeatureStateHandleReferenceController::MergeGameFeatureStateHandle(const FGameFeatureStateHandle & From,const FGameFeatureStateHandle & To)
```

[Разбор связанной реализации](symbols-0612.md#sym-611318)

Комментарий исходника

```
The From StateHandles internals are appended to the To StateHandle, and the list of GFPs in From are Emptied
```

<a id="sym-611939"></a>

## FGameFeatureStateHandleReferenceController::CompareAndLogGameFeatureDifferences

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 56 · prototype

```
UE_API int32 FGameFeatureStateHandleReferenceController::CompareAndLogGameFeatureDifferences(const FGameFeatureStateHandle & A,const FGameFeatureStateHandle & B)
```

[Разбор связанной реализации](symbols-0612.md#sym-611319)

Комментарий исходника

```
Compare and log differences between two state handle owned GFPs. Note: only compares plugin sets across handles (not target states)
```

<a id="sym-611940"></a>

## FGameFeatureStateHandleReferenceController::FGameFeatureStateHandleReferenceController

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 60 · prototype

```
FGameFeatureStateHandleReferenceController::FGameFeatureStateHandleReferenceController()
```

[Разбор связанной реализации](symbols-0612.md#sym-611288)

<a id="sym-611941"></a>

## FGameFeatureStateHandleReferenceController::FGameFeatureStateHandleReferenceController

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 61 · prototype

```
FGameFeatureStateHandleReferenceController::FGameFeatureStateHandleReferenceController(FGameFeatureStateHandleReferenceController const &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-611942"></a>

## FGameFeatureStateHandleReferenceController::operator =

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 62 · prototype

```
FGameFeatureStateHandleReferenceController & FGameFeatureStateHandleReferenceController::operator =(FGameFeatureStateHandleReferenceController const &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-611943"></a>

## FGameFeatureStateHandleReferenceController::AddOrUpdateReference

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 65 · prototype

```
void FGameFeatureStateHandleReferenceController::AddOrUpdateReference(const FGuid & StateHandleId,const FString & GameFeaturePluginURL,EGameFeaturePluginState PluginState,bool bCollectDepends=true)
```

[Разбор связанной реализации](symbols-0612.md#sym-611296)

Комментарий исходника

```
Internal function so we can handle callbacks safely if the StateHandle passed in goes out of scope, we can detect missing guids over corrupted memory
```

<a id="sym-611944"></a>

## FGameFeatureStateHandleReferenceController::RemoveReferences

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 67 · prototype

```
void FGameFeatureStateHandleReferenceController::RemoveReferences(const FGameFeatureStateHandle & StateHandle,const TArray<FString> & PluginsToRemoveRefences,TFunction<void (bool)> OnComplete)
```

[Разбор связанной реализации](symbols-0612.md#sym-611299)

<a id="sym-611945"></a>

## FGameFeatureStateHandleReferenceController::GetDowngradedTargetState

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureStateHandleReferenceController.h, строка 69 · prototype

```
bool FGameFeatureStateHandleReferenceController::GetDowngradedTargetState(const FString & PluginURL,EGameFeaturePluginState & OutTransitionState) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611298)

<a id="sym-611946"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureTypes.h, строка 69 · prototype

```
ENUM_RANGE_BY_COUNT(EGameFeaturePluginState,EGameFeaturePluginState::MAX)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-611947"></a>

## SerializeForLog

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureTypes.h, строка 71 · prototype

```
void SerializeForLog(FCbWriter & Writer,EGameFeaturePluginState State)
```

Реализация для этой записи пока не установлена.

<a id="sym-611948"></a>

## UE::GameFeatures::ToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureTypes.h, строка 75 · prototype

```
FString UE::GameFeatures::ToString(EGameFeaturePluginState InType)
```

[Разбор связанной реализации](symbols-0612.md#sym-611327)

<a id="sym-611949"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureTypes.h, строка 92 · prototype

```
ENUM_RANGE_BY_COUNT(EGameFeaturePluginProtocol,EGameFeaturePluginProtocol::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-611950"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureTypes.h, строка 109 · prototype

```
ENUM_CLASS_FLAGS(EGameFeatureURLOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-611951"></a>

## LexToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureTypes.h, строка 111 · prototype

```
const TCHAR * LexToString(EGameFeatureURLOptions)
```

[Разбор связанной реализации](symbols-0612.md#sym-611328)

<a id="sym-611952"></a>

## LexFromString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureTypes.h, строка 112 · prototype

```
void LexFromString(EGameFeatureURLOptions & ValueOut,const FStringView & StringIn)
```

[Разбор связанной реализации](symbols-0612.md#sym-611329)

<a id="sym-611953"></a>

## UE::GameFeatures::ToString

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureTypesFwd.h, строка 18 · prototype

```
FString UE::GameFeatures::ToString(EGameFeaturePluginState InType)
```

[Разбор связанной реализации](symbols-0612.md#sym-611327)

<a id="sym-611954"></a>

## FGameFeaturePluginInfo::Serialize

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 30 · prototype

```
bool FGameFeaturePluginInfo::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0612.md#sym-611373)

Комментарий исходника

```
Serialize natively
```

<a id="sym-611955"></a>

## operator <<

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 32 · function

```
FArchive & operator <<(FArchive & Ar,FGameFeaturePluginInfo & GameFeaturePluginInfo)
```

Границы Ctags · строки 32–36

```
34 Вызывает GameFeaturePluginInfo.Serialize(Ar)
35 Возвращает Ar
```

<a id="sym-611956"></a>

## GameFeatureVersePathMapper::FCaseSensitiveKeyMapFuncs::GetSetKey

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 45 · function

```
const FString & GameFeatureVersePathMapper::FCaseSensitiveKeyMapFuncs::GetSetKey(const TPair<FString,ValueType> & Element)
```

Границы Ctags · строки 45–48

```
47 Возвращает Element.Key
```

<a id="sym-611957"></a>

## GameFeatureVersePathMapper::FCaseSensitiveKeyMapFuncs::Matches

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 49 · function

```
bool GameFeatureVersePathMapper::FCaseSensitiveKeyMapFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-611958"></a>

## GameFeatureVersePathMapper::FCaseSensitiveKeyMapFuncs::GetKeyHash

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 53 · function

```
uint32 GameFeatureVersePathMapper::FCaseSensitiveKeyMapFuncs::GetKeyHash(const FString & Key)
```

Возвращает результат FCrc::StrCrc32 с аргументами *Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FCrc::StrCrc32(*Key)
```

<a id="sym-611959"></a>

## GameFeatureVersePathMapper::FindGFPToDLC

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 72 · prototype

```
TArray<FDLCInfo> GameFeatureVersePathMapper::FindGFPToDLC(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0612.md#sym-611351)

<a id="sym-611960"></a>

## GameFeatureVersePathMapper::GetVerseAppDomain

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 74 · prototype

```
FString GameFeatureVersePathMapper::GetVerseAppDomain()
```

[Разбор связанной реализации](symbols-0612.md#sym-611333)

<a id="sym-611961"></a>

## GameFeatureVersePathMapper::GetAltVerseAppDomain

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 75 · prototype

```
FString GameFeatureVersePathMapper::GetAltVerseAppDomain()
```

[Разбор связанной реализации](symbols-0612.md#sym-611334)

<a id="sym-611962"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Visit

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 95 · prototype

```
bool GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Visit(FName Plugin,TFunctionRef<void (FName,const FString &)> AddOutput)
```

[Разбор связанной реализации](symbols-0612.md#sym-611354)

<a id="sym-611963"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::FDepthFirstGameFeatureSorter

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 102 · function

```
GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::FDepthFirstGameFeatureSorter(const TMap<FName,FGameFeaturePluginInfo> & InGfpInfoMap,bool bInIncludeVirtualNodes=false)
```

AST · строки 102–105

```
103 Инициализирует — : GfpInfoMap(InGfpInfoMap) , bIncludeVirtualNodes(bInIncludeVirtualNodes)
105 Пустое тело функции.
```

<a id="sym-611964"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 115 · prototype

```
bool GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort(TFunctionRef<FName ()> GetNextRootPlugin,TFunctionRef<void (FName,const FString &)> AddOutput)
```

[Разбор связанной реализации](symbols-0612.md#sym-611355)

Комментарий исходника

```
Find and sort all dependencies
@Param GetNextRootPlugin function that iterates plugins in the root set, returning None after the final plugin in the set.
@Param AddOutput callback to receive roots and dependencies, called in dependency order
@Return false if there is an error or a cyclic dependency is discovered
```

<a id="sym-611965"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 123 · prototype

```
bool GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort(TConstArrayView<FName> RootPlugins,TFunctionRef<void (FName,const FString &)> AddOutput)
```

[Разбор связанной реализации](symbols-0612.md#sym-611356)

Комментарий исходника

```
Find and sort all dependencies
@Param RootPlugins set of root plugins
@Param AddOutput callback to receive roots and dependencies, called in dependency order
@Return false if there is an error or a cyclic dependency is discovered
```

<a id="sym-611966"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 124 · function

```
bool GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort(FName RootPlugin,TFunctionRef<void (FName,const FString &)> AddOutput)
```

AST · строки 124–124

```
124 Возвращает Sort(MakeArrayView(&RootPlugin, 1), AddOutput)
```

<a id="sym-611967"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 132 · prototype

```
bool GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort(TConstArrayView<FName> RootPlugins,TArray<FName> & OutPlugins)
```

[Разбор связанной реализации](symbols-0612.md#sym-611358)

Комментарий исходника

```
Find and sort all dependencies
@Param RootPlugins set of root plugins
@Param OutPlugins roots and dependencies in dependency order
@Return false if there is an error or a cyclic dependency is discovered
```

<a id="sym-611968"></a>

## GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 133 · function

```
bool GameFeatureVersePathMapper::FDepthFirstGameFeatureSorter::Sort(FName RootPlugin,TArray<FName> & OutPlugins)
```

AST · строки 133–133

```
133 Возвращает Sort(MakeArrayView(&RootPlugin, 1), OutPlugins)
```

<a id="sym-611969"></a>

## GameFeatureVersePathMapper::ENUM_CLASS_FLAGS

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 142 · prototype

```
GameFeatureVersePathMapper::ENUM_CLASS_FLAGS(EBuildLookupOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-611970"></a>

## GameFeatureVersePathMapper::GetVerseLookupBinaryPath

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 162 · prototype

```
FString GameFeatureVersePathMapper::GetVerseLookupBinaryPath(FStringView PlatformName=FStringView ())
```

[Разбор связанной реализации](symbols-0612.md#sym-611361)

Комментарий исходника

```
Returns the path where GameFeatureVersePaths.bin is written (commandlet) or read (runtime).
Pass the target platform name at cook time to get Saved/Cooked/<Platform>/<Project>/GameFeatureVersePaths.bin.
Pass empty (default) at runtime to get FPaths::ProjectDir()/GameFeatureVersePaths.bin (same level as AssetRegistry.bin).
```

<a id="sym-611971"></a>

## GameFeatureVersePathMapper::SerializeLookupBinary

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 168 · prototype

```
bool GameFeatureVersePathMapper::SerializeLookupBinary(FArchive & Ar,FGameFeatureVersePathLookup & Lookup)
```

[Разбор связанной реализации](symbols-0612.md#sym-611362)

Комментарий исходника

```
Binary serialize or deserialize a FGameFeatureVersePathLookup.
Direction is determined by Ar.IsLoading(). Returns false on magic/version mismatch or archive error.
```

<a id="sym-611972"></a>

## UGameFeatureVersePathMapperCommandlet::Main

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 177 · prototype

```
int32 UGameFeatureVersePathMapperCommandlet::Main(const FString & CmdLineParams)
```

[Разбор связанной реализации](symbols-0612.md#sym-611367)

<a id="sym-611973"></a>

## UGameFeatureVersePathMapperCommandlet::GetGameFeatureRootVersePath

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeatureVersePathMapperCommandlet.h, строка 179 · prototype

```
FString UGameFeatureVersePathMapperCommandlet::GetGameFeatureRootVersePath()
```

[Разбор связанной реализации](symbols-0612.md#sym-611372)

<a id="sym-611974"></a>

## UE::GameFeatures::GetCVarForceAsyncLoad

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 17 · prototype

```
UE_API const TAutoConsoleVariable<bool> & UE::GameFeatures::GetCVarForceAsyncLoad()
```

[Разбор связанной реализации](symbols-0612.md#sym-611374)

<a id="sym-611975"></a>

## UGameFeaturesProjectPolicies::InitGameFeatureManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 53 · function

```
void UGameFeaturesProjectPolicies::InitGameFeatureManager()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-611976"></a>

## UGameFeaturesProjectPolicies::ShutdownGameFeatureManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 56 · function

```
void UGameFeaturesProjectPolicies::ShutdownGameFeatureManager()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-611977"></a>

## UGameFeaturesProjectPolicies::GetThreadSafetyVersion

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 73 · prototype

```
UE_API EGameFeaturesProjectPoliciesThreadSafetyVersion UGameFeaturesProjectPolicies::GetThreadSafetyVersion() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611375)

Комментарий исходника

```
Returns which methods of this class may be called from any thread.
The methods which must be callable from any thread for each version are marked as such in this file.
Derived classes should return the maximum value of the enum when they were written.
The base implementation returns the maximum current version if this is not a derived class.

Specifically, implementations should expect that these methods may be called concurrently with calls 
the game makes into UGameFeaturesSubsystem, and during the subsystem's own ticks.
The subsystem makes no particular guarantees about avoid reentrancy if these methods call into UGameFeaturesSubsystem.
e.g. if the implementation of IsPluginAllowed calls into the subsystem, the subsystem may call back into another method such as
GetGameFeaturePluginURL. The possibility of priority inversion / deadlocks should be considered.

Note that no implementation needs to support methods being called concurrently with InitGameFeatureManager
or ShutdownGameFeatureManager unless otherwise specified.
```

<a id="sym-611978"></a>

## UGameFeaturesProjectPolicies::WillPluginBeCooked

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 76 · prototype

```
UE_API bool UGameFeaturesProjectPolicies::WillPluginBeCooked(const FString & PluginFilename,const FGameFeaturePluginDetails & PluginDetails) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611382)

Комментарий исходника

```
Called to determined the expected state of a plugin under the WhenLoading conditions.
```

<a id="sym-611979"></a>

## UGameFeaturesProjectPolicies::GetPreloadAssetListForGameFeature

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 79 · function

```
TArray<FPrimaryAssetId> UGameFeaturesProjectPolicies::GetPreloadAssetListForGameFeature(const UGameFeatureData * GameFeatureToLoad,bool bIncludeLoadedAssets=false) const
```

AST · строки 79–79

```
79 Возвращает TArray<FPrimaryAssetId>()
```

<a id="sym-611980"></a>

## UGameFeaturesProjectPolicies::GetPreloadBundleStateForGameFeature

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 84 · function

```
const TArray<FName> UGameFeaturesProjectPolicies::GetPreloadBundleStateForGameFeature() const
```

AST · строки 84–84

```
84 Возвращает TArray<FName>()
```

<a id="sym-611981"></a>

## UGameFeaturesProjectPolicies::GetPreloadBundleStateForPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 85 · function

```
const TArray<FName> UGameFeaturesProjectPolicies::GetPreloadBundleStateForPlugin(const FString & PluginName) const
```

Возвращает результат GetPreloadBundleStateForGameFeature без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает GetPreloadBundleStateForGameFeature()
```

<a id="sym-611982"></a>

## UGameFeaturesProjectPolicies::GetGameFeatureLoadingMode

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 89 · function

```
void UGameFeaturesProjectPolicies::GetGameFeatureLoadingMode(bool & bLoadClientData,bool & bLoadServerData) const
```

AST · строки 89–89

```
89 Записывает в bLoadClientData значение true
89 Записывает в bLoadServerData значение true
```

<a id="sym-611983"></a>

## UGameFeaturesProjectPolicies::IsLoadingStartupPlugins

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 93 · prototype

```
UE_API bool UGameFeaturesProjectPolicies::IsLoadingStartupPlugins() const
```

[Разбор связанной реализации](symbols-0612.md#sym-611380)

Комментарий исходника

```
Called to determine if we are still during engine startup, which can modify loading behavior.
This defaults to true for the first few frames of a normal game or editor, but can be overridden.
```

<a id="sym-611984"></a>

## UGameFeaturesProjectPolicies::GetGameFeaturePluginURL

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 100 · prototype

```
UE_API bool UGameFeaturesProjectPolicies::GetGameFeaturePluginURL(const TSharedRef<IPlugin> & Plugin,FString & OutPluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611381)

Комментарий исходника

```
Called to determine the plugin URL for a given known Plugin. Can be used if the policy wants to deliver non file based URLs.

THREAD SAFETY: Should be threadsafe for EGameFeaturesProjectPoliciesThreadSafetyVersion::Initial
```

<a id="sym-611985"></a>

## UGameFeaturesProjectPolicies::IsPluginAllowed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 103 · function

```
bool UGameFeaturesProjectPolicies::IsPluginAllowed(const FString & PluginURL) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 103–103

```
103 Возвращает true
```

<a id="sym-611986"></a>

## UGameFeaturesProjectPolicies::IsPluginAllowed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 111 · function

```
bool UGameFeaturesProjectPolicies::IsPluginAllowed(const FString & PluginURL,FString * OutReason) const
```

AST с фрагментами · строки 111–120

```
113 Если (OutReason)
115   Записывает в *OutReason значение {}
117 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return IsPluginAllowed(PluginURL);
119 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-611987"></a>

## UGameFeaturesProjectPolicies::IsPluginAllowed

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 130 · function

```
bool UGameFeaturesProjectPolicies::IsPluginAllowed(const FString & PluginURL,const FGameFeaturePluginDetails * InDetails,FString * OutReason) const
```

Возвращает результат IsPluginAllowed с аргументами PluginURL, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает IsPluginAllowed(PluginURL, OutReason)
```

<a id="sym-611988"></a>

## UGameFeaturesProjectPolicies::ShouldReadPluginDetails

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 142 · function

```
bool UGameFeaturesProjectPolicies::ShouldReadPluginDetails(const FString & PluginDescriptorFilename) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–142

```
142 Возвращает true
```

<a id="sym-611989"></a>

## UGameFeaturesProjectPolicies::ShouldAllowMissingGameFeatureData

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 145 · function

```
bool UGameFeaturesProjectPolicies::ShouldAllowMissingGameFeatureData(const FString & PluginName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 145–145

```
145 Возвращает false
```

<a id="sym-611990"></a>

## UGameFeaturesProjectPolicies::ResolvePluginDependency

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 150 · prototype

```
UE_API TValueOrError<FString,FString> UGameFeaturesProjectPolicies::ResolvePluginDependency(const FString & PluginURL,const FString & DependencyName,FPluginDependencyDetails & OutDetails) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611383)

Комментарий исходника

```
Called to resolve plugin dependencies, will successfully return an empty string if a dependency is not a GFP.
This may be called with file protocol for built-in plugins in some cases, even if a different protocol is used at runtime.
returns The dependency URL or an error if the dependency could not be resolved
```

<a id="sym-611991"></a>

## UGameFeaturesProjectPolicies::ResolvePluginDependency

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 151 · prototype

```
UE_API TValueOrError<FString,FString> UGameFeaturesProjectPolicies::ResolvePluginDependency(const FString & PluginURL,const FString & DependencyName) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611384)

<a id="sym-611992"></a>

## UGameFeaturesProjectPolicies::GetStreamingAssetInstallBundles

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 155 · function

```
TValueOrError<TArray<FName>,FString> UGameFeaturesProjectPolicies::GetStreamingAssetInstallBundles(FStringView PluginURL) const
```

Возвращает результат MakeValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–155

```
155 Возвращает MakeValue()
```

<a id="sym-611993"></a>

## UGameFeaturesProjectPolicies::GetStreamingAssetInstallModes

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 159 · prototype

```
UE_API TValueOrError<TArray<EStreamingAssetInstallMode>,FString> UGameFeaturesProjectPolicies::GetStreamingAssetInstallModes(FStringView PluginURL,TConstArrayView<FName> InstallBundleNames) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611385)

Комментарий исходника

```
Called to resolve install modes for streaming asset dependencies
Return a streaming asset install mode for each install bundle
```

<a id="sym-611994"></a>

## UGameFeaturesProjectPolicies::ExplicitLoadGameFeaturePlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 163 · prototype

```
UE_API void UGameFeaturesProjectPolicies::ExplicitLoadGameFeaturePlugin(const FString & PluginURL,const FGameFeaturePluginLoadComplete & CompleteDelegate,const bool bActivateGameFeatures)
```

[Разбор связанной реализации](symbols-0612.md#sym-611386)

Комментарий исходника

```
Called by code that explicitly wants to load a specific plugin
(e.g., when using a fast cook a game might want to allow explicitly loaded game feature plugins)
```

<a id="sym-611995"></a>

## UGameFeaturesProjectPolicies::AllowAsyncLoad

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 166 · prototype

```
UE_API bool UGameFeaturesProjectPolicies::AllowAsyncLoad(FStringView PluginURL) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611387)

Комментарий исходника

```
Called to determine if async loading is allowed
```

<a id="sym-611996"></a>

## UGameFeaturesProjectPolicies::GetInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 173 · prototype

```
UE_API FString UGameFeaturesProjectPolicies::GetInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist=false)
```

[Разбор связанной реализации](symbols-0612.md#sym-611388)

Комментарий исходника

```
Returns the install bundle name if one exists for this plugin.
@param - PluginName - the name of the GameFeaturePlugin we want to get a bundle for. Should be the same name as the .uplugin file
@param - bEvenIfDoesntExist - when true will return the name of bundle we are looking for without checking if it exists or not.
```

<a id="sym-611997"></a>

## UGameFeaturesProjectPolicies::GetOptionalInstallBundleName

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 180 · prototype

```
UE_API FString UGameFeaturesProjectPolicies::GetOptionalInstallBundleName(FStringView PluginName,bool bEvenIfDoesntExist=false)
```

[Разбор связанной реализации](symbols-0612.md#sym-611389)

Комментарий исходника

```
Returns the optional install bundle name if one exists for this plugin.
@param - PluginName - the name of the GameFeaturePlugin we want to get a bundle for. Should be the same name as the .uplugin file
@param - bEvenIfDoesntExist - when true will return the name of bundle we are looking for without checking if it exists or not.
```

<a id="sym-611998"></a>

## UDefaultGameFeaturesProjectPolicies::InitGameFeatureManager

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 198 · prototype

```
UE_API void UDefaultGameFeaturesProjectPolicies::InitGameFeatureManager()
```

[Разбор связанной реализации](symbols-0612.md#sym-611376)

Комментарий исходника

```
~UGameFeaturesProjectPolicies interface
```

<a id="sym-611999"></a>

## UDefaultGameFeaturesProjectPolicies::GetGameFeatureLoadingMode

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 199 · prototype

```
UE_API void UDefaultGameFeaturesProjectPolicies::GetGameFeatureLoadingMode(bool & bLoadClientData,bool & bLoadServerData) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611378)

<a id="sym-612000"></a>

## UDefaultGameFeaturesProjectPolicies::GetPreloadBundleStateForPlugin

Plugins/Runtime/GameFeatures/Source/GameFeatures/Public/GameFeaturesProjectPolicies.h, строка 200 · prototype

```
UE_API const TArray<FName> UDefaultGameFeaturesProjectPolicies::GetPreloadBundleStateForPlugin(const FString & PluginName) const
```

[Разбор связанной реализации](symbols-0612.md#sym-611379)

