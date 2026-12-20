# Записи 1392001–1393000

[По модулям](README.md) · [Предыдущий том](symbols-1392.md) · [Следующий том](symbols-1394.md)

<a id="sym-1392001"></a>

## UWorldPartition::HasRuntimeCellTransformerOfType

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 340 · prototype

```
bool UWorldPartition::HasRuntimeCellTransformerOfType(const UClass * InCellTransformerClass)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362990)

<a id="sym-1392002"></a>

## UWorldPartition::AddRuntimeCellTransformerOfType

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 341 · prototype

```
void UWorldPartition::AddRuntimeCellTransformerOfType(TSubclassOf<UWorldPartitionRuntimeCellTransformer> InCellTransformerClass,int32 PositionToInsert=-1)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362991)

<a id="sym-1392003"></a>

## UWorldPartition::GetDefaultHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 343 · function

```
UHLODLayer * UWorldPartition::GetDefaultHLODLayer() const
```

AST · строки 343–343

```
343 Возвращает DefaultHLODLayer
```

<a id="sym-1392004"></a>

## UWorldPartition::SetDefaultHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 344 · function

```
void UWorldPartition::SetDefaultHLODLayer(UHLODLayer * InDefaultHLODLayer)
```

Выполняет присваивание DefaultHLODLayer из InDefaultHLODLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 344–344

```
344 Записывает в DefaultHLODLayer значение InDefaultHLODLayer
```

<a id="sym-1392005"></a>

## UWorldPartition::FSetupHLODActorsParams::FSetupHLODActorsParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 349 · function

```
UWorldPartition::FSetupHLODActorsParams::FSetupHLODActorsParams()
```

AST · строки 349–354

```
350 Инициализирует — : SourceControlHelper(nullptr) , bReportOnly(false) , bConsiderUnsavedHLODActors(false) , bSaveActors(true)
354 Пустое тело функции.
```

<a id="sym-1392006"></a>

## UWorldPartition::FSetupHLODActorsParams::SetSourceControlHelper

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 363 · function

```
FSetupHLODActorsParams & UWorldPartition::FSetupHLODActorsParams::SetSourceControlHelper(ISourceControlHelper * InSourceControlHelper)
```

Границы Ctags · строки 363–363

```
363 Записывает в SourceControlHelper значение InSourceControlHelper
363 Возвращает *this
```

<a id="sym-1392007"></a>

## UWorldPartition::FSetupHLODActorsParams::SetReportOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 364 · function

```
FSetupHLODActorsParams & UWorldPartition::FSetupHLODActorsParams::SetReportOnly(bool bInReportOnly)
```

Границы Ctags · строки 364–364

```
364 Записывает в bReportOnly значение bInReportOnly
364 Возвращает *this
```

<a id="sym-1392008"></a>

## UWorldPartition::FSetupHLODActorsParams::SetConsiderUnsavedHLODActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 365 · function

```
FSetupHLODActorsParams & UWorldPartition::FSetupHLODActorsParams::SetConsiderUnsavedHLODActors(bool bInConsiderUnsavedHLODActors)
```

Границы Ctags · строки 365–365

```
365 Записывает в bConsiderUnsavedHLODActors значение bInConsiderUnsavedHLODActors
365 Возвращает *this
```

<a id="sym-1392009"></a>

## UWorldPartition::FSetupHLODActorsParams::SetSaveActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 366 · function

```
FSetupHLODActorsParams & UWorldPartition::FSetupHLODActorsParams::SetSaveActors(bool bInSaveActors)
```

Границы Ctags · строки 366–366

```
366 Записывает в bSaveActors значение bInSaveActors
366 Возвращает *this
```

<a id="sym-1392010"></a>

## UWorldPartition::FSetupHLODActorsParams::SetFilters

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 367 · function

```
FSetupHLODActorsParams & UWorldPartition::FSetupHLODActorsParams::SetFilters(const TArray<TSharedPtr<IHLODCreationFilter>> & InFilters)
```

Границы Ctags · строки 367–367

```
367 Записывает в Filters значение InFilters
367 Возвращает *this
```

<a id="sym-1392011"></a>

## UWorldPartition::SetupHLODActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 370 · prototype

```
void UWorldPartition::SetupHLODActors(const FSetupHLODActorsParams & Params)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363981)

<a id="sym-1392012"></a>

## UWorldPartition::DrawRuntimeHashPreview

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 373 · prototype

```
void UWorldPartition::DrawRuntimeHashPreview()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362954)

Комментарий исходника

```
Debugging
```

<a id="sym-1392013"></a>

## UWorldPartition::DumpActorDescs

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 374 · prototype

```
void UWorldPartition::DumpActorDescs(const FString & Path)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362957)

<a id="sym-1392014"></a>

## UWorldPartition::CheckForErrors

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 376 · prototype

```
void UWorldPartition::CheckForErrors(IStreamingGenerationErrorHandler * ErrorHandler) const
```

[Разбор связанной реализации](symbols-1365.md#sym-1364001)

<a id="sym-1392015"></a>

## UWorldPartition::FCheckForErrorsParams::FCheckForErrorsParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 381 · prototype

```
UWorldPartition::FCheckForErrorsParams::FCheckForErrorsParams()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363880)

<a id="sym-1392016"></a>

## UWorldPartition::FCheckForErrorsParams::SetErrorHandler

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 390 · function

```
FCheckForErrorsParams & UWorldPartition::FCheckForErrorsParams::SetErrorHandler(IStreamingGenerationErrorHandler * InErrorHandler)
```

Границы Ctags · строки 390–390

```
390 Записывает в ErrorHandler значение InErrorHandler
390 Возвращает *this
```

<a id="sym-1392017"></a>

## UWorldPartition::FCheckForErrorsParams::SetActorDescContainerInstanceCollection

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 391 · function

```
FCheckForErrorsParams & UWorldPartition::FCheckForErrorsParams::SetActorDescContainerInstanceCollection(const FActorDescContainerInstanceCollection * InActorDescContainerInstanceCollection)
```

Границы Ctags · строки 391–391

```
391 Записывает в ActorDescContainerInstanceCollection значение InActorDescContainerInstanceCollection
391 Возвращает *this
```

<a id="sym-1392018"></a>

## UWorldPartition::FCheckForErrorsParams::SetEnableStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 392 · function

```
FCheckForErrorsParams & UWorldPartition::FCheckForErrorsParams::SetEnableStreaming(bool bInEnableStreaming)
```

Границы Ctags · строки 392–392

```
392 Записывает в bEnableStreaming значение bInEnableStreaming
392 Возвращает *this
```

<a id="sym-1392019"></a>

## UWorldPartition::FCheckForErrorsParams::SetActorGuidsToContainerInstanceMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 393 · function

```
FCheckForErrorsParams & UWorldPartition::FCheckForErrorsParams::SetActorGuidsToContainerInstanceMap(const TMap<FGuid,const UActorDescContainerInstance * > & InActorGuidsToContainerInstanceMap)
```

Границы Ctags · строки 393–393

```
393 Записывает в ActorGuidsToContainerInstanceMap значение InActorGuidsToContainerInstanceMap
393 Возвращает *this
```

<a id="sym-1392020"></a>

## UWorldPartition::CheckForErrors

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 396 · prototype

```
void UWorldPartition::CheckForErrors(const FCheckForErrorsParams & Params)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364002)

<a id="sym-1392021"></a>

## UWorldPartition::AppendAssetRegistryTags

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 401 · prototype

```
void UWorldPartition::AppendAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362962)

<a id="sym-1392022"></a>

## UWorldPartition::FContainerRegistrationParams::FContainerRegistrationParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 405 · function

```
UWorldPartition::FContainerRegistrationParams::FContainerRegistrationParams(FName InPackageName)
```

AST · строки 405–407

```
406 Инициализирует — : PackageName(InPackageName)
407 Пустое тело функции.
```

<a id="sym-1392023"></a>

## UWorldPartition::DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 417 · prototype

```
UWorldPartition::DECLARE_DELEGATE_TwoParams(FActorDescContainerInstancePreInitializeDelegate,UActorDescContainerInstance::FInitializeParams &,UActorDescContainerInstance *)
```

Явное объявление · строки 417–417

```
Объявляет одноадресный делегат. Аргументы объявления — (FActorDescContainerInstancePreInitializeDelegate,UActorDescContainerInstance::FInitializeParams &,UActorDescContainerInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1392024"></a>

## UWorldPartition::UninitializeActorDescContainers

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 420 · prototype

```
void UWorldPartition::UninitializeActorDescContainers()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362967)

<a id="sym-1392025"></a>

## UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 422 · prototype

```
UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam(FActorDescContainerRegistrationDelegate,UActorDescContainer *)
```

Явное объявление · строки 422–422

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorDescContainerRegistrationDelegate,UActorDescContainer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1392026"></a>

## UWorldPartition::RegisterActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 424 · prototype

```
UActorDescContainerInstance * UWorldPartition::RegisterActorDescContainerInstance(const UActorDescContainerInstance::FInitializeParams & InInitializationParams)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362963)

<a id="sym-1392027"></a>

## UWorldPartition::UnregisterActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 425 · prototype

```
bool UWorldPartition::UnregisterActorDescContainerInstance(UActorDescContainerInstance * InContainerInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362966)

<a id="sym-1392028"></a>

## UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 427 · prototype

```
UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam(FActorDescContainerInstanceRegistrationDelegate,UActorDescContainerInstance *)
```

Явное объявление · строки 427–427

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorDescContainerInstanceRegistrationDelegate,UActorDescContainerInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1392029"></a>

## UWorldPartition::PinActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 432 · prototype

```
void UWorldPartition::PinActors(const TArray<FGuid> & ActorGuids)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362968)

Комментарий исходника

```
Actors pinning
```

<a id="sym-1392030"></a>

## UWorldPartition::UnpinActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 433 · prototype

```
void UWorldPartition::UnpinActors(const TArray<FGuid> & ActorGuids)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362969)

<a id="sym-1392031"></a>

## UWorldPartition::IsActorPinned

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 434 · prototype

```
bool UWorldPartition::IsActorPinned(const FGuid & ActorGuid) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362970)

<a id="sym-1392032"></a>

## UWorldPartition::LoadLastLoadedRegions

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 436 · prototype

```
void UWorldPartition::LoadLastLoadedRegions(const TArray<FBox> & EditorLastLoadedRegions)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362971)

<a id="sym-1392033"></a>

## UWorldPartition::LoadLastLoadedRegions

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 437 · prototype

```
void UWorldPartition::LoadLastLoadedRegions()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362972)

<a id="sym-1392034"></a>

## UWorldPartition::HasLoadedUserCreatedRegions

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 439 · function

```
bool UWorldPartition::HasLoadedUserCreatedRegions() const
```

AST · строки 439–439

```
439 Возвращает !!NumUserCreatedLoadedRegions
```

<a id="sym-1392035"></a>

## UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 441 · prototype

```
UWorldPartition::DECLARE_MULTICAST_DELEGATE_OneParam(FLoaderAdapterStateChangedDelegate,const IWorldPartitionActorLoaderInterface::ILoaderAdapter *)
```

Явное объявление · строки 441–441

```
Объявляет многоадресный делегат. Аргументы объявления — (FLoaderAdapterStateChangedDelegate,const IWorldPartitionActorLoaderInterface::ILoaderAdapter *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1392036"></a>

## UWorldPartition::OnLoaderAdapterStateChanged

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 444 · prototype

```
void UWorldPartition::OnLoaderAdapterStateChanged(IWorldPartitionActorLoaderInterface::ILoaderAdapter * InLoaderAdapter)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362973)

<a id="sym-1392037"></a>

## UWorldPartition::IsEnablingStreamingJustified

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 446 · function

```
bool UWorldPartition::IsEnablingStreamingJustified() const
```

AST · строки 446–446

```
446 Возвращает bEnablingStreamingJustified
```

<a id="sym-1392038"></a>

## UWorldPartition::IsHLODsInEditorAllowed

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 448 · function

```
bool UWorldPartition::IsHLODsInEditorAllowed() const
```

AST · строки 448–448

```
448 Возвращает bAllowShowingHLODsInEditor
```

<a id="sym-1392039"></a>

## UWorldPartition::IsStandaloneHLODAllowed

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 451 · prototype

```
bool UWorldPartition::IsStandaloneHLODAllowed() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362974)

<a id="sym-1392040"></a>

## UWorldPartition::SetIsStandaloneHLODWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 453 · function

```
void UWorldPartition::SetIsStandaloneHLODWorld(bool bInIsStandaloneHLODWorld)
```

Выполняет присваивание bIsStandaloneHLODWorld из bInIsStandaloneHLODWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 453–453

```
453 Записывает в bIsStandaloneHLODWorld значение bInIsStandaloneHLODWorld
```

<a id="sym-1392041"></a>

## UWorldPartition::HasStandaloneHLOD

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 456 · function

```
bool UWorldPartition::HasStandaloneHLOD() const
```

AST · строки 456–456

```
456 Возвращает bHasStandaloneHLOD
```

<a id="sym-1392042"></a>

## UWorldPartition::IsStandaloneHLODWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 457 · function

```
bool UWorldPartition::IsStandaloneHLODWorld() const
```

AST · строки 457–457

```
457 Возвращает bIsStandaloneHLODWorld
```

<a id="sym-1392043"></a>

## UWorldPartition::ShouldExternalizeHLODAssets

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 458 · function

```
bool UWorldPartition::ShouldExternalizeHLODAssets() const
```

AST · строки 458–458

```
458 Возвращает bExternalizeHLODAssets
```

<a id="sym-1392044"></a>

## UWorldPartition::IsSimulating

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 461 · prototype

```
bool UWorldPartition::IsSimulating(bool bIncludeTestEnableSimulationStreamingSource=true)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362914)

<a id="sym-1392045"></a>

## UWorldPartition::GetStreamingStateEpoch

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 462 · prototype

```
int32 UWorldPartition::GetStreamingStateEpoch() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362913)

<a id="sym-1392046"></a>

## UWorldPartition::CanInitialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 464 · prototype

```
bool UWorldPartition::CanInitialize(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362881)

<a id="sym-1392047"></a>

## UWorldPartition::Initialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 465 · prototype

```
void UWorldPartition::Initialize(UWorld * World,const FTransform & InTransform)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362882)

<a id="sym-1392048"></a>

## UWorldPartition::IsInitialized

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 466 · prototype

```
bool UWorldPartition::IsInitialized() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362889)

<a id="sym-1392049"></a>

## UWorldPartition::Uninitialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 467 · prototype

```
void UWorldPartition::Uninitialize()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362885)

<a id="sym-1392050"></a>

## UWorldPartition::SupportsStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 469 · prototype

```
bool UWorldPartition::SupportsStreaming() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362890)

<a id="sym-1392051"></a>

## UWorldPartition::IsStreamingEnabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 470 · prototype

```
bool UWorldPartition::IsStreamingEnabled() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362891)

<a id="sym-1392052"></a>

## UWorldPartition::CanStream

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 471 · prototype

```
bool UWorldPartition::CanStream() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362892)

<a id="sym-1392053"></a>

## UWorldPartition::IsServer

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 472 · prototype

```
bool UWorldPartition::IsServer() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362907)

<a id="sym-1392054"></a>

## UWorldPartition::IsServerStreamingEnabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 473 · prototype

```
bool UWorldPartition::IsServerStreamingEnabled() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362908)

<a id="sym-1392055"></a>

## UWorldPartition::IsContentBundleEnabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 474 · function

```
bool UWorldPartition::IsContentBundleEnabled() const
```

Возвращает результат применения оператора ! к bDisableContentBundles.

AST · строки 474–474

```
474 Возвращает !bDisableContentBundles
```

<a id="sym-1392056"></a>

## UWorldPartition::IsServerStreamingOutEnabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 475 · prototype

```
bool UWorldPartition::IsServerStreamingOutEnabled() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362909)

<a id="sym-1392057"></a>

## UWorldPartition::UseMakingVisibleTransactionRequests

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 476 · prototype

```
bool UWorldPartition::UseMakingVisibleTransactionRequests() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362910)

<a id="sym-1392058"></a>

## UWorldPartition::UseMakingInvisibleTransactionRequests

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 477 · prototype

```
bool UWorldPartition::UseMakingInvisibleTransactionRequests() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362911)

<a id="sym-1392059"></a>

## UWorldPartition::InvalidateVisiblityTransactionRequestCachedVariables

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 478 · prototype

```
void UWorldPartition::InvalidateVisiblityTransactionRequestCachedVariables()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362912)

<a id="sym-1392060"></a>

## UWorldPartition::IsMainWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 480 · prototype

```
bool UWorldPartition::IsMainWorldPartition() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362893)

<a id="sym-1392061"></a>

## UWorldPartition::CanAddCellToWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 482 · prototype

```
bool UWorldPartition::CanAddCellToWorld(const IWorldPartitionCell * InCell) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362941)

<a id="sym-1392062"></a>

## UWorldPartition::IsStreamingCompleted

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 483 · prototype

```
bool UWorldPartition::IsStreamingCompleted(const TArray<FWorldPartitionStreamingSource> * InStreamingSources) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362942)

<a id="sym-1392063"></a>

## UWorldPartition::IsStreamingCompleted

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 484 · prototype

```
bool UWorldPartition::IsStreamingCompleted(EWorldPartitionRuntimeCellState QueryState,const TArray<FWorldPartitionStreamingQuerySource> & QuerySources,bool bExactState) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362943)

<a id="sym-1392064"></a>

## UWorldPartition::GetIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 485 · prototype

```
bool UWorldPartition::GetIntersectingCells(const TArray<FWorldPartitionStreamingQuerySource> & InSources,TArray<const IWorldPartitionCell * > & OutCells) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362940)

<a id="sym-1392065"></a>

## UWorldPartition::IsExternalStreamingObjectInjected

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 487 · prototype

```
bool UWorldPartition::IsExternalStreamingObjectInjected(URuntimeHashExternalStreamingObjectBase * InExternalStreamingObject) const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362937)

<a id="sym-1392066"></a>

## UWorldPartition::InjectExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 488 · prototype

```
bool UWorldPartition::InjectExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362938)

<a id="sym-1392067"></a>

## UWorldPartition::RemoveExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 489 · prototype

```
bool UWorldPartition::RemoveExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362939)

<a id="sym-1392068"></a>

## UWorldPartition::GetStreamingSources

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 491 · prototype

```
const TArray<FWorldPartitionStreamingSource> & UWorldPartition::GetStreamingSources() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362906)

<a id="sym-1392069"></a>

## UWorldPartition::DrawRuntimeHash2D

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 494 · prototype

```
bool UWorldPartition::DrawRuntimeHash2D(FWorldPartitionDraw2DContext & DrawContext)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362946)

Комментарий исходника

```
Debugging
```

<a id="sym-1392070"></a>

## UWorldPartition::DrawRuntimeHash3D

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 495 · prototype

```
void UWorldPartition::DrawRuntimeHash3D()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362947)

<a id="sym-1392071"></a>

## UWorldPartition::DrawRuntimeCellsDetails

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 496 · prototype

```
void UWorldPartition::DrawRuntimeCellsDetails(UCanvas * Canvas,FVector2D & Offset)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362948)

<a id="sym-1392072"></a>

## UWorldPartition::OnCellShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 498 · prototype

```
void UWorldPartition::OnCellShown(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362944)

<a id="sym-1392073"></a>

## UWorldPartition::OnCellHidden

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 499 · prototype

```
void UWorldPartition::OnCellHidden(const UWorldPartitionRuntimeCell * InCell)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362945)

<a id="sym-1392074"></a>

## UWorldPartition::GetStreamingPerformance

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 501 · prototype

```
EWorldPartitionStreamingPerformance UWorldPartition::GetStreamingPerformance() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362949)

<a id="sym-1392075"></a>

## UWorldPartition::IsStreamingInEnabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 503 · prototype

```
bool UWorldPartition::IsStreamingInEnabled() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362950)

<a id="sym-1392076"></a>

## UWorldPartition::DisableStreamingIn

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 504 · prototype

```
void UWorldPartition::DisableStreamingIn()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362951)

<a id="sym-1392077"></a>

## UWorldPartition::EnableStreamingIn

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 505 · prototype

```
void UWorldPartition::EnableStreamingIn()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362952)

<a id="sym-1392078"></a>

## UWorldPartition::GetDataLayerManager

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 507 · prototype

```
UDataLayerManager * UWorldPartition::GetDataLayerManager() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362886)

<a id="sym-1392079"></a>

## UWorldPartition::GetResolvingDataLayerManager

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 508 · prototype

```
UDataLayerManager * UWorldPartition::GetResolvingDataLayerManager() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362887)

<a id="sym-1392080"></a>

## UWorldPartition::GetExternalDataLayerManager

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 509 · prototype

```
UExternalDataLayerManager * UWorldPartition::GetExternalDataLayerManager() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362888)

<a id="sym-1392081"></a>

## UWorldPartition::GetDataLayersLogicOperator

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 511 · function

```
EWorldPartitionDataLayersLogicOperator UWorldPartition::GetDataLayersLogicOperator() const
```

AST · строки 511–511

```
511 Возвращает DataLayersLogicOperator
```

<a id="sym-1392082"></a>

## UWorldPartition::OnCleanupLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 542 · prototype

```
void UWorldPartition::OnCleanupLevel()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362884)

<a id="sym-1392083"></a>

## UWorldPartition::GetActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 546 · function

```
UActorDescContainerInstance * UWorldPartition::GetActorDescContainerInstance() const
```

AST · строки 546–546

```
546 Возвращает ActorDescContainerInstance
```

<a id="sym-1392084"></a>

## UWorldPartition::SetContainerInstanceClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 548 · function

```
void UWorldPartition::SetContainerInstanceClass(TSubclassOf<UActorDescContainerInstance> InContainerInstanceClass)
```

AST · строки 548–552

```
550 Вызывает check(!IsInitialized())
551 Записывает в ContainerInstanceClass значение InContainerInstanceClass
```

<a id="sym-1392085"></a>

## UWorldPartition::FWorldPartitionExternalDirtyActorsTrackerReference::Store

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 620 · function

```
FWorldPartitionReference UWorldPartition::FWorldPartitionExternalDirtyActorsTrackerReference::Store(UWorldPartition * InOwner,AActor * InActor)
```

AST · строки 620–620

```
620 Возвращает FWorldPartitionReference(InOwner, InActor->GetActorGuid())
```

<a id="sym-1392086"></a>

## UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::FWorldPartitionExternalDirtyActorsTracker

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 626 · prototype

```
UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::FWorldPartitionExternalDirtyActorsTracker()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362857)

<a id="sym-1392087"></a>

## UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::FWorldPartitionExternalDirtyActorsTracker

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 627 · prototype

```
UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::FWorldPartitionExternalDirtyActorsTracker(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362858)

<a id="sym-1392088"></a>

## UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::OnRemoveNonDirtyActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 630 · prototype

```
void UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::OnRemoveNonDirtyActor(const TWeakObjectPtr<AActor> InActor,FWorldPartitionReference & InValue)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362859)

Комментарий исходника

```
~ Begin TExternalDirtyActorsTracker interface
```

<a id="sym-1392089"></a>

## UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::Tick

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 631 · prototype

```
void UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362860)

<a id="sym-1392090"></a>

## UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::SetNonDirtyTrackingDisabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 634 · function

```
void UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::SetNonDirtyTrackingDisabled(bool bInIsNonDirtyTrackingDisabled)
```

Выполняет присваивание bIsNonDirtyTrackingDisabled из bInIsNonDirtyTrackingDisabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 634–634

```
634 Записывает в bIsNonDirtyTrackingDisabled значение bInIsNonDirtyTrackingDisabled
```

<a id="sym-1392091"></a>

## UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::IsNonDirtyTrackingDisabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 635 · function

```
bool UWorldPartition::FWorldPartitionExternalDirtyActorsTracker::IsNonDirtyTrackingDisabled() const
```

AST · строки 635–635

```
635 Возвращает bIsNonDirtyTrackingDisabled
```

<a id="sym-1392092"></a>

## UWorldPartition::FDisableNonDirtyActorTrackingScope::FDisableNonDirtyActorTrackingScope

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 659 · prototype

```
UWorldPartition::FDisableNonDirtyActorTrackingScope::FDisableNonDirtyActorTrackingScope(UWorldPartition * InWorldPartition,bool bInDisableTracking)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362855)

<a id="sym-1392093"></a>

## UWorldPartition::FDisableNonDirtyActorTrackingScope::~FDisableNonDirtyActorTrackingScope

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 660 · prototype

```
UWorldPartition::FDisableNonDirtyActorTrackingScope::~FDisableNonDirtyActorTrackingScope()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362856)

<a id="sym-1392094"></a>

## UWorldPartition::AddReferencedObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 669 · prototype

```
void UWorldPartition::AddReferencedObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362996)

Комментарий исходника

```
~ Begin Verse support
```

<a id="sym-1392095"></a>

## UWorldPartition::RemoveReferencedObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 670 · prototype

```
void UWorldPartition::RemoveReferencedObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362997)

<a id="sym-1392096"></a>

## UWorldPartition::GetReferencedObjects

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 671 · function

```
const TSet<TObjectPtr<UObject>> & UWorldPartition::GetReferencedObjects() const
```

Границы Ctags · строки 671–671

```
671 Возвращает ReferencedObjects
```

<a id="sym-1392097"></a>

## UWorldPartition::OnWorldMatchStarting

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 721 · prototype

```
void UWorldPartition::OnWorldMatchStarting()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362900)

<a id="sym-1392098"></a>

## UWorldPartition::OnWorldPreBeginPlay

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 722 · prototype

```
void UWorldPartition::OnWorldPreBeginPlay()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362899)

<a id="sym-1392099"></a>

## UWorldPartition::OnStreamingStateUpdated

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 723 · prototype

```
void UWorldPartition::OnStreamingStateUpdated()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362901)

<a id="sym-1392100"></a>

## UWorldPartition::Tick

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 724 · prototype

```
void UWorldPartition::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362935)

<a id="sym-1392101"></a>

## UWorldPartition::OnPreChangeStreamingContent

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 725 · prototype

```
void UWorldPartition::OnPreChangeStreamingContent()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362902)

<a id="sym-1392102"></a>

## UWorldPartition::GetUpdateStreamingStateEpoch

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 726 · prototype

```
int32 UWorldPartition::GetUpdateStreamingStateEpoch() const
```

[Разбор связанной реализации](symbols-1363.md#sym-1362903)

<a id="sym-1392103"></a>

## UWorldPartition::RegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 729 · prototype

```
void UWorldPartition::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362896)

Комментарий исходника

```
Delegates registration
```

<a id="sym-1392104"></a>

## UWorldPartition::UnregisterDelegates

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 730 · prototype

```
void UWorldPartition::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362897)

<a id="sym-1392105"></a>

## UWorldPartition::OnLevelActorDeleted

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 733 · prototype

```
void UWorldPartition::OnLevelActorDeleted(AActor * Actor)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362894)

<a id="sym-1392106"></a>

## UWorldPartition::OnPostBugItGoCalled

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 734 · prototype

```
void UWorldPartition::OnPostBugItGoCalled(const FVector & Loc,const FRotator & Rot)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362895)

<a id="sym-1392107"></a>

## UWorldPartition::HashActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 736 · prototype

```
void UWorldPartition::HashActorDescInstance(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362926)

<a id="sym-1392108"></a>

## UWorldPartition::UnhashActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 737 · prototype

```
void UWorldPartition::UnhashActorDescInstance(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362927)

<a id="sym-1392109"></a>

## UWorldPartition::OnContentBundleRemovedContent

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 738 · prototype

```
void UWorldPartition::OnContentBundleRemovedContent(const FContentBundleEditor * ContentBundle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1392110"></a>

## UWorldPartition::GetCookPackageObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 739 · prototype

```
IWorldPartitionCookPackageObject * UWorldPartition::GetCookPackageObject(const FWorldPartitionCookPackage & PackageToCook) const
```

[Разбор связанной реализации](symbols-1362.md#sym-1361576)

<a id="sym-1392111"></a>

## UWorldPartition::HasStreamingContent

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 740 · prototype

```
bool UWorldPartition::HasStreamingContent() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363977)

<a id="sym-1392112"></a>

## UWorldPartition::CreateEditorLoaderAdapter

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 745 · function

```
UWorldPartitionEditorLoaderAdapter * UWorldPartition::CreateEditorLoaderAdapter(ArgsType &&...Args)
```

AST · строки 745–751

```
747 Объявляет — UWorldPartitionEditorLoaderAdapter* EditorLoaderAdapter = NewObject<UWorldPartitionEditorLoaderAdapter>(GetTransientPackage());
748 Вызывает EditorLoaderAdapter->SetLoaderAdapter(new T(Forward<ArgsType>(Args)...))
749 Вызывает RegisteredEditorLoaderAdapters.Add(EditorLoaderAdapter)
750 Возвращает EditorLoaderAdapter
```

<a id="sym-1392113"></a>

## UWorldPartition::ReleaseEditorLoaderAdapter

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 753 · function

```
void UWorldPartition::ReleaseEditorLoaderAdapter(UWorldPartitionEditorLoaderAdapter * EditorLoaderAdapter)
```

AST · строки 753–757

```
755 Вызывает verify(RegisteredEditorLoaderAdapters.Remove(EditorLoaderAdapter) != INDEX_NONE)
756 Вызывает EditorLoaderAdapter->Release()
```

<a id="sym-1392114"></a>

## UWorldPartition::GetRegisteredEditorLoaderAdapters

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 759 · function

```
const TSet<TObjectPtr<UWorldPartitionEditorLoaderAdapter>> & UWorldPartition::GetRegisteredEditorLoaderAdapters() const
```

Границы Ctags · строки 759–762

```
761 Возвращает RegisteredEditorLoaderAdapters
```

<a id="sym-1392115"></a>

## UWorldPartition::FRegisterWorldAssetStreamingParams::FRegisterWorldAssetStreamingParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 777 · function

```
UWorldPartition::FRegisterWorldAssetStreamingParams::FRegisterWorldAssetStreamingParams()
```

AST · строки 777–778

```
778 Пустое тело функции.
```

<a id="sym-1392116"></a>

## UWorldPartition::FRegisterWorldAssetStreamingParams::IsValid

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 790 · function

```
bool UWorldPartition::FRegisterWorldAssetStreamingParams::IsValid() const
```

AST · строки 790–793

```
792 Возвращает !WorldAssetDesc.WorldAsset.IsNull() && !WorldAssetDesc.TargetGrid.IsNone() && Guid.IsValid() && Bounds.IsValid
```

<a id="sym-1392117"></a>

## UWorldPartition::FRegisterWorldAssetStreamingParams::SetWorldAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 795 · function

```
FRegisterWorldAssetStreamingParams & UWorldPartition::FRegisterWorldAssetStreamingParams::SetWorldAsset(const TSoftObjectPtr<UWorld> & InWorldAsset,const FName & InTargetGrid)
```

Границы Ctags · строки 795–795

```
795 Записывает в WorldAssetDesc.WorldAsset значение InWorldAsset
795 Записывает в WorldAssetDesc.TargetGrid значение InTargetGrid
795 Возвращает *this
```

<a id="sym-1392118"></a>

## UWorldPartition::FRegisterWorldAssetStreamingParams::AddHLODWorldAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 796 · function

```
FRegisterWorldAssetStreamingParams & UWorldPartition::FRegisterWorldAssetStreamingParams::AddHLODWorldAsset(const TSoftObjectPtr<UWorld> & InHLODWorldAsset,const FName & InHLODTargetGrid)
```

Границы Ctags · строки 796–796

```
796 Вызывает HLODWorldAssetDescs.Add({ InHLODWorldAsset, InHLODTargetGrid })
796 Возвращает *this
```

<a id="sym-1392119"></a>

## UWorldPartition::FRegisterWorldAssetStreamingParams::RemoveAllHLODWorldAssets

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 797 · function

```
FRegisterWorldAssetStreamingParams & UWorldPartition::FRegisterWorldAssetStreamingParams::RemoveAllHLODWorldAssets()
```

Границы Ctags · строки 797–797

```
797 Вызывает HLODWorldAssetDescs.Reset()
797 Возвращает *this
```

<a id="sym-1392120"></a>

## UWorldPartition::FRegisterWorldAssetStreamingParams::SetGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 798 · function

```
FRegisterWorldAssetStreamingParams & UWorldPartition::FRegisterWorldAssetStreamingParams::SetGuid(const FGuid InGuid)
```

Границы Ctags · строки 798–798

```
798 Записывает в Guid значение InGuid
798 Возвращает *this
```

<a id="sym-1392121"></a>

## UWorldPartition::FRegisterWorldAssetStreamingParams::SetTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 799 · function

```
FRegisterWorldAssetStreamingParams & UWorldPartition::FRegisterWorldAssetStreamingParams::SetTransform(const FTransform InTransform)
```

Границы Ctags · строки 799–799

```
799 Записывает в Transform значение InTransform
799 Возвращает *this
```

<a id="sym-1392122"></a>

## UWorldPartition::FRegisterWorldAssetStreamingParams::SetBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 800 · function

```
FRegisterWorldAssetStreamingParams & UWorldPartition::FRegisterWorldAssetStreamingParams::SetBounds(const FBox & InBounds)
```

Границы Ctags · строки 800–800

```
800 Записывает в Bounds значение InBounds
800 Возвращает *this
```

<a id="sym-1392123"></a>

## UWorldPartition::FRegisterWorldAssetStreamingParams::SetPriority

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 801 · function

```
FRegisterWorldAssetStreamingParams & UWorldPartition::FRegisterWorldAssetStreamingParams::SetPriority(const int32 & InPriority)
```

Границы Ctags · строки 801–801

```
801 Записывает в Priority значение InPriority
801 Возвращает *this
```

<a id="sym-1392124"></a>

## UWorldPartition::FRegisterWorldAssetStreamingParams::SetCellInstanceSuffix

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 802 · function

```
FRegisterWorldAssetStreamingParams & UWorldPartition::FRegisterWorldAssetStreamingParams::SetCellInstanceSuffix(const FString & InCellInstanceSuffix)
```

Границы Ctags · строки 802–802

```
802 Записывает в CellInstanceSuffix значение InCellInstanceSuffix
802 Возвращает *this
```

<a id="sym-1392125"></a>

## UWorldPartition::FRegisterWorldAssetStreamingParams::SetBoundsPlacement

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 803 · function

```
FRegisterWorldAssetStreamingParams & UWorldPartition::FRegisterWorldAssetStreamingParams::SetBoundsPlacement(bool bInBoundsPlacement)
```

Границы Ctags · строки 803–803

```
803 Записывает в bBoundsPlacement значение bInBoundsPlacement
803 Возвращает *this
```

<a id="sym-1392126"></a>

## UWorldPartition::SupportsWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 806 · prototype

```
bool UWorldPartition::SupportsWorldAssetStreaming(const FName & InTargetGrid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362992)

<a id="sym-1392127"></a>

## UWorldPartition::RegisterWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 807 · prototype

```
FGuid UWorldPartition::RegisterWorldAssetStreaming(const FRegisterWorldAssetStreamingParams & InParams)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362993)

<a id="sym-1392128"></a>

## UWorldPartition::UnregisterWorldAssetStreaming

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 808 · prototype

```
bool UWorldPartition::UnregisterWorldAssetStreaming(const FGuid & InWorldAssetStreamingGuid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362994)

<a id="sym-1392129"></a>

## UWorldPartition::GetWorldAssetStreamingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 809 · prototype

```
TArray<UWorldPartitionRuntimeCell * > UWorldPartition::GetWorldAssetStreamingCells(const FGuid & InWorldAssetStreamingGuid)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362995)

<a id="sym-1392130"></a>

## UWorldPartition::GetOnScreenMessages

Source/Runtime/Engine/Public/WorldPartition/WorldPartition.h, строка 819 · prototype

```
void UWorldPartition::GetOnScreenMessages(FCoreDelegates::FSeverityMessageMap & OutMessages)
```

[Разбор связанной реализации](symbols-1363.md#sym-1362898)

<a id="sym-1392131"></a>

## GetTypeHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 16 · function

```
uint32 GetTypeHash(const FActorContainerPath & InActorContainerPath)
```

AST · строки 16–30

```
18 Если (InActorContainerPath.ContainerGuids.Num() > 0)
20   Объявляет — FGuid Guid = InActorContainerPath.ContainerGuids[0];
21   Цикл — for (int32 i = 1; i < InActorContainerPath.ContainerGuids.Num(); ++i)
23     Записывает в Guid значение FGuid::Combine(Guid, InActorContainerPath.ContainerGuids[i])
26   Возвращает GetTypeHash(Guid)
29 Возвращает 0
```

<a id="sym-1392132"></a>

## operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 32 · function

```
FArchive & operator <<(FArchive & Ar,FActorContainerPath & InActorContainerPath)
```

Границы Ctags · строки 32–36

```
34 Операция — Ar << InActorContainerPath.ContainerGuids
35 Возвращает Ar
```

<a id="sym-1392133"></a>

## FActorContainerPath::operator ==

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 38 · prototype

```
bool FActorContainerPath::operator ==(const FActorContainerPath & InOther) const
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1392134"></a>

## FActorContainerPath::operator !=

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 39 · prototype

```
bool FActorContainerPath::operator !=(const FActorContainerPath & InOther) const
```

Явное объявление · строки 39–39

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1392135"></a>

## FActorContainerID::FActorContainerID

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 47 · function

```
GENERATED_USTRUCT_BODY () FActorContainerID::FActorContainerID()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-1392136"></a>

## FActorContainerID::FActorContainerID

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 50 · function

```
FActorContainerID::FActorContainerID(const FActorContainerID & InOther)
```

AST · строки 50–52

```
51 Инициализирует — : Guid(InOther.Guid)
52 Пустое тело функции.
```

<a id="sym-1392137"></a>

## FActorContainerID::FActorContainerID

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 54 · function

```
FActorContainerID::FActorContainerID(const FActorContainerID & InParent,const FActorContainerID & InOther)
```

AST · строки 54–56

```
55 Инициализирует — : Guid(FGuid::Combine(InParent.Guid, InOther.Guid))
56 Пустое тело функции.
```

<a id="sym-1392138"></a>

## FActorContainerID::FActorContainerID

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 58 · function

```
FActorContainerID::FActorContainerID(const FActorContainerID & InParent,const FGuid & InActorGuid)
```

AST · строки 58–60

```
59 Инициализирует — : Guid(FGuid::Combine(InParent.Guid, InActorGuid))
60 Пустое тело функции.
```

<a id="sym-1392139"></a>

## FActorContainerID::FActorContainerID

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 62 · function

```
FActorContainerID::FActorContainerID(const FActorContainerID & InParent,const FActorContainerPath & InPath)
```

AST · строки 62–69

```
63 Инициализирует — : Guid(InParent.Guid)
65 Перебор — for (const FGuid& ContainerGuid : InPath.ContainerGuids)
67   Записывает в Guid значение FGuid::Combine(Guid, ContainerGuid)
```

<a id="sym-1392140"></a>

## FActorContainerID::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 71 · function

```
void FActorContainerID::operator =(const FActorContainerID & InOther)
```

Выполняет присваивание Guid из InOther.Guid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в Guid значение InOther.Guid
```

<a id="sym-1392141"></a>

## FActorContainerID::operator ==

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 76 · function

```
bool FActorContainerID::operator ==(const FActorContainerID & InOther) const
```

Результат определяет оператор == для левого операнда Guid и правого операнда InOther.Guid.

AST · строки 76–79

```
78 Возвращает Guid == InOther.Guid
```

<a id="sym-1392142"></a>

## FActorContainerID::operator !=

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 81 · function

```
bool FActorContainerID::operator !=(const FActorContainerID & InOther) const
```

Результат определяет оператор != для левого операнда Guid и правого операнда InOther.Guid.

AST · строки 81–84

```
83 Возвращает Guid != InOther.Guid
```

<a id="sym-1392143"></a>

## FActorContainerID::operator <

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 86 · function

```
bool FActorContainerID::operator <(const FActorContainerID & InOther) const
```

Результат определяет оператор < для левого операнда Guid и правого операнда InOther.Guid.

AST · строки 86–89

```
88 Возвращает Guid < InOther.Guid
```

<a id="sym-1392144"></a>

## operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 91 · function

```
FArchive & operator <<(FArchive & Ar,FActorContainerID & InActorContainer)
```

Границы Ctags · строки 91–94

```
93 Возвращает Ar << InActorContainer.Guid
```

<a id="sym-1392145"></a>

## FActorContainerID::IsMainContainer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 96 · function

```
bool FActorContainerID::IsMainContainer() const
```

AST · строки 96–99

```
98 Возвращает !Guid.IsValid()
```

<a id="sym-1392146"></a>

## FActorContainerID::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 101 · function

```
FString FActorContainerID::ToString() const
```

Возвращает результат Guid.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает Guid.ToString()
```

<a id="sym-1392147"></a>

## FActorContainerID::ToShortString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 106 · function

```
FString FActorContainerID::ToShortString() const
```

AST · строки 106–110

```
108 Объявляет — const uint64 ID = CityHash64((const char*)&Guid, sizeof(FGuid));
109 Возвращает FString::Printf(TEXT("%016llx"), ID)
```

<a id="sym-1392148"></a>

## FActorContainerID::GetActorGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 112 · function

```
FGuid FActorContainerID::GetActorGuid(const FGuid & InActorGuid) const
```

AST · строки 112–116

```
115 Возвращает Guid.IsValid() ? FGuid::Combine(Guid, InActorGuid) : InActorGuid
```

<a id="sym-1392149"></a>

## GetTypeHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 118 · function

```
uint32 GetTypeHash(const FActorContainerID & InContainerID)
```

Возвращает результат GetTypeHash с аргументами InContainerID.Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает GetTypeHash(InContainerID.Guid)
```

<a id="sym-1392150"></a>

## FActorContainerID::GetMainContainerID

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorContainerID.h, строка 123 · function

```
FActorContainerID FActorContainerID::GetMainContainerID()
```

Возвращает результат FActorContainerID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает FActorContainerID()
```

<a id="sym-1392151"></a>

## FWorldPartitionActorDescInitData::FWorldPartitionActorDescInitData

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 26 · function

```
FWorldPartitionActorDescInitData::FWorldPartitionActorDescInitData()
```

AST · строки 26–28

```
27 Инициализирует — : DataSource(TInPlaceType<TArray<uint8>>(), TArray<uint8>())
28 Пустое тело функции.
```

<a id="sym-1392152"></a>

## FWorldPartitionActorDescInitData::FWorldPartitionActorDescInitData

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 30 · function

```
FWorldPartitionActorDescInitData::FWorldPartitionActorDescInitData(FActorDescArchive * InArchive)
```

AST · строки 30–32

```
31 Инициализирует — : DataSource(TInPlaceType<FActorDescArchive*>(), InArchive)
32 Пустое тело функции.
```

<a id="sym-1392153"></a>

## FWorldPartitionActorDescInitData::GetSerializedData

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 38 · function

```
TArray<uint8> & FWorldPartitionActorDescInitData::GetSerializedData()
```

Границы Ctags · строки 38–42

```
40 Вызывает check(DataSource.IsType<TArray<uint8>>())
41 Возвращает DataSource.Get<TArray<uint8>>()
```

<a id="sym-1392154"></a>

## FWorldPartitionActorDescInitData::GetSerializedData

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 44 · function

```
const TArray<uint8> & FWorldPartitionActorDescInitData::GetSerializedData() const
```

Границы Ctags · строки 44–48

```
46 Вызывает check(DataSource.IsType<TArray<uint8>>())
47 Возвращает DataSource.Get<TArray<uint8>>()
```

<a id="sym-1392155"></a>

## FWorldPartitionActorDescInitData::GetArchive

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 50 · function

```
FActorDescArchive * FWorldPartitionActorDescInitData::GetArchive() const
```

AST · строки 50–54

```
52 Вызывает check(DataSource.IsType<FActorDescArchive*>())
53 Возвращает DataSource.Get<FActorDescArchive*>()
```

<a id="sym-1392156"></a>

## FWorldPartitionActorDescInitData::IsUsingArchive

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 56 · function

```
bool FWorldPartitionActorDescInitData::IsUsingArchive() const
```

AST · строки 56–59

```
58 Возвращает DataSource.IsType<FActorDescArchive*>()
```

<a id="sym-1392157"></a>

## FWorldPartitionActorDescInitData::SetNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 61 · function

```
FWorldPartitionActorDescInitData & FWorldPartitionActorDescInitData::SetNativeClass(UClass * InNativeClass)
```

Границы Ctags · строки 61–61

```
61 Записывает в NativeClass значение InNativeClass
61 Возвращает *this
```

<a id="sym-1392158"></a>

## FWorldPartitionActorDescInitData::SetPackageName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 62 · function

```
FWorldPartitionActorDescInitData & FWorldPartitionActorDescInitData::SetPackageName(FName InPackageName)
```

Границы Ctags · строки 62–62

```
62 Записывает в PackageName значение InPackageName
62 Возвращает *this
```

<a id="sym-1392159"></a>

## FWorldPartitionActorDescInitData::SetActorPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 63 · function

```
FWorldPartitionActorDescInitData & FWorldPartitionActorDescInitData::SetActorPath(const FSoftObjectPath & InActorPath)
```

Границы Ctags · строки 63–63

```
63 Записывает в ActorPath значение InActorPath
63 Возвращает *this
```

<a id="sym-1392160"></a>

## FWorldPartitionRelativeBounds::FWorldPartitionRelativeBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 72 · function

```
FWorldPartitionRelativeBounds::FWorldPartitionRelativeBounds()
```

AST · строки 72–74

```
73 Инициализирует — : bIsValid(false)
74 Пустое тело функции.
```

<a id="sym-1392161"></a>

## FWorldPartitionRelativeBounds::FWorldPartitionRelativeBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 76 · function

```
FWorldPartitionRelativeBounds::FWorldPartitionRelativeBounds(EForceInit ForceInit)
```

AST · строки 76–81

```
77 Инициализирует — : Center(ForceInit) , Rotation(ForceInit) , Extents(ForceInit) , bIsValid(false)
81 Пустое тело функции.
```

<a id="sym-1392162"></a>

## FWorldPartitionRelativeBounds::FWorldPartitionRelativeBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 83 · function

```
FWorldPartitionRelativeBounds::FWorldPartitionRelativeBounds(const FVector & InCenter,const FQuat & InRotation,const FVector & InExtents)
```

AST · строки 83–88

```
84 Инициализирует — : Center(InCenter) , Rotation(InRotation) , Extents(InExtents) , bIsValid(true)
88 Пустое тело функции.
```

<a id="sym-1392163"></a>

## FWorldPartitionRelativeBounds::FWorldPartitionRelativeBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 90 · function

```
FWorldPartitionRelativeBounds::FWorldPartitionRelativeBounds(const FBox & InBox)
```

AST · строки 90–99

```
91 Инициализирует — : FWorldPartitionRelativeBounds(ForceInit)
93 Если (InBox.IsValid)
95   Вызывает InBox.GetCenterAndExtents(Center, Extents)
96   Записывает в Rotation значение FQuat::Identity
97   Записывает в bIsValid значение true
```

<a id="sym-1392164"></a>

## FWorldPartitionRelativeBounds::Equals

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 101 · function

```
bool FWorldPartitionRelativeBounds::Equals(const FWorldPartitionRelativeBounds & Other,double Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 101–105

```
103 Возвращает (!bIsValid && !Other.bIsValid) || ((bIsValid && Other.bIsValid) && Center.Equals(Other.Center, Tolerance) && Rotation.Equals(Other.Rotation, Tolerance) && Extents.Equals(Other.Extents, Tolerance))
```

<a id="sym-1392165"></a>

## FWorldPartitionRelativeBounds::IsValid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 107 · function

```
bool FWorldPartitionRelativeBounds::IsValid() const
```

AST · строки 107–110

```
109 Возвращает bIsValid
```

<a id="sym-1392166"></a>

## FWorldPartitionRelativeBounds::ToAABB

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 112 · function

```
FBox FWorldPartitionRelativeBounds::ToAABB() const
```

AST · строки 112–133

```
114 Объявляет — FBox Result(ForceInit);
116 Если (bIsValid)
118   Объявляет — double X = Extents.X;
119   Объявляет — double Y = Extents.Y;
120   Объявляет — double Z = Extents.Z;
122   Обновляет Result операцией += с Rotation * FVector(-X, -Y, -Z) + Center
123   Обновляет Result операцией += с Rotation * FVector( X, -Y, -Z) + Center
124   Обновляет Result операцией += с Rotation * FVector(-X, Y, -Z) + Center
125   Обновляет Result операцией += с Rotation * FVector( X, Y, -Z) + Center
126   Обновляет Result операцией += с Rotation * FVector(-X, -Y, Z) + Center
127   Обновляет Result операцией += с Rotation * FVector( X, -Y, Z) + Center
128   Обновляет Result операцией += с Rotation * FVector(-X, Y, Z) + Center
129   Обновляет Result операцией += с Rotation * FVector( X, Y, Z) + Center
132 Возвращает Result
```

<a id="sym-1392167"></a>

## FWorldPartitionRelativeBounds::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 135 · function

```
FString FWorldPartitionRelativeBounds::ToString() const
```

AST · строки 135–138

```
137 Возвращает FString::Printf(TEXT("IsValid=%s, Center=(%s), Rotation=(%s), Extents=(%s)"), bIsValid ? TEXT("true") : TEXT("false"), *Center.ToString(), *Rotation.Euler().ToString(), *Extents.ToString())
```

<a id="sym-1392168"></a>

## operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 140 · function

```
FArchive & operator <<(FArchive & Ar,FWorldPartitionRelativeBounds & Bounds)
```

Границы Ctags · строки 140–143

```
142 Возвращает Ar << Bounds.Center << Bounds.Rotation << Bounds.Extents << Bounds.bIsValid
```

<a id="sym-1392169"></a>

## FWorldPartitionRelativeBounds::TransformBy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 145 · function

```
FWorldPartitionRelativeBounds FWorldPartitionRelativeBounds::TransformBy(const FTransform & Transform) const
```

AST · строки 145–159

```
147 Если (!bIsValid)
149   Возвращает FWorldPartitionRelativeBounds(ForceInit)
152 Объявляет — FWorldPartitionRelativeBounds NewBounds;
153 Записывает в NewBounds.Center значение Transform.TransformPosition(Center)
154 Записывает в NewBounds.Rotation значение Transform.GetRotation() * Rotation
155 Записывает в NewBounds.Extents значение Extents * Transform.GetScale3D()
156 Записывает в NewBounds.bIsValid значение true
158 Возвращает NewBounds
```

<a id="sym-1392170"></a>

## FWorldPartitionRelativeBounds::InverseTransformBy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 161 · function

```
FWorldPartitionRelativeBounds FWorldPartitionRelativeBounds::InverseTransformBy(const FTransform & Transform) const
```

AST · строки 161–175

```
163 Если (!bIsValid)
165   Возвращает FWorldPartitionRelativeBounds(ForceInit)
168 Объявляет — FWorldPartitionRelativeBounds NewBounds;
169 Записывает в NewBounds.Center значение Transform.InverseTransformPosition(Center)
170 Записывает в NewBounds.Rotation значение Transform.GetRotation().Inverse() * Rotation
171 Записывает в NewBounds.Extents значение Extents * FTransform::GetSafeScaleReciprocal(Transform.GetScale3D())
172 Записывает в NewBounds.bIsValid значение true
174 Возвращает NewBounds
```

<a id="sym-1392171"></a>

## FWorldPartitionAssetDataPatcher::~FWorldPartitionAssetDataPatcher

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 186 · prototype

```
FWorldPartitionAssetDataPatcher::~FWorldPartitionAssetDataPatcher()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1392172"></a>

## FWorldPartitionAssetDataPatcher::DoPatch

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 187 · prototype

```
bool FWorldPartitionAssetDataPatcher::DoPatch(FString & InOutString)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392173"></a>

## FWorldPartitionAssetDataPatcher::DoPatch

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 188 · prototype

```
bool FWorldPartitionAssetDataPatcher::DoPatch(FName & InOutName)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392174"></a>

## FWorldPartitionAssetDataPatcher::DoPatch

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 189 · prototype

```
bool FWorldPartitionAssetDataPatcher::DoPatch(FSoftObjectPath & InOutSoft)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392175"></a>

## FWorldPartitionAssetDataPatcher::DoPatch

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 190 · prototype

```
bool FWorldPartitionAssetDataPatcher::DoPatch(FTopLevelAssetPath & InOutPath)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392176"></a>

## CompareUnsortedArrays

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 207 · function

```
bool CompareUnsortedArrays(const TArray<T> & Array1,const TArray<T> & Array2,F Func)
```

AST · строки 207–218

```
209 Если (Array1.Num() == Array2.Num())
211   Объявляет — TArray<T> SortedArray1(Array1);
212   Объявляет — TArray<T> SortedArray2(Array2);
213   Вызывает SortedArray1.Sort(Func)
214   Вызывает SortedArray2.Sort(Func)
215   Возвращает SortedArray1 == SortedArray2
217 Возвращает false
```

<a id="sym-1392177"></a>

## CompareUnsortedArrays

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 221 · function

```
bool CompareUnsortedArrays(const TArray<T> & Array1,const TArray<T> & Array2)
```

AST · строки 221–224

```
223 Возвращает CompareUnsortedArrays(Array1, Array2, [](const T& A, const T& B) { return A < B; })
```

<a id="sym-1392178"></a>

## CompareUnsortedArrays::__anon4a33d30c0102

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 223 · function

```
CompareUnsortedArrays::__anon4a33d30c0102(const T& A, const T& B)
```

Лямбда AST · строки 223–223

```
223 Захват лямбды — []
223 Возвращает A < B
```

<a id="sym-1392179"></a>

## CompareUnsortedArrays

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 227 · function

```
bool CompareUnsortedArrays(const TArray<FName> & Array1,const TArray<FName> & Array2)
```

AST · строки 227–230

```
229 Возвращает CompareUnsortedArrays(Array1, Array2, [](const FName& A, const FName& B) { return A.LexicalLess(B); })
```

<a id="sym-1392180"></a>

## CompareUnsortedArrays::__anon4a33d30c0202

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 229 · function

```
CompareUnsortedArrays::__anon4a33d30c0202(const FName& A, const FName& B)
```

Лямбда AST · строки 229–229

```
229 Захват лямбды — []
229 Возвращает A.LexicalLess(B)
```

<a id="sym-1392181"></a>

## operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 242 · function

```
FArchive & operator <<(FArchive & Ar,FWorldPartitionComponentDescInitData & ComponentDescInitData)
```

Границы Ctags · строки 242–245

```
244 Возвращает Ar << ComponentDescInitData.Type << ComponentDescInitData.Name
```

<a id="sym-1392182"></a>

## FWorldPartitionComponentDesc::~FWorldPartitionComponentDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 256 · prototype

```
FWorldPartitionComponentDesc::~FWorldPartitionComponentDesc()
```

Явное объявление · строки 256–256

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1392183"></a>

## FWorldPartitionComponentDesc::GetSizeOf

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 258 · prototype

```
uint32 FWorldPartitionComponentDesc::GetSizeOf() const
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392184"></a>

## FWorldPartitionComponentDesc::Init

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 259 · prototype

```
void FWorldPartitionComponentDesc::Init(const UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-1363.md#sym-1363000)

<a id="sym-1392185"></a>

## FWorldPartitionComponentDesc::Serialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 260 · prototype

```
void FWorldPartitionComponentDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363001)

<a id="sym-1392186"></a>

## FWorldPartitionComponentDesc::GetBaseClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 262 · function

```
FTopLevelAssetPath FWorldPartitionComponentDesc::GetBaseClass() const
```

AST · строки 262–262

```
262 Возвращает BaseClass
```

<a id="sym-1392187"></a>

## FWorldPartitionComponentDesc::GetNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 263 · function

```
FTopLevelAssetPath FWorldPartitionComponentDesc::GetNativeClass() const
```

AST · строки 263–263

```
263 Возвращает NativeClass
```

<a id="sym-1392188"></a>

## FWorldPartitionComponentDesc::GetComponentNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 264 · function

```
UClass * FWorldPartitionComponentDesc::GetComponentNativeClass() const
```

AST · строки 264–264

```
264 Возвращает ComponentNativeClass
```

<a id="sym-1392189"></a>

## FWorldPartitionComponentDesc::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 266 · function

```
FString FWorldPartitionComponentDesc::ToString() const
```

AST · строки 266–269

```
268 Возвращает FString::Printf(TEXT("BaseClass=%s, NativeClass=%s, ComponentName=%s"), *BaseClass.ToString(), *NativeClass.ToString(), *ComponentName.ToString())
```

<a id="sym-1392190"></a>

## FWorldPartitionComponentDesc::FWorldPartitionComponentDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 272 · prototype

```
FWorldPartitionComponentDesc::FWorldPartitionComponentDesc()
```

[Разбор связанной реализации](symbols-1363.md#sym-1362999)

<a id="sym-1392191"></a>

## FWorldPartitionActorDesc::~FWorldPartitionActorDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 306 · prototype

```
FWorldPartitionActorDesc::~FWorldPartitionActorDesc()
```

Явное объявление · строки 306–306

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1392192"></a>

## FWorldPartitionActorDesc::GetGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 308 · function

```
const FGuid & FWorldPartitionActorDesc::GetGuid() const
```

Границы Ctags · строки 308–308

```
308 Возвращает Guid
```

<a id="sym-1392193"></a>

## FWorldPartitionActorDesc::GetBaseClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 310 · function

```
FTopLevelAssetPath FWorldPartitionActorDesc::GetBaseClass() const
```

AST · строки 310–310

```
310 Возвращает BaseClass
```

<a id="sym-1392194"></a>

## FWorldPartitionActorDesc::GetNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 311 · function

```
FTopLevelAssetPath FWorldPartitionActorDesc::GetNativeClass() const
```

AST · строки 311–311

```
311 Возвращает NativeClass
```

<a id="sym-1392195"></a>

## FWorldPartitionActorDesc::GetActorNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 312 · function

```
UClass * FWorldPartitionActorDesc::GetActorNativeClass() const
```

AST · строки 312–312

```
312 Возвращает ActorNativeClass
```

<a id="sym-1392196"></a>

## FWorldPartitionActorDesc::GetRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 314 · function

```
FName FWorldPartitionActorDesc::GetRuntimeGrid() const
```

AST · строки 314–314

```
314 Возвращает RuntimeGrid
```

<a id="sym-1392197"></a>

## FWorldPartitionActorDesc::GetIsSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 315 · function

```
bool FWorldPartitionActorDesc::GetIsSpatiallyLoaded() const
```

Выбирает возвращаемое выражение по условию RuntimeBounds.IsValid. При истинном условии вычисляется bIsSpatiallyLoaded, при ложном — false.

AST · строки 315–315

```
315 Возвращает RuntimeBounds.IsValid ? bIsSpatiallyLoaded : false
```

<a id="sym-1392198"></a>

## FWorldPartitionActorDesc::GetIsSpatiallyLoadedRaw

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 316 · function

```
bool FWorldPartitionActorDesc::GetIsSpatiallyLoadedRaw() const
```

AST · строки 316–316

```
316 Возвращает bIsSpatiallyLoaded
```

<a id="sym-1392199"></a>

## FWorldPartitionActorDesc::GetActorIsEditorOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 317 · function

```
bool FWorldPartitionActorDesc::GetActorIsEditorOnly() const
```

AST · строки 317–317

```
317 Возвращает bActorIsEditorOnly
```

<a id="sym-1392200"></a>

## FWorldPartitionActorDesc::GetActorIsEditorOnlyLoadedInPIE

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 318 · prototype

```
bool FWorldPartitionActorDesc::GetActorIsEditorOnlyLoadedInPIE() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363013)

<a id="sym-1392201"></a>

## FWorldPartitionActorDesc::GetActorIsRuntimeOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 319 · function

```
bool FWorldPartitionActorDesc::GetActorIsRuntimeOnly() const
```

AST · строки 319–319

```
319 Возвращает bActorIsRuntimeOnly
```

<a id="sym-1392202"></a>

## FWorldPartitionActorDesc::GetActorIsHLODRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 321 · function

```
bool FWorldPartitionActorDesc::GetActorIsHLODRelevant() const
```

AST · строки 321–321

```
321 Возвращает bActorIsHLODRelevant
```

<a id="sym-1392203"></a>

## FWorldPartitionActorDesc::GetHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 322 · function

```
FSoftObjectPath FWorldPartitionActorDesc::GetHLODLayer() const
```

AST · строки 322–322

```
322 Возвращает HLODLayer
```

<a id="sym-1392204"></a>

## FWorldPartitionActorDesc::GetDataLayers

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 323 · prototype

```
TArray<FName> FWorldPartitionActorDesc::GetDataLayers(bool bIncludeExternalDataLayer=true) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363014)

<a id="sym-1392205"></a>

## FWorldPartitionActorDesc::GetNonExternalDataLayers

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 324 · function

```
const TArray<FName> & FWorldPartitionActorDesc::GetNonExternalDataLayers() const
```

Границы Ctags · строки 324–324

```
324 Возвращает DataLayers
```

<a id="sym-1392206"></a>

## FWorldPartitionActorDesc::GetExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 325 · prototype

```
FName FWorldPartitionActorDesc::GetExternalDataLayer() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363015)

<a id="sym-1392207"></a>

## FWorldPartitionActorDesc::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 326 · function

```
const FSoftObjectPath & FWorldPartitionActorDesc::GetExternalDataLayerAsset() const
```

Границы Ctags · строки 326–326

```
326 Возвращает ExternalDataLayerAsset
```

<a id="sym-1392208"></a>

## FWorldPartitionActorDesc::GetTags

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 328 · function

```
const TArray<FName> & FWorldPartitionActorDesc::GetTags() const
```

Границы Ctags · строки 328–328

```
328 Возвращает Tags
```

<a id="sym-1392209"></a>

## FWorldPartitionActorDesc::GetActorPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 330 · function

```
FName FWorldPartitionActorDesc::GetActorPackage() const
```

AST · строки 330–330

```
330 Возвращает ActorPackage
```

<a id="sym-1392210"></a>

## FWorldPartitionActorDesc::GetActorSoftPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 331 · function

```
FSoftObjectPath FWorldPartitionActorDesc::GetActorSoftPath() const
```

AST · строки 331–331

```
331 Возвращает ActorPath
```

<a id="sym-1392211"></a>

## FWorldPartitionActorDesc::GetActorLabel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 332 · function

```
FName FWorldPartitionActorDesc::GetActorLabel() const
```

AST · строки 332–332

```
332 Возвращает ActorLabel
```

<a id="sym-1392212"></a>

## FWorldPartitionActorDesc::GetFolderPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 333 · function

```
FName FWorldPartitionActorDesc::GetFolderPath() const
```

AST · строки 333–333

```
333 Возвращает FolderPath
```

<a id="sym-1392213"></a>

## FWorldPartitionActorDesc::GetFolderGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 334 · function

```
const FGuid & FWorldPartitionActorDesc::GetFolderGuid() const
```

Границы Ctags · строки 334–334

```
334 Возвращает FolderGuid
```

<a id="sym-1392214"></a>

## FWorldPartitionActorDesc::GetActorTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 335 · function

```
const FTransform & FWorldPartitionActorDesc::GetActorTransform() const
```

Границы Ctags · строки 335–335

```
335 Возвращает ActorTransform
```

<a id="sym-1392215"></a>

## FWorldPartitionActorDesc::GetActorTransformRelative

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 336 · function

```
const FTransform & FWorldPartitionActorDesc::GetActorTransformRelative() const
```

Границы Ctags · строки 336–336

```
336 Возвращает ActorTransformRelative
```

<a id="sym-1392216"></a>

## FWorldPartitionActorDesc::GetEditorBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 338 · prototype

```
FBox FWorldPartitionActorDesc::GetEditorBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363026)

<a id="sym-1392217"></a>

## FWorldPartitionActorDesc::GetRuntimeBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 339 · prototype

```
FBox FWorldPartitionActorDesc::GetRuntimeBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363027)

<a id="sym-1392218"></a>

## FWorldPartitionActorDesc::GetParentActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 341 · function

```
const FGuid & FWorldPartitionActorDesc::GetParentActor() const
```

Границы Ctags · строки 341–341

```
341 Возвращает ParentActor
```

<a id="sym-1392219"></a>

## FWorldPartitionActorDesc::IsUsingDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 344 · function

```
bool FWorldPartitionActorDesc::IsUsingDataLayerAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 344–344

```
344 Возвращает true
```

<a id="sym-1392220"></a>

## FWorldPartitionActorDesc::AddProperty

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 346 · function

```
void FWorldPartitionActorDesc::AddProperty(FName PropertyName,FName PropertyValue=NAME_None)
```

Передаёт управление Properties.AddProperty с аргументами PropertyName, PropertyValue. Сам вызов записан как отдельная инструкция.

AST · строки 346–346

```
346 Вызывает Properties.AddProperty(PropertyName, PropertyValue)
```

<a id="sym-1392221"></a>

## FWorldPartitionActorDesc::GetProperty

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 347 · function

```
bool FWorldPartitionActorDesc::GetProperty(FName PropertyName,FName * PropertyValue) const
```

Возвращает результат Properties.GetProperty с аргументами PropertyName, PropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает Properties.GetProperty(PropertyName, PropertyValue)
```

<a id="sym-1392222"></a>

## FWorldPartitionActorDesc::HasProperty

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 348 · function

```
bool FWorldPartitionActorDesc::HasProperty(FName PropertyName) const
```

Возвращает результат Properties.HasProperty с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–348

```
348 Возвращает Properties.HasProperty(PropertyName)
```

<a id="sym-1392223"></a>

## FWorldPartitionActorDesc::GetComponentDescs

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 349 · function

```
const TArray<TUniquePtr<FWorldPartitionComponentDesc>> & FWorldPartitionActorDesc::GetComponentDescs() const
```

Границы Ctags · строки 349–349

```
349 Возвращает ComponentDescs
```

<a id="sym-1392224"></a>

## FWorldPartitionActorDesc::GetActorName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 351 · prototype

```
FName FWorldPartitionActorDesc::GetActorName() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363030)

<a id="sym-1392225"></a>

## FWorldPartitionActorDesc::GetActorLabelOrName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 352 · prototype

```
FName FWorldPartitionActorDesc::GetActorLabelOrName() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363034)

<a id="sym-1392226"></a>

## FWorldPartitionActorDesc::GetDisplayClassName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 353 · prototype

```
FName FWorldPartitionActorDesc::GetDisplayClassName() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363035)

<a id="sym-1392227"></a>

## FWorldPartitionActorDesc::GetActorNameString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 356 · prototype

```
const FString & FWorldPartitionActorDesc::GetActorNameString() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363031)

Комментарий исходника

```
Faster accessors for names as strings
```

<a id="sym-1392228"></a>

## FWorldPartitionActorDesc::GetActorLabelString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 357 · prototype

```
const FString & FWorldPartitionActorDesc::GetActorLabelString() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363032)

<a id="sym-1392229"></a>

## FWorldPartitionActorDesc::GetDisplayClassNameString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 358 · prototype

```
const FString & FWorldPartitionActorDesc::GetDisplayClassNameString() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363033)

<a id="sym-1392230"></a>

## FWorldPartitionActorDesc::IsDefaultActorDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 360 · function

```
bool FWorldPartitionActorDesc::IsDefaultActorDesc() const
```

AST · строки 360–360

```
360 Возвращает bIsDefaultActorDesc
```

<a id="sym-1392231"></a>

## FWorldPartitionActorDesc::IsChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 362 · function

```
bool FWorldPartitionActorDesc::IsChildContainerInstance() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 362–362

```
362 Возвращает false
```

<a id="sym-1392232"></a>

## FWorldPartitionActorDesc::GetChildContainerPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 363 · function

```
FName FWorldPartitionActorDesc::GetChildContainerPackage() const
```

AST · строки 363–363

```
363 Возвращает NAME_None
```

<a id="sym-1392233"></a>

## FWorldPartitionActorDesc::GetChildContainerName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 364 · function

```
FString FWorldPartitionActorDesc::GetChildContainerName() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–364

```
364 Возвращает FString()
```

<a id="sym-1392234"></a>

## FWorldPartitionActorDesc::GetChildContainerFilterType

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 365 · function

```
EWorldPartitionActorFilterType FWorldPartitionActorDesc::GetChildContainerFilterType() const
```

AST · строки 365–365

```
365 Возвращает EWorldPartitionActorFilterType::None
```

<a id="sym-1392235"></a>

## FWorldPartitionActorDesc::GetChildContainerFilter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 366 · function

```
const FWorldPartitionActorFilter * FWorldPartitionActorDesc::GetChildContainerFilter() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 366–366

```
366 Возвращает nullptr
```

<a id="sym-1392236"></a>

## FWorldPartitionActorDesc::GetChildContainer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 367 · function

```
UActorDescContainer * FWorldPartitionActorDesc::GetChildContainer() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 367–367

```
367 Возвращает nullptr
```

<a id="sym-1392237"></a>

## FWorldPartitionActorDesc::GetContentBundleGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 369 · prototype

```
FGuid FWorldPartitionActorDesc::GetContentBundleGuid() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363037)

<a id="sym-1392238"></a>

## FWorldPartitionActorDesc::GetSceneOutlinerParent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 371 · function

```
const FGuid & FWorldPartitionActorDesc::GetSceneOutlinerParent() const
```

Возвращает результат GetParentActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 371–371

```
371 Возвращает GetParentActor()
```

<a id="sym-1392239"></a>

## FWorldPartitionActorDesc::IsResaveNeeded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 372 · function

```
bool FWorldPartitionActorDesc::IsResaveNeeded() const
```

AST · строки 372–372

```
372 Возвращает bIsSpatiallyLoaded && !RuntimeBounds.IsValid
```

<a id="sym-1392240"></a>

## FWorldPartitionActorDesc::CheckForErrors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 374 · prototype

```
void FWorldPartitionActorDesc::CheckForErrors(const IWorldPartitionActorDescInstanceView * InActorDescView,IStreamingGenerationErrorHandler * ErrorHandler) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363038)

<a id="sym-1392241"></a>

## FWorldPartitionActorDesc::operator ==

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 376 · function

```
bool FWorldPartitionActorDesc::operator ==(const FWorldPartitionActorDesc & Other) const
```

Результат определяет оператор == для левого операнда Guid и правого операнда Other.Guid.

AST · строки 376–379

```
378 Возвращает Guid == Other.Guid
```

<a id="sym-1392242"></a>

## GetTypeHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 381 · function

```
uint32 GetTypeHash(const FWorldPartitionActorDesc & Key)
```

Возвращает результат GetTypeHash с аргументами Key.Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает GetTypeHash(Key.Guid)
```

<a id="sym-1392243"></a>

## FWorldPartitionActorDesc::SetIsSpatiallyLoadedRaw

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 388 · function

```
void FWorldPartitionActorDesc::SetIsSpatiallyLoadedRaw(bool bNewIsSpatiallyLoaded)
```

Выполняет присваивание bIsSpatiallyLoaded из bNewIsSpatiallyLoaded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 388–388

```
388 Записывает в bIsSpatiallyLoaded значение bNewIsSpatiallyLoaded
```

<a id="sym-1392244"></a>

## FWorldPartitionActorDesc::GetReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 392 · function

```
const TArray<FGuid> & FWorldPartitionActorDesc::GetReferences() const
```

Границы Ctags · строки 392–395

```
394 Возвращает References
```

<a id="sym-1392245"></a>

## FWorldPartitionActorDesc::GetEditorOnlyReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 397 · function

```
const TArray<FGuid> & FWorldPartitionActorDesc::GetEditorOnlyReferences() const
```

Границы Ctags · строки 397–400

```
399 Возвращает EditorOnlyReferences
```

<a id="sym-1392246"></a>

## FWorldPartitionActorDesc::IsEditorOnlyReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 402 · function

```
bool FWorldPartitionActorDesc::IsEditorOnlyReference(const FGuid & ReferenceGuid) const
```

Возвращает результат EditorOnlyReferences.Contains с аргументами ReferenceGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает EditorOnlyReferences.Contains(ReferenceGuid)
```

<a id="sym-1392247"></a>

## FWorldPartitionActorDesc::GetContainer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 407 · function

```
UActorDescContainer * FWorldPartitionActorDesc::GetContainer() const
```

AST · строки 407–410

```
409 Возвращает Container
```

<a id="sym-1392248"></a>

## FWorldPartitionActorDesc::SetContainer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 412 · function

```
void FWorldPartitionActorDesc::SetContainer(UActorDescContainer * InContainer)
```

AST · строки 412–416

```
414 Вызывает check(!Container || !InContainer)
415 Записывает в Container значение InContainer
```

<a id="sym-1392249"></a>

## FWorldPartitionActorDesc::UpdateActorToWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 418 · prototype

```
void FWorldPartitionActorDesc::UpdateActorToWorld(FTransform * InParentTransform=nullptr)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363043)

<a id="sym-1392250"></a>

## FWorldPartitionActorDesc::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 429 · prototype

```
FString FWorldPartitionActorDesc::ToString(EToStringMode Mode=EToStringMode::Compact) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363018)

<a id="sym-1392251"></a>

## FWorldPartitionActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 431 · prototype

```
void FWorldPartitionActorDesc::Init(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363003)

<a id="sym-1392252"></a>

## FWorldPartitionActorDesc::Init

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 432 · prototype

```
void FWorldPartitionActorDesc::Init(const FWorldPartitionActorDescInitData & DescData)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363007)

<a id="sym-1392253"></a>

## FWorldPartitionActorDesc::Patch

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 434 · prototype

```
void FWorldPartitionActorDesc::Patch(const FWorldPartitionActorDescInitData & DescData,TArray<uint8> & OutData,FWorldPartitionAssetDataPatcher * InAssetDataPatcher)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363009)

<a id="sym-1392254"></a>

## FWorldPartitionActorDesc::Equals

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 436 · prototype

```
bool FWorldPartitionActorDesc::Equals(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363010)

<a id="sym-1392255"></a>

## FWorldPartitionActorDesc::HasStandaloneHLOD

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 438 · function

```
bool FWorldPartitionActorDesc::HasStandaloneHLOD() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 438–438

```
438 Возвращает false
```

<a id="sym-1392256"></a>

## FWorldPartitionActorDesc::ShouldResave

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 444 · prototype

```
bool FWorldPartitionActorDesc::ShouldResave(const FWorldPartitionActorDesc * Other) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363011)

Комментарий исходника

```
Returns true if resaving this actor will have an impact on streaming generation. Before class descriptors, properties changed on a Blueprint 
that would affect streaming generation weren't taken into account until the actors affected by the change were resaved.
```

<a id="sym-1392257"></a>

## FWorldPartitionActorDesc::SerializeTo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 446 · prototype

```
void FWorldPartitionActorDesc::SerializeTo(TArray<uint8> & OutData,FWorldPartitionActorDesc * BaseDesc=nullptr) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363012)

<a id="sym-1392258"></a>

## FWorldPartitionActorDesc::RegisterActorDescDeprecator

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 449 · prototype

```
void FWorldPartitionActorDesc::RegisterActorDescDeprecator(TSubclassOf<AActor> ActorClass,const FActorDescDeprecator & Deprecator)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363017)

<a id="sym-1392259"></a>

## FWorldPartitionActorDesc::IsMainWorldOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 451 · prototype

```
bool FWorldPartitionActorDesc::IsMainWorldOnly() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363039)

<a id="sym-1392260"></a>

## FWorldPartitionActorDesc::IsListedInSceneOutliner

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 452 · prototype

```
bool FWorldPartitionActorDesc::IsListedInSceneOutliner() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363040)

<a id="sym-1392261"></a>

## FWorldPartitionActorDesc::InitTransientProperties

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 455 · prototype

```
void FWorldPartitionActorDesc::InitTransientProperties(const FWorldPartitionActorDescInitData & DescData)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363006)

<a id="sym-1392262"></a>

## FWorldPartitionActorDesc::GetChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 456 · function

```
bool FWorldPartitionActorDesc::GetChildContainerInstance(const FWorldPartitionActorDescInstance * InActorDescInstance,FContainerInstance & OutContainerInstance) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 456–456

```
456 Возвращает false
```

<a id="sym-1392263"></a>

## FWorldPartitionActorDesc::CreateChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 457 · function

```
UActorDescContainerInstance * FWorldPartitionActorDesc::CreateChildContainerInstance(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 457–457

```
457 Возвращает nullptr
```

<a id="sym-1392264"></a>

## FWorldPartitionActorDesc::GetLoadedChildWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 458 · function

```
UWorldPartition * FWorldPartitionActorDesc::GetLoadedChildWorldPartition(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 458–458

```
458 Возвращает nullptr
```

<a id="sym-1392265"></a>

## FWorldPartitionActorDesc::IsRuntimeRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 459 · prototype

```
bool FWorldPartitionActorDesc::IsRuntimeRelevant(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363042)

<a id="sym-1392266"></a>

## FWorldPartitionActorDesc::IsEditorRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 460 · prototype

```
bool FWorldPartitionActorDesc::IsEditorRelevant(const FWorldPartitionActorDescInstance * InActorDescInstance) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363041)

<a id="sym-1392267"></a>

## FWorldPartitionActorDesc::FWorldPartitionActorDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 462 · prototype

```
FWorldPartitionActorDesc::FWorldPartitionActorDesc()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363002)

<a id="sym-1392268"></a>

## FWorldPartitionActorDesc::TransferFrom

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 464 · prototype

```
void FWorldPartitionActorDesc::TransferFrom(const FWorldPartitionActorDesc * From)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363016)

<a id="sym-1392269"></a>

## FWorldPartitionActorDesc::TransferWorldData

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 466 · function

```
void FWorldPartitionActorDesc::TransferWorldData(const FWorldPartitionActorDesc * From)
```

AST · строки 466–477

```
468 Записывает в ActorTransform значение From->ActorTransform
469 Записывает в RuntimeBounds значение From->RuntimeBounds
470 Записывает в EditorBounds значение From->EditorBounds
473 Записывает в ActorTransformRelative значение From->ActorTransformRelative
474 Записывает в RuntimeBoundsRelative значение From->RuntimeBoundsRelative
475 Записывает в EditorBoundsRelative значение From->EditorBoundsRelative
476 Записывает в bHasValidRelativeBounds значение From->bHasValidRelativeBounds
```

<a id="sym-1392270"></a>

## FWorldPartitionActorDesc::GetSizeOf

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 479 · function

```
uint32 FWorldPartitionActorDesc::GetSizeOf() const
```

Возвращает результат sizeof с аргументами FWorldPartitionActorDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–479

```
479 Возвращает sizeof(FWorldPartitionActorDesc)
```

<a id="sym-1392271"></a>

## FWorldPartitionActorDesc::Serialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 481 · prototype

```
void FWorldPartitionActorDesc::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363024)

<a id="sym-1392272"></a>

## FWorldPartitionActorDesc::SetEditorBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 483 · prototype

```
void FWorldPartitionActorDesc::SetEditorBounds(const FBox & InEditorBounds)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363028)

<a id="sym-1392273"></a>

## FWorldPartitionActorDesc::SetRuntimeBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 484 · prototype

```
void FWorldPartitionActorDesc::SetRuntimeBounds(const FBox & InRuntimeBounds)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363029)

<a id="sym-1392274"></a>

## FWorldPartitionActorDesc::FixupStreamingBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 534 · prototype

```
void FWorldPartitionActorDesc::FixupStreamingBounds()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363044)

<a id="sym-1392275"></a>

## FWorldPartitionActorDescStringBuilder::FWorldPartitionActorDescStringBuilder

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 543 · prototype

```
FWorldPartitionActorDescStringBuilder::FWorldPartitionActorDescStringBuilder(FWorldPartitionActorDesc::EToStringMode InMode)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363045)

<a id="sym-1392276"></a>

## FWorldPartitionActorDescStringBuilder::AppendFromString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 544 · prototype

```
void FWorldPartitionActorDescStringBuilder::AppendFromString(const TCHAR * Name,const FString & Value,bool bUseLineStart=true)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363046)

<a id="sym-1392277"></a>

## FWorldPartitionActorDescStringBuilder::AppendFromBool

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 545 · prototype

```
void FWorldPartitionActorDescStringBuilder::AppendFromBool(const TCHAR * Name,bool bValue,bool bUseLineStart=true)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363047)

<a id="sym-1392278"></a>

## FWorldPartitionActorDescStringBuilder::AppendToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 548 · function

```
void FWorldPartitionActorDescStringBuilder::AppendToString(const TCHAR * Name,const Type & Value,bool bUseLineStart=true)
```

AST · строки 548–569

```
550 Если (std::is_same_v<Type, FBox>)
552   Если (!Value.IsValid)
554     Вызывает AppendPair(Name, TEXT("IsValid=false"), bUseLineStart)
555     Завершает вызов без значения
559 Если (std::is_same_v<Type, FWorldPartitionRelativeBounds>)
561   Если (!Value.IsValid())
563     Вызывает AppendPair(Name, TEXT("IsValid=false"), bUseLineStart)
564     Завершает вызов без значения
568 Вызывает AppendFromString(Name, Value.ToString(), bUseLineStart)
```

<a id="sym-1392279"></a>

## FWorldPartitionActorDescStringBuilder::AppendPair

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDesc.h, строка 572 · prototype

```
void FWorldPartitionActorDescStringBuilder::AppendPair(const TCHAR * Name,const TCHAR * Value,bool bUseLineStart)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363048)

<a id="sym-1392280"></a>

## FActorDescArchive::FActorDescArchive

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 17 · prototype

```
FActorDescArchive::FActorDescArchive(FArchive & InArchive,FWorldPartitionActorDesc * InActorDesc,const FWorldPartitionActorDesc * InBaseActorDesc=nullptr)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363049)

<a id="sym-1392281"></a>

## FActorDescArchive::Init

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 19 · prototype

```
void FActorDescArchive::Init(const FTopLevelAssetPath InClassPath=FTopLevelAssetPath ())
```

[Разбор связанной реализации](symbols-1364.md#sym-1363051)

<a id="sym-1392282"></a>

## FActorDescArchive::SetComponentDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 20 · prototype

```
void FActorDescArchive::SetComponentDesc(FWorldPartitionComponentDesc * InComponentDesc)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363050)

<a id="sym-1392283"></a>

## FActorDescArchive::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 23 · function

```
FArchive & FActorDescArchive::operator <<(FName & Value)
```

Границы Ctags · строки 23–23

```
23 Вызывает FArchiveProxy::operator<<(Value)
23 Возвращает *this
```

<a id="sym-1392284"></a>

## FActorDescArchive::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 24 · function

```
FArchive & FActorDescArchive::operator <<(FText & Value)
```

Границы Ctags · строки 24–24

```
24 Вызывает unimplemented()
24 Возвращает *this
```

<a id="sym-1392285"></a>

## FActorDescArchive::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 25 · function

```
FArchive & FActorDescArchive::operator <<(UObject * & Value)
```

Границы Ctags · строки 25–25

```
25 Вызывает unimplemented()
25 Возвращает *this
```

<a id="sym-1392286"></a>

## FActorDescArchive::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 26 · function

```
FArchive & FActorDescArchive::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 26–26

```
26 Вызывает unimplemented()
26 Возвращает *this
```

<a id="sym-1392287"></a>

## FActorDescArchive::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 27 · function

```
FArchive & FActorDescArchive::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 27–27

```
27 Вызывает unimplemented()
27 Возвращает *this
```

<a id="sym-1392288"></a>

## FActorDescArchive::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 28 · function

```
FArchive & FActorDescArchive::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 28–28

```
28 Вызывает unimplemented()
28 Возвращает *this
```

<a id="sym-1392289"></a>

## FActorDescArchive::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 29 · prototype

```
FArchive & FActorDescArchive::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363054)

<a id="sym-1392290"></a>

## FActorDescArchive::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 30 · function

```
FArchive & FActorDescArchive::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 30–30

```
30 Вызывает unimplemented()
30 Возвращает *this
```

<a id="sym-1392291"></a>

## FActorDescArchive::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 34 · prototype

```
FArchive & FActorDescArchive::operator <<(FTopLevelAssetPath & Value)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363053)

<a id="sym-1392292"></a>

## FActorDescArchive::TDeltaSerializer::TDeltaSerializer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 41 · function

```
FActorDescArchive::TDeltaSerializer::TDeltaSerializer(DestPropertyType & InValue)
```

AST · строки 41–43

```
42 Инициализирует — : Value(InValue)
43 Пустое тело функции.
```

<a id="sym-1392293"></a>

## FActorDescArchive::TDeltaSerializer::TDeltaSerializer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 45 · function

```
FActorDescArchive::TDeltaSerializer::TDeltaSerializer(DestPropertyType & InValue,FDeprecateFunction InFunc)
```

AST · строки 45–48

```
46 Инициализирует — : Value(InValue) , Func(InFunc)
48 Пустое тело функции.
```

<a id="sym-1392294"></a>

## FActorDescArchive::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 50 · function

```
FArchive & FActorDescArchive::operator <<(FArchive & Ar,const TDeltaSerializer<DestPropertyType,SourcePropertyType> & V)
```

Границы Ctags · строки 50–144

```
52 Объявляет — FActorDescArchive& ActorDescAr = (FActorDescArchive&)Ar;
54 Вызывает check(ActorDescAr.BaseDesc || Ar.IsSaving())
55 Вызывает check(ActorDescAr.ActorDesc)
57 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
59 Объявляет — auto GetBaseDefaultValue = [&V, &ActorDescAr](UPTRINT BasePtr, UPTRINT DefaultPtr, uint32 SizeOf) -> const DestPropertyType* { const UPTRINT PropertyOffset = (UPTRINT)&V.Value - BasePtr; if ((PropertyOffset + sizeof(V.Value)) <= SizeOf) { const DestPropertyType* RefValue = (const DestPropertyType*)(DefaultPtr + PropertyOffset); return RefValue; } return nullptr; };
72 Объявляет — uint8 bSerialize = 1;
74 Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::WorldPartitionActorClassDescSerialize)
76   Если (Ar.IsSaving())
78     Если (ActorDescAr.ComponentDesc)
80       Если (ActorDescAr.BaseComponentDesc)
82         Если (std::is_same_v<DestPropertyType, SourcePropertyType>)
85           Объявляет — const DestPropertyType* BaseDefaultValue = GetBaseDefaultValue(*(UPTRINT*)&ActorDescAr.ComponentDesc, *(UPTRINT*)&ActorDescAr.BaseComponentDesc, ActorDescAr.BaseComponentDescSizeof);
86           Вызывает check(BaseDefaultValue)
88           Записывает в bSerialize значение (V.Value != *BaseDefaultValue) ? 1 : 0
92     Иначе
92       Если (ActorDescAr.BaseDesc)
94         Если (std::is_same_v<DestPropertyType, SourcePropertyType>)
97           Объявляет — const DestPropertyType* BaseDefaultValue = GetBaseDefaultValue(*(UPTRINT*)&ActorDescAr.ActorDesc, *(UPTRINT*)&ActorDescAr.BaseDesc, ActorDescAr.BaseDescSizeof);
98           Вызывает check(BaseDefaultValue)
100           Записывает в bSerialize значение (V.Value != *BaseDefaultValue) ? 1 : 0
105   Операция — Ar << bSerialize
108 Если (bSerialize)
110   Если (std::is_same_v<DestPropertyType, SourcePropertyType>)
112     Операция — Ar << V.Value
114   Иначе
116     Вызывает check(Ar.IsLoading())
118     Объявляет — SourcePropertyType SourceValue;
119     Операция — Ar << SourceValue
120     Вызывает V.Func(V.Value, SourceValue)
123 Иначе
123   Если (Ar.IsLoading())
126     Если (ActorDescAr.ComponentDesc)
128       Если (const DestPropertyType* BaseDefaultValue = GetBaseDefaultValue(*(UPTRINT*)&ActorDescAr.ComponentDesc, *(UPTRINT*)&ActorDescAr.BaseComponentDesc, ActorDescAr.BaseComponentDescSizeof))
130         Записывает в V.Value значение *BaseDefaultValue
133     Иначе
133       Если (const DestPropertyType* BaseDefaultValue = GetBaseDefaultValue(*(UPTRINT*)&ActorDescAr.ActorDesc, *(UPTRINT*)&ActorDescAr.BaseDesc, ActorDescAr.BaseDescSizeof))
135         Записывает в V.Value значение *BaseDefaultValue
137       Иначе
139         Вызывает check(ActorDescAr.bIsMissingBaseDesc)
143 Возвращает Ar
```

<a id="sym-1392295"></a>

## FActorDescArchive::TDeltaSerializer::operator <<::__anon6739970e0102

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 60 · function

```
const DestPropertyType * FActorDescArchive::TDeltaSerializer::operator <<::__anon6739970e0102(UPTRINT BasePtr, UPTRINT DefaultPtr, uint32 SizeOf)
```

Лямбда AST · строки 60–70

```
59 Захват лямбды — [&V, &ActorDescAr]
61 Объявляет — const UPTRINT PropertyOffset = (UPTRINT)&V.Value - BasePtr;
63 Если ((PropertyOffset + sizeof(V.Value)) <= SizeOf)
65   Объявляет — const DestPropertyType* RefValue = (const DestPropertyType*)(DefaultPtr + PropertyOffset);
66   Возвращает RefValue
69 Возвращает nullptr
```

<a id="sym-1392296"></a>

## FActorDescArchivePatcher::FActorDescArchivePatcher

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 162 · function

```
FActorDescArchivePatcher::FActorDescArchivePatcher(FArchive & InArchive,FWorldPartitionActorDesc * InActorDesc,FArchive & OutArchive,FWorldPartitionAssetDataPatcher * InAssetDataPatcher)
```

AST · строки 162–169

```
163 Инициализирует — : FActorDescArchive(InArchive, InActorDesc) , OutAr(OutArchive) , AssetDataPatcher(InAssetDataPatcher) , bIsPatching(false)
168 Вызывает check(AssetDataPatcher)
```

<a id="sym-1392297"></a>

## FActorDescArchivePatcher::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 172 · prototype

```
FArchive & FActorDescArchivePatcher::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363055)

Комментарий исходника

```
~ Begin FArchive Interface
```

<a id="sym-1392298"></a>

## FActorDescArchivePatcher::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 173 · prototype

```
FArchive & FActorDescArchivePatcher::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363056)

<a id="sym-1392299"></a>

## FActorDescArchivePatcher::Serialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 174 · prototype

```
void FActorDescArchivePatcher::Serialize(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363058)

<a id="sym-1392300"></a>

## FActorDescArchivePatcher::operator <<

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescArchive.h, строка 177 · prototype

```
FArchive & FActorDescArchivePatcher::operator <<(FTopLevelAssetPath & Value)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363057)

<a id="sym-1392301"></a>

## FWorldPartitionActorDescInstance::FWorldPartitionActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 35 · prototype

```
FWorldPartitionActorDescInstance::FWorldPartitionActorDescInstance()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363059)

<a id="sym-1392302"></a>

## FWorldPartitionActorDescInstance::FWorldPartitionActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 37 · prototype

```
FWorldPartitionActorDescInstance::FWorldPartitionActorDescInstance(UActorDescContainerInstance * InContainerInstance,FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363060)

<a id="sym-1392303"></a>

## FWorldPartitionActorDescInstance::~FWorldPartitionActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 38 · prototype

```
FWorldPartitionActorDescInstance::~FWorldPartitionActorDescInstance()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1392304"></a>

## FWorldPartitionActorDescInstance::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 40 · prototype

```
FWorldPartitionActorDescInstance::DECLARE_MULTICAST_DELEGATE_OneParam(FActorDescUpdatedEvent,FWorldPartitionActorDescInstance *)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorDescUpdatedEvent,FWorldPartitionActorDescInstance *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1392305"></a>

## FWorldPartitionActorDescInstance::GetGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 44 · function

```
const FGuid & FWorldPartitionActorDescInstance::GetGuid() const
```

Возвращает результат ActorDesc->GetGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 44–44

```
44 Возвращает ActorDesc->GetGuid()
```

<a id="sym-1392306"></a>

## FWorldPartitionActorDescInstance::GetBaseClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 45 · function

```
FTopLevelAssetPath FWorldPartitionActorDescInstance::GetBaseClass() const
```

Возвращает результат ActorDesc->GetBaseClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает ActorDesc->GetBaseClass()
```

<a id="sym-1392307"></a>

## FWorldPartitionActorDescInstance::GetNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 46 · function

```
FTopLevelAssetPath FWorldPartitionActorDescInstance::GetNativeClass() const
```

Возвращает результат ActorDesc->GetNativeClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает ActorDesc->GetNativeClass()
```

<a id="sym-1392308"></a>

## FWorldPartitionActorDescInstance::GetActorNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 47 · function

```
UClass * FWorldPartitionActorDescInstance::GetActorNativeClass() const
```

Возвращает результат ActorDesc->GetActorNativeClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает ActorDesc->GetActorNativeClass()
```

<a id="sym-1392309"></a>

## FWorldPartitionActorDescInstance::GetRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 49 · function

```
FName FWorldPartitionActorDescInstance::GetRuntimeGrid() const
```

Возвращает результат ActorDesc->GetRuntimeGrid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает ActorDesc->GetRuntimeGrid()
```

<a id="sym-1392310"></a>

## FWorldPartitionActorDescInstance::GetIsSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 50 · function

```
bool FWorldPartitionActorDescInstance::GetIsSpatiallyLoaded() const
```

AST · строки 50–50

```
50 Возвращает !GetForceNonSpatiallyLoaded() && ActorDesc->GetIsSpatiallyLoaded()
```

<a id="sym-1392311"></a>

## FWorldPartitionActorDescInstance::GetActorIsEditorOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 51 · function

```
bool FWorldPartitionActorDescInstance::GetActorIsEditorOnly() const
```

Возвращает результат ActorDesc->GetActorIsEditorOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает ActorDesc->GetActorIsEditorOnly()
```

<a id="sym-1392312"></a>

## FWorldPartitionActorDescInstance::GetActorIsEditorOnlyLoadedInPIE

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 52 · function

```
bool FWorldPartitionActorDescInstance::GetActorIsEditorOnlyLoadedInPIE() const
```

Возвращает результат ActorDesc->GetActorIsEditorOnlyLoadedInPIE без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает ActorDesc->GetActorIsEditorOnlyLoadedInPIE()
```

<a id="sym-1392313"></a>

## FWorldPartitionActorDescInstance::GetActorIsRuntimeOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 53 · function

```
bool FWorldPartitionActorDescInstance::GetActorIsRuntimeOnly() const
```

Возвращает результат ActorDesc->GetActorIsRuntimeOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает ActorDesc->GetActorIsRuntimeOnly()
```

<a id="sym-1392314"></a>

## FWorldPartitionActorDescInstance::IsRuntimeRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 54 · prototype

```
bool FWorldPartitionActorDescInstance::IsRuntimeRelevant() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363069)

<a id="sym-1392315"></a>

## FWorldPartitionActorDescInstance::IsEditorRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 55 · prototype

```
bool FWorldPartitionActorDescInstance::IsEditorRelevant() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363068)

<a id="sym-1392316"></a>

## FWorldPartitionActorDescInstance::IsUsingDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 58 · function

```
bool FWorldPartitionActorDescInstance::IsUsingDataLayerAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-1392317"></a>

## FWorldPartitionActorDescInstance::GetDataLayers

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 59 · function

```
TArray<FName> FWorldPartitionActorDescInstance::GetDataLayers() const
```

Возвращает результат ActorDesc->GetDataLayers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает ActorDesc->GetDataLayers()
```

<a id="sym-1392318"></a>

## FWorldPartitionActorDescInstance::GetActorIsHLODRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 61 · function

```
bool FWorldPartitionActorDescInstance::GetActorIsHLODRelevant() const
```

Возвращает результат ActorDesc->GetActorIsHLODRelevant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает ActorDesc->GetActorIsHLODRelevant()
```

<a id="sym-1392319"></a>

## FWorldPartitionActorDescInstance::GetHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 62 · function

```
FSoftObjectPath FWorldPartitionActorDescInstance::GetHLODLayer() const
```

Возвращает результат ActorDesc->GetHLODLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает ActorDesc->GetHLODLayer()
```

<a id="sym-1392320"></a>

## FWorldPartitionActorDescInstance::GetTags

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 64 · function

```
const TArray<FName> & FWorldPartitionActorDescInstance::GetTags() const
```

Возвращает результат ActorDesc->GetTags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 64–64

```
64 Возвращает ActorDesc->GetTags()
```

<a id="sym-1392321"></a>

## FWorldPartitionActorDescInstance::GetActorPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 65 · function

```
FName FWorldPartitionActorDescInstance::GetActorPackage() const
```

Возвращает результат ActorDesc->GetActorPackage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает ActorDesc->GetActorPackage()
```

<a id="sym-1392322"></a>

## FWorldPartitionActorDescInstance::GetActorSoftPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 66 · prototype

```
FSoftObjectPath FWorldPartitionActorDescInstance::GetActorSoftPath() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363065)

<a id="sym-1392323"></a>

## FWorldPartitionActorDescInstance::GetActorLabel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 67 · function

```
FName FWorldPartitionActorDescInstance::GetActorLabel() const
```

Возвращает результат ActorDesc->GetActorLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает ActorDesc->GetActorLabel()
```

<a id="sym-1392324"></a>

## FWorldPartitionActorDescInstance::GetActorName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 68 · prototype

```
FName FWorldPartitionActorDescInstance::GetActorName() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363066)

<a id="sym-1392325"></a>

## FWorldPartitionActorDescInstance::GetFolderPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 69 · function

```
FName FWorldPartitionActorDescInstance::GetFolderPath() const
```

Возвращает результат ActorDesc->GetFolderPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает ActorDesc->GetFolderPath()
```

<a id="sym-1392326"></a>

## FWorldPartitionActorDescInstance::GetFolderGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 70 · function

```
const FGuid & FWorldPartitionActorDescInstance::GetFolderGuid() const
```

Возвращает результат ActorDesc->GetFolderGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 70–70

```
70 Возвращает ActorDesc->GetFolderGuid()
```

<a id="sym-1392327"></a>

## FWorldPartitionActorDescInstance::GetActorTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 71 · function

```
const FTransform & FWorldPartitionActorDescInstance::GetActorTransform() const
```

Возвращает результат ActorDesc->GetActorTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 71–71

```
71 Возвращает ActorDesc->GetActorTransform()
```

<a id="sym-1392328"></a>

## FWorldPartitionActorDescInstance::GetEditorBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 73 · prototype

```
FBox FWorldPartitionActorDescInstance::GetEditorBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363070)

<a id="sym-1392329"></a>

## FWorldPartitionActorDescInstance::GetRuntimeBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 74 · prototype

```
FBox FWorldPartitionActorDescInstance::GetRuntimeBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363077)

<a id="sym-1392330"></a>

## FWorldPartitionActorDescInstance::GetAsyncLoadID

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 76 · function

```
int32 FWorldPartitionActorDescInstance::GetAsyncLoadID() const
```

AST · строки 76–76

```
76 Возвращает AsyncLoadID
```

<a id="sym-1392331"></a>

## FWorldPartitionActorDescInstance::GetProperty

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 78 · function

```
bool FWorldPartitionActorDescInstance::GetProperty(FName PropertyName,FName * PropertyValue) const
```

Возвращает результат ActorDesc->GetProperty с аргументами PropertyName, PropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает ActorDesc->GetProperty(PropertyName, PropertyValue)
```

<a id="sym-1392332"></a>

## FWorldPartitionActorDescInstance::HasProperty

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 79 · function

```
bool FWorldPartitionActorDescInstance::HasProperty(FName PropertyName) const
```

Возвращает результат ActorDesc->HasProperty с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает ActorDesc->HasProperty(PropertyName)
```

<a id="sym-1392333"></a>

## FWorldPartitionActorDescInstance::GetReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 81 · function

```
const TArray<FGuid> & FWorldPartitionActorDescInstance::GetReferences() const
```

Возвращает результат ActorDesc->GetReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–81

```
81 Возвращает ActorDesc->GetReferences()
```

<a id="sym-1392334"></a>

## FWorldPartitionActorDescInstance::GetEditorOnlyReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 82 · function

```
const TArray<FGuid> & FWorldPartitionActorDescInstance::GetEditorOnlyReferences() const
```

Возвращает результат ActorDesc->GetEditorOnlyReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–82

```
82 Возвращает ActorDesc->GetEditorOnlyReferences()
```

<a id="sym-1392335"></a>

## FWorldPartitionActorDescInstance::IsEditorOnlyReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 83 · function

```
bool FWorldPartitionActorDescInstance::IsEditorOnlyReference(const FGuid & ReferenceGuid) const
```

Возвращает результат ActorDesc->IsEditorOnlyReference с аргументами ReferenceGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает ActorDesc->IsEditorOnlyReference(ReferenceGuid)
```

<a id="sym-1392336"></a>

## FWorldPartitionActorDescInstance::GetParentActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 85 · function

```
const FGuid & FWorldPartitionActorDescInstance::GetParentActor() const
```

Возвращает результат ActorDesc->GetParentActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает ActorDesc->GetParentActor()
```

<a id="sym-1392337"></a>

## FWorldPartitionActorDescInstance::GetContentBundleGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 87 · function

```
FGuid FWorldPartitionActorDescInstance::GetContentBundleGuid() const
```

Возвращает результат ActorDesc->GetContentBundleGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает ActorDesc->GetContentBundleGuid()
```

<a id="sym-1392338"></a>

## FWorldPartitionActorDescInstance::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 88 · function

```
const FSoftObjectPath & FWorldPartitionActorDescInstance::GetExternalDataLayerAsset() const
```

Возвращает результат ActorDesc->GetExternalDataLayerAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 88–88

```
88 Возвращает ActorDesc->GetExternalDataLayerAsset()
```

<a id="sym-1392339"></a>

## FWorldPartitionActorDescInstance::IsChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 90 · function

```
bool FWorldPartitionActorDescInstance::IsChildContainerInstance() const
```

AST · строки 90–90

```
90 Возвращает ChildContainerInstance || ActorDesc->IsChildContainerInstance()
```

<a id="sym-1392340"></a>

## FWorldPartitionActorDescInstance::GetChildContainerPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 91 · function

```
FName FWorldPartitionActorDescInstance::GetChildContainerPackage() const
```

Возвращает результат ActorDesc->GetChildContainerPackage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает ActorDesc->GetChildContainerPackage()
```

<a id="sym-1392341"></a>

## FWorldPartitionActorDescInstance::GetChildContainerName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 92 · function

```
FString FWorldPartitionActorDescInstance::GetChildContainerName() const
```

Возвращает результат ActorDesc->GetChildContainerName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает ActorDesc->GetChildContainerName()
```

<a id="sym-1392342"></a>

## FWorldPartitionActorDescInstance::GetChildContainerFilterType

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 93 · function

```
EWorldPartitionActorFilterType FWorldPartitionActorDescInstance::GetChildContainerFilterType() const
```

Возвращает результат ActorDesc->GetChildContainerFilterType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–93

```
93 Возвращает ActorDesc->GetChildContainerFilterType()
```

<a id="sym-1392343"></a>

## FWorldPartitionActorDescInstance::GetChildContainerFilter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 94 · function

```
const FWorldPartitionActorFilter * FWorldPartitionActorDescInstance::GetChildContainerFilter() const
```

Возвращает результат ActorDesc->GetChildContainerFilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает ActorDesc->GetChildContainerFilter()
```

<a id="sym-1392344"></a>

## FWorldPartitionActorDescInstance::GetChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 95 · function

```
bool FWorldPartitionActorDescInstance::GetChildContainerInstance(FWorldPartitionActorDesc::FContainerInstance & OutContainerInstance) const
```

Возвращает результат ActorDesc->GetChildContainerInstance с аргументами this, OutContainerInstance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает ActorDesc->GetChildContainerInstance(this, OutContainerInstance)
```

<a id="sym-1392345"></a>

## FWorldPartitionActorDescInstance::IsMainWorldOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 97 · function

```
bool FWorldPartitionActorDescInstance::IsMainWorldOnly() const
```

Возвращает результат ActorDesc->IsMainWorldOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает ActorDesc->IsMainWorldOnly()
```

<a id="sym-1392346"></a>

## FWorldPartitionActorDescInstance::IsListedInSceneOutliner

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 98 · function

```
bool FWorldPartitionActorDescInstance::IsListedInSceneOutliner() const
```

Возвращает результат ActorDesc->IsListedInSceneOutliner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает ActorDesc->IsListedInSceneOutliner()
```

<a id="sym-1392347"></a>

## FWorldPartitionActorDescInstance::GetSceneOutlinerParent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 99 · function

```
const FGuid & FWorldPartitionActorDescInstance::GetSceneOutlinerParent() const
```

Возвращает результат ActorDesc->GetSceneOutlinerParent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–99

```
99 Возвращает ActorDesc->GetSceneOutlinerParent()
```

<a id="sym-1392348"></a>

## FWorldPartitionActorDescInstance::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 101 · function

```
const FWorldPartitionActorDesc * FWorldPartitionActorDescInstance::GetActorDesc() const
```

AST · строки 101–101

```
101 Возвращает ActorDesc
```

<a id="sym-1392349"></a>

## FWorldPartitionActorDescInstance::HasResolvedDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 103 · function

```
bool FWorldPartitionActorDescInstance::HasResolvedDataLayerInstanceNames() const
```

Возвращает результат ResolvedDataLayerInstanceNames.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает ResolvedDataLayerInstanceNames.IsSet()
```

<a id="sym-1392350"></a>

## FWorldPartitionActorDescInstance::GetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 104 · prototype

```
const FDataLayerInstanceNames & FWorldPartitionActorDescInstance::GetDataLayerInstanceNames() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363084)

<a id="sym-1392351"></a>

## FWorldPartitionActorDescInstance::IsLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 106 · prototype

```
bool FWorldPartitionActorDescInstance::IsLoaded(bool bEvenIfPendingKill=false) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363062)

<a id="sym-1392352"></a>

## FWorldPartitionActorDescInstance::GetActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 107 · prototype

```
AActor * FWorldPartitionActorDescInstance::GetActor(bool bEvenIfPendingKill=true,bool bEvenIfUnreachable=false) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363063)

<a id="sym-1392353"></a>

## FWorldPartitionActorDescInstance::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 109 · prototype

```
FString FWorldPartitionActorDescInstance::ToString(FWorldPartitionActorDesc::EToStringMode Mode=FWorldPartitionActorDesc::EToStringMode::Compact) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363089)

<a id="sym-1392354"></a>

## FWorldPartitionActorDescInstance::GetContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 111 · function

```
UActorDescContainerInstance * FWorldPartitionActorDescInstance::GetContainerInstance() const
```

AST · строки 111–111

```
111 Возвращает ContainerInstance
```

<a id="sym-1392355"></a>

## FWorldPartitionActorDescInstance::GetActorLabelOrName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 113 · function

```
FName FWorldPartitionActorDescInstance::GetActorLabelOrName() const
```

AST · строки 113–113

```
113 Возвращает GetActorLabel().IsNone() ? GetActorName() : GetActorLabel()
```

<a id="sym-1392356"></a>

## FWorldPartitionActorDescInstance::GetChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 115 · function

```
UActorDescContainerInstance * FWorldPartitionActorDescInstance::GetChildContainerInstance() const
```

AST · строки 115–115

```
115 Возвращает ChildContainerInstance
```

<a id="sym-1392357"></a>

## FWorldPartitionActorDescInstance::GetActorPtr

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 117 · prototype

```
TWeakObjectPtr<AActor> * FWorldPartitionActorDescInstance::GetActorPtr(bool bEvenIfPendingKill=true,bool bEvenIfUnreachable=false) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363064)

<a id="sym-1392358"></a>

## FWorldPartitionActorDescInstance::IsValid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 118 · prototype

```
bool FWorldPartitionActorDescInstance::IsValid() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363067)

<a id="sym-1392359"></a>

## FWorldPartitionActorDescInstance::SetForceNonSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 120 · function

```
void FWorldPartitionActorDescInstance::SetForceNonSpatiallyLoaded(bool bForce)
```

Выполняет присваивание bIsForcedNonSpatiallyLoaded из bForce. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 120–120

```
120 Записывает в bIsForcedNonSpatiallyLoaded значение bForce
```

<a id="sym-1392360"></a>

## FWorldPartitionActorDescInstance::GetForceNonSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 121 · function

```
bool FWorldPartitionActorDescInstance::GetForceNonSpatiallyLoaded() const
```

AST · строки 121–121

```
121 Возвращает bIsForcedNonSpatiallyLoaded
```

<a id="sym-1392361"></a>

## FWorldPartitionActorDescInstance::SetUnloadedReason

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 123 · function

```
void FWorldPartitionActorDescInstance::SetUnloadedReason(FText * InUnloadedReason)
```

Выполняет присваивание UnloadedReason из InUnloadedReason. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–123

```
123 Записывает в UnloadedReason значение InUnloadedReason
```

<a id="sym-1392362"></a>

## FWorldPartitionActorDescInstance::GetDisplayClassName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 125 · function

```
FName FWorldPartitionActorDescInstance::GetDisplayClassName() const
```

Возвращает результат ActorDesc->GetDisplayClassName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает ActorDesc->GetDisplayClassName()
```

<a id="sym-1392363"></a>

## FWorldPartitionActorDescInstance::GetUnloadedReason

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 127 · prototype

```
const FText & FWorldPartitionActorDescInstance::GetUnloadedReason() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363085)

<a id="sym-1392364"></a>

## FWorldPartitionActorDescInstance::GetActorNameString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 129 · prototype

```
const FString & FWorldPartitionActorDescInstance::GetActorNameString() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363086)

<a id="sym-1392365"></a>

## FWorldPartitionActorDescInstance::GetActorLabelString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 130 · prototype

```
const FString & FWorldPartitionActorDescInstance::GetActorLabelString() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363087)

<a id="sym-1392366"></a>

## FWorldPartitionActorDescInstance::GetDisplayClassNameString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 131 · prototype

```
const FString & FWorldPartitionActorDescInstance::GetDisplayClassNameString() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363088)

<a id="sym-1392367"></a>

## FWorldPartitionActorDescInstance::GetLocalEditorBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 134 · prototype

```
FBox FWorldPartitionActorDescInstance::GetLocalEditorBounds(bool bInForceComputeOnChildContainerInstance=false) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363071)

<a id="sym-1392368"></a>

## FWorldPartitionActorDescInstance::StartAsyncLoad

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 136 · prototype

```
bool FWorldPartitionActorDescInstance::StartAsyncLoad()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363078)

<a id="sym-1392369"></a>

## FWorldPartitionActorDescInstance::FlushAsyncLoad

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 137 · prototype

```
void FWorldPartitionActorDescInstance::FlushAsyncLoad() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363080)

<a id="sym-1392370"></a>

## FWorldPartitionActorDescInstance::AsyncLoadFinished

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 138 · prototype

```
void FWorldPartitionActorDescInstance::AsyncLoadFinished(const FName & ActorPackage,const FName & PackageName,UPackage * Package,bool bSuccessful) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363081)

<a id="sym-1392371"></a>

## FWorldPartitionActorDescInstance::MarkUnload

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 139 · prototype

```
void FWorldPartitionActorDescInstance::MarkUnload()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363082)

<a id="sym-1392372"></a>

## FWorldPartitionActorDescInstance::GetLoadedChildWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 141 · function

```
UWorldPartition * FWorldPartitionActorDescInstance::GetLoadedChildWorldPartition() const
```

Возвращает результат ActorDesc->GetLoadedChildWorldPartition с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает ActorDesc->GetLoadedChildWorldPartition(this)
```

<a id="sym-1392373"></a>

## FWorldPartitionActorDescInstance::UpdateActorDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 142 · prototype

```
void FWorldPartitionActorDescInstance::UpdateActorDesc(FWorldPartitionActorDesc * InActorDesc)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363061)

<a id="sym-1392374"></a>

## FWorldPartitionActorDescInstance::Invalidate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 143 · prototype

```
void FWorldPartitionActorDescInstance::Invalidate()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363083)

<a id="sym-1392375"></a>

## FWorldPartitionActorDescInstance::IncSoftRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 145 · function

```
uint32 FWorldPartitionActorDescInstance::IncSoftRefCount() const
```

AST · строки 145–148

```
147 Возвращает ++SoftRefCount
```

<a id="sym-1392376"></a>

## FWorldPartitionActorDescInstance::DecSoftRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 150 · function

```
uint32 FWorldPartitionActorDescInstance::DecSoftRefCount() const
```

AST · строки 150–154

```
152 Вызывает check(SoftRefCount > 0)
153 Возвращает --SoftRefCount
```

<a id="sym-1392377"></a>

## FWorldPartitionActorDescInstance::IncHardRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 156 · function

```
uint32 FWorldPartitionActorDescInstance::IncHardRefCount() const
```

AST · строки 156–159

```
158 Возвращает ++HardRefCount
```

<a id="sym-1392378"></a>

## FWorldPartitionActorDescInstance::DecHardRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 161 · function

```
uint32 FWorldPartitionActorDescInstance::DecHardRefCount() const
```

AST · строки 161–165

```
163 Вызывает check(HardRefCount > 0)
164 Возвращает --HardRefCount
```

<a id="sym-1392379"></a>

## FWorldPartitionActorDescInstance::GetSoftRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 167 · function

```
uint32 FWorldPartitionActorDescInstance::GetSoftRefCount() const
```

AST · строки 167–170

```
169 Возвращает SoftRefCount
```

<a id="sym-1392380"></a>

## FWorldPartitionActorDescInstance::GetHardRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 172 · function

```
uint32 FWorldPartitionActorDescInstance::GetHardRefCount() const
```

AST · строки 172–175

```
174 Возвращает HardRefCount
```

<a id="sym-1392381"></a>

## FWorldPartitionActorDescInstance::SetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 177 · function

```
void FWorldPartitionActorDescInstance::SetDataLayerInstanceNames(const FDataLayerInstanceNames & InDataLayerInstanceNames)
```

Выполняет присваивание ResolvedDataLayerInstanceNames из InDataLayerInstanceNames. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 177–177

```
177 Записывает в ResolvedDataLayerInstanceNames значение InDataLayerInstanceNames
```

<a id="sym-1392382"></a>

## FWorldPartitionActorDescInstance::RegisterChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 179 · prototype

```
void FWorldPartitionActorDescInstance::RegisterChildContainerInstance()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363090)

<a id="sym-1392383"></a>

## FWorldPartitionActorDescInstance::UnregisterChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 180 · prototype

```
void FWorldPartitionActorDescInstance::UnregisterChildContainerInstance()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363091)

<a id="sym-1392384"></a>

## FWorldPartitionActorDescInstance::UpdateChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 181 · prototype

```
void FWorldPartitionActorDescInstance::UpdateChildContainerInstance()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363092)

<a id="sym-1392385"></a>

## FWorldPartitionActorDescInstance::OnPreUpdate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 185 · prototype

```
void FWorldPartitionActorDescInstance::OnPreUpdate()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363075)

Комментарий исходника

```
Called by UActorDescContainerInstance::OnActorDescPreUpdate
```

<a id="sym-1392386"></a>

## FWorldPartitionActorDescInstance::InvalidateCachedBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstance.h, строка 186 · prototype

```
void FWorldPartitionActorDescInstance::InvalidateCachedBounds()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363076)

<a id="sym-1392387"></a>

## FWorldPartitionActorDescInstanceView::FWorldPartitionActorDescInstanceView

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 15 · function

```
FWorldPartitionActorDescInstanceView::FWorldPartitionActorDescInstanceView(const FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 15–17

```
16 Инициализирует — : ActorDescInstance(InActorDescInstance)
17 Пустое тело функции.
```

<a id="sym-1392388"></a>

## FWorldPartitionActorDescInstanceView::GetGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 20 · function

```
const FGuid & FWorldPartitionActorDescInstanceView::GetGuid() const
```

Возвращает результат ActorDescInstance->GetGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–20

```
20 Возвращает ActorDescInstance->GetGuid()
```

<a id="sym-1392389"></a>

## FWorldPartitionActorDescInstanceView::GetBaseClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 22 · function

```
FTopLevelAssetPath FWorldPartitionActorDescInstanceView::GetBaseClass() const
```

Возвращает результат ActorDescInstance->GetBaseClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает ActorDescInstance->GetBaseClass()
```

<a id="sym-1392390"></a>

## FWorldPartitionActorDescInstanceView::GetNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 23 · function

```
FTopLevelAssetPath FWorldPartitionActorDescInstanceView::GetNativeClass() const
```

Возвращает результат ActorDescInstance->GetNativeClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает ActorDescInstance->GetNativeClass()
```

<a id="sym-1392391"></a>

## FWorldPartitionActorDescInstanceView::GetActorNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 24 · function

```
UClass * FWorldPartitionActorDescInstanceView::GetActorNativeClass() const
```

Возвращает результат ActorDescInstance->GetActorNativeClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает ActorDescInstance->GetActorNativeClass()
```

<a id="sym-1392392"></a>

## FWorldPartitionActorDescInstanceView::GetRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 26 · function

```
FName FWorldPartitionActorDescInstanceView::GetRuntimeGrid() const
```

Возвращает результат ActorDescInstance->GetRuntimeGrid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает ActorDescInstance->GetRuntimeGrid()
```

<a id="sym-1392393"></a>

## FWorldPartitionActorDescInstanceView::GetIsSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 27 · function

```
bool FWorldPartitionActorDescInstanceView::GetIsSpatiallyLoaded() const
```

Возвращает результат ActorDescInstance->GetIsSpatiallyLoaded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает ActorDescInstance->GetIsSpatiallyLoaded()
```

<a id="sym-1392394"></a>

## FWorldPartitionActorDescInstanceView::GetActorIsEditorOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 28 · function

```
bool FWorldPartitionActorDescInstanceView::GetActorIsEditorOnly() const
```

Возвращает результат ActorDescInstance->GetActorIsEditorOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает ActorDescInstance->GetActorIsEditorOnly()
```

<a id="sym-1392395"></a>

## FWorldPartitionActorDescInstanceView::GetActorIsEditorOnlyLoadedInPIE

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 29 · function

```
bool FWorldPartitionActorDescInstanceView::GetActorIsEditorOnlyLoadedInPIE() const
```

Возвращает результат ActorDescInstance->GetActorIsEditorOnlyLoadedInPIE без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает ActorDescInstance->GetActorIsEditorOnlyLoadedInPIE()
```

<a id="sym-1392396"></a>

## FWorldPartitionActorDescInstanceView::GetActorIsRuntimeOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 30 · function

```
bool FWorldPartitionActorDescInstanceView::GetActorIsRuntimeOnly() const
```

Возвращает результат ActorDescInstance->GetActorIsRuntimeOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает ActorDescInstance->GetActorIsRuntimeOnly()
```

<a id="sym-1392397"></a>

## FWorldPartitionActorDescInstanceView::IsRuntimeRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 31 · function

```
bool FWorldPartitionActorDescInstanceView::IsRuntimeRelevant() const
```

Возвращает результат ActorDescInstance->IsRuntimeRelevant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает ActorDescInstance->IsRuntimeRelevant()
```

<a id="sym-1392398"></a>

## FWorldPartitionActorDescInstanceView::IsEditorRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 32 · function

```
bool FWorldPartitionActorDescInstanceView::IsEditorRelevant() const
```

Возвращает результат ActorDescInstance->IsEditorRelevant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает ActorDescInstance->IsEditorRelevant()
```

<a id="sym-1392399"></a>

## FWorldPartitionActorDescInstanceView::IsUsingDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 35 · function

```
bool FWorldPartitionActorDescInstanceView::IsUsingDataLayerAsset() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-1392400"></a>

## FWorldPartitionActorDescInstanceView::GetDataLayers

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 36 · function

```
TArray<FName> FWorldPartitionActorDescInstanceView::GetDataLayers() const
```

Возвращает результат ActorDescInstance->GetDataLayers без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает ActorDescInstance->GetDataLayers()
```

<a id="sym-1392401"></a>

## FWorldPartitionActorDescInstanceView::GetActorIsHLODRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 38 · function

```
bool FWorldPartitionActorDescInstanceView::GetActorIsHLODRelevant() const
```

Возвращает результат ActorDescInstance->GetActorIsHLODRelevant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает ActorDescInstance->GetActorIsHLODRelevant()
```

<a id="sym-1392402"></a>

## FWorldPartitionActorDescInstanceView::GetHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 39 · function

```
FSoftObjectPath FWorldPartitionActorDescInstanceView::GetHLODLayer() const
```

Возвращает результат ActorDescInstance->GetHLODLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает ActorDescInstance->GetHLODLayer()
```

<a id="sym-1392403"></a>

## FWorldPartitionActorDescInstanceView::GetTags

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 41 · function

```
const TArray<FName> & FWorldPartitionActorDescInstanceView::GetTags() const
```

Возвращает результат ActorDescInstance->GetTags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–41

```
41 Возвращает ActorDescInstance->GetTags()
```

<a id="sym-1392404"></a>

## FWorldPartitionActorDescInstanceView::GetActorPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 42 · function

```
FName FWorldPartitionActorDescInstanceView::GetActorPackage() const
```

Возвращает результат ActorDescInstance->GetActorPackage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает ActorDescInstance->GetActorPackage()
```

<a id="sym-1392405"></a>

## FWorldPartitionActorDescInstanceView::GetActorSoftPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 43 · function

```
FSoftObjectPath FWorldPartitionActorDescInstanceView::GetActorSoftPath() const
```

Возвращает результат ActorDescInstance->GetActorSoftPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает ActorDescInstance->GetActorSoftPath()
```

<a id="sym-1392406"></a>

## FWorldPartitionActorDescInstanceView::GetActorLabel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 44 · function

```
FName FWorldPartitionActorDescInstanceView::GetActorLabel() const
```

Возвращает результат ActorDescInstance->GetActorLabel без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает ActorDescInstance->GetActorLabel()
```

<a id="sym-1392407"></a>

## FWorldPartitionActorDescInstanceView::GetActorName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 45 · function

```
FName FWorldPartitionActorDescInstanceView::GetActorName() const
```

Возвращает результат ActorDescInstance->GetActorName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает ActorDescInstance->GetActorName()
```

<a id="sym-1392408"></a>

## FWorldPartitionActorDescInstanceView::GetFolderPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 46 · function

```
FName FWorldPartitionActorDescInstanceView::GetFolderPath() const
```

Возвращает результат ActorDescInstance->GetFolderPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает ActorDescInstance->GetFolderPath()
```

<a id="sym-1392409"></a>

## FWorldPartitionActorDescInstanceView::GetFolderGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 47 · function

```
const FGuid & FWorldPartitionActorDescInstanceView::GetFolderGuid() const
```

Возвращает результат ActorDescInstance->GetFolderGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–47

```
47 Возвращает ActorDescInstance->GetFolderGuid()
```

<a id="sym-1392410"></a>

## FWorldPartitionActorDescInstanceView::GetEditorBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 49 · function

```
FBox FWorldPartitionActorDescInstanceView::GetEditorBounds() const
```

Возвращает результат ActorDescInstance->GetEditorBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает ActorDescInstance->GetEditorBounds()
```

<a id="sym-1392411"></a>

## FWorldPartitionActorDescInstanceView::GetRuntimeBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 50 · function

```
FBox FWorldPartitionActorDescInstanceView::GetRuntimeBounds() const
```

Возвращает результат ActorDescInstance->GetRuntimeBounds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает ActorDescInstance->GetRuntimeBounds()
```

<a id="sym-1392412"></a>

## FWorldPartitionActorDescInstanceView::GetProperty

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 52 · function

```
bool FWorldPartitionActorDescInstanceView::GetProperty(FName PropertyName,FName * PropertyValue) const
```

Возвращает результат ActorDescInstance->GetProperty с аргументами PropertyName, PropertyValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает ActorDescInstance->GetProperty(PropertyName, PropertyValue)
```

<a id="sym-1392413"></a>

## FWorldPartitionActorDescInstanceView::HasProperty

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 53 · function

```
bool FWorldPartitionActorDescInstanceView::HasProperty(FName PropertyName) const
```

Возвращает результат ActorDescInstance->HasProperty с аргументами PropertyName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает ActorDescInstance->HasProperty(PropertyName)
```

<a id="sym-1392414"></a>

## FWorldPartitionActorDescInstanceView::GetReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 55 · function

```
const TArray<FGuid> & FWorldPartitionActorDescInstanceView::GetReferences() const
```

Возвращает результат ActorDescInstance->GetReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–55

```
55 Возвращает ActorDescInstance->GetReferences()
```

<a id="sym-1392415"></a>

## FWorldPartitionActorDescInstanceView::GetEditorOnlyReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 56 · function

```
const TArray<FGuid> & FWorldPartitionActorDescInstanceView::GetEditorOnlyReferences() const
```

Возвращает результат ActorDescInstance->GetEditorOnlyReferences без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–56

```
56 Возвращает ActorDescInstance->GetEditorOnlyReferences()
```

<a id="sym-1392416"></a>

## FWorldPartitionActorDescInstanceView::IsEditorOnlyReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 57 · function

```
bool FWorldPartitionActorDescInstanceView::IsEditorOnlyReference(const FGuid & ReferenceGuid) const
```

Возвращает результат ActorDescInstance->IsEditorOnlyReference с аргументами ReferenceGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает ActorDescInstance->IsEditorOnlyReference(ReferenceGuid)
```

<a id="sym-1392417"></a>

## FWorldPartitionActorDescInstanceView::GetParentActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 59 · function

```
const FGuid & FWorldPartitionActorDescInstanceView::GetParentActor() const
```

Возвращает результат ActorDescInstance->GetParentActor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 59–59

```
59 Возвращает ActorDescInstance->GetParentActor()
```

<a id="sym-1392418"></a>

## FWorldPartitionActorDescInstanceView::GetContentBundleGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 61 · function

```
FGuid FWorldPartitionActorDescInstanceView::GetContentBundleGuid() const
```

Возвращает результат ActorDescInstance->GetContentBundleGuid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает ActorDescInstance->GetContentBundleGuid()
```

<a id="sym-1392419"></a>

## FWorldPartitionActorDescInstanceView::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 62 · function

```
const FSoftObjectPath & FWorldPartitionActorDescInstanceView::GetExternalDataLayerAsset() const
```

Возвращает результат ActorDescInstance->GetExternalDataLayerAsset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–62

```
62 Возвращает ActorDescInstance->GetExternalDataLayerAsset()
```

<a id="sym-1392420"></a>

## FWorldPartitionActorDescInstanceView::IsChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 64 · function

```
bool FWorldPartitionActorDescInstanceView::IsChildContainerInstance() const
```

Возвращает результат ActorDescInstance->IsChildContainerInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает ActorDescInstance->IsChildContainerInstance()
```

<a id="sym-1392421"></a>

## FWorldPartitionActorDescInstanceView::GetChildContainerPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 65 · function

```
FName FWorldPartitionActorDescInstanceView::GetChildContainerPackage() const
```

Возвращает результат ActorDescInstance->GetChildContainerPackage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает ActorDescInstance->GetChildContainerPackage()
```

<a id="sym-1392422"></a>

## FWorldPartitionActorDescInstanceView::GetChildContainerFilterType

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 66 · function

```
EWorldPartitionActorFilterType FWorldPartitionActorDescInstanceView::GetChildContainerFilterType() const
```

Возвращает результат ActorDescInstance->GetChildContainerFilterType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–66

```
66 Возвращает ActorDescInstance->GetChildContainerFilterType()
```

<a id="sym-1392423"></a>

## FWorldPartitionActorDescInstanceView::GetChildContainerFilter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 67 · function

```
const FWorldPartitionActorFilter * FWorldPartitionActorDescInstanceView::GetChildContainerFilter() const
```

Возвращает результат ActorDescInstance->GetChildContainerFilter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает ActorDescInstance->GetChildContainerFilter()
```

<a id="sym-1392424"></a>

## FWorldPartitionActorDescInstanceView::GetChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 68 · function

```
bool FWorldPartitionActorDescInstanceView::GetChildContainerInstance(FWorldPartitionActorDesc::FContainerInstance & OutContainerInstance) const
```

Возвращает результат ActorDescInstance->GetChildContainerInstance с аргументами OutContainerInstance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает ActorDescInstance->GetChildContainerInstance(OutContainerInstance)
```

<a id="sym-1392425"></a>

## FWorldPartitionActorDescInstanceView::IsMainWorldOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 70 · function

```
bool FWorldPartitionActorDescInstanceView::IsMainWorldOnly() const
```

Возвращает результат ActorDescInstance->IsMainWorldOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает ActorDescInstance->IsMainWorldOnly()
```

<a id="sym-1392426"></a>

## FWorldPartitionActorDescInstanceView::IsListedInSceneOutliner

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 71 · function

```
bool FWorldPartitionActorDescInstanceView::IsListedInSceneOutliner() const
```

Возвращает результат ActorDescInstance->IsListedInSceneOutliner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает ActorDescInstance->IsListedInSceneOutliner()
```

<a id="sym-1392427"></a>

## FWorldPartitionActorDescInstanceView::GetSceneOutlinerParent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 72 · function

```
const FGuid & FWorldPartitionActorDescInstanceView::GetSceneOutlinerParent() const
```

Возвращает результат ActorDescInstance->GetSceneOutlinerParent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–72

```
72 Возвращает ActorDescInstance->GetSceneOutlinerParent()
```

<a id="sym-1392428"></a>

## FWorldPartitionActorDescInstanceView::CheckForErrors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 74 · function

```
void FWorldPartitionActorDescInstanceView::CheckForErrors(IStreamingGenerationErrorHandler * ErrorHandler) const
```

AST · строки 74–74

```
74 Вызывает GetActorDesc()->CheckForErrors(this, ErrorHandler)
```

<a id="sym-1392429"></a>

## FWorldPartitionActorDescInstanceView::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 76 · function

```
FString FWorldPartitionActorDescInstanceView::ToString(FWorldPartitionActorDesc::EToStringMode Mode) const
```

Возвращает результат ActorDescInstance->ToString с аргументами Mode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает ActorDescInstance->ToString(Mode)
```

<a id="sym-1392430"></a>

## FWorldPartitionActorDescInstanceView::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 77 · function

```
const FWorldPartitionActorDesc * FWorldPartitionActorDescInstanceView::GetActorDesc() const
```

Возвращает результат ActorDescInstance->GetActorDesc без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает ActorDescInstance->GetActorDesc()
```

<a id="sym-1392431"></a>

## FWorldPartitionActorDescInstanceView::HasResolvedDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 79 · function

```
bool FWorldPartitionActorDescInstanceView::HasResolvedDataLayerInstanceNames() const
```

Возвращает результат ActorDescInstance->HasResolvedDataLayerInstanceNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает ActorDescInstance->HasResolvedDataLayerInstanceNames()
```

<a id="sym-1392432"></a>

## FWorldPartitionActorDescInstanceView::GetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 80 · function

```
const FDataLayerInstanceNames & FWorldPartitionActorDescInstanceView::GetDataLayerInstanceNames() const
```

Возвращает результат ActorDescInstance->GetDataLayerInstanceNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–80

```
80 Возвращает ActorDescInstance->GetDataLayerInstanceNames()
```

<a id="sym-1392433"></a>

## FWorldPartitionActorDescInstanceView::GetActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 82 · function

```
AActor * FWorldPartitionActorDescInstanceView::GetActor(bool bEvenIfPendingKill=true,bool bEvenIfUnreachable=false) const
```

Возвращает результат ActorDescInstance->GetActor с аргументами bEvenIfPendingKill, bEvenIfUnreachable. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает ActorDescInstance->GetActor(bEvenIfPendingKill, bEvenIfUnreachable)
```

<a id="sym-1392434"></a>

## FWorldPartitionActorDescInstanceView::IsLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 83 · function

```
bool FWorldPartitionActorDescInstanceView::IsLoaded(bool bEvenIfPendingKill=false) const
```

Возвращает результат ActorDescInstance->IsLoaded с аргументами bEvenIfPendingKill. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает ActorDescInstance->IsLoaded(bEvenIfPendingKill)
```

<a id="sym-1392435"></a>

## FWorldPartitionActorDescInstanceView::GetContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceView.h, строка 85 · function

```
UActorDescContainerInstance * FWorldPartitionActorDescInstanceView::GetContainerInstance() const
```

Возвращает результат ActorDescInstance->GetContainerInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–85

```
85 Возвращает ActorDescInstance->GetContainerInstance()
```

<a id="sym-1392436"></a>

## IWorldPartitionActorDescInstanceView::~IWorldPartitionActorDescInstanceView

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 21 · prototype

```
IWorldPartitionActorDescInstanceView::~IWorldPartitionActorDescInstanceView()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1392437"></a>

## IWorldPartitionActorDescInstanceView::GetGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 23 · prototype

```
const FGuid & IWorldPartitionActorDescInstanceView::GetGuid() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392438"></a>

## IWorldPartitionActorDescInstanceView::GetBaseClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 25 · prototype

```
FTopLevelAssetPath IWorldPartitionActorDescInstanceView::GetBaseClass() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392439"></a>

## IWorldPartitionActorDescInstanceView::GetNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 26 · prototype

```
FTopLevelAssetPath IWorldPartitionActorDescInstanceView::GetNativeClass() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392440"></a>

## IWorldPartitionActorDescInstanceView::GetActorNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 27 · prototype

```
UClass * IWorldPartitionActorDescInstanceView::GetActorNativeClass() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392441"></a>

## IWorldPartitionActorDescInstanceView::GetRuntimeGrid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 29 · prototype

```
FName IWorldPartitionActorDescInstanceView::GetRuntimeGrid() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392442"></a>

## IWorldPartitionActorDescInstanceView::GetIsSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 30 · prototype

```
bool IWorldPartitionActorDescInstanceView::GetIsSpatiallyLoaded() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392443"></a>

## IWorldPartitionActorDescInstanceView::GetActorIsEditorOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 31 · prototype

```
bool IWorldPartitionActorDescInstanceView::GetActorIsEditorOnly() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392444"></a>

## IWorldPartitionActorDescInstanceView::GetActorIsEditorOnlyLoadedInPIE

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 32 · prototype

```
bool IWorldPartitionActorDescInstanceView::GetActorIsEditorOnlyLoadedInPIE() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392445"></a>

## IWorldPartitionActorDescInstanceView::GetActorIsRuntimeOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 33 · prototype

```
bool IWorldPartitionActorDescInstanceView::GetActorIsRuntimeOnly() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392446"></a>

## IWorldPartitionActorDescInstanceView::IsRuntimeRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 34 · prototype

```
bool IWorldPartitionActorDescInstanceView::IsRuntimeRelevant() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392447"></a>

## IWorldPartitionActorDescInstanceView::IsEditorRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 35 · prototype

```
bool IWorldPartitionActorDescInstanceView::IsEditorRelevant() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392448"></a>

## IWorldPartitionActorDescInstanceView::IsUsingDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 37 · prototype

```
bool IWorldPartitionActorDescInstanceView::IsUsingDataLayerAsset() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392449"></a>

## IWorldPartitionActorDescInstanceView::GetDataLayers

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 38 · prototype

```
TArray<FName> IWorldPartitionActorDescInstanceView::GetDataLayers() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392450"></a>

## IWorldPartitionActorDescInstanceView::GetActorIsHLODRelevant

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 40 · prototype

```
bool IWorldPartitionActorDescInstanceView::GetActorIsHLODRelevant() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392451"></a>

## IWorldPartitionActorDescInstanceView::GetHLODLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 41 · prototype

```
FSoftObjectPath IWorldPartitionActorDescInstanceView::GetHLODLayer() const
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392452"></a>

## IWorldPartitionActorDescInstanceView::GetTags

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 43 · prototype

```
const TArray<FName> & IWorldPartitionActorDescInstanceView::GetTags() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392453"></a>

## IWorldPartitionActorDescInstanceView::GetActorPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 44 · prototype

```
FName IWorldPartitionActorDescInstanceView::GetActorPackage() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392454"></a>

## IWorldPartitionActorDescInstanceView::GetActorSoftPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 45 · prototype

```
FSoftObjectPath IWorldPartitionActorDescInstanceView::GetActorSoftPath() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392455"></a>

## IWorldPartitionActorDescInstanceView::GetActorLabel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 46 · prototype

```
FName IWorldPartitionActorDescInstanceView::GetActorLabel() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392456"></a>

## IWorldPartitionActorDescInstanceView::GetActorName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 47 · prototype

```
FName IWorldPartitionActorDescInstanceView::GetActorName() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392457"></a>

## IWorldPartitionActorDescInstanceView::GetFolderPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 48 · prototype

```
FName IWorldPartitionActorDescInstanceView::GetFolderPath() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392458"></a>

## IWorldPartitionActorDescInstanceView::GetFolderGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 49 · prototype

```
const FGuid & IWorldPartitionActorDescInstanceView::GetFolderGuid() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392459"></a>

## IWorldPartitionActorDescInstanceView::GetEditorBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 51 · prototype

```
FBox IWorldPartitionActorDescInstanceView::GetEditorBounds() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392460"></a>

## IWorldPartitionActorDescInstanceView::GetRuntimeBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 52 · prototype

```
FBox IWorldPartitionActorDescInstanceView::GetRuntimeBounds() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392461"></a>

## IWorldPartitionActorDescInstanceView::GetProperty

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 54 · prototype

```
bool IWorldPartitionActorDescInstanceView::GetProperty(FName PropertyName,FName * PropertyValue) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392462"></a>

## IWorldPartitionActorDescInstanceView::HasProperty

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 55 · prototype

```
bool IWorldPartitionActorDescInstanceView::HasProperty(FName PropertyName) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392463"></a>

## IWorldPartitionActorDescInstanceView::GetReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 57 · prototype

```
const TArray<FGuid> & IWorldPartitionActorDescInstanceView::GetReferences() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392464"></a>

## IWorldPartitionActorDescInstanceView::GetEditorOnlyReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 58 · prototype

```
const TArray<FGuid> & IWorldPartitionActorDescInstanceView::GetEditorOnlyReferences() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392465"></a>

## IWorldPartitionActorDescInstanceView::IsEditorOnlyReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 59 · prototype

```
bool IWorldPartitionActorDescInstanceView::IsEditorOnlyReference(const FGuid & ReferenceGuid) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392466"></a>

## IWorldPartitionActorDescInstanceView::GetParentActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 61 · prototype

```
const FGuid & IWorldPartitionActorDescInstanceView::GetParentActor() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392467"></a>

## IWorldPartitionActorDescInstanceView::GetContentBundleGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 63 · prototype

```
FGuid IWorldPartitionActorDescInstanceView::GetContentBundleGuid() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392468"></a>

## IWorldPartitionActorDescInstanceView::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 64 · prototype

```
const FSoftObjectPath & IWorldPartitionActorDescInstanceView::GetExternalDataLayerAsset() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392469"></a>

## IWorldPartitionActorDescInstanceView::IsChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 66 · prototype

```
bool IWorldPartitionActorDescInstanceView::IsChildContainerInstance() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392470"></a>

## IWorldPartitionActorDescInstanceView::GetChildContainerPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 67 · prototype

```
FName IWorldPartitionActorDescInstanceView::GetChildContainerPackage() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392471"></a>

## IWorldPartitionActorDescInstanceView::GetChildContainerFilterType

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 68 · prototype

```
EWorldPartitionActorFilterType IWorldPartitionActorDescInstanceView::GetChildContainerFilterType() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392472"></a>

## IWorldPartitionActorDescInstanceView::GetChildContainerFilter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 69 · prototype

```
const FWorldPartitionActorFilter * IWorldPartitionActorDescInstanceView::GetChildContainerFilter() const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392473"></a>

## IWorldPartitionActorDescInstanceView::GetChildContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 70 · prototype

```
bool IWorldPartitionActorDescInstanceView::GetChildContainerInstance(FWorldPartitionActorDesc::FContainerInstance & OutContainerInstance) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392474"></a>

## IWorldPartitionActorDescInstanceView::IsMainWorldOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 72 · prototype

```
bool IWorldPartitionActorDescInstanceView::IsMainWorldOnly() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392475"></a>

## IWorldPartitionActorDescInstanceView::IsListedInSceneOutliner

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 73 · prototype

```
bool IWorldPartitionActorDescInstanceView::IsListedInSceneOutliner() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392476"></a>

## IWorldPartitionActorDescInstanceView::GetSceneOutlinerParent

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 74 · prototype

```
const FGuid & IWorldPartitionActorDescInstanceView::GetSceneOutlinerParent() const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392477"></a>

## IWorldPartitionActorDescInstanceView::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 76 · prototype

```
FString IWorldPartitionActorDescInstanceView::ToString(FWorldPartitionActorDesc::EToStringMode Mode) const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392478"></a>

## IWorldPartitionActorDescInstanceView::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 77 · prototype

```
const FWorldPartitionActorDesc * IWorldPartitionActorDescInstanceView::GetActorDesc() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392479"></a>

## IWorldPartitionActorDescInstanceView::GetActorLabelOrName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 79 · function

```
FName IWorldPartitionActorDescInstanceView::GetActorLabelOrName() const
```

AST · строки 79–79

```
79 Возвращает GetActorLabel().IsNone() ? GetActorName() : GetActorLabel()
```

<a id="sym-1392480"></a>

## IWorldPartitionActorDescInstanceView::HasResolvedDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 81 · prototype

```
bool IWorldPartitionActorDescInstanceView::HasResolvedDataLayerInstanceNames() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392481"></a>

## IWorldPartitionActorDescInstanceView::GetDataLayerInstanceNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 82 · prototype

```
const FDataLayerInstanceNames & IWorldPartitionActorDescInstanceView::GetDataLayerInstanceNames() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392482"></a>

## IWorldPartitionActorDescInstanceView::GetActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 84 · prototype

```
AActor * IWorldPartitionActorDescInstanceView::GetActor(bool bEvenIfPendingKill=true,bool bEvenIfUnreachable=false) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392483"></a>

## IWorldPartitionActorDescInstanceView::IsLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 85 · prototype

```
bool IWorldPartitionActorDescInstanceView::IsLoaded(bool bEvenIfPendingKill=false) const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392484"></a>

## IWorldPartitionActorDescInstanceView::GetContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 87 · prototype

```
UActorDescContainerInstance * IWorldPartitionActorDescInstanceView::GetContainerInstance() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392485"></a>

## IWorldPartitionActorDescInstanceView::CheckForErrors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescInstanceViewInterface.h, строка 89 · prototype

```
void IWorldPartitionActorDescInstanceView::CheckForErrors(IStreamingGenerationErrorHandler * ErrorHandler) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392486"></a>

## FWorldPartitionActorDescUtils::ActorMetaDataClassTagName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 16 · prototype

```
FName FWorldPartitionActorDescUtils::ActorMetaDataClassTagName()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363098)

Комментарий исходника

```
@return The asset registry tag name for ActorMetaDataClass
```

<a id="sym-1392487"></a>

## FWorldPartitionActorDescUtils::ActorMetaDataTagName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 19 · prototype

```
FName FWorldPartitionActorDescUtils::ActorMetaDataTagName()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363099)

Комментарий исходника

```
@return The asset registry tag name for ActorMetaData
```

<a id="sym-1392488"></a>

## FWorldPartitionActorDescUtils::FActorDescInitParams::FActorDescInitParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 23 · function

```
FWorldPartitionActorDescUtils::FActorDescInitParams::FActorDescInitParams()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1392489"></a>

## FWorldPartitionActorDescUtils::FActorDescInitParams::FActorDescInitParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 24 · prototype

```
FWorldPartitionActorDescUtils::FActorDescInitParams::FActorDescInitParams(const AActor * InActor)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363094)

<a id="sym-1392490"></a>

## FWorldPartitionActorDescUtils::FActorDescInitParams::FActorDescInitParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 25 · prototype

```
FWorldPartitionActorDescUtils::FActorDescInitParams::FActorDescInitParams(const FString & InString)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363096)

<a id="sym-1392491"></a>

## FWorldPartitionActorDescUtils::FActorDescInitParams::ToString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 27 · prototype

```
FString FWorldPartitionActorDescUtils::FActorDescInitParams::ToString() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363097)

<a id="sym-1392492"></a>

## FWorldPartitionActorDescUtils::IsValidActorDescriptorFromAssetData

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 40 · prototype

```
bool FWorldPartitionActorDescUtils::IsValidActorDescriptorFromAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363100)

Комментарий исходника

```
Checks if the provided asset data contains a valid actor descriptor.
@param InAssetData	The asset data to look into.
@return				Whether the provideed asset data contains a valid actor descriptor or not.
```

<a id="sym-1392493"></a>

## FWorldPartitionActorDescUtils::GetActorNativeClassFromAssetData

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 47 · prototype

```
UClass * FWorldPartitionActorDescUtils::GetActorNativeClassFromAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363101)

Комментарий исходника

```
Retrieve the actor's native class from the asset data.
@param InAssetData	The asset data to look into.
@return				The actor's native class.
```

<a id="sym-1392494"></a>

## FWorldPartitionActorDescUtils::GetActorNativeClassFromString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 54 · prototype

```
UClass * FWorldPartitionActorDescUtils::GetActorNativeClassFromString(const FString & InClassPath)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363102)

Комментарий исходника

```
Retrieve the actor's native class from the string.
@param InClassPath	The class path to resolve.
@return				The actor's native class.
```

<a id="sym-1392495"></a>

## FWorldPartitionActorDescUtils::GetActorDescriptorFromInitParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 62 · prototype

```
TUniquePtr<FWorldPartitionActorDesc> FWorldPartitionActorDescUtils::GetActorDescriptorFromInitParams(const FActorDescInitParams & InActorDescInitParams,FName InPackageName)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363104)

Комментарий исходника

```
Creates a valid actor descriptor from the provided actor descriptor init params.
@param InActorDescInitParams	The actor dfescriptor input params.
@param InPackageName			The package name the actor descriptor comes from.
@return						Actor descriptor retrieved from the provided asset data.
```

<a id="sym-1392496"></a>

## FWorldPartitionActorDescUtils::GetActorDescriptorFromAssetData

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 70 · prototype

```
TUniquePtr<FWorldPartitionActorDesc> FWorldPartitionActorDescUtils::GetActorDescriptorFromAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363105)

Комментарий исходника

```
Creates a valid actor descriptor from the provided asset data.
@param InAssetData	The asset data to look into.
@return				Actor descriptor retrieved from the provided asset data.
```

<a id="sym-1392497"></a>

## FWorldPartitionActorDescUtils::AppendAssetDataTagsFromActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 77 · prototype

```
void FWorldPartitionActorDescUtils::AppendAssetDataTagsFromActor(const AActor * InActor,FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363106)

Комментарий исходника

```
Appends the actor's actor descriptor data into the provided asset registry tags.
@param InActor		The actor that will append its actor descriptor.
@param Context		Context to output into.
```

<a id="sym-1392498"></a>

## FWorldPartitionActorDescUtils::GetAssetDataFromActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 84 · prototype

```
FString FWorldPartitionActorDescUtils::GetAssetDataFromActorDescriptor(TUniquePtr<FWorldPartitionActorDesc> & InActorDesc)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363108)

Комментарий исходника

```
Return the actor descriptor data.
@param InActorDesc	The actor descriptor that will generate the data.
@return				The actor descriptor data.
```

<a id="sym-1392499"></a>

## FWorldPartitionActorDescUtils::GetPatchedAssetDataFromAssetData

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 93 · prototype

```
bool FWorldPartitionActorDescUtils::GetPatchedAssetDataFromAssetData(const FAssetData & InAssetData,FString & OutAssetData,FWorldPartitionAssetDataPatcher * InAssetDataPatcher)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363109)

Комментарий исходника

```
Patches an actor descriptor's asset data
@param InAssetData			The asset data to be patched.
@param OutAssetData			The patched asset data.
@param InAssetDataPatcher	The patcher object.
@return						The actor descriptor patched data.
```

<a id="sym-1392500"></a>

## FWorldPartitionActorDescUtils::UpdateActorDescriptorFromActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 100 · prototype

```
void FWorldPartitionActorDescUtils::UpdateActorDescriptorFromActor(const AActor * InActor,TUniquePtr<FWorldPartitionActorDesc> & OutActorDesc)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363110)

Комментарий исходника

```
Update an actor descriptor with new values coming from the provided actor.
@param InActor		The actor to update from.
@param OutActorDesc	Actor descriptor unique pointer that will get updated with the new actor descriptor.
```

<a id="sym-1392501"></a>

## FWorldPartitionActorDescUtils::UpdateActorDescriptorFromActorDescriptor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 107 · prototype

```
void FWorldPartitionActorDescUtils::UpdateActorDescriptorFromActorDescriptor(TUniquePtr<FWorldPartitionActorDesc> & InActorDesc,TUniquePtr<FWorldPartitionActorDesc> & OutActorDesc)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363111)

Комментарий исходника

```
Update an actor descriptor with new values coming from the provided actor descriptor.
@param InActorDesc	The actor descriptor to update from.
@param OutActorDesc	Actor descriptor unique pointer that will get updated with the new actor descriptor.
```

<a id="sym-1392502"></a>

## FWorldPartitionActorDescUtils::ReplaceActorDescriptorPointerFromActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 115 · prototype

```
void FWorldPartitionActorDescUtils::ReplaceActorDescriptorPointerFromActor(const AActor * InOldActor,AActor * InNewActor,FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363112)

Комментарий исходника

```
Replaces the actor descriptor's actor pointer with the provided new actor pointer.
@param InOldActor	The old actor that the provided actor descriptor was representing.
@param InNewActor	The new actor that the provided actor descriptor should be representing.
@param InActorDescInstance	Actor descriptor instance that will get its actor pointer updated.
```

<a id="sym-1392503"></a>

## FWorldPartitionActorDescUtils::GetNativeClassFromClassName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescUtils.h, строка 117 · prototype

```
UClass * FWorldPartitionActorDescUtils::GetNativeClassFromClassName(FName InClassName)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363113)

<a id="sym-1392504"></a>

## TActorDescViewMap::ForEachActorDescView

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 17 · function

```
void TActorDescViewMap::ForEachActorDescView(Func InFunc)
```

AST · строки 17–28

```
19 Объявляет — TOverrideVoidReturnInvoker Invoker(true, InFunc);
21 Перебор — for (TUniquePtr<Type>& ActorDescView : ActorDescViewList)
23   Если (!Invoker(*((Type*)ActorDescView.Get())))
25     Завершает вызов без значения
```

<a id="sym-1392505"></a>

## TActorDescViewMap::FindByGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 30 · function

```
Type * TActorDescViewMap::FindByGuid(const FGuid & InGuid)
```

AST · строки 30–37

```
32 Если (Type** ActorDescViewPtr = ActorDescViewsByGuid.Find(InGuid))
34   Возвращает *ActorDescViewPtr
36 Возвращает nullptr
```

<a id="sym-1392506"></a>

## TActorDescViewMap::FindByGuidChecked

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 39 · function

```
Type & TActorDescViewMap::FindByGuidChecked(const FGuid & InGuid)
```

Границы Ctags · строки 39–42

```
41 Возвращает *ActorDescViewsByGuid.FindChecked(InGuid)
```

<a id="sym-1392507"></a>

## TActorDescViewMap::TActorDescViewMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 45 · function

```
TActorDescViewMap::TActorDescViewMap()
```

AST · строки 45–46

```
46 Пустое тело функции.
```

<a id="sym-1392508"></a>

## TActorDescViewMap::TActorDescViewMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 49 · prototype

```
TActorDescViewMap::TActorDescViewMap(const TActorDescViewMap &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1392509"></a>

## TActorDescViewMap::TActorDescViewMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 50 · prototype

```
TActorDescViewMap::TActorDescViewMap(TActorDescViewMap &&)
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1392510"></a>

## TActorDescViewMap::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 51 · prototype

```
TActorDescViewMap & TActorDescViewMap::operator =(const TActorDescViewMap &)
```

Явное объявление · строки 51–51

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1392511"></a>

## TActorDescViewMap::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 52 · prototype

```
TActorDescViewMap & TActorDescViewMap::operator =(TActorDescViewMap &&)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1392512"></a>

## TActorDescViewMap::Emplace

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 54 · function

```
Type * TActorDescViewMap::Emplace(const FGuid & InActorGuid,const Type & InActorDescView)
```

AST · строки 54–65

```
56 Объявляет — Type* NewActorDescView = (Type*)ActorDescViewList.Emplace_GetRef(MakeUnique<Type>(InActorDescView)).Get();
58 Объявляет — const UClass* NativeClass = NewActorDescView->GetActorNativeClass();
59 Объявляет — const FName NativeClassName = NativeClass->GetFName();
61 Вызывает ActorDescViewsByGuid.Emplace(InActorGuid, NewActorDescView)
62 Вызывает ActorDescViewsByClass.Add(NativeClassName, NewActorDescView)
64 Возвращает NewActorDescView
```

<a id="sym-1392513"></a>

## TActorDescViewMap::Emplace

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 67 · function

```
Type * TActorDescViewMap::Emplace(const FWorldPartitionActorDesc * InActorDesc)
```

AST · строки 67–70

```
69 Возвращает Emplace(InActorDesc->GetGuid(), Type(InActorDesc))
```

<a id="sym-1392514"></a>

## TActorDescViewMap::Num

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 72 · function

```
int32 TActorDescViewMap::Num() const
```

Возвращает результат ActorDescViewList.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает ActorDescViewList.Num()
```

<a id="sym-1392515"></a>

## TActorDescViewMap::ForEachActorDescView

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 78 · function

```
void TActorDescViewMap::ForEachActorDescView(Func InFunc) const
```

AST · строки 78–89

```
80 Объявляет — TOverrideVoidReturnInvoker Invoker(true, InFunc);
82 Перебор — for (const TUniquePtr<Type>& ActorDescView : ActorDescViewList)
84   Если (!Invoker(*ActorDescView))
86     Завершает вызов без значения
```

<a id="sym-1392516"></a>

## TActorDescViewMap::FindByGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 91 · function

```
const Type * TActorDescViewMap::FindByGuid(const FGuid & InGuid) const
```

AST · строки 91–98

```
93 Если (const Type* const* ActorDescViewPtr = ActorDescViewsByGuid.Find(InGuid))
95   Возвращает *ActorDescViewPtr
97 Возвращает nullptr
```

<a id="sym-1392517"></a>

## TActorDescViewMap::FindByGuidChecked

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 100 · function

```
const Type & TActorDescViewMap::FindByGuidChecked(const FGuid & InGuid) const
```

Границы Ctags · строки 100–103

```
102 Возвращает *ActorDescViewsByGuid.FindChecked(InGuid)
```

<a id="sym-1392518"></a>

## TActorDescViewMap::FindByExactNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 106 · function

```
TArray<const Type * > TActorDescViewMap::FindByExactNativeClass() const
```

AST · строки 106–109

```
108 Возвращает FindByExactNativeClass(ClassType::StaticClass())
```

<a id="sym-1392519"></a>

## TActorDescViewMap::FindByExactNativeClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 111 · function

```
TArray<const Type * > TActorDescViewMap::FindByExactNativeClass(UClass * InExactNativeClass) const
```

AST · строки 111–118

```
113 Вызывает check(InExactNativeClass->IsNative())
114 Объявляет — const FName NativeClassName = InExactNativeClass->GetFName();
115 Объявляет — TArray<const Type*> Result;
116 Вызывает ActorDescViewsByClass.MultiFind(NativeClassName, Result)
117 Возвращает Result
```

<a id="sym-1392520"></a>

## TActorDescViewMap::GetActorDescViewsByGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorDescViewMap.h, строка 120 · function

```
const TMap<FGuid,Type * > & TActorDescViewMap::GetActorDescViewsByGuid() const
```

Границы Ctags · строки 120–120

```
120 Возвращает ActorDescViewsByGuid
```

<a id="sym-1392521"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::ILoaderAdapter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 32 · prototype

```
IWorldPartitionActorLoaderInterface::ILoaderAdapter::ILoaderAdapter(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363118)

<a id="sym-1392522"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::~ILoaderAdapter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 33 · prototype

```
IWorldPartitionActorLoaderInterface::ILoaderAdapter::~ILoaderAdapter()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363119)

<a id="sym-1392523"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::Load

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 35 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::Load()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363120)

<a id="sym-1392524"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::Unload

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 36 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::Unload()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363121)

<a id="sym-1392525"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::IsLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 37 · prototype

```
bool IWorldPartitionActorLoaderInterface::ILoaderAdapter::IsLoaded() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363122)

<a id="sym-1392526"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 39 · function

```
UWorld * IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetWorld() const
```

AST · строки 39–39

```
39 Возвращает World
```

<a id="sym-1392527"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetUserCreated

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 41 · function

```
bool IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetUserCreated() const
```

AST · строки 41–41

```
41 Возвращает bUserCreated
```

<a id="sym-1392528"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::SetUserCreated

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 42 · function

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::SetUserCreated(bool bValue)
```

Выполняет присваивание bUserCreated из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–42

```
42 Записывает в bUserCreated значение bValue
```

<a id="sym-1392529"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetBoundingBox

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 45 · function

```
TOptional<FBox> IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetBoundingBox() const
```

AST · строки 45–45

```
45 Возвращает TOptional<FBox>()
```

<a id="sym-1392530"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetLabel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 46 · function

```
TOptional<FString> IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetLabel() const
```

AST · строки 46–46

```
46 Возвращает TOptional<FString>()
```

<a id="sym-1392531"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetColor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 47 · function

```
TOptional<FColor> IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetColor() const
```

AST · строки 47–47

```
47 Возвращает TOptional<FColor>()
```

<a id="sym-1392532"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::OnActorDescContainerInstanceInitialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 50 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::OnActorDescContainerInstanceInitialize(UActorDescContainerInstance * ContainerInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363128)

<a id="sym-1392533"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::OnActorDescContainerInstanceUninitialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 51 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::OnActorDescContainerInstanceUninitialize(UActorDescContainerInstance * ContainerInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363129)

<a id="sym-1392534"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::ForEachActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 54 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::ForEachActor(TFunctionRef<void (const FWorldPartitionHandle &)> InOperation) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392535"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::ShouldActorBeLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 56 · prototype

```
bool IWorldPartitionActorLoaderInterface::ILoaderAdapter::ShouldActorBeLoaded(const FWorldPartitionHandle & Actor) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363130)

<a id="sym-1392536"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::RegisterDelegates

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 58 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::RegisterDelegates()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363123)

<a id="sym-1392537"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::UnregisterDelegates

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 59 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::UnregisterDelegates()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363124)

<a id="sym-1392538"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::PassActorDescFilter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 62 · prototype

```
bool IWorldPartitionActorLoaderInterface::ILoaderAdapter::PassActorDescFilter(const FWorldPartitionHandle & Actor) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363125)

Комментарий исходника

```
Actors filtering
```

<a id="sym-1392539"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::RefreshLoadedState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 63 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::RefreshLoadedState()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363126)

<a id="sym-1392540"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::PostLoadedStateChanged

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 65 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::PostLoadedStateChanged(int32 NumLoads,int32 NumUnloads,bool bClearTransactions)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363131)

<a id="sym-1392541"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::AddReferenceToActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 66 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::AddReferenceToActor(FWorldPartitionHandle & Actor)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363132)

<a id="sym-1392542"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::RemoveReferenceToActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 67 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::RemoveReferenceToActor(FWorldPartitionHandle & Actor)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363134)

<a id="sym-1392543"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::OnRefreshLoadedState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 68 · prototype

```
void IWorldPartitionActorLoaderInterface::ILoaderAdapter::OnRefreshLoadedState(bool bFromUserOperation)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363135)

<a id="sym-1392544"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetContainerReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 71 · prototype

```
FActorReferenceMap & IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetContainerReferences(UActorDescContainerInstance * InContainerInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363138)

Комментарий исходника

```
Helpers
```

<a id="sym-1392545"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetContainerReferencesConst

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 72 · prototype

```
const FActorReferenceMap * IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetContainerReferencesConst(UActorDescContainerInstance * InContainerInstance) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1392546"></a>

## IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetLoadedChildWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 73 · prototype

```
UWorldPartition * IWorldPartitionActorLoaderInterface::ILoaderAdapter::GetLoadedChildWorldPartition(const FWorldPartitionHandle & Handle) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363140)

<a id="sym-1392547"></a>

## IWorldPartitionActorLoaderInterface::GetLoaderAdapter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 84 · prototype

```
ILoaderAdapter * IWorldPartitionActorLoaderInterface::GetLoaderAdapter()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392548"></a>

## IWorldPartitionActorLoaderInterface::FActorDescFilter::~FActorDescFilter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 89 · prototype

```
IWorldPartitionActorLoaderInterface::FActorDescFilter::~FActorDescFilter()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1392549"></a>

## IWorldPartitionActorLoaderInterface::FActorDescFilter::PassFilter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 90 · prototype

```
bool IWorldPartitionActorLoaderInterface::FActorDescFilter::PassFilter(class UWorld *,const FWorldPartitionHandle &)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392550"></a>

## IWorldPartitionActorLoaderInterface::FActorDescFilter::GetFilterPriority

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 93 · prototype

```
uint32 IWorldPartitionActorLoaderInterface::FActorDescFilter::GetFilterPriority() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392551"></a>

## IWorldPartitionActorLoaderInterface::FActorDescFilter::GetFilterReason

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 94 · prototype

```
FText * IWorldPartitionActorLoaderInterface::FActorDescFilter::GetFilterReason() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392552"></a>

## IWorldPartitionActorLoaderInterface::RegisterActorDescFilter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 97 · prototype

```
void IWorldPartitionActorLoaderInterface::RegisterActorDescFilter(const TSharedRef<FActorDescFilter> & InActorDescFilter)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363116)

<a id="sym-1392553"></a>

## IWorldPartitionActorLoaderInterface::RefreshLoadedState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 99 · prototype

```
void IWorldPartitionActorLoaderInterface::RefreshLoadedState(bool bIsFromUserChange)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363136)

<a id="sym-1392554"></a>

## IWorldPartitionActorLoaderInterface::GetLoadedChildWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 102 · prototype

```
UWorldPartition * IWorldPartitionActorLoaderInterface::GetLoadedChildWorldPartition(const FWorldPartitionHandle & Handle)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363141)

<a id="sym-1392555"></a>

## IWorldPartitionActorLoaderInterface::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionActorLoaderInterface.h, строка 104 · prototype

```
IWorldPartitionActorLoaderInterface::DECLARE_EVENT_OneParam(IWorldPartitionActorLoaderInterface,FOnActorLoaderInterfaceRefreshState,bool)
```

Явное объявление · строки 104–104

```
Объявляет событие. Аргументы объявления — (IWorldPartitionActorLoaderInterface,FOnActorLoaderInterfaceRefreshState,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1392556"></a>

## FActorDesc::FActorDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 25 · prototype

```
GENERATED_USTRUCT_BODY () FActorDesc::FActorDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1392557"></a>

## FActorDesc::FActorDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 28 · prototype

```
FActorDesc::FActorDesc(const FWorldPartitionActorDescInstance & InActorDesc)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364172)

<a id="sym-1392558"></a>

## UWorldPartitionBlueprintLibrary::GetEditorWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 86 · prototype

```
UWorld * UWorldPartitionBlueprintLibrary::GetEditorWorld()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364173)

<a id="sym-1392559"></a>

## UWorldPartitionBlueprintLibrary::GetWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 87 · prototype

```
UWorldPartition * UWorldPartitionBlueprintLibrary::GetWorldPartition()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364174)

<a id="sym-1392560"></a>

## UWorldPartitionBlueprintLibrary::OnWorldPartitionUninitialized

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 89 · prototype

```
void UWorldPartitionBlueprintLibrary::OnWorldPartitionUninitialized(UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364175)

<a id="sym-1392561"></a>

## UWorldPartitionBlueprintLibrary::GetActorDescs

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 93 · prototype

```
bool UWorldPartitionBlueprintLibrary::GetActorDescs(const UWorldPartition * WorldPartition,TArray<FActorDesc> & OutActorDescs)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364176)

<a id="sym-1392562"></a>

## UWorldPartitionBlueprintLibrary::GetActorDescs

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 94 · prototype

```
bool UWorldPartitionBlueprintLibrary::GetActorDescs(const UActorDescContainerInstance * InContainer,TArray<FActorDesc> & OutActorDescs)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364178)

<a id="sym-1392563"></a>

## UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 95 · prototype

```
bool UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs(UWorldPartition * WorldPartition,const FBox & InBox,TArray<FActorDesc> & OutActorDescs)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364180)

<a id="sym-1392564"></a>

## UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 96 · prototype

```
bool UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs(const UActorDescContainerInstance * InContainerInstance,const FBox & InBox,TArray<FActorDesc> & OutActorDescs)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364182)

<a id="sym-1392565"></a>

## UWorldPartitionBlueprintLibrary::HandleIntersectingActorDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 97 · prototype

```
bool UWorldPartitionBlueprintLibrary::HandleIntersectingActorDesc(const FWorldPartitionActorDescInstance * ActorDescInstance,const FBox & InBox,TArray<FActorDesc> & OutActorDescs)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364179)

<a id="sym-1392566"></a>

## UWorldPartitionBlueprintLibrary::GetEditorWorldBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 106 · prototype

```
FBox UWorldPartitionBlueprintLibrary::GetEditorWorldBounds()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364183)

Комментарий исходника

```
Gets the editor world bounds, which includes all actor descriptors.
@return The editor world bounds.
```

<a id="sym-1392567"></a>

## UWorldPartitionBlueprintLibrary::GetRuntimeWorldBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 113 · prototype

```
FBox UWorldPartitionBlueprintLibrary::GetRuntimeWorldBounds()
```

[Разбор связанной реализации](symbols-1365.md#sym-1364184)

Комментарий исходника

```
Gets the runtime world bounds, which only includes actor descriptors that aren't editor only.
@return The runtime world bounds.
```

<a id="sym-1392568"></a>

## UWorldPartitionBlueprintLibrary::LoadActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 119 · prototype

```
void UWorldPartitionBlueprintLibrary::LoadActors(const TArray<FGuid> & InActorsToLoad)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364185)

Комментарий исходника

```
Load actors
```

<a id="sym-1392569"></a>

## UWorldPartitionBlueprintLibrary::UnloadActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 125 · prototype

```
void UWorldPartitionBlueprintLibrary::UnloadActors(const TArray<FGuid> & InActorsToUnload)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364186)

Комментарий исходника

```
Unload actors
```

<a id="sym-1392570"></a>

## UWorldPartitionBlueprintLibrary::PinActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 131 · prototype

```
void UWorldPartitionBlueprintLibrary::PinActors(const TArray<FGuid> & InActorsToPin)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364187)

Комментарий исходника

```
Pin actors
```

<a id="sym-1392571"></a>

## UWorldPartitionBlueprintLibrary::UnpinActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 137 · prototype

```
void UWorldPartitionBlueprintLibrary::UnpinActors(const TArray<FGuid> & InActorsToUnpin)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364188)

Комментарий исходника

```
Unpin actors
```

<a id="sym-1392572"></a>

## UWorldPartitionBlueprintLibrary::GetActorDescs

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 144 · prototype

```
bool UWorldPartitionBlueprintLibrary::GetActorDescs(TArray<FActorDesc> & OutActorDescs)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364189)

Комментарий исходника

```
Gets all the actor descriptors into the provided array, recursing into actor containers.
@return True if the operation was successful.
```

<a id="sym-1392573"></a>

## UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 151 · prototype

```
bool UWorldPartitionBlueprintLibrary::GetIntersectingActorDescs(const FBox & InBox,TArray<FActorDesc> & OutActorDescs)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364190)

Комментарий исходника

```
Gets all the actor descriptors intersecting the provided box into the provided array, recursing into actor containers.
@return True if the operation was successful.
```

<a id="sym-1392574"></a>

## UWorldPartitionBlueprintLibrary::GetActorDescsForActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 159 · prototype

```
bool UWorldPartitionBlueprintLibrary::GetActorDescsForActors(const TArray<AActor * > & InActors,TArray<FActorDesc> & OutActorDescs)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364191)

Комментарий исходника

```
Gets all the actor descriptors from the provided actor pointers, which represents descriptors on disk, e.g. will not 
reflect properties of unsaved actors.
@return True if the operation was successful.
```

<a id="sym-1392575"></a>

## UWorldPartitionBlueprintLibrary::GetDataLayerManager

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 165 · prototype

```
UDataLayerManager * UWorldPartitionBlueprintLibrary::GetDataLayerManager(class UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364192)

Комментарий исходника

```
Returns the Data Layer Manager for the current world context.
```

<a id="sym-1392576"></a>

## UWorldPartitionBlueprintLibrary::GetDataLayerManagerForObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionBlueprintLibrary.h, строка 171 · prototype

```
UDataLayerManager * UWorldPartitionBlueprintLibrary::GetDataLayerManagerForObject(class UObject * Object)
```

[Разбор связанной реализации](symbols-1365.md#sym-1364193)

Комментарий исходника

```
Returns the Data Layer Manager for the provided object.
```

<a id="sym-1392577"></a>

## FWorldPartitionClassDescRegistry::Get

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 21 · prototype

```
FWorldPartitionClassDescRegistry & FWorldPartitionClassDescRegistry::Get()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363153)

<a id="sym-1392578"></a>

## FWorldPartitionClassDescRegistry::TearDown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 22 · prototype

```
void FWorldPartitionClassDescRegistry::TearDown()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363154)

<a id="sym-1392579"></a>

## FWorldPartitionClassDescRegistry::Initialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 24 · prototype

```
void FWorldPartitionClassDescRegistry::Initialize()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363155)

<a id="sym-1392580"></a>

## FWorldPartitionClassDescRegistry::Uninitialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 25 · prototype

```
void FWorldPartitionClassDescRegistry::Uninitialize()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363156)

<a id="sym-1392581"></a>

## FWorldPartitionClassDescRegistry::IsInitialized

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 27 · prototype

```
bool FWorldPartitionClassDescRegistry::IsInitialized() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363157)

<a id="sym-1392582"></a>

## FWorldPartitionClassDescRegistry::PrefetchClassDescs

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 29 · prototype

```
void FWorldPartitionClassDescRegistry::PrefetchClassDescs(const TArray<FTopLevelAssetPath> & InClassPaths)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363158)

<a id="sym-1392583"></a>

## FWorldPartitionClassDescRegistry::IsRegisteredClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 31 · prototype

```
bool FWorldPartitionClassDescRegistry::IsRegisteredClass(const FTopLevelAssetPath & InClassPath) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363172)

<a id="sym-1392584"></a>

## FWorldPartitionClassDescRegistry::IsDerivedFrom

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 33 · prototype

```
bool FWorldPartitionClassDescRegistry::IsDerivedFrom(const FWorldPartitionActorDesc * InClassDesc,const FWorldPartitionActorDesc * InParentClassDesc) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363173)

<a id="sym-1392585"></a>

## FWorldPartitionClassDescRegistry::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 35 · prototype

```
FWorldPartitionClassDescRegistry::DECLARE_EVENT_OneParam(FWorldPartitionClassDescRegistry,FClassDescriptorUpdated,const FWorldPartitionActorDesc *)
```

Явное объявление · строки 35–35

```
Объявляет событие. Аргументы объявления — (FWorldPartitionClassDescRegistry,FClassDescriptorUpdated,const FWorldPartitionActorDesc *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1392586"></a>

## FWorldPartitionClassDescRegistry::OnClassDescriptorUpdated

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 36 · function

```
FClassDescriptorUpdated & FWorldPartitionClassDescRegistry::OnClassDescriptorUpdated()
```

Границы Ctags · строки 36–36

```
36 Возвращает ClassDescriptorUpdatedEvent
```

<a id="sym-1392587"></a>

## FWorldPartitionClassDescRegistry::PrefetchClassDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 39 · prototype

```
void FWorldPartitionClassDescRegistry::PrefetchClassDesc(UClass * InClass)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363178)

<a id="sym-1392588"></a>

## FWorldPartitionClassDescRegistry::RegisterClassDescriptor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 41 · prototype

```
void FWorldPartitionClassDescRegistry::RegisterClassDescriptor(FWorldPartitionActorDesc * InClassDesc)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363179)

<a id="sym-1392589"></a>

## FWorldPartitionClassDescRegistry::UnregisterClassDescriptor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 42 · prototype

```
void FWorldPartitionClassDescRegistry::UnregisterClassDescriptor(FWorldPartitionActorDesc * InClassDesc)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363180)

<a id="sym-1392590"></a>

## FWorldPartitionClassDescRegistry::RegisterClassDescriptorFromAssetData

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 44 · prototype

```
void FWorldPartitionClassDescRegistry::RegisterClassDescriptorFromAssetData(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363181)

<a id="sym-1392591"></a>

## FWorldPartitionClassDescRegistry::RegisterClassDescriptorFromActorClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 45 · prototype

```
void FWorldPartitionClassDescRegistry::RegisterClassDescriptorFromActorClass(const UClass * InActorClass)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363182)

<a id="sym-1392592"></a>

## FWorldPartitionClassDescRegistry::GetClassDescDefault

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 51 · prototype

```
const FWorldPartitionActorDesc * FWorldPartitionClassDescRegistry::GetClassDescDefault(const FTopLevelAssetPath & InClassPath) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363175)

<a id="sym-1392593"></a>

## FWorldPartitionClassDescRegistry::GetClassDescDefaultForActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 52 · prototype

```
const FWorldPartitionActorDesc * FWorldPartitionClassDescRegistry::GetClassDescDefaultForActor(const FTopLevelAssetPath & InClassPath) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363176)

<a id="sym-1392594"></a>

## FWorldPartitionClassDescRegistry::GetClassDescDefaultForClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 53 · prototype

```
const FWorldPartitionActorDesc * FWorldPartitionClassDescRegistry::GetClassDescDefaultForClass(const FTopLevelAssetPath & InClassPath) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363177)

<a id="sym-1392595"></a>

## FWorldPartitionClassDescRegistry::GetParentClassMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 57 · function

```
const FParentClassMap & FWorldPartitionClassDescRegistry::GetParentClassMap() const
```

Границы Ctags · строки 57–57

```
57 Вызывает check(IsInitialized())
57 Возвращает ParentClassMap
```

<a id="sym-1392596"></a>

## FWorldPartitionClassDescRegistry::OnObjectPreSave

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 59 · prototype

```
void FWorldPartitionClassDescRegistry::OnObjectPreSave(UObject * InObject,FObjectPreSaveContext InSaveContext)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363183)

<a id="sym-1392597"></a>

## FWorldPartitionClassDescRegistry::OnObjectPropertyChanged

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 60 · prototype

```
void FWorldPartitionClassDescRegistry::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363184)

<a id="sym-1392598"></a>

## FWorldPartitionClassDescRegistry::OnPluginLoadingPhaseComplete

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 62 · prototype

```
void FWorldPartitionClassDescRegistry::OnPluginLoadingPhaseComplete(ELoadingPhase::Type InLoadingPhase,bool bInPhaseSuccessful)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363185)

<a id="sym-1392599"></a>

## FWorldPartitionClassDescRegistry::OnAssetRemoved

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 64 · prototype

```
void FWorldPartitionClassDescRegistry::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363186)

<a id="sym-1392600"></a>

## FWorldPartitionClassDescRegistry::OnAssetRenamed

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 65 · prototype

```
void FWorldPartitionClassDescRegistry::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363187)

<a id="sym-1392601"></a>

## FWorldPartitionClassDescRegistry::RegisterClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 67 · prototype

```
void FWorldPartitionClassDescRegistry::RegisterClass(UClass * Class)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363188)

<a id="sym-1392602"></a>

## FWorldPartitionClassDescRegistry::RegisterClasses

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 68 · prototype

```
void FWorldPartitionClassDescRegistry::RegisterClasses()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363189)

<a id="sym-1392603"></a>

## FWorldPartitionClassDescRegistry::UpdateClassDescriptor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 71 · prototype

```
const FWorldPartitionActorDesc * FWorldPartitionClassDescRegistry::UpdateClassDescriptor(UObject * InObject,bool bOnlyIfExists)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363190)

Комментарий исходника

```
Returns the updated descriptor if one was modified (for deferred broadcast outside the lock), or nullptr.
```

<a id="sym-1392604"></a>

## FWorldPartitionClassDescRegistry::ValidateInternalState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 73 · prototype

```
void FWorldPartitionClassDescRegistry::ValidateInternalState()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363191)

<a id="sym-1392605"></a>

## FWorldPartitionClassDescRegistry::RedirectClassPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 75 · prototype

```
FTopLevelAssetPath FWorldPartitionClassDescRegistry::RedirectClassPath(const FTopLevelAssetPath & InClassPath) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363193)

<a id="sym-1392606"></a>

## FWorldPartitionClassDescRegistry::GetClassDescDefaultInternal

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 78 · prototype

```
const FWorldPartitionActorDesc * FWorldPartitionClassDescRegistry::GetClassDescDefaultInternal(const FTopLevelAssetPath & InClassPath) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363174)

Комментарий исходника

```
Internal variants that assume ClassDescLock is already held by the caller
```

<a id="sym-1392607"></a>

## FWorldPartitionClassDescRegistry::RedirectClassPathInternal

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 79 · prototype

```
FTopLevelAssetPath FWorldPartitionClassDescRegistry::RedirectClassPathInternal(const FTopLevelAssetPath & InClassPath) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363192)

<a id="sym-1392608"></a>

## FWorldPartitionClassDescRegistry::PrefetchClassDescsInternal

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionClassDescRegistry.h, строка 80 · prototype

```
void FWorldPartitionClassDescRegistry::PrefetchClassDescsInternal(const TArray<FTopLevelAssetPath> & InClassPaths)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363159)

<a id="sym-1392609"></a>

## FWorldPartitionConverter::FParameters::FParameters

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionConverter.h, строка 21 · function

```
FWorldPartitionConverter::FParameters::FParameters()
```

AST · строки 21–28

```
22 Инициализирует — : bConvertSubLevels(true) , bEnableStreaming(true) , bEnableLoadingInEditor(true) , bUseActorFolders(true) , EditorHashClass(nullptr) , RuntimeHashClass(nullptr)
28 Пустое тело функции.
```

<a id="sym-1392610"></a>

## FWorldPartitionConverter::Convert

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionConverter.h, строка 38 · prototype

```
bool FWorldPartitionConverter::Convert(UWorld * InWorld,const FWorldPartitionConverter::FParameters & InParameters)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363194)

<a id="sym-1392611"></a>

## FWorldPartitionConverter::FWorldPartitionConverter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionConverter.h, строка 42 · prototype

```
FWorldPartitionConverter::FWorldPartitionConverter(UWorld * InWorld,const FWorldPartitionConverter::FParameters & InParameters)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363195)

<a id="sym-1392612"></a>

## FWorldPartitionConverter::Convert

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionConverter.h, строка 43 · prototype

```
bool FWorldPartitionConverter::Convert()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363196)

<a id="sym-1392613"></a>

## FWorldPartitionConverter::ShouldDeleteActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionConverter.h, строка 44 · prototype

```
bool FWorldPartitionConverter::ShouldDeleteActor(AActor * InActor,bool bIsMainLevel) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363198)

<a id="sym-1392614"></a>

## FWorldPartitionConverter::ChangeObjectOuter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionConverter.h, строка 45 · prototype

```
void FWorldPartitionConverter::ChangeObjectOuter(UObject * InObject,UObject * InNewOuter)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363199)

<a id="sym-1392615"></a>

## FWorldPartitionConverter::GatherAndPrepareSubLevelsToConvert

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionConverter.h, строка 46 · prototype

```
void FWorldPartitionConverter::GatherAndPrepareSubLevelsToConvert(ULevel * InLevel,TArray<ULevel * > & OutSubLevels)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363200)

<a id="sym-1392616"></a>

## FWorldPartitionConverter::PrepareStreamingLevelForConversion

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionConverter.h, строка 47 · prototype

```
bool FWorldPartitionConverter::PrepareStreamingLevelForConversion(ULevelStreaming * InStreamingLevel)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363201)

<a id="sym-1392617"></a>

## FWorldPartitionConverter::LevelHasLevelScriptBlueprint

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionConverter.h, строка 48 · prototype

```
bool FWorldPartitionConverter::LevelHasLevelScriptBlueprint(ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363202)

<a id="sym-1392618"></a>

## FWorldPartitionConverter::FixupSoftObjectPaths

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionConverter.h, строка 49 · prototype

```
void FWorldPartitionConverter::FixupSoftObjectPaths(UPackage * OuterPackage)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363203)

<a id="sym-1392619"></a>

## FWorldPartitionDebugHelper::IsDebugDataLayerShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionDebugHelper.h, строка 18 · prototype

```
bool FWorldPartitionDebugHelper::IsDebugDataLayerShown(FName DataLayerName)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363226)

<a id="sym-1392620"></a>

## FWorldPartitionDebugHelper::AreDebugDataLayersShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionDebugHelper.h, строка 19 · prototype

```
bool FWorldPartitionDebugHelper::AreDebugDataLayersShown(const TArray<FName> & DataLayerNames)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363227)

<a id="sym-1392621"></a>

## FWorldPartitionDebugHelper::IsDebugStreamingStatusShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionDebugHelper.h, строка 20 · prototype

```
bool FWorldPartitionDebugHelper::IsDebugStreamingStatusShown(EStreamingStatus StreamingStatus)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363229)

<a id="sym-1392622"></a>

## FWorldPartitionDebugHelper::IsDebugRuntimeHashGridShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionDebugHelper.h, строка 21 · prototype

```
bool FWorldPartitionDebugHelper::IsDebugRuntimeHashGridShown(FName Name)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363222)

<a id="sym-1392623"></a>

## FWorldPartitionDebugHelper::IsDebugCellNameShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionDebugHelper.h, строка 22 · prototype

```
bool FWorldPartitionDebugHelper::IsDebugCellNameShown(const FString & Name)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363231)

<a id="sym-1392624"></a>

## FWorldPartitionDebugHelper::DrawText

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionDebugHelper.h, строка 23 · prototype

```
void FWorldPartitionDebugHelper::DrawText(UCanvas * Canvas,const FString & Text,const UFont * Font,const FColor & Color,FVector2D & Pos,float * MaxTextWidth=nullptr)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363233)

<a id="sym-1392625"></a>

## FWorldPartitionDebugHelper::DrawLegendItem

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionDebugHelper.h, строка 24 · prototype

```
void FWorldPartitionDebugHelper::DrawLegendItem(UCanvas * Canvas,const FString & Text,const UFont * Font,const FColor & Color,const FColor & TextColor,FVector2D & Pos,float * MaxItemWidth=nullptr)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363234)

<a id="sym-1392626"></a>

## FWorldPartitionDebugHelper::IsRuntimeSpatialHashCellStreamingPriorityShown

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionDebugHelper.h, строка 25 · function

```
bool FWorldPartitionDebugHelper::IsRuntimeSpatialHashCellStreamingPriorityShown()
```

Результат определяет оператор != для левого операнда ShowRuntimeSpatialHashCellStreamingPriorityMode и правого операнда 0.

AST · строки 25–25

```
25 Возвращает ShowRuntimeSpatialHashCellStreamingPriorityMode != 0
```

<a id="sym-1392627"></a>

## FWorldPartitionDebugHelper::GetRuntimeSpatialHashCellStreamingPriorityMode

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionDebugHelper.h, строка 26 · function

```
int32 FWorldPartitionDebugHelper::GetRuntimeSpatialHashCellStreamingPriorityMode()
```

AST · строки 26–26

```
26 Возвращает ShowRuntimeSpatialHashCellStreamingPriorityMode
```

<a id="sym-1392628"></a>

## FWorldPartitionDebugHelper::CanDrawContentBundles

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionDebugHelper.h, строка 27 · function

```
bool FWorldPartitionDebugHelper::CanDrawContentBundles()
```

AST · строки 27–27

```
27 Возвращает bCanDrawContentBundles
```

<a id="sym-1392629"></a>

## UWorldPartitionEditorHash::Initialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 18 · prototype

```
void UWorldPartitionEditorHash::Initialize()
```

Явное объявление · строки 18–18

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392630"></a>

## UWorldPartitionEditorHash::SetDefaultValues

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 19 · prototype

```
void UWorldPartitionEditorHash::SetDefaultValues()
```

Явное объявление · строки 19–19

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392631"></a>

## UWorldPartitionEditorHash::GetWorldPartitionEditorName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 20 · prototype

```
FName UWorldPartitionEditorHash::GetWorldPartitionEditorName() const
```

Явное объявление · строки 20–20

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392632"></a>

## UWorldPartitionEditorHash::GetEditorWorldBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 21 · prototype

```
FBox UWorldPartitionEditorHash::GetEditorWorldBounds() const
```

Явное объявление · строки 21–21

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392633"></a>

## UWorldPartitionEditorHash::GetRuntimeWorldBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 22 · prototype

```
FBox UWorldPartitionEditorHash::GetRuntimeWorldBounds() const
```

Явное объявление · строки 22–22

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392634"></a>

## UWorldPartitionEditorHash::GetNonSpatialBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 23 · prototype

```
FBox UWorldPartitionEditorHash::GetNonSpatialBounds() const
```

Явное объявление · строки 23–23

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392635"></a>

## UWorldPartitionEditorHash::Tick

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 24 · prototype

```
void UWorldPartitionEditorHash::Tick(float DeltaSeconds)
```

Явное объявление · строки 24–24

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392636"></a>

## UWorldPartitionEditorHash::HashActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 26 · prototype

```
void UWorldPartitionEditorHash::HashActor(FWorldPartitionHandle & InActorHandle)
```

Явное объявление · строки 26–26

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392637"></a>

## UWorldPartitionEditorHash::UnhashActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 27 · prototype

```
void UWorldPartitionEditorHash::UnhashActor(FWorldPartitionHandle & InActorHandle)
```

Явное объявление · строки 27–27

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392638"></a>

## UWorldPartitionEditorHash::FForEachIntersectingActorParams::FForEachIntersectingActorParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 32 · prototype

```
UWorldPartitionEditorHash::FForEachIntersectingActorParams::FForEachIntersectingActorParams()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363280)

<a id="sym-1392639"></a>

## UWorldPartitionEditorHash::FForEachIntersectingActorParams::SetIncludeSpatiallyLoadedActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 43 · function

```
FForEachIntersectingActorParams & UWorldPartitionEditorHash::FForEachIntersectingActorParams::SetIncludeSpatiallyLoadedActors(bool bInIncludeSpatiallyLoadedActors)
```

Границы Ctags · строки 43–43

```
43 Записывает в bIncludeSpatiallyLoadedActors значение bInIncludeSpatiallyLoadedActors
43 Возвращает *this
```

<a id="sym-1392640"></a>

## UWorldPartitionEditorHash::FForEachIntersectingActorParams::SetIncludeNonSpatiallyLoadedActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 44 · function

```
FForEachIntersectingActorParams & UWorldPartitionEditorHash::FForEachIntersectingActorParams::SetIncludeNonSpatiallyLoadedActors(bool bInIncludeNonSpatiallyLoadedActors)
```

Границы Ctags · строки 44–44

```
44 Записывает в bIncludeNonSpatiallyLoadedActors значение bInIncludeNonSpatiallyLoadedActors
44 Возвращает *this
```

<a id="sym-1392641"></a>

## UWorldPartitionEditorHash::FForEachIntersectingActorParams::SetMinimumBox

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 45 · function

```
FForEachIntersectingActorParams & UWorldPartitionEditorHash::FForEachIntersectingActorParams::SetMinimumBox(const FBox & InMinimumBox)
```

Границы Ctags · строки 45–45

```
45 Записывает в MinimumBox значение InMinimumBox
45 Возвращает *this
```

<a id="sym-1392642"></a>

## UWorldPartitionEditorHash::ForEachIntersectingActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorHash.h, строка 48 · prototype

```
int32 UWorldPartitionEditorHash::ForEachIntersectingActor(const FBox & Box,TFunctionRef<void (FWorldPartitionActorDescInstance *)> InOperation,const FForEachIntersectingActorParams & Params=FForEachIntersectingActorParams ())
```

Явное объявление · строки 48–48

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392643"></a>

## UWorldPartitionEditorLoaderAdapter::GetLoaderAdapter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorLoaderAdapter.h, строка 17 · function

```
IWorldPartitionActorLoaderInterface::ILoaderAdapter * UWorldPartitionEditorLoaderAdapter::GetLoaderAdapter()
```

AST · строки 17–17

```
17 Возвращает LoaderAdapter
```

<a id="sym-1392644"></a>

## UWorldPartitionEditorLoaderAdapter::BeginDestroy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorLoaderAdapter.h, строка 19 · function

```
void UWorldPartitionEditorLoaderAdapter::BeginDestroy()
```

AST · строки 19–23

```
21 Вызывает Super::BeginDestroy()
22 Вызывает check(!LoaderAdapter)
```

<a id="sym-1392645"></a>

## UWorldPartitionEditorLoaderAdapter::SetLoaderAdapter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorLoaderAdapter.h, строка 26 · function

```
void UWorldPartitionEditorLoaderAdapter::SetLoaderAdapter(IWorldPartitionActorLoaderInterface::ILoaderAdapter * InLoaderAdapter)
```

AST · строки 26–30

```
28 Вызывает check(!LoaderAdapter)
29 Записывает в LoaderAdapter значение InLoaderAdapter
```

<a id="sym-1392646"></a>

## UWorldPartitionEditorLoaderAdapter::Release

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorLoaderAdapter.h, строка 32 · function

```
void UWorldPartitionEditorLoaderAdapter::Release()
```

AST · строки 32–39

```
34 Если (LoaderAdapter)
36   Операция — delete LoaderAdapter
37   Записывает в LoaderAdapter значение nullptr
```

<a id="sym-1392647"></a>

## FWorldPartitionPerWorldSettings::FWorldPartitionPerWorldSettings

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 20 · function

```
FWorldPartitionPerWorldSettings::FWorldPartitionPerWorldSettings()
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-1392648"></a>

## FWorldPartitionPerWorldSettings::Reset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 23 · function

```
void FWorldPartitionPerWorldSettings::Reset()
```

AST · строки 23–30

```
25 Вызывает LoadedEditorRegions.Empty()
26 Вызывает LoadedEditorLocationVolumes.Empty()
27 Вызывает NotLoadedDataLayers.Empty()
28 Вызывает LoadedDataLayers.Empty()
29 Записывает в bForceDisableDynamicLoadingRangeScaling значение false
```

<a id="sym-1392649"></a>

## UWorldPartitionEditorPerProjectUserSettings::UWorldPartitionEditorPerProjectUserSettings

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 58 · function

```
UWorldPartitionEditorPerProjectUserSettings::UWorldPartitionEditorPerProjectUserSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 58–71

```
59 Инициализирует — : Super(ObjectInitializer) #if WITH_EDITORONLY_DATA , bHideEditorDataLayers(false) , bHideRuntimeDataLayers(false) , bHideDataLayerActors(true) , bHideUnloadedActors(false) , bShowOnlySelectedActors(false) , bHighlightSelectedDataLayers(true) , bHideLevelInstanceContent(true) , bDisableLoadingOfLastLoadedRegions(false) , MinimapUnloadedOpacity(0.66f)
71 Пустое тело функции.
```

<a id="sym-1392650"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetEditorLoadedRegions

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 74 · prototype

```
TArray<FBox> UWorldPartitionEditorPerProjectUserSettings::GetEditorLoadedRegions(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363287)

<a id="sym-1392651"></a>

## UWorldPartitionEditorPerProjectUserSettings::SetEditorLoadedRegions

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 75 · prototype

```
void UWorldPartitionEditorPerProjectUserSettings::SetEditorLoadedRegions(UWorld * InWorld,const TArray<FBox> & InEditorLoadedRegions)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363284)

<a id="sym-1392652"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetEditorLoadedLocationVolumes

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 77 · prototype

```
TArray<FName> UWorldPartitionEditorPerProjectUserSettings::GetEditorLoadedLocationVolumes(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363289)

<a id="sym-1392653"></a>

## UWorldPartitionEditorPerProjectUserSettings::SetEditorLoadedLocationVolumes

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 78 · prototype

```
void UWorldPartitionEditorPerProjectUserSettings::SetEditorLoadedLocationVolumes(UWorld * InWorld,const TArray<FName> & InEditorLoadedLocationVolumes)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363288)

<a id="sym-1392654"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetEnableLoadingOfLastLoadedRegions

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 80 · function

```
bool UWorldPartitionEditorPerProjectUserSettings::GetEnableLoadingOfLastLoadedRegions() const
```

Возвращает результат применения оператора ! к bDisableLoadingOfLastLoadedRegions.

AST · строки 80–83

```
82 Возвращает !bDisableLoadingOfLastLoadedRegions
```

<a id="sym-1392655"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetBugItGoLoadRegion

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 85 · function

```
bool UWorldPartitionEditorPerProjectUserSettings::GetBugItGoLoadRegion() const
```

AST · строки 85–88

```
87 Возвращает bBugItGoLoadRegion
```

<a id="sym-1392656"></a>

## UWorldPartitionEditorPerProjectUserSettings::SetBugItGoLoadRegion

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 90 · function

```
void UWorldPartitionEditorPerProjectUserSettings::SetBugItGoLoadRegion(bool bInBugItGoLoadRegion)
```

AST · строки 90–97

```
92 Если (bBugItGoLoadRegion != bInBugItGoLoadRegion)
94   Записывает в bBugItGoLoadRegion значение bInBugItGoLoadRegion
95   Вызывает SaveConfig()
```

<a id="sym-1392657"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetShowCellCoords

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 99 · function

```
bool UWorldPartitionEditorPerProjectUserSettings::GetShowCellCoords() const
```

AST · строки 99–102

```
101 Возвращает bShowCellCoords
```

<a id="sym-1392658"></a>

## UWorldPartitionEditorPerProjectUserSettings::SetShowCellCoords

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 104 · function

```
void UWorldPartitionEditorPerProjectUserSettings::SetShowCellCoords(bool bInShowCellCoords)
```

AST · строки 104–111

```
106 Если (bShowCellCoords != bInShowCellCoords)
108   Записывает в bShowCellCoords значение bInShowCellCoords
109   Вызывает SaveConfig()
```

<a id="sym-1392659"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetMinimapUnloadedOpacity

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 113 · function

```
float UWorldPartitionEditorPerProjectUserSettings::GetMinimapUnloadedOpacity() const
```

AST · строки 113–116

```
115 Возвращает MinimapUnloadedOpacity
```

<a id="sym-1392660"></a>

## UWorldPartitionEditorPerProjectUserSettings::SetMinimapUnloadedOpacity

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 118 · function

```
void UWorldPartitionEditorPerProjectUserSettings::SetMinimapUnloadedOpacity(float InMinimapUnloadedOpacity)
```

AST · строки 118–125

```
120 Если (MinimapUnloadedOpacity != InMinimapUnloadedOpacity)
122   Записывает в MinimapUnloadedOpacity значение InMinimapUnloadedOpacity
123   Вызывает SaveConfig()
```

<a id="sym-1392661"></a>

## UWorldPartitionEditorPerProjectUserSettings::ClearPerWorldSettings

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 127 · function

```
void UWorldPartitionEditorPerProjectUserSettings::ClearPerWorldSettings()
```

AST · строки 127–131

```
129 Вызывает PerWorldEditorSettings.Empty()
130 Вызывает SaveConfig()
```

<a id="sym-1392662"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayersNotLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 134 · function

```
TArray<const UDataLayerInstance * > UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayersNotLoadedInEditor(UWorld * InWorld) const
```

AST · строки 134–134

```
134 Возвращает TArray<const UDataLayerInstance*>()
```

<a id="sym-1392663"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayersLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 136 · function

```
TArray<const UDataLayerInstance * > UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayersLoadedInEditor(UWorld * InWorld) const
```

AST · строки 136–136

```
136 Возвращает TArray<const UDataLayerInstance*>()
```

<a id="sym-1392664"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayersNotLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 138 · function

```
TArray<UDataLayerInstance * > UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayersNotLoadedInEditor(UWorld * InWorld)
```

AST · строки 138–138

```
138 Возвращает TArray<UDataLayerInstance*>()
```

<a id="sym-1392665"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayersLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 140 · function

```
TArray<UDataLayerInstance * > UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayersLoadedInEditor(UWorld * InWorld)
```

AST · строки 140–140

```
140 Возвращает TArray<UDataLayerInstance*>()
```

<a id="sym-1392666"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayerAssetsLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 142 · prototype

```
TArray<const UDataLayerAsset * > UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayerAssetsLoadedInEditor(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363293)

<a id="sym-1392667"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayerAssetsLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 143 · prototype

```
TArray<UDataLayerAsset * > UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayerAssetsLoadedInEditor(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363294)

<a id="sym-1392668"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayerAssetsNotLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 144 · prototype

```
TArray<const UDataLayerAsset * > UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayerAssetsNotLoadedInEditor(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363290)

<a id="sym-1392669"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayerAssetsNotLoadedInEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 145 · prototype

```
TArray<UDataLayerAsset * > UWorldPartitionEditorPerProjectUserSettings::GetWorldDataLayerAssetsNotLoadedInEditor(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363291)

<a id="sym-1392670"></a>

## UWorldPartitionEditorPerProjectUserSettings::SetWorldDataLayersNonDefaultEditorLoadStates

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 147 · prototype

```
void UWorldPartitionEditorPerProjectUserSettings::SetWorldDataLayersNonDefaultEditorLoadStates(UWorld * InWorld,const TArray<const UDataLayerInstance * > & InDataLayersLoadedInEditor,const TArray<const UDataLayerInstance * > & InDataLayersNotLoadedInEditor)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363281)

<a id="sym-1392671"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetWorldPartitionPerWorldSettings

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 150 · prototype

```
const FWorldPartitionPerWorldSettings * UWorldPartitionEditorPerProjectUserSettings::GetWorldPartitionPerWorldSettings(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363296)

<a id="sym-1392672"></a>

## UWorldPartitionEditorPerProjectUserSettings::GetForceDisableDynamicLoadingRangeScaling

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 155 · prototype

```
bool UWorldPartitionEditorPerProjectUserSettings::GetForceDisableDynamicLoadingRangeScaling(UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363297)

<a id="sym-1392673"></a>

## UWorldPartitionEditorPerProjectUserSettings::SetForceDisableDynamicLoadingRangeScaling

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 156 · prototype

```
void UWorldPartitionEditorPerProjectUserSettings::SetForceDisableDynamicLoadingRangeScaling(UWorld * InWorld,bool bOverride)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363298)

<a id="sym-1392674"></a>

## UWorldPartitionEditorPerProjectUserSettings::ShouldSaveSettings

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 187 · prototype

```
bool UWorldPartitionEditorPerProjectUserSettings::ShouldSaveSettings(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363299)

<a id="sym-1392675"></a>

## UWorldPartitionEditorPerProjectUserSettings::ShouldLoadSettings

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorPerProjectUserSettings.h, строка 189 · prototype

```
bool UWorldPartitionEditorPerProjectUserSettings::ShouldLoadSettings(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363300)

<a id="sym-1392676"></a>

## UWorldPartitionEditorSpatialHash::FCell::FCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 23 · function

```
UWorldPartitionEditorSpatialHash::FCell::FCell()
```

AST · строки 23–25

```
24 Инициализирует — : Bounds(ForceInitToZero)
25 Пустое тело функции.
```

<a id="sym-1392677"></a>

## UWorldPartitionEditorSpatialHash::FCellCoord::FCellCoord

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 33 · function

```
UWorldPartitionEditorSpatialHash::FCellCoord::FCellCoord(int64 InX,int64 InY,int64 InZ,int32 InLevel)
```

AST · строки 33–38

```
34 Инициализирует — : X(InX) , Y(InY) , Z(InZ) , Level(InLevel)
38 Пустое тело функции.
```

<a id="sym-1392678"></a>

## UWorldPartitionEditorSpatialHash::FCellCoord::GetChildIndex

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 45 · function

```
uint32 UWorldPartitionEditorSpatialHash::FCellCoord::GetChildIndex() const
```

AST · строки 45–48

```
47 Возвращает ((X & 1) << 2) | ((Y & 1) << 1) | (Z & 1)
```

<a id="sym-1392679"></a>

## UWorldPartitionEditorSpatialHash::FCellCoord::GetChildCellCoord

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 50 · function

```
FCellCoord UWorldPartitionEditorSpatialHash::FCellCoord::GetChildCellCoord(uint32 ChildIndex) const
```

AST · строки 50–61

```
52 Вызывает check(Level)
53 Вызывает check(ChildIndex < 8)
55 Возвращает FCellCoord( (X << 1) | (ChildIndex >> 2), (Y << 1) | ((ChildIndex >> 1) & 1), (Z << 1) | (ChildIndex & 1), Level - 1 )
```

<a id="sym-1392680"></a>

## UWorldPartitionEditorSpatialHash::FCellCoord::GetParentCellCoord

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 63 · function

```
FCellCoord UWorldPartitionEditorSpatialHash::FCellCoord::GetParentCellCoord() const
```

Возвращает результат FCellCoord с аргументами X >> 1, Y >> 1, Z >> 1, Level + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FCellCoord(X >> 1, Y >> 1, Z >> 1, Level + 1)
```

<a id="sym-1392681"></a>

## UWorldPartitionEditorSpatialHash::FCellCoord::operator ==

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 68 · function

```
bool UWorldPartitionEditorSpatialHash::FCellCoord::operator ==(const FCellCoord & Other) const
```

AST · строки 68–71

```
70 Возвращает (X == Other.X) && (Y == Other.Y) && (Z == Other.Z) && (Level == Other.Level)
```

<a id="sym-1392682"></a>

## UWorldPartitionEditorSpatialHash::GetTypeHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 73 · function

```
uint32 UWorldPartitionEditorSpatialHash::GetTypeHash(const FCellCoord & CellCoord)
```

AST · строки 73–78

```
75 Объявляет — FHashBuilder HashBuilder;
76 Операция — HashBuilder << CellCoord.X << CellCoord.Y << CellCoord.Z << CellCoord.Level
77 Возвращает HashBuilder.GetHash()
```

<a id="sym-1392683"></a>

## UWorldPartitionEditorSpatialHash::GetCellCoords

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 81 · function

```
FCellCoord UWorldPartitionEditorSpatialHash::GetCellCoords(const FVector & InPos,int32 Level) const
```

AST · строки 81–91

```
83 Вызывает check(Level >= 0)
84 Объявляет — const int64 CellSizeForLevel = (int64)CellSize * (1LL << Level);
85 Возвращает FCellCoord( FMath::FloorToInt(InPos.X / CellSizeForLevel), FMath::FloorToInt(InPos.Y / CellSizeForLevel), FMath::FloorToInt(InPos.Z / CellSizeForLevel), Level )
```

<a id="sym-1392684"></a>

## UWorldPartitionEditorSpatialHash::GetCellBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 93 · function

```
FBox UWorldPartitionEditorSpatialHash::GetCellBounds(const FCellCoord & InCellCoord) const
```

AST · строки 93–104

```
95 Вызывает check(InCellCoord.Level >= 0)
96 Объявляет — const int64 CellSizeForLevel = (int64)CellSize * (1LL << InCellCoord.Level);
97 Объявляет — const FVector Min = FVector( static_cast<FVector::FReal>(InCellCoord.X * CellSizeForLevel), static_cast<FVector::FReal>(InCellCoord.Y * CellSizeForLevel), static_cast<FVector::FReal>(InCellCoord.Z * CellSizeForLevel) );
102 Объявляет — const FVector Max = Min + FVector(static_cast<double>(CellSizeForLevel));
103 Возвращает FBox(Min, Max)
```

<a id="sym-1392685"></a>

## UWorldPartitionEditorSpatialHash::GetLevelForBox

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 106 · function

```
int32 UWorldPartitionEditorSpatialHash::GetLevelForBox(const FBox & Box) const
```

AST · строки 106–111

```
108 Объявляет — const FVector Extent = Box.GetExtent();
109 Объявляет — const FVector::FReal MaxLength = Extent.GetMax() * 2.0;
110 Возвращает FMath::CeilToInt32(FMath::Max<FVector::FReal>(FMath::Log2(MaxLength / CellSize), 0))
```

<a id="sym-1392686"></a>

## UWorldPartitionEditorSpatialHash::ForEachIntersectingCells

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 113 · function

```
int32 UWorldPartitionEditorSpatialHash::ForEachIntersectingCells(const FBox & InBounds,int32 Level,TFunctionRef<void (const FCellCoord &)> InOperation) const
```

AST · строки 113–133

```
115 Объявляет — int32 NumCells = 0;
117 Объявляет — FCellCoord MinCellCoords(GetCellCoords(InBounds.Min, Level));
118 Объявляет — FCellCoord MaxCellCoords(GetCellCoords(InBounds.Max, Level));
120 Цикл — for (int64 z=MinCellCoords.Z; z<=MaxCellCoords.Z; z++)
122   Цикл — for (int64 y=MinCellCoords.Y; y<=MaxCellCoords.Y; y++)
124     Цикл — for (int64 x=MinCellCoords.X; x<=MaxCellCoords.X; x++)
126       Вызывает InOperation(FCellCoord(x, y, z, Level))
127       Операция — NumCells++
132 Возвращает NumCells
```

<a id="sym-1392687"></a>

## UWorldPartitionEditorSpatialHash::FCellNode::FCellNode

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 137 · function

```
UWorldPartitionEditorSpatialHash::FCellNode::FCellNode()
```

AST · строки 137–139

```
138 Инициализирует — : ChildNodesMask(0)
139 Пустое тело функции.
```

<a id="sym-1392688"></a>

## UWorldPartitionEditorSpatialHash::FCellNode::HasChildNodes

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 141 · function

```
bool UWorldPartitionEditorSpatialHash::FCellNode::HasChildNodes() const
```

AST · строки 141–144

```
143 Возвращает !!ChildNodesMask
```

<a id="sym-1392689"></a>

## UWorldPartitionEditorSpatialHash::FCellNode::HasChildNode

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 146 · function

```
bool UWorldPartitionEditorSpatialHash::FCellNode::HasChildNode(uint32 ChildIndex) const
```

AST · строки 146–150

```
148 Вызывает check(ChildIndex < 8)
149 Возвращает !!(ChildNodesMask & (1 << ChildIndex))
```

<a id="sym-1392690"></a>

## UWorldPartitionEditorSpatialHash::FCellNode::AddChildNode

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 152 · function

```
void UWorldPartitionEditorSpatialHash::FCellNode::AddChildNode(uint32 ChildIndex)
```

AST · строки 152–158

```
154 Вызывает check(ChildIndex < 8)
155 Объявляет — uint32 ChildMask = 1 << ChildIndex;
156 Вызывает check(!(ChildNodesMask & ChildMask))
157 Обновляет ChildNodesMask операцией |= с ChildMask
```

<a id="sym-1392691"></a>

## UWorldPartitionEditorSpatialHash::FCellNode::RemoveChildNode

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 160 · function

```
void UWorldPartitionEditorSpatialHash::FCellNode::RemoveChildNode(uint32 ChildIndex)
```

AST · строки 160–166

```
162 Вызывает check(ChildIndex < 8)
163 Объявляет — uint32 ChildMask = 1 << ChildIndex;
164 Вызывает check(ChildNodesMask & ChildMask)
165 Обновляет ChildNodesMask операцией &= с ~ChildMask
```

<a id="sym-1392692"></a>

## UWorldPartitionEditorSpatialHash::FCellNode::ForEachChild

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 168 · function

```
void UWorldPartitionEditorSpatialHash::FCellNode::ForEachChild(TFunctionRef<void (uint32 ChildIndex)> InOperation) const
```

AST · строки 168–181

```
170 Объявляет — int32 CurChildNodesMask = ChildNodesMask;
172 Цикл с условием — while(CurChildNodesMask)
174   Объявляет — const int32 ChildIndex = FMath::CountTrailingZeros(CurChildNodesMask);
176   Вызывает check(CurChildNodesMask & (1 << ChildIndex))
177   Обновляет CurChildNodesMask операцией &= с ~(1 << ChildIndex)
179   Вызывает InOperation(ChildIndex)
```

<a id="sym-1392693"></a>

## UWorldPartitionEditorSpatialHash::~UWorldPartitionEditorSpatialHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 187 · prototype

```
UWorldPartitionEditorSpatialHash::~UWorldPartitionEditorSpatialHash()
```

Явное объявление · строки 187–187

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1392694"></a>

## UWorldPartitionEditorSpatialHash::Initialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 190 · prototype

```
void UWorldPartitionEditorSpatialHash::Initialize()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363302)

Комментарий исходника

```
UWorldPartitionEditorHash interface begin
```

<a id="sym-1392695"></a>

## UWorldPartitionEditorSpatialHash::SetDefaultValues

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 191 · prototype

```
void UWorldPartitionEditorSpatialHash::SetDefaultValues()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363303)

<a id="sym-1392696"></a>

## UWorldPartitionEditorSpatialHash::GetWorldPartitionEditorName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 192 · prototype

```
FName UWorldPartitionEditorSpatialHash::GetWorldPartitionEditorName() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363304)

<a id="sym-1392697"></a>

## UWorldPartitionEditorSpatialHash::GetEditorWorldBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 193 · prototype

```
FBox UWorldPartitionEditorSpatialHash::GetEditorWorldBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363305)

<a id="sym-1392698"></a>

## UWorldPartitionEditorSpatialHash::GetRuntimeWorldBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 194 · prototype

```
FBox UWorldPartitionEditorSpatialHash::GetRuntimeWorldBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363306)

<a id="sym-1392699"></a>

## UWorldPartitionEditorSpatialHash::GetNonSpatialBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 195 · prototype

```
FBox UWorldPartitionEditorSpatialHash::GetNonSpatialBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363307)

<a id="sym-1392700"></a>

## UWorldPartitionEditorSpatialHash::Tick

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 196 · prototype

```
void UWorldPartitionEditorSpatialHash::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363308)

<a id="sym-1392701"></a>

## UWorldPartitionEditorSpatialHash::HashActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 198 · prototype

```
void UWorldPartitionEditorSpatialHash::HashActor(FWorldPartitionHandle & InActorHandle)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363309)

<a id="sym-1392702"></a>

## UWorldPartitionEditorSpatialHash::UnhashActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 199 · prototype

```
void UWorldPartitionEditorSpatialHash::UnhashActor(FWorldPartitionHandle & InActorHandle)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363311)

<a id="sym-1392703"></a>

## UWorldPartitionEditorSpatialHash::ForEachIntersectingActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 201 · prototype

```
int32 UWorldPartitionEditorSpatialHash::ForEachIntersectingActor(const FBox & Box,TFunctionRef<void (FWorldPartitionActorDescInstance *)> InOperation,const FForEachIntersectingActorParams & Params=FForEachIntersectingActorParams ())
```

[Разбор связанной реализации](symbols-1364.md#sym-1363313)

<a id="sym-1392704"></a>

## UWorldPartitionEditorSpatialHash::ForEachIntersectingCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 207 · prototype

```
int32 UWorldPartitionEditorSpatialHash::ForEachIntersectingCell(const FBox & Box,TFunctionRef<void (FCell *)> InOperation,int32 MinimumLevel=0)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363317)

<a id="sym-1392705"></a>

## UWorldPartitionEditorSpatialHash::ForEachIntersectingCellInner

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionEditorSpatialHash.h, строка 208 · prototype

```
int32 UWorldPartitionEditorSpatialHash::ForEachIntersectingCellInner(const FBox & Box,const FCellCoord & CellCoord,TFunctionRef<void (FCell *)> InOperation,int32 MinimumLevel=0)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363315)

<a id="sym-1392706"></a>

## FWorldPartitionLoadingContext::IContext::IContext

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 38 · prototype

```
FWorldPartitionLoadingContext::IContext::IContext()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363330)

<a id="sym-1392707"></a>

## FWorldPartitionLoadingContext::IContext::~IContext

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 39 · prototype

```
FWorldPartitionLoadingContext::IContext::~IContext()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363331)

<a id="sym-1392708"></a>

## FWorldPartitionLoadingContext::IContext::IsDeferringRawObjects

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 43 · function

```
bool FWorldPartitionLoadingContext::IContext::IsDeferringRawObjects()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 43–43

```
43 Возвращает false
```

<a id="sym-1392709"></a>

## FWorldPartitionLoadingContext::IContext::RegisterActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 44 · prototype

```
void FWorldPartitionLoadingContext::IContext::RegisterActor(FWorldPartitionActorDescInstance * InActorDescInstance)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392710"></a>

## FWorldPartitionLoadingContext::IContext::UnregisterActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 45 · prototype

```
void FWorldPartitionLoadingContext::IContext::UnregisterActor(FWorldPartitionActorDescInstance * InActorDescInstance)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392711"></a>

## FWorldPartitionLoadingContext::IContext::CancelOperation

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 46 · prototype

```
void FWorldPartitionLoadingContext::IContext::CancelOperation(FWorldPartitionActorDescInstance * InActorDescInstance)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1392712"></a>

## FWorldPartitionLoadingContext::FImmediate::RegisterActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 55 · prototype

```
void FWorldPartitionLoadingContext::FImmediate::RegisterActor(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363332)

<a id="sym-1392713"></a>

## FWorldPartitionLoadingContext::FImmediate::UnregisterActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 56 · prototype

```
void FWorldPartitionLoadingContext::FImmediate::UnregisterActor(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363333)

<a id="sym-1392714"></a>

## FWorldPartitionLoadingContext::FImmediate::CancelOperation

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 57 · function

```
void FWorldPartitionLoadingContext::FImmediate::CancelOperation(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1392715"></a>

## FWorldPartitionLoadingContext::FDeferred::~FDeferred

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 68 · prototype

```
FWorldPartitionLoadingContext::FDeferred::~FDeferred()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363334)

<a id="sym-1392716"></a>

## FWorldPartitionLoadingContext::FDeferred::GetNumRegistrations

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 70 · function

```
int32 FWorldPartitionLoadingContext::FDeferred::GetNumRegistrations() const
```

AST · строки 70–70

```
70 Возвращает NumRegistrations
```

<a id="sym-1392717"></a>

## FWorldPartitionLoadingContext::FDeferred::GetNumUnregistrations

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 71 · function

```
int32 FWorldPartitionLoadingContext::FDeferred::GetNumUnregistrations() const
```

AST · строки 71–71

```
71 Возвращает NumUnregistrations
```

<a id="sym-1392718"></a>

## FWorldPartitionLoadingContext::FDeferred::GetNeedsClearTransactions

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 72 · function

```
bool FWorldPartitionLoadingContext::FDeferred::GetNeedsClearTransactions() const
```

AST · строки 72–72

```
72 Возвращает bNeedsClearTransactions
```

<a id="sym-1392719"></a>

## FWorldPartitionLoadingContext::FDeferred::IsDeferringRawObjects

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 75 · function

```
bool FWorldPartitionLoadingContext::FDeferred::IsDeferringRawObjects()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-1392720"></a>

## FWorldPartitionLoadingContext::FDeferred::RegisterActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 76 · prototype

```
void FWorldPartitionLoadingContext::FDeferred::RegisterActor(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363336)

<a id="sym-1392721"></a>

## FWorldPartitionLoadingContext::FDeferred::UnregisterActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 77 · prototype

```
void FWorldPartitionLoadingContext::FDeferred::UnregisterActor(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363337)

<a id="sym-1392722"></a>

## FWorldPartitionLoadingContext::FDeferred::CancelOperation

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 78 · prototype

```
void FWorldPartitionLoadingContext::FDeferred::CancelOperation(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363338)

<a id="sym-1392723"></a>

## FWorldPartitionLoadingContext::FNull::RegisterActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 100 · function

```
void FWorldPartitionLoadingContext::FNull::RegisterActor(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1392724"></a>

## FWorldPartitionLoadingContext::FNull::UnregisterActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 101 · function

```
void FWorldPartitionLoadingContext::FNull::UnregisterActor(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-1392725"></a>

## FWorldPartitionLoadingContext::FNull::CancelOperation

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 102 · function

```
void FWorldPartitionLoadingContext::FNull::CancelOperation(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1392726"></a>

## FWorldPartitionLoadingContext::IsDeferringRawObjects

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 106 · prototype

```
bool FWorldPartitionLoadingContext::IsDeferringRawObjects()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363326)

Комментарий исходника

```
Returns true if the current context is vulnerable to deleted objects
```

<a id="sym-1392727"></a>

## FWorldPartitionLoadingContext::CancelOperationIfAny

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 108 · prototype

```
void FWorldPartitionLoadingContext::CancelOperationIfAny(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363327)

Комментарий исходника

```
If the current context is operating on the actor desc, cancel it
```

<a id="sym-1392728"></a>

## FWorldPartitionLoadingContext::LoadAndRegisterActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 111 · prototype

```
void FWorldPartitionLoadingContext::LoadAndRegisterActor(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363328)

<a id="sym-1392729"></a>

## FWorldPartitionLoadingContext::UnloadAndUnregisterActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 112 · prototype

```
void FWorldPartitionLoadingContext::UnloadAndUnregisterActor(FWorldPartitionActorDescInstance * ActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363329)

<a id="sym-1392730"></a>

## TWorldPartitionHandle::TWorldPartitionHandle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 122 · function

```
TWorldPartitionHandle::TWorldPartitionHandle()
```

AST · строки 122–125

```
123 Инициализирует — : ContainerInstance(nullptr) , ActorDescInstance(nullptr)
125 Пустое тело функции.
```

<a id="sym-1392731"></a>

## TWorldPartitionHandle::TWorldPartitionHandle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 127 · function

```
TWorldPartitionHandle::TWorldPartitionHandle(TUniquePtr<FWorldPartitionActorDescInstance> * InActorDescInstance)
```

AST · строки 127–135

```
128 Инициализирует — : ContainerInstance(Impl::GetActorDescContainerInstance(InActorDescInstance)) , ActorDescInstance(InActorDescInstance)
131 Если (IsValid())
133   Вызывает IncRefCount()
```

<a id="sym-1392732"></a>

## TWorldPartitionHandle::TWorldPartitionHandle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 137 · function

```
TWorldPartitionHandle::TWorldPartitionHandle(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 137–150

```
138 Инициализирует — : ContainerInstance(Impl::GetActorDescContainerInstance(InActorDescInstance)) , ActorDescInstance(nullptr)
141 Если (ContainerInstance != nullptr)
143   Записывает в ActorDescInstance значение Impl::GetActorDescInstance(ContainerInstance.Get(), Impl::GetActorDescInstanceGuid(InActorDescInstance))
146 Если (IsValid())
148   Вызывает IncRefCount()
```

<a id="sym-1392733"></a>

## TWorldPartitionHandle::TWorldPartitionHandle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 152 · function

```
TWorldPartitionHandle::TWorldPartitionHandle(UActorDescContainerInstance * InContainerInstance,const FGuid & InActorGuid)
```

AST · строки 152–160

```
153 Инициализирует — : ContainerInstance(InContainerInstance) , ActorDescInstance(Impl::GetActorDescInstance(InContainerInstance, InActorGuid))
156 Если (IsValid())
158   Вызывает IncRefCount()
```

<a id="sym-1392734"></a>

## TWorldPartitionHandle::TWorldPartitionHandle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 163 · function

```
TWorldPartitionHandle::TWorldPartitionHandle(TActorDescContainerInstanceCollection<U> * ContainerCollection,const FGuid & ActorGuid)
```

AST · строки 163–176

```
164 Инициализирует — : ContainerInstance(Impl::GetActorDescContainerInstance(ContainerCollection, ActorGuid)) , ActorDescInstance(nullptr)
167 Если (ContainerInstance != nullptr)
169   Записывает в ActorDescInstance значение Impl::GetActorDescInstance(ContainerInstance.Get(), ActorGuid)
172 Если (IsValid())
174   Вызывает IncRefCount()
```

<a id="sym-1392735"></a>

## TWorldPartitionHandle::TWorldPartitionHandle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 178 · function

```
TWorldPartitionHandle::TWorldPartitionHandle(const TWorldPartitionHandle & Other)
```

AST · строки 178–183

```
179 Инициализирует — : ContainerInstance(nullptr) , ActorDescInstance(nullptr)
182 Записывает в *this значение Other
```

<a id="sym-1392736"></a>

## TWorldPartitionHandle::TWorldPartitionHandle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 185 · function

```
TWorldPartitionHandle::TWorldPartitionHandle(TWorldPartitionHandle && Other)
```

AST · строки 185–190

```
186 Инициализирует — : ContainerInstance(nullptr) , ActorDescInstance(nullptr)
189 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1392737"></a>

## TWorldPartitionHandle::ToHandle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 192 · function

```
TWorldPartitionHandle<FWorldPartitionHandleImpl> TWorldPartitionHandle::ToHandle() const
```

Возвращает результат Impl::ToHandle с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает Impl::ToHandle(*this)
```

<a id="sym-1392738"></a>

## TWorldPartitionHandle::ToReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 197 · function

```
TWorldPartitionHandle<FWorldPartitionReferenceImpl> TWorldPartitionHandle::ToReference() const
```

Возвращает результат Impl::ToReference с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает Impl::ToReference(*this)
```

<a id="sym-1392739"></a>

## TWorldPartitionHandle::TWorldPartitionHandle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 203 · function

```
TWorldPartitionHandle::TWorldPartitionHandle(TWorldPartitionHandle<T> && Other)
```

AST · строки 203–207

```
204 Инициализирует — : ActorDescInstance(nullptr)
206 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1392740"></a>

## TWorldPartitionHandle::~TWorldPartitionHandle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 209 · function

```
TWorldPartitionHandle::~TWorldPartitionHandle()
```

AST · строки 209–215

```
211 Если (IsValid())
213   Вызывает DecRefCount()
```

<a id="sym-1392741"></a>

## TWorldPartitionHandle::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 217 · function

```
TWorldPartitionHandle & TWorldPartitionHandle::operator =(const TWorldPartitionHandle & Other)
```

Границы Ctags · строки 217–236

```
219 Если (this != &Other)
221   Если (IsValid())
223     Вызывает DecRefCount()
226   Записывает в ContainerInstance значение Other.ContainerInstance
227   Записывает в ActorDescInstance значение Other.ActorDescInstance
229   Если (IsValid())
231     Вызывает IncRefCount()
235 Возвращает *this
```

<a id="sym-1392742"></a>

## TWorldPartitionHandle::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 238 · function

```
TWorldPartitionHandle<Impl> & TWorldPartitionHandle::operator =(TWorldPartitionHandle && Other)
```

Границы Ctags · строки 238–255

```
240 Если (this != &Other)
242   Если (IsValid())
244     Вызывает DecRefCount()
247   Записывает в ContainerInstance значение Other.ContainerInstance
248   Записывает в ActorDescInstance значение Other.ActorDescInstance
250   Записывает в Other.ContainerInstance значение nullptr
251   Записывает в Other.ActorDescInstance значение nullptr
254 Возвращает *this
```

<a id="sym-1392743"></a>

## TWorldPartitionHandle::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 259 · function

```
TWorldPartitionHandle<Impl> & TWorldPartitionHandle::operator =(const TWorldPartitionHandle<T> & Other)
```

Границы Ctags · строки 259–275

```
261 Если (IsValid())
263   Вызывает DecRefCount()
266 Записывает в ContainerInstance значение Other.ContainerInstance
267 Записывает в ActorDescInstance значение Other.ActorDescInstance
269 Если (IsValid())
271   Вызывает IncRefCount()
274 Возвращает *this
```

<a id="sym-1392744"></a>

## TWorldPartitionHandle::operator =

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 278 · function

```
TWorldPartitionHandle<Impl> & TWorldPartitionHandle::operator =(TWorldPartitionHandle<T> && Other)
```

Границы Ctags · строки 278–298

```
280 Если (IsValid())
282   Вызывает DecRefCount()
285 Записывает в ContainerInstance значение Other.ContainerInstance
286 Записывает в ActorDescInstance значение Other.ActorDescInstance
288 Если (IsValid())
290   Вызывает IncRefCount()
291   Вызывает Other.DecRefCount()
293   Записывает в Other.ContainerInstance значение nullptr
294   Записывает в Other.ActorDescInstance значение nullptr
297 Возвращает *this
```

<a id="sym-1392745"></a>

## TWorldPartitionHandle::operator ->

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 300 · function

```
FWorldPartitionActorDescInstance * TWorldPartitionHandle::operator ->() const
```

Возвращает результат GetInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает GetInstance()
```

<a id="sym-1392746"></a>

## TWorldPartitionHandle::operator *

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 305 · function

```
FWorldPartitionActorDescInstance * TWorldPartitionHandle::operator *() const
```

Возвращает результат GetInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает GetInstance()
```

<a id="sym-1392747"></a>

## TWorldPartitionHandle::GetInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 310 · function

```
FWorldPartitionActorDescInstance * TWorldPartitionHandle::GetInstance() const
```

AST · строки 310–313

```
312 Возвращает IsValid() ? ActorDescInstance->Get() : nullptr
```

<a id="sym-1392748"></a>

## TWorldPartitionHandle::IsValid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 315 · function

```
bool TWorldPartitionHandle::IsValid() const
```

AST · строки 315–318

```
317 Возвращает ContainerInstance.IsValid() && ActorDescInstance && ActorDescInstance->IsValid()
```

<a id="sym-1392749"></a>

## TWorldPartitionHandle::IsLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 320 · function

```
bool TWorldPartitionHandle::IsLoaded() const
```

AST · строки 320–323

```
322 Возвращает IsValid() && Impl::IsLoaded(ActorDescInstance->Get())
```

<a id="sym-1392750"></a>

## TWorldPartitionHandle::GetActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 325 · function

```
AActor * TWorldPartitionHandle::GetActor() const
```

AST · строки 325–328

```
327 Возвращает IsValid() ? Impl::GetActor(ActorDescInstance->Get()) : nullptr
```

<a id="sym-1392751"></a>

## TWorldPartitionHandle::Reset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 330 · function

```
void TWorldPartitionHandle::Reset()
```

AST · строки 330–339

```
332 Если (IsValid())
334   Вызывает DecRefCount()
337 Записывает в ContainerInstance значение nullptr
338 Записывает в ActorDescInstance значение nullptr
```

<a id="sym-1392752"></a>

## GetTypeHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 341 · function

```
uint32 GetTypeHash(const TWorldPartitionHandle<Impl> & HandleBase)
```

AST · строки 341–344

```
343 Возвращает ::PointerHash(HandleBase.ActorDescInstance)
```

<a id="sym-1392753"></a>

## TWorldPartitionHandle::operator ==

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 346 · function

```
bool TWorldPartitionHandle::operator ==(const TWorldPartitionHandle & Other) const
```

Результат определяет оператор == для левого операнда ActorDescInstance и правого операнда Other.ActorDescInstance.

AST · строки 346–349

```
348 Возвращает ActorDescInstance == Other.ActorDescInstance
```

<a id="sym-1392754"></a>

## TWorldPartitionHandle::operator !=

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 351 · function

```
bool TWorldPartitionHandle::operator !=(const TWorldPartitionHandle & Other) const
```

AST · строки 351–354

```
353 Возвращает !(*this == Other)
```

<a id="sym-1392755"></a>

## TWorldPartitionHandle::operator ==

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 358 · function

```
bool TWorldPartitionHandle::operator ==(const TWorldPartitionHandle<T> & Other) const
```

AST · строки 358–361

```
360 Возвращает GetInstance() == Other.GetInstance()
```

<a id="sym-1392756"></a>

## TWorldPartitionHandle::operator !=

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 364 · function

```
bool TWorldPartitionHandle::operator !=(const TWorldPartitionHandle<T> & Other) const
```

AST · строки 364–367

```
366 Возвращает !(*this == Other)
```

<a id="sym-1392757"></a>

## TWorldPartitionHandle::IncRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 370 · function

```
void TWorldPartitionHandle::IncRefCount()
```

AST · строки 370–373

```
372 Вызывает Impl::IncRefCount(ActorDescInstance->Get())
```

<a id="sym-1392758"></a>

## TWorldPartitionHandle::DecRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 375 · function

```
void TWorldPartitionHandle::DecRefCount()
```

AST · строки 375–378

```
377 Вызывает Impl::DecRefCount(ActorDescInstance->Get())
```

<a id="sym-1392759"></a>

## FWorldPartitionImplBase::GetActorDescContainer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 387 · function

```
UActorDescContainer * FWorldPartitionImplBase::GetActorDescContainer(TActorDescContainerCollection<U> * ContainerCollection,const FGuid & ActorGuid)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 387–390

```
389 Возвращает nullptr
```

<a id="sym-1392760"></a>

## FWorldPartitionImplBase::IsLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 392 · prototype

```
bool FWorldPartitionImplBase::IsLoaded(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363324)

<a id="sym-1392761"></a>

## FWorldPartitionImplBase::GetActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 393 · prototype

```
UActorDescContainerInstance * FWorldPartitionImplBase::GetActorDescContainerInstance(TUniquePtr<FWorldPartitionActorDescInstance> * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363319)

<a id="sym-1392762"></a>

## FWorldPartitionImplBase::GetActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 394 · prototype

```
UActorDescContainerInstance * FWorldPartitionImplBase::GetActorDescContainerInstance(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363320)

<a id="sym-1392763"></a>

## FWorldPartitionImplBase::GetActorDescInstanceGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 395 · prototype

```
FGuid FWorldPartitionImplBase::GetActorDescInstanceGuid(const FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363321)

<a id="sym-1392764"></a>

## FWorldPartitionImplBase::GetActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 396 · prototype

```
TUniquePtr<FWorldPartitionActorDescInstance> * FWorldPartitionImplBase::GetActorDescInstance(UActorDescContainerInstance * InContainerInstance,const FGuid & InActorGuid)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363322)

<a id="sym-1392765"></a>

## FWorldPartitionImplBase::GetActorDesc

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 397 · prototype

```
FWorldPartitionActorDesc * FWorldPartitionImplBase::GetActorDesc(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363323)

<a id="sym-1392766"></a>

## FWorldPartitionImplBase::GetActor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 399 · prototype

```
AActor * FWorldPartitionImplBase::GetActor(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363325)

<a id="sym-1392767"></a>

## FWorldPartitionImplBase::GetActorDescContainerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 402 · function

```
UActorDescContainerInstance * FWorldPartitionImplBase::GetActorDescContainerInstance(TActorDescContainerInstanceCollection<U> * ContainerCollection,const FGuid & ActorGuid)
```

AST · строки 402–405

```
404 Возвращает ContainerCollection ? ContainerCollection->GetActorDescContainerInstance(ActorGuid) : nullptr
```

<a id="sym-1392768"></a>

## FWorldPartitionHandleImpl::IncRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 410 · prototype

```
void FWorldPartitionHandleImpl::IncRefCount(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363339)

<a id="sym-1392769"></a>

## FWorldPartitionHandleImpl::DecRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 411 · prototype

```
void FWorldPartitionHandleImpl::DecRefCount(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363340)

<a id="sym-1392770"></a>

## FWorldPartitionHandleImpl::ToReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 413 · prototype

```
TWorldPartitionHandle<FWorldPartitionReferenceImpl> FWorldPartitionHandleImpl::ToReference(const TWorldPartitionHandle<FWorldPartitionHandleImpl> & Source)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363341)

<a id="sym-1392771"></a>

## FWorldPartitionReferenceImpl::IncRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 418 · prototype

```
void FWorldPartitionReferenceImpl::IncRefCount(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363342)

<a id="sym-1392772"></a>

## FWorldPartitionReferenceImpl::DecRefCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 419 · prototype

```
void FWorldPartitionReferenceImpl::DecRefCount(FWorldPartitionActorDescInstance * InActorDescInstance)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363343)

<a id="sym-1392773"></a>

## FWorldPartitionReferenceImpl::ToHandle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 421 · prototype

```
TWorldPartitionHandle<FWorldPartitionHandleImpl> FWorldPartitionReferenceImpl::ToHandle(const TWorldPartitionHandle<FWorldPartitionReferenceImpl> & Source)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363344)

<a id="sym-1392774"></a>

## FWorldPartitionHandlePinRefScope::FWorldPartitionHandlePinRefScope

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 444 · function

```
FWorldPartitionHandlePinRefScope::FWorldPartitionHandlePinRefScope(const FWorldPartitionHandle & InHandle)
```

AST · строки 444–450

```
446 Если (InHandle.IsLoaded())
448   Записывает в Reference значение InHandle
```

<a id="sym-1392775"></a>

## FWorldPartitionHandlePinRefScope::FWorldPartitionHandlePinRefScope

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHandle.h, строка 452 · function

```
FWorldPartitionHandlePinRefScope::FWorldPartitionHandlePinRefScope(const FWorldPartitionReference & InReference)
```

Выполняет присваивание Reference из InReference. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 452–455

```
454 Записывает в Reference значение InReference
```

<a id="sym-1392776"></a>

## FWorldPartitionHelpersPrivate::GetWorldPartitionFromObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 24 · prototype

```
UWorldPartition * FWorldPartitionHelpersPrivate::GetWorldPartitionFromObject(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363345)

<a id="sym-1392777"></a>

## FWorldPartitionHelpersPrivate::GetWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 27 · function

```
UWorldPartition * FWorldPartitionHelpersPrivate::GetWorldPartition(const T * InObject)
```

AST · строки 27–30

```
29 Возвращает IsValid(InObject) ? GetWorldPartitionFromObject(InObject) : nullptr
```

<a id="sym-1392778"></a>

## FWorldPartitionHelpersPrivate::GetWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 33 · function

```
UWorldPartition * FWorldPartitionHelpersPrivate::GetWorldPartition(const ULevel * InLevel)
```

AST · строки 33–48

```
35 Если (IsValid(InLevel))
37   Если (const IWorldPartitionCell* Cell = InLevel->GetWorldPartitionRuntimeCell())
39     Возвращает Cell->GetOuterWorld()->GetWorldPartition()
41   Иначе
41     Если (const UWorld* OuterWorld = Cast<UWorld>(InLevel->GetOuter()))
43       Возвращает OuterWorld->GetWorldPartition()
47 Возвращает nullptr
```

<a id="sym-1392779"></a>

## FWorldPartitionHelpersPrivate::GetWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 51 · function

```
UWorldPartition * FWorldPartitionHelpersPrivate::GetWorldPartition(const UWorld * InWorld)
```

AST · строки 51–54

```
53 Возвращает IsValid(InWorld) ? GetWorldPartition<ULevel>(InWorld->PersistentLevel) : nullptr
```

<a id="sym-1392780"></a>

## FWorldPartitionHelpersPrivate::GetWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 57 · function

```
UWorldPartition * FWorldPartitionHelpersPrivate::GetWorldPartition(const AActor * InActor)
```

AST · строки 57–60

```
59 Возвращает IsValid(InActor) ? GetWorldPartition<ULevel>(InActor->GetLevel()) : nullptr
```

<a id="sym-1392781"></a>

## FWorldPartitionHelpers::GetWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 68 · function

```
UWorldPartition * FWorldPartitionHelpers::GetWorldPartition(const T * InObject)
```

Возвращает результат FWorldPartitionHelpersPrivate::GetWorldPartition с аргументами InObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FWorldPartitionHelpersPrivate::GetWorldPartition(InObject)
```

<a id="sym-1392782"></a>

## FWorldPartitionHelpers::ServerExecConsoleCommand

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 74 · prototype

```
void FWorldPartitionHelpers::ServerExecConsoleCommand(UWorld * InWorld,const FString & InConsoleCommandName,const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363346)

Комментарий исходника

```
Sends an RPC console command to the server (non shipping builds only).
```

<a id="sym-1392783"></a>

## FWorldPartitionHelpers::IsActorDescClassCompatibleWith

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 78 · prototype

```
bool FWorldPartitionHelpers::IsActorDescClassCompatibleWith(const FWorldPartitionActorDesc * ActorDesc,const UClass * Class)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363347)

<a id="sym-1392784"></a>

## FWorldPartitionHelpers::ForEachIntersectingActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 83 · function

```
void FWorldPartitionHelpers::ForEachIntersectingActorDescInstance(UWorldPartition * WorldPartition,const FBox & Box,TFunctionRef<bool (const FWorldPartitionActorDescInstance *)> Func)
```

AST · строки 83–86

```
85 Вызывает ForEachIntersectingActorDescInstance(WorldPartition, Box, ActorClass::StaticClass(), Func)
```

<a id="sym-1392785"></a>

## FWorldPartitionHelpers::ForEachActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 89 · function

```
void FWorldPartitionHelpers::ForEachActorDescInstance(UWorldPartition * WorldPartition,TFunctionRef<bool (const FWorldPartitionActorDescInstance *)> Func)
```

AST · строки 89–92

```
91 Вызывает ForEachActorDescInstance(WorldPartition, ActorClass::StaticClass(), Func)
```

<a id="sym-1392786"></a>

## FWorldPartitionHelpers::ForEachIntersectingActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 94 · prototype

```
void FWorldPartitionHelpers::ForEachIntersectingActorDescInstance(UWorldPartition * WorldPartition,const FBox & Box,TSubclassOf<AActor> ActorClass,TFunctionRef<bool (const FWorldPartitionActorDescInstance *)> Func)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363348)

<a id="sym-1392787"></a>

## FWorldPartitionHelpers::ForEachActorDescInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 95 · prototype

```
void FWorldPartitionHelpers::ForEachActorDescInstance(UWorldPartition * WorldPartition,TSubclassOf<AActor> ActorClass,TFunctionRef<bool (const FWorldPartitionActorDescInstance *)> Func)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363351)

<a id="sym-1392788"></a>

## FWorldPartitionHelpers::FForEachActorWithLoadingParams::FForEachActorWithLoadingParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 100 · prototype

```
FWorldPartitionHelpers::FForEachActorWithLoadingParams::FForEachActorWithLoadingParams()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363354)

<a id="sym-1392789"></a>

## FWorldPartitionHelpers::ForEachActorWithLoading

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 131 · prototype

```
void FWorldPartitionHelpers::ForEachActorWithLoading(UWorldPartition * WorldPartition,TFunctionRef<bool (const FWorldPartitionActorDescInstance *)> Func,const FForEachActorWithLoadingParams & Params=FForEachActorWithLoadingParams ())
```

[Разбор связанной реализации](symbols-1364.md#sym-1363355)

<a id="sym-1392790"></a>

## FWorldPartitionHelpers::ForEachActorWithLoading

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 132 · prototype

```
void FWorldPartitionHelpers::ForEachActorWithLoading(UWorldPartition * WorldPartition,TFunctionRef<bool (const FWorldPartitionActorDescInstance *)> Func,const FForEachActorWithLoadingParams & Params,FForEachActorWithLoadingResult & Result)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363356)

<a id="sym-1392791"></a>

## FWorldPartitionHelpers::HasExceededMaxMemory

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 134 · prototype

```
bool FWorldPartitionHelpers::HasExceededMaxMemory()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363360)

<a id="sym-1392792"></a>

## FWorldPartitionHelpers::ShouldCollectGarbage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 135 · prototype

```
bool FWorldPartitionHelpers::ShouldCollectGarbage()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363361)

<a id="sym-1392793"></a>

## FWorldPartitionHelpers::DoCollectGarbage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 136 · prototype

```
void FWorldPartitionHelpers::DoCollectGarbage()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363362)

<a id="sym-1392794"></a>

## FWorldPartitionHelpers::FakeEngineTick

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 139 · prototype

```
void FWorldPartitionHelpers::FakeEngineTick(UWorld * World)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363363)

Комментарий исходника

```
Simulate an engine frame tick
```

<a id="sym-1392795"></a>

## FWorldPartitionHelpers::ConvertRuntimePathToEditorPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 142 · prototype

```
bool FWorldPartitionHelpers::ConvertRuntimePathToEditorPath(const FSoftObjectPath & InPath,FSoftObjectPath & OutPath)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363364)

Комментарий исходника

```
Runtime/Editor conversions
```

<a id="sym-1392796"></a>

## FWorldPartitionHelpers::GetLoadedActorsForLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 145 · prototype

```
TMap<FGuid,AActor * > FWorldPartitionHelpers::GetLoadedActorsForLevel(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363365)

Комментарий исходника

```
Returns all loaded actors for a specific level, including unregistered and garbage ones
```

<a id="sym-1392797"></a>

## FWorldPartitionHelpers::GetRegisteredActorsForLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 148 · prototype

```
TMap<FGuid,AActor * > FWorldPartitionHelpers::GetRegisteredActorsForLevel(const ULevel * InLevel)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363367)

Комментарий исходника

```
Returns all loaded and registered actors for a specific level
```

<a id="sym-1392798"></a>

## FWorldPartitionHelpers::ConvertEditorPathToRuntimePath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionHelpers.h, строка 152 · prototype

```
bool FWorldPartitionHelpers::ConvertEditorPathToRuntimePath(const FSoftObjectPath & InPath,FSoftObjectPath & OutPath)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363370)

Комментарий исходника

```
Editor/Runtime conversions
```

<a id="sym-1392799"></a>

## FWorldPartitionLevelHelper::AddActorContainerIDToSubPathString

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 25 · prototype

```
FString FWorldPartitionLevelHelper::AddActorContainerIDToSubPathString(const FActorContainerID & InContainerID,const FString & InSubPathString)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363373)

<a id="sym-1392800"></a>

## FWorldPartitionLevelHelper::AddActorContainerID

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 26 · prototype

```
FString FWorldPartitionLevelHelper::AddActorContainerID(const FActorContainerID & InContainerID,const FString & InActorName)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363372)

<a id="sym-1392801"></a>

## FWorldPartitionLevelHelper::Get

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 30 · prototype

```
FWorldPartitionLevelHelper & FWorldPartitionLevelHelper::Get()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363374)

<a id="sym-1392802"></a>

## FWorldPartitionLevelHelper::FPackageReferencer::~FPackageReferencer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 34 · function

```
FWorldPartitionLevelHelper::FPackageReferencer::~FPackageReferencer()
```

Передаёт управление RemoveReferences без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает RemoveReferences()
```

<a id="sym-1392803"></a>

## FWorldPartitionLevelHelper::FPackageReferencer::AddReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 36 · prototype

```
void FWorldPartitionLevelHelper::FPackageReferencer::AddReference(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363380)

<a id="sym-1392804"></a>

## FWorldPartitionLevelHelper::FPackageReferencer::RemoveReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 37 · prototype

```
void FWorldPartitionLevelHelper::FPackageReferencer::RemoveReferences()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363381)

<a id="sym-1392805"></a>

## FWorldPartitionLevelHelper::CreateEmptyLevelForRuntimeCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 40 · prototype

```
ULevel * FWorldPartitionLevelHelper::CreateEmptyLevelForRuntimeCell(const UWorldPartitionRuntimeCell * Cell,const UWorld * InWorld,const FString & InWorldAssetName,UPackage * DestPackage=nullptr)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363389)

<a id="sym-1392806"></a>

## FWorldPartitionLevelHelper::MoveExternalActorsToLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 41 · prototype

```
void FWorldPartitionLevelHelper::MoveExternalActorsToLevel(const TArray<FWorldPartitionRuntimeCellObjectMapping> & InChildPackages,ULevel * InLevel,TArray<UPackage * > & OutModifiedPackages)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363383)

<a id="sym-1392807"></a>

## FWorldPartitionLevelHelper::RemapLevelSoftObjectPaths

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 42 · prototype

```
void FWorldPartitionLevelHelper::RemapLevelSoftObjectPaths(ULevel * InLevel,UWorldPartition * InWorldPartition)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363385)

<a id="sym-1392808"></a>

## FWorldPartitionLevelHelper::FLoadActorsParams::FLoadActorsParams

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 47 · function

```
FWorldPartitionLevelHelper::FLoadActorsParams::FLoadActorsParams()
```

AST · строки 47–54

```
48 Инициализирует — : OuterWorld(nullptr) , DestLevel(nullptr) , PackageReferencer(nullptr) , bLoadAsync(false) , bSilenceLoadFailures(false) , AsyncRequestIDs(nullptr)
54 Пустое тело функции.
```

<a id="sym-1392809"></a>

## FWorldPartitionLevelHelper::FLoadActorsParams::SetOuterWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 66 · function

```
FLoadActorsParams & FWorldPartitionLevelHelper::FLoadActorsParams::SetOuterWorld(UWorld * InOuterWorld)
```

Границы Ctags · строки 66–66

```
66 Записывает в OuterWorld значение InOuterWorld
66 Возвращает *this
```

<a id="sym-1392810"></a>

## FWorldPartitionLevelHelper::FLoadActorsParams::SetDestLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 67 · function

```
FLoadActorsParams & FWorldPartitionLevelHelper::FLoadActorsParams::SetDestLevel(ULevel * InDestLevel)
```

Границы Ctags · строки 67–67

```
67 Записывает в DestLevel значение InDestLevel
67 Возвращает *this
```

<a id="sym-1392811"></a>

## FWorldPartitionLevelHelper::FLoadActorsParams::SetActorPackages

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 68 · function

```
FLoadActorsParams & FWorldPartitionLevelHelper::FLoadActorsParams::SetActorPackages(TArrayView<FWorldPartitionRuntimeCellObjectMapping> InActorPackages)
```

Границы Ctags · строки 68–68

```
68 Записывает в ActorPackages значение InActorPackages
68 Возвращает *this
```

<a id="sym-1392812"></a>

## FWorldPartitionLevelHelper::FLoadActorsParams::SetPackageReferencer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 69 · function

```
FLoadActorsParams & FWorldPartitionLevelHelper::FLoadActorsParams::SetPackageReferencer(FPackageReferencer * InPackageReferencer)
```

Границы Ctags · строки 69–69

```
69 Записывает в PackageReferencer значение InPackageReferencer
69 Возвращает *this
```

<a id="sym-1392813"></a>

## FWorldPartitionLevelHelper::FLoadActorsParams::SetCompletionCallback

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 70 · function

```
FLoadActorsParams & FWorldPartitionLevelHelper::FLoadActorsParams::SetCompletionCallback(TFunction<void (bool)> InCompletionCallback)
```

Границы Ctags · строки 70–70

```
70 Записывает в CompletionCallback значение InCompletionCallback
70 Возвращает *this
```

<a id="sym-1392814"></a>

## FWorldPartitionLevelHelper::FLoadActorsParams::SetLoadAsync

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 71 · function

```
FLoadActorsParams & FWorldPartitionLevelHelper::FLoadActorsParams::SetLoadAsync(bool bInLoadAsync,TArray<int32> * OutAsyncRequestIDs=nullptr)
```

Границы Ctags · строки 71–76

```
73 Записывает в bLoadAsync значение bInLoadAsync
74 Записывает в AsyncRequestIDs значение OutAsyncRequestIDs
75 Возвращает *this
```

<a id="sym-1392815"></a>

## FWorldPartitionLevelHelper::FLoadActorsParams::SetSilenceLoadFailures

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 77 · function

```
FLoadActorsParams & FWorldPartitionLevelHelper::FLoadActorsParams::SetSilenceLoadFailures(bool bInSilenceLoadFailures)
```

Границы Ctags · строки 77–77

```
77 Записывает в bSilenceLoadFailures значение bInSilenceLoadFailures
77 Возвращает *this
```

<a id="sym-1392816"></a>

## FWorldPartitionLevelHelper::FLoadActorsParams::SetInstancingContext

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 78 · function

```
FLoadActorsParams & FWorldPartitionLevelHelper::FLoadActorsParams::SetInstancingContext(FLinkerInstancingContext InInstancingContext)
```

Границы Ctags · строки 78–78

```
78 Записывает в InstancingContext значение InInstancingContext
78 Возвращает *this
```

<a id="sym-1392817"></a>

## FWorldPartitionLevelHelper::LoadActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 81 · prototype

```
bool FWorldPartitionLevelHelper::LoadActors(const FLoadActorsParams & InParams)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363392)

<a id="sym-1392818"></a>

## FWorldPartitionLevelHelper::LoadActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 82 · prototype

```
bool FWorldPartitionLevelHelper::LoadActors(FLoadActorsParams && InParams)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363393)

<a id="sym-1392819"></a>

## FWorldPartitionLevelHelper::RemapActorPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 84 · prototype

```
FSoftObjectPath FWorldPartitionLevelHelper::RemapActorPath(const FActorContainerID & InContainerID,const FString & SourceWorldName,const FSoftObjectPath & InActorPath)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363387)

<a id="sym-1392820"></a>

## FWorldPartitionLevelHelper::FWorldPartitionLevelHelper

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 87 · prototype

```
FWorldPartitionLevelHelper::FWorldPartitionLevelHelper()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363375)

<a id="sym-1392821"></a>

## FWorldPartitionLevelHelper::AddReference

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 89 · prototype

```
void FWorldPartitionLevelHelper::AddReference(UPackage * InPackage,FPackageReferencer * InReferencer)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363378)

<a id="sym-1392822"></a>

## FWorldPartitionLevelHelper::RemoveReferences

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 90 · prototype

```
void FWorldPartitionLevelHelper::RemoveReferences(FPackageReferencer * InReferencer)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363379)

<a id="sym-1392823"></a>

## FWorldPartitionLevelHelper::PreGarbageCollect

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 91 · prototype

```
void FWorldPartitionLevelHelper::PreGarbageCollect()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363376)

<a id="sym-1392824"></a>

## FWorldPartitionLevelHelper::GetWorldInitializationValues

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 93 · prototype

```
UWorld::InitializationValues FWorldPartitionLevelHelper::GetWorldInitializationValues()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363382)

<a id="sym-1392825"></a>

## FWorldPartitionLevelHelper::RemapLevelCellPathInContentBundle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 96 · prototype

```
bool FWorldPartitionLevelHelper::RemapLevelCellPathInContentBundle(ULevel * Level,const class FContentBundleEditor * ContentBundleEditor,const UWorldPartitionRuntimeCell * Cell)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363388)

<a id="sym-1392826"></a>

## FWorldPartitionLevelHelper::LoadActorsInternal

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 103 · prototype

```
bool FWorldPartitionLevelHelper::LoadActorsInternal(FLoadActorsParams && InParams,FLoadedPropertyOverrides && InLoadedPropertyOverrides)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363394)

<a id="sym-1392827"></a>

## FWorldPartitionLevelHelper::LoadActorsWithPropertyOverridesInternal

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 104 · prototype

```
bool FWorldPartitionLevelHelper::LoadActorsWithPropertyOverridesInternal(FLoadActorsParams && InParams)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363390)

<a id="sym-1392828"></a>

## FWorldPartitionLevelHelper::SetForcePackageTrashingAtCleanup

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 118 · prototype

```
void FWorldPartitionLevelHelper::SetForcePackageTrashingAtCleanup(ULevel * Level,bool bForcePackageTrashingAtCleanup)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363403)

<a id="sym-1392829"></a>

## FWorldPartitionLevelHelper::FActorPropertyOverridesAnnotation::FActorPropertyOverridesAnnotation

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 130 · function

```
FWorldPartitionLevelHelper::FActorPropertyOverridesAnnotation::FActorPropertyOverridesAnnotation()
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1392830"></a>

## FWorldPartitionLevelHelper::FActorPropertyOverridesAnnotation::FActorPropertyOverridesAnnotation

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 131 · function

```
FWorldPartitionLevelHelper::FActorPropertyOverridesAnnotation::FActorPropertyOverridesAnnotation(TArray<FActorPropertyOverride> && InActorPropertyOverrides,const FTransform & InContainerTransform)
```

AST · строки 131–131

```
131 Инициализирует — : ActorPropertyOverrides(MoveTemp(InActorPropertyOverrides)), ContainerTransform(InContainerTransform)
131 Пустое тело функции.
```

<a id="sym-1392831"></a>

## FWorldPartitionLevelHelper::FActorPropertyOverridesAnnotation::IsDefault

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 135 · function

```
bool FWorldPartitionLevelHelper::FActorPropertyOverridesAnnotation::IsDefault()
```

Возвращает результат ActorPropertyOverrides.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает ActorPropertyOverrides.IsEmpty()
```

<a id="sym-1392832"></a>

## FWorldPartitionLevelHelper::ApplyConstructionScriptPropertyOverridesFromAnnotation

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelHelper.h, строка 143 · prototype

```
void FWorldPartitionLevelHelper::ApplyConstructionScriptPropertyOverridesFromAnnotation(AActor * InActor)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363377)

Комментарий исходника

```
Apply Existing Property Override annotation to Actor
```

<a id="sym-1392833"></a>

## UWorldPartitionLevelStreamingDynamic::Load

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 29 · prototype

```
void UWorldPartitionLevelStreamingDynamic::Load()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363421)

<a id="sym-1392834"></a>

## UWorldPartitionLevelStreamingDynamic::Unload

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 30 · prototype

```
void UWorldPartitionLevelStreamingDynamic::Unload()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363422)

<a id="sym-1392835"></a>

## UWorldPartitionLevelStreamingDynamic::Activate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 31 · prototype

```
void UWorldPartitionLevelStreamingDynamic::Activate()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363423)

<a id="sym-1392836"></a>

## UWorldPartitionLevelStreamingDynamic::Deactivate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 32 · prototype

```
void UWorldPartitionLevelStreamingDynamic::Deactivate()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363424)

<a id="sym-1392837"></a>

## UWorldPartitionLevelStreamingDynamic::GetStreamingWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 33 · prototype

```
UWorld * UWorldPartitionLevelStreamingDynamic::GetStreamingWorld() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363425)

<a id="sym-1392838"></a>

## UWorldPartitionLevelStreamingDynamic::SetShouldBeAlwaysLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 34 · function

```
void UWorldPartitionLevelStreamingDynamic::SetShouldBeAlwaysLoaded(bool bInShouldBeAlwaysLoaded)
```

Выполняет присваивание bShouldBeAlwaysLoaded из bInShouldBeAlwaysLoaded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в bShouldBeAlwaysLoaded значение bInShouldBeAlwaysLoaded
```

<a id="sym-1392839"></a>

## UWorldPartitionLevelStreamingDynamic::GetWorldPartitionRuntimeCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 35 · function

```
const UWorldPartitionRuntimeCell * UWorldPartitionLevelStreamingDynamic::GetWorldPartitionRuntimeCell() const
```

Возвращает результат StreamingCell.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает StreamingCell.Get()
```

<a id="sym-1392840"></a>

## UWorldPartitionLevelStreamingDynamic::ShouldBeAlwaysLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 37 · function

```
bool UWorldPartitionLevelStreamingDynamic::ShouldBeAlwaysLoaded() const
```

AST · строки 37–37

```
37 Возвращает bShouldBeAlwaysLoaded
```

<a id="sym-1392841"></a>

## UWorldPartitionLevelStreamingDynamic::ShouldBlockOnUnload

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 38 · prototype

```
bool UWorldPartitionLevelStreamingDynamic::ShouldBlockOnUnload() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363428)

<a id="sym-1392842"></a>

## UWorldPartitionLevelStreamingDynamic::ShouldRequireFullVisibilityToRender

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 39 · function

```
bool UWorldPartitionLevelStreamingDynamic::ShouldRequireFullVisibilityToRender() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1392843"></a>

## UWorldPartitionLevelStreamingDynamic::RequestVisibilityChange

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 40 · prototype

```
bool UWorldPartitionLevelStreamingDynamic::RequestVisibilityChange(bool bVisible)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363427)

<a id="sym-1392844"></a>

## UWorldPartitionLevelStreamingDynamic::GetWorldPartitionCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 41 · function

```
const IWorldPartitionCell * UWorldPartitionLevelStreamingDynamic::GetWorldPartitionCell() const
```

Возвращает результат GetWorldPartitionRuntimeCell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает GetWorldPartitionRuntimeCell()
```

<a id="sym-1392845"></a>

## UWorldPartitionLevelStreamingDynamic::PostLoad

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 44 · prototype

```
void UWorldPartitionLevelStreamingDynamic::PostLoad()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363430)

<a id="sym-1392846"></a>

## UWorldPartitionLevelStreamingDynamic::Initialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 47 · prototype

```
void UWorldPartitionLevelStreamingDynamic::Initialize(const UWorldPartitionRuntimeLevelStreamingCell & InCell)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363405)

<a id="sym-1392847"></a>

## UWorldPartitionLevelStreamingDynamic::SetLevelTransform

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 48 · prototype

```
void UWorldPartitionLevelStreamingDynamic::SetLevelTransform(const FTransform & InLevelTransform)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363406)

<a id="sym-1392848"></a>

## UWorldPartitionLevelStreamingDynamic::GetOuterWorldPartition

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 49 · function

```
const FSoftObjectPath & UWorldPartitionLevelStreamingDynamic::GetOuterWorldPartition() const
```

Возвращает результат OuterWorldPartition.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–49

```
49 Возвращает OuterWorldPartition.ToSoftObjectPath()
```

<a id="sym-1392849"></a>

## UWorldPartitionLevelStreamingDynamic::CanReplicateStreamingStatus

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 51 · function

```
bool UWorldPartitionLevelStreamingDynamic::CanReplicateStreamingStatus() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1392850"></a>

## UWorldPartitionLevelStreamingDynamic::RequestLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 55 · prototype

```
bool UWorldPartitionLevelStreamingDynamic::RequestLevel(UWorld * PersistentWorld,bool bAllowLevelLoadRequests,EReqLevelBlock BlockPolicy)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363412)

Комментарий исходника

```
Override ULevelStreaming
```

<a id="sym-1392851"></a>

## UWorldPartitionLevelStreamingDynamic::BeginDestroy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 56 · prototype

```
void UWorldPartitionLevelStreamingDynamic::BeginDestroy()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363410)

<a id="sym-1392852"></a>

## UWorldPartitionLevelStreamingDynamic::GetFolderRootObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 57 · prototype

```
TOptional<FFolder::FRootObject> UWorldPartitionLevelStreamingDynamic::GetFolderRootObject() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363420)

<a id="sym-1392853"></a>

## UWorldPartitionLevelStreamingDynamic::GetLoadSucceeded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 59 · function

```
bool UWorldPartitionLevelStreamingDynamic::GetLoadSucceeded() const
```

AST · строки 59–59

```
59 Возвращает bLoadSucceeded
```

<a id="sym-1392854"></a>

## UWorldPartitionLevelStreamingDynamic::SetShouldPerformStandardLevelLoading

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 61 · function

```
void UWorldPartitionLevelStreamingDynamic::SetShouldPerformStandardLevelLoading(bool bInShouldPerformStandardLevelLoading)
```

Выполняет присваивание bShouldPerformStandardLevelLoading из bInShouldPerformStandardLevelLoading. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в bShouldPerformStandardLevelLoading значение bInShouldPerformStandardLevelLoading
```

<a id="sym-1392855"></a>

## UWorldPartitionLevelStreamingDynamic::LoadInEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 64 · prototype

```
UWorldPartitionLevelStreamingDynamic * UWorldPartitionLevelStreamingDynamic::LoadInEditor(UWorld * World,FName LevelStreamingName,const TArray<FWorldPartitionRuntimeCellObjectMapping> & InPackages)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363407)

<a id="sym-1392856"></a>

## UWorldPartitionLevelStreamingDynamic::UnloadFromEditor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 67 · prototype

```
void UWorldPartitionLevelStreamingDynamic::UnloadFromEditor(UWorldPartitionLevelStreamingDynamic * InLevelStreaming)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363408)

<a id="sym-1392857"></a>

## UWorldPartitionLevelStreamingDynamic::GetChildPackages

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 69 · function

```
const TArray<FWorldPartitionRuntimeCellObjectMapping> & UWorldPartitionLevelStreamingDynamic::GetChildPackages() const
```

Границы Ctags · строки 69–69

```
69 Возвращает ChildPackages
```

<a id="sym-1392858"></a>

## UWorldPartitionLevelStreamingDynamic::CreateRuntimeLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 72 · prototype

```
void UWorldPartitionLevelStreamingDynamic::CreateRuntimeLevel()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363411)

<a id="sym-1392859"></a>

## UWorldPartitionLevelStreamingDynamic::IssueLoadRequests

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 73 · prototype

```
bool UWorldPartitionLevelStreamingDynamic::IssueLoadRequests()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363413)

<a id="sym-1392860"></a>

## UWorldPartitionLevelStreamingDynamic::FinalizeRuntimeLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 74 · prototype

```
void UWorldPartitionLevelStreamingDynamic::FinalizeRuntimeLevel()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363417)

<a id="sym-1392861"></a>

## UWorldPartitionLevelStreamingDynamic::OnCleanupLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 75 · prototype

```
void UWorldPartitionLevelStreamingDynamic::OnCleanupLevel()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363419)

<a id="sym-1392862"></a>

## UWorldPartitionLevelStreamingDynamic::OnCurrentStateChanged

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 76 · prototype

```
void UWorldPartitionLevelStreamingDynamic::OnCurrentStateChanged(ELevelStreamingState InPrevState,ELevelStreamingState InNewState)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363416)

<a id="sym-1392863"></a>

## UWorldPartitionLevelStreamingDynamic::Initialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 78 · prototype

```
void UWorldPartitionLevelStreamingDynamic::Initialize(UWorld * OuterWorld,const TArray<FWorldPartitionRuntimeCellObjectMapping> & InPackages)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363409)

<a id="sym-1392864"></a>

## UWorldPartitionLevelStreamingDynamic::UpdateShouldSkipMakingVisibilityTransactionRequest

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 96 · prototype

```
void UWorldPartitionLevelStreamingDynamic::UpdateShouldSkipMakingVisibilityTransactionRequest()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363429)

<a id="sym-1392865"></a>

## UWorldPartitionLevelStreamingDynamic::CanChangeVisibility

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingDynamic.h, строка 97 · prototype

```
bool UWorldPartitionLevelStreamingDynamic::CanChangeVisibility(bool bMakeVisible) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363426)

<a id="sym-1392866"></a>

## UWorldPartitionLevelStreamingPolicy::DrawRuntimeCellsDetails

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 28 · prototype

```
void UWorldPartitionLevelStreamingPolicy::DrawRuntimeCellsDetails(class UCanvas * Canvas,FVector2D & Offset)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363445)

<a id="sym-1392867"></a>

## UWorldPartitionLevelStreamingPolicy::IsStreamingCompleted

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 29 · prototype

```
bool UWorldPartitionLevelStreamingPolicy::IsStreamingCompleted(const TArray<FWorldPartitionStreamingSource> * InStreamingSources) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363432)

<a id="sym-1392868"></a>

## UWorldPartitionLevelStreamingPolicy::GetRuntimeCellClass

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 32 · prototype

```
TSubclassOf<class UWorldPartitionRuntimeCell> UWorldPartitionLevelStreamingPolicy::GetRuntimeCellClass() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363434)

<a id="sym-1392869"></a>

## UWorldPartitionLevelStreamingPolicy::PrepareActorToCellRemapping

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 33 · prototype

```
void UWorldPartitionLevelStreamingPolicy::PrepareActorToCellRemapping()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363435)

<a id="sym-1392870"></a>

## UWorldPartitionLevelStreamingPolicy::SetContainerResolver

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 34 · function

```
void UWorldPartitionLevelStreamingPolicy::SetContainerResolver(const FWorldPartitionRuntimeContainerResolver & InContainerResolver)
```

Выполняет присваивание ContainerResolver из InContainerResolver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в ContainerResolver значение InContainerResolver
```

<a id="sym-1392871"></a>

## UWorldPartitionLevelStreamingPolicy::RemapSoftObjectPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 35 · prototype

```
void UWorldPartitionLevelStreamingPolicy::RemapSoftObjectPath(FSoftObjectPath & ObjectPath) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363437)

<a id="sym-1392872"></a>

## UWorldPartitionLevelStreamingPolicy::GetCellPackagePath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 36 · prototype

```
FString UWorldPartitionLevelStreamingPolicy::GetCellPackagePath(const FName & InCellName,const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363433)

<a id="sym-1392873"></a>

## UWorldPartitionLevelStreamingPolicy::StoreStreamingContentToExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 38 · prototype

```
bool UWorldPartitionLevelStreamingPolicy::StoreStreamingContentToExternalStreamingObject(URuntimeHashExternalStreamingObjectBase & OutExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363438)

<a id="sym-1392874"></a>

## UWorldPartitionLevelStreamingPolicy::ConvertContainerPathToEditorPath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 39 · prototype

```
bool UWorldPartitionLevelStreamingPolicy::ConvertContainerPathToEditorPath(const FActorContainerID & InContainerID,const FSoftObjectPath & InPath,FSoftObjectPath & OutPath) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363439)

<a id="sym-1392875"></a>

## UWorldPartitionLevelStreamingPolicy::ConvertEditorPathToRuntimePath

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 42 · prototype

```
bool UWorldPartitionLevelStreamingPolicy::ConvertEditorPathToRuntimePath(const FSoftObjectPath & InPath,FSoftObjectPath & OutPath) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363440)

<a id="sym-1392876"></a>

## UWorldPartitionLevelStreamingPolicy::GetSubObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 43 · prototype

```
UObject * UWorldPartitionLevelStreamingPolicy::GetSubObject(const TCHAR * SubObjectPath)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363441)

<a id="sym-1392877"></a>

## UWorldPartitionLevelStreamingPolicy::InjectExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 45 · prototype

```
bool UWorldPartitionLevelStreamingPolicy::InjectExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363442)

<a id="sym-1392878"></a>

## UWorldPartitionLevelStreamingPolicy::RemoveExternalStreamingObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 46 · prototype

```
bool UWorldPartitionLevelStreamingPolicy::RemoveExternalStreamingObject(URuntimeHashExternalStreamingObjectBase * ExternalStreamingObject)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363443)

<a id="sym-1392879"></a>

## UWorldPartitionLevelStreamingPolicy::GetResourceSizeEx

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 48 · prototype

```
void UWorldPartitionLevelStreamingPolicy::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363444)

<a id="sym-1392880"></a>

## UWorldPartitionLevelStreamingPolicy::ForEachActiveRuntimeCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 50 · prototype

```
void UWorldPartitionLevelStreamingPolicy::ForEachActiveRuntimeCell(TFunctionRef<void (const UWorldPartitionRuntimeCell *)> Func) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363431)

<a id="sym-1392881"></a>

## UWorldPartitionLevelStreamingPolicy::FindCellNameForSubObject

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLevelStreamingPolicy.h, строка 53 · prototype

```
const FName * UWorldPartitionLevelStreamingPolicy::FindCellNameForSubObject(const FString & InSubObjectString,bool bInResolveContainers,FString & OutSubObjectString,const UObject * & OutLevelMountPointContext,UObject * & OutCellOuter) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363448)

<a id="sym-1392882"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWorldPartition,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1392883"></a>

## AWorldPartitionMiniMap::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 20 · function

```
bool AWorldPartitionMiniMap::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-1392884"></a>

## AWorldPartitionMiniMap::ActorTypeSupportsExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 21 · function

```
bool AWorldPartitionMiniMap::ActorTypeSupportsExternalDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-1392885"></a>

## AWorldPartitionMiniMap::ActorTypeIsMainWorldOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 22 · function

```
bool AWorldPartitionMiniMap::ActorTypeIsMainWorldOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-1392886"></a>

## AWorldPartitionMiniMap::ShouldImport

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 23 · function

```
bool AWorldPartitionMiniMap::ShouldImport(FStringView ActorPropString,bool IsMovingLevel)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-1392887"></a>

## AWorldPartitionMiniMap::AWorldPartitionMiniMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 27 · prototype

```
AWorldPartitionMiniMap::AWorldPartitionMiniMap(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1364.md#sym-1363450)

<a id="sym-1392888"></a>

## AWorldPartitionMiniMap::IsEditorOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 29 · function

```
bool AWorldPartitionMiniMap::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-1392889"></a>

## AWorldPartitionMiniMap::PostLoad

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 30 · prototype

```
void AWorldPartitionMiniMap::PostLoad()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363451)

<a id="sym-1392890"></a>

## AWorldPartitionMiniMap::IsLockLocation

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 33 · function

```
bool AWorldPartitionMiniMap::IsLockLocation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-1392891"></a>

## AWorldPartitionMiniMap::IsUserManaged

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 34 · function

```
bool AWorldPartitionMiniMap::IsUserManaged() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-1392892"></a>

## AWorldPartitionMiniMap::CheckForErrors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 35 · prototype

```
void AWorldPartitionMiniMap::CheckForErrors()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363452)

<a id="sym-1392893"></a>

## AWorldPartitionMiniMap::GetMiniMapWorldBounds

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 36 · prototype

```
FBox AWorldPartitionMiniMap::GetMiniMapWorldBounds() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363453)

<a id="sym-1392894"></a>

## AWorldPartitionMiniMap::GetMiniMapResolution

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMap.h, строка 37 · prototype

```
void AWorldPartitionMiniMap::GetMiniMapResolution(int32 & OutMinimapImageSizeX,int32 & OutMinimapImageSizeY,int32 & OutWorldUnitsPerPixel) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363454)

<a id="sym-1392895"></a>

## FWorldPartitionMiniMapHelper::GetWorldPartitionMiniMap

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMapHelper.h, строка 24 · prototype

```
AWorldPartitionMiniMap * FWorldPartitionMiniMapHelper::GetWorldPartitionMiniMap(UWorld * World,bool bCreateNewMiniMap=false)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363456)

<a id="sym-1392896"></a>

## FWorldPartitionMiniMapHelper::CaptureBoundsMiniMapToTexture

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMapHelper.h, строка 25 · prototype

```
void FWorldPartitionMiniMapHelper::CaptureBoundsMiniMapToTexture(UWorld * InWorld,UObject * InOuterForTexture,uint32 InMiniMapSize,UTexture2D * & InOutMiniMapTexture,const FString & InTextureName,const FBox & InBounds)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363457)

<a id="sym-1392897"></a>

## FWorldPartitionMiniMapHelper::CaptureBoundsMiniMapToTexture

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMapHelper.h, строка 26 · prototype

```
void FWorldPartitionMiniMapHelper::CaptureBoundsMiniMapToTexture(UWorld * InWorld,UObject * InOuterForTexture,uint32 InMiniMapSizeX,uint32 InMiniMapSizeY,UTexture2D * & InOutMiniMapTexture,const FString & InTextureName,const FBox & InBounds,ESceneCaptureSource InCaptureSource,uint32 InNumWarmupFrames,TFunctionRef<void ()> WarmupTickCallback)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363459)

<a id="sym-1392898"></a>

## FWorldPartitionMiniMapHelper::CalTopViewOfWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMapHelper.h, строка 29 · prototype

```
void FWorldPartitionMiniMapHelper::CalTopViewOfWorld(FMatrix & OutProjectionMatrix,const FBox & WorldBox,uint32 ViewportWidth,uint32 ViewportHeight)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363461)

<a id="sym-1392899"></a>

## AWorldPartitionMiniMapVolume::AWorldPartitionMiniMapVolume

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMapVolume.h, строка 14 · prototype

```
AWorldPartitionMiniMapVolume::AWorldPartitionMiniMapVolume(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1364.md#sym-1363462)

<a id="sym-1392900"></a>

## AWorldPartitionMiniMapVolume::IsEditorOnly

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMapVolume.h, строка 16 · function

```
bool AWorldPartitionMiniMapVolume::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–16

```
16 Возвращает true
```

<a id="sym-1392901"></a>

## AWorldPartitionMiniMapVolume::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMapVolume.h, строка 19 · function

```
bool AWorldPartitionMiniMapVolume::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-1392902"></a>

## AWorldPartitionMiniMapVolume::ActorTypeSupportsExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMapVolume.h, строка 20 · function

```
bool AWorldPartitionMiniMapVolume::ActorTypeSupportsExternalDataLayer() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-1392903"></a>

## AWorldPartitionMiniMapVolume::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionMiniMapVolume.h, строка 21 · function

```
bool AWorldPartitionMiniMapVolume::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–21

```
21 Возвращает false
```

<a id="sym-1392904"></a>

## FWorldPartitionPackageHelper::UnloadPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionPackageHelper.h, строка 14 · prototype

```
void FWorldPartitionPackageHelper::UnloadPackage(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363463)

<a id="sym-1392905"></a>

## UWorldPartitionPropertyOverride::UWorldPartitionPropertyOverride

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionPropertyOverride.h, строка 84 · function

```
UWorldPartitionPropertyOverride::UWorldPartitionPropertyOverride()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1392906"></a>

## UWorldPartitionPropertyOverride::~UWorldPartitionPropertyOverride

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionPropertyOverride.h, строка 85 · prototype

```
UWorldPartitionPropertyOverride::~UWorldPartitionPropertyOverride()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1392907"></a>

## UWorldPartitionPropertyOverride::GetPropertyOverridesPerContainer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionPropertyOverride.h, строка 88 · function

```
const TMap<FActorContainerPath,FContainerPropertyOverride> & UWorldPartitionPropertyOverride::GetPropertyOverridesPerContainer() const
```

Границы Ctags · строки 88–88

```
88 Возвращает PropertyOverridesPerContainer
```

<a id="sym-1392908"></a>

## UWorldPartitionPropertyOverride::ApplyPropertyOverrides

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionPropertyOverride.h, строка 95 · prototype

```
bool UWorldPartitionPropertyOverride::ApplyPropertyOverrides(const FActorPropertyOverride * InPropertyOverride,AActor * InActor,bool bConstructionScriptProperties)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363465)

<a id="sym-1392909"></a>

## UWorldPartitionPropertyOverridePolicy::UWorldPartitionPropertyOverridePolicy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionPropertyOverride.h, строка 110 · function

```
UWorldPartitionPropertyOverridePolicy::UWorldPartitionPropertyOverridePolicy()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1392910"></a>

## UWorldPartitionPropertyOverridePolicy::~UWorldPartitionPropertyOverridePolicy

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionPropertyOverride.h, строка 111 · prototype

```
UWorldPartitionPropertyOverridePolicy::~UWorldPartitionPropertyOverridePolicy()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1392911"></a>

## FWorldPartitionReplayStreamingSource::FWorldPartitionReplayStreamingSource

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 13 · function

```
FWorldPartitionReplayStreamingSource::FWorldPartitionReplayStreamingSource()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-1392912"></a>

## FWorldPartitionReplayStreamingSource::FWorldPartitionReplayStreamingSource

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 18 · function

```
FWorldPartitionReplayStreamingSource::FWorldPartitionReplayStreamingSource(const FWorldPartitionStreamingSource & InStreamingSource)
```

AST · строки 18–21

```
19 Инициализирует — : FWorldPartitionReplayStreamingSource(InStreamingSource.Name, InStreamingSource.Location, InStreamingSource.Rotation, InStreamingSource.TargetState, InStreamingSource.bBlockOnSlowLoading, InStreamingSource.Priority, InStreamingSource.Velocity)
20 Пустое тело функции.
```

<a id="sym-1392913"></a>

## FWorldPartitionReplayStreamingSource::FWorldPartitionReplayStreamingSource

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 23 · function

```
FWorldPartitionReplayStreamingSource::FWorldPartitionReplayStreamingSource(FName InName,const FVector & InLocation,const FRotator & InRotation,EStreamingSourceTargetState InTargetState,bool bInBlockOnSlowLoading,EStreamingSourcePriority InPriority,FVector InVelocity)
```

AST · строки 23–27

```
24 Инициализирует — : FWorldPartitionStreamingSource(InName, InLocation, InRotation, InTargetState, bInBlockOnSlowLoading, InPriority, false, InVelocity)
26 Записывает в bReplay значение true
```

<a id="sym-1392914"></a>

## FWorldPartitionReplaySample::FWorldPartitionReplaySample

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 34 · prototype

```
FWorldPartitionReplaySample::FWorldPartitionReplaySample(AWorldPartitionReplay * InReplay)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363493)

<a id="sym-1392915"></a>

## AWorldPartitionReplay::Initialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 53 · prototype

```
void AWorldPartitionReplay::Initialize(UWorld * World)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363497)

<a id="sym-1392916"></a>

## AWorldPartitionReplay::Uninitialize

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 54 · prototype

```
void AWorldPartitionReplay::Uninitialize(UWorld * World)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363498)

<a id="sym-1392917"></a>

## AWorldPartitionReplay::IsPlaybackEnabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 55 · prototype

```
bool AWorldPartitionReplay::IsPlaybackEnabled(const UWorld * World)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363499)

<a id="sym-1392918"></a>

## AWorldPartitionReplay::IsRecordingEnabled

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 56 · prototype

```
bool AWorldPartitionReplay::IsRecordingEnabled(const UWorld * World)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363500)

<a id="sym-1392919"></a>

## AWorldPartitionReplay::RewindForReplay

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 58 · prototype

```
void AWorldPartitionReplay::RewindForReplay()
```

[Разбор связанной реализации](symbols-1364.md#sym-1363496)

<a id="sym-1392920"></a>

## AWorldPartitionReplay::PreReplication

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 59 · prototype

```
void AWorldPartitionReplay::PreReplication(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363502)

<a id="sym-1392921"></a>

## AWorldPartitionReplay::GetReplayStreamingSources

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 61 · prototype

```
bool AWorldPartitionReplay::GetReplayStreamingSources(TArray<FWorldPartitionStreamingSource> & OutStreamingSources)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363503)

<a id="sym-1392922"></a>

## AWorldPartitionReplay::GetRecordingStreamingSources

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionReplay.h, строка 66 · prototype

```
TArray<FWorldPartitionStreamingSource> AWorldPartitionReplay::GetRecordingStreamingSources() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363505)

<a id="sym-1392923"></a>

## FWorldPartitionRuntimeCellPropertyOverride::FWorldPartitionRuntimeCellPropertyOverride

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 44 · function

```
GENERATED_USTRUCT_BODY () FWorldPartitionRuntimeCellPropertyOverride::FWorldPartitionRuntimeCellPropertyOverride()
```

AST · строки 44–45

```
45 Пустое тело функции.
```

<a id="sym-1392924"></a>

## FWorldPartitionRuntimeCellPropertyOverride::FWorldPartitionRuntimeCellPropertyOverride

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 47 · function

```
FWorldPartitionRuntimeCellPropertyOverride::FWorldPartitionRuntimeCellPropertyOverride(const FActorContainerID & InOwnerContainerID,const FString & InAssetPath,FName InPackageName,const FActorContainerPath & InContainerPath)
```

AST · строки 47–54

```
49 Инициализирует — : OwnerContainerID(InOwnerContainerID) , AssetPath(InAssetPath) , PackageName(InPackageName) , ContainerPath(InContainerPath)
54 Пустое тело функции.
```

<a id="sym-1392925"></a>

## FWorldPartitionRuntimeCellPropertyOverride::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 69 · prototype

```
void FWorldPartitionRuntimeCellPropertyOverride::UpdateHash(FWorldPartitionPackageHashBuilder & Builder) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363529)

<a id="sym-1392926"></a>

## FWorldPartitionRuntimeCellObjectMapping::FWorldPartitionRuntimeCellObjectMapping

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 78 · function

```
GENERATED_USTRUCT_BODY () FWorldPartitionRuntimeCellObjectMapping::FWorldPartitionRuntimeCellObjectMapping()
```

Границы Ctags · строки 78–83

```
83 Пустое тело функции.
```

<a id="sym-1392927"></a>

## FWorldPartitionRuntimeCellObjectMapping::FWorldPartitionRuntimeCellObjectMapping

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 85 · function

```
FWorldPartitionRuntimeCellObjectMapping::FWorldPartitionRuntimeCellObjectMapping(FName InPackage,FName InPath,const FTopLevelAssetPath & InBaseClass,const FTopLevelAssetPath & InNativeClass,const FActorContainerID & InContainerID,const FTransform & InContainerTransform,const FTransform & InEditorOnlyParentTransform,FName InContainerPackage,FName InWorldPackage,const FGuid & InActorInstanceGuid,bool bInIsEditorOnly)
```

AST · строки 85–112

```
99 Инициализирует — : Package(InPackage) , Path(InPath) , BaseClass(InBaseClass) , NativeClass(InNativeClass) , ContainerID(InContainerID) , ContainerTransform(InContainerTransform) , EditorOnlyParentTransform(InEditorOnlyParentTransform) , ContainerPackage(InContainerPackage) , WorldPackage(InWorldPackage) , ActorInstanceGuid(InActorInstanceGuid) , LoadedPath(InPath) , bIsEditorOnly(bInIsEditorOnly)
112 Пустое тело функции.
```

<a id="sym-1392928"></a>

## FWorldPartitionRuntimeCellObjectMapping::UpdateHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 192 · prototype

```
void FWorldPartitionRuntimeCellObjectMapping::UpdateHash(FWorldPartitionPackageHashBuilder & Builder) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363528)

<a id="sym-1392929"></a>

## UWorldPartitionRuntimeCell::PostDuplicate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 241 · prototype

```
void UWorldPartitionRuntimeCell::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363509)

<a id="sym-1392930"></a>

## UWorldPartitionRuntimeCell::GetTypedOuter

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 245 · function

```
T * UWorldPartitionRuntimeCell::GetTypedOuter() const
```

AST · строки 245–250

```
247 Операция — static_assert(!std::is_same<T, UWorld>::value, "Use GetOuterWorld instead");
248 Операция — static_assert(!std::is_same<T, UWorldPartition>::value, "Use GetOuterWorld()->GetWorldPartition() instead");
249 Возвращает Super::GetTypedOuter<T>()
```

<a id="sym-1392931"></a>

## UWorldPartitionRuntimeCell::Load

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 252 · prototype

```
void UWorldPartitionRuntimeCell::Load() const
```

Явное объявление · строки 252–252

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392932"></a>

## UWorldPartitionRuntimeCell::Unload

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 253 · prototype

```
void UWorldPartitionRuntimeCell::Unload() const
```

Явное объявление · строки 253–253

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392933"></a>

## UWorldPartitionRuntimeCell::CanUnload

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 254 · prototype

```
bool UWorldPartitionRuntimeCell::CanUnload() const
```

Явное объявление · строки 254–254

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392934"></a>

## UWorldPartitionRuntimeCell::Activate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 255 · prototype

```
void UWorldPartitionRuntimeCell::Activate() const
```

Явное объявление · строки 255–255

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392935"></a>

## UWorldPartitionRuntimeCell::Deactivate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 256 · prototype

```
void UWorldPartitionRuntimeCell::Deactivate() const
```

Явное объявление · строки 256–256

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392936"></a>

## UWorldPartitionRuntimeCell::GetLevel

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 257 · prototype

```
ULevel * UWorldPartitionRuntimeCell::GetLevel() const
```

Явное объявление · строки 257–257

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392937"></a>

## UWorldPartitionRuntimeCell::GetCurrentState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 258 · prototype

```
EWorldPartitionRuntimeCellState UWorldPartitionRuntimeCell::GetCurrentState() const
```

Явное объявление · строки 258–258

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392938"></a>

## UWorldPartitionRuntimeCell::GetDebugColor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 259 · function

```
FLinearColor UWorldPartitionRuntimeCell::GetDebugColor(EWorldPartitionRuntimeCellVisualizeMode VisualizeMode) const
```

AST · строки 259–259

```
259 Объявляет — static const FLinearColor DefaultColor = FLinearColor::Black.CopyWithNewOpacity(0.25f);
259 Возвращает DefaultColor
```

<a id="sym-1392939"></a>

## UWorldPartitionRuntimeCell::IsAlwaysLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 260 · function

```
bool UWorldPartitionRuntimeCell::IsAlwaysLoaded() const
```

AST · строки 260–260

```
260 Возвращает bIsAlwaysLoaded
```

<a id="sym-1392940"></a>

## UWorldPartitionRuntimeCell::IsSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 261 · function

```
bool UWorldPartitionRuntimeCell::IsSpatiallyLoaded() const
```

AST · строки 261–261

```
261 Возвращает bIsSpatiallyLoaded
```

<a id="sym-1392941"></a>

## UWorldPartitionRuntimeCell::SetIsAlwaysLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 262 · function

```
void UWorldPartitionRuntimeCell::SetIsAlwaysLoaded(bool bInIsAlwaysLoaded)
```

Выполняет присваивание bIsAlwaysLoaded из bInIsAlwaysLoaded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 262–262

```
262 Записывает в bIsAlwaysLoaded значение bInIsAlwaysLoaded
```

<a id="sym-1392942"></a>

## UWorldPartitionRuntimeCell::SetIsSpatiallyLoaded

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 263 · function

```
void UWorldPartitionRuntimeCell::SetIsSpatiallyLoaded(bool bInIsSpatiallyLoaded)
```

Выполняет присваивание bIsSpatiallyLoaded из bInIsSpatiallyLoaded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 263–263

```
263 Записывает в bIsSpatiallyLoaded значение bInIsSpatiallyLoaded
```

<a id="sym-1392943"></a>

## UWorldPartitionRuntimeCell::SetStreamingPriority

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 264 · prototype

```
void UWorldPartitionRuntimeCell::SetStreamingPriority(int32 InStreamingPriority) const
```

Явное объявление · строки 264–264

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392944"></a>

## UWorldPartitionRuntimeCell::GetStreamingStatus

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 265 · function

```
EStreamingStatus UWorldPartitionRuntimeCell::GetStreamingStatus() const
```

AST · строки 265–265

```
265 Возвращает LEVEL_Unloaded
```

<a id="sym-1392945"></a>

## UWorldPartitionRuntimeCell::IsVisible

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 267 · function

```
bool UWorldPartitionRuntimeCell::IsVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 267–267

```
267 Возвращает false
```

<a id="sym-1392946"></a>

## UWorldPartitionRuntimeCell::SetClientOnlyVisible

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 268 · function

```
void UWorldPartitionRuntimeCell::SetClientOnlyVisible(bool bInClientOnlyVisible)
```

Выполняет присваивание bClientOnlyVisible из bInClientOnlyVisible. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 268–268

```
268 Записывает в bClientOnlyVisible значение bInClientOnlyVisible
```

<a id="sym-1392947"></a>

## UWorldPartitionRuntimeCell::GetClientOnlyVisible

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 269 · function

```
bool UWorldPartitionRuntimeCell::GetClientOnlyVisible() const
```

AST · строки 269–269

```
269 Возвращает bClientOnlyVisible
```

<a id="sym-1392948"></a>

## UWorldPartitionRuntimeCell::GetContentBundleID

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 270 · function

```
FGuid const & UWorldPartitionRuntimeCell::GetContentBundleID() const
```

Границы Ctags · строки 270–270

```
270 Возвращает ContentBundleID
```

<a id="sym-1392949"></a>

## UWorldPartitionRuntimeCell::GetActors

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 271 · prototype

```
TArray<FName> UWorldPartitionRuntimeCell::GetActors() const
```

Явное объявление · строки 271–271

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392950"></a>

## UWorldPartitionRuntimeCell::GetDataLayerInstances

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 274 · prototype

```
TArray<const UDataLayerInstance * > UWorldPartitionRuntimeCell::GetDataLayerInstances() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363521)

Комментарий исходника

```
~Begin IWorldPartitionCell Interface
```

<a id="sym-1392951"></a>

## UWorldPartitionRuntimeCell::GetExternalDataLayerInstance

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 275 · prototype

```
const UExternalDataLayerInstance * UWorldPartitionRuntimeCell::GetExternalDataLayerInstance() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363522)

<a id="sym-1392952"></a>

## UWorldPartitionRuntimeCell::ContainsDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 276 · prototype

```
bool UWorldPartitionRuntimeCell::ContainsDataLayer(const UDataLayerAsset * DataLayerAsset) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363523)

<a id="sym-1392953"></a>

## UWorldPartitionRuntimeCell::ContainsDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 277 · prototype

```
bool UWorldPartitionRuntimeCell::ContainsDataLayer(const UDataLayerInstance * DataLayerInstance) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363525)

<a id="sym-1392954"></a>

## UWorldPartitionRuntimeCell::HasContentBundle

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 278 · prototype

```
bool UWorldPartitionRuntimeCell::HasContentBundle() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363524)

<a id="sym-1392955"></a>

## UWorldPartitionRuntimeCell::GetDataLayers

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 279 · function

```
const TArray<FName> & UWorldPartitionRuntimeCell::GetDataLayers() const
```

Возвращает результат GetDataLayersInline без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 279–279

```
279 Возвращает GetDataLayersInline()
```

<a id="sym-1392956"></a>

## UWorldPartitionRuntimeCell::GetExternalDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 280 · function

```
FName UWorldPartitionRuntimeCell::GetExternalDataLayer() const
```

Возвращает результат DataLayers.GetExternalDataLayer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает DataLayers.GetExternalDataLayer()
```

<a id="sym-1392957"></a>

## UWorldPartitionRuntimeCell::HasAnyDataLayer

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 281 · function

```
bool UWorldPartitionRuntimeCell::HasAnyDataLayer(const TSet<FName> & InDataLayers) const
```

AST · строки 281–284

```
283 Возвращает Algo::AnyOf(GetDataLayers(), [&InDataLayers](const FName& DataLayer) { return InDataLayers.Contains(DataLayer); })
```

<a id="sym-1392958"></a>

## UWorldPartitionRuntimeCell::HasAnyDataLayer::__anon9f6357380102

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 283 · function

```
UWorldPartitionRuntimeCell::HasAnyDataLayer::__anon9f6357380102(const FName& DataLayer)
```

Лямбда AST · строки 283–283

```
283 Захват лямбды — [&InDataLayers]
283 Возвращает InDataLayers.Contains(DataLayer)
```

<a id="sym-1392959"></a>

## UWorldPartitionRuntimeCell::GetLevelPackageName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 285 · prototype

```
FName UWorldPartitionRuntimeCell::GetLevelPackageName() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363526)

<a id="sym-1392960"></a>

## UWorldPartitionRuntimeCell::GetDebugName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 286 · prototype

```
FString UWorldPartitionRuntimeCell::GetDebugName() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363527)

<a id="sym-1392961"></a>

## UWorldPartitionRuntimeCell::GetOwningWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 287 · prototype

```
UWorld * UWorldPartitionRuntimeCell::GetOwningWorld() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363507)

<a id="sym-1392962"></a>

## UWorldPartitionRuntimeCell::GetOuterWorld

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 288 · prototype

```
UWorld * UWorldPartitionRuntimeCell::GetOuterWorld() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363508)

<a id="sym-1392963"></a>

## UWorldPartitionRuntimeCell::GetDataLayerManager

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 291 · prototype

```
UDataLayerManager * UWorldPartitionRuntimeCell::GetDataLayerManager() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363519)

<a id="sym-1392964"></a>

## UWorldPartitionRuntimeCell::GetCellEffectiveWantedState

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 293 · prototype

```
EDataLayerRuntimeState UWorldPartitionRuntimeCell::GetCellEffectiveWantedState(const FWorldPartitionStreamingContext & Context) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363520)

Комментарий исходника

```
Thread-safe resolve and cache of the effective wanted state for this cell's data layers.
```

<a id="sym-1392965"></a>

## UWorldPartitionRuntimeCell::HasDataLayers

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 294 · function

```
bool UWorldPartitionRuntimeCell::HasDataLayers() const
```

AST · строки 294–294

```
294 Возвращает !DataLayers.IsEmpty()
```

<a id="sym-1392966"></a>

## UWorldPartitionRuntimeCell::SetBlockOnSlowLoading

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 296 · function

```
void UWorldPartitionRuntimeCell::SetBlockOnSlowLoading(bool bInBlockOnSlowLoading)
```

Выполняет присваивание bBlockOnSlowLoading из bInBlockOnSlowLoading. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–296

```
296 Записывает в bBlockOnSlowLoading значение bInBlockOnSlowLoading
```

<a id="sym-1392967"></a>

## UWorldPartitionRuntimeCell::GetBlockOnSlowLoading

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 297 · function

```
bool UWorldPartitionRuntimeCell::GetBlockOnSlowLoading() const
```

AST · строки 297–297

```
297 Возвращает bBlockOnSlowLoading
```

<a id="sym-1392968"></a>

## UWorldPartitionRuntimeCell::NeedsActorToCellRemapping

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 299 · prototype

```
bool UWorldPartitionRuntimeCell::NeedsActorToCellRemapping() const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363510)

<a id="sym-1392969"></a>

## UWorldPartitionRuntimeCell::SetDataLayers

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 300 · prototype

```
void UWorldPartitionRuntimeCell::SetDataLayers(const TArray<const UDataLayerInstance * > & InDataLayerInstances)
```

[Разбор связанной реализации](symbols-1364.md#sym-1363511)

<a id="sym-1392970"></a>

## UWorldPartitionRuntimeCell::SetContentBundleUID

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 301 · function

```
void UWorldPartitionRuntimeCell::SetContentBundleUID(const FGuid & InContentBundleID)
```

Выполняет присваивание ContentBundleID из InContentBundleID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–301

```
301 Записывает в ContentBundleID значение InContentBundleID
```

<a id="sym-1392971"></a>

## UWorldPartitionRuntimeCell::SetLevelPackageName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 302 · function

```
void UWorldPartitionRuntimeCell::SetLevelPackageName(const FName & InLevelPackageName)
```

Выполняет присваивание LevelPackageName из InLevelPackageName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 302–302

```
302 Записывает в LevelPackageName значение InLevelPackageName
```

<a id="sym-1392972"></a>

## UWorldPartitionRuntimeCell::GetCookPackageName

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 303 · prototype

```
FName UWorldPartitionRuntimeCell::GetCookPackageName() const
```

Явное объявление · строки 303–303

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392973"></a>

## UWorldPartitionRuntimeCell::GetActorPackageNames

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 306 · function

```
TSet<FName> UWorldPartitionRuntimeCell::GetActorPackageNames() const
```

AST · строки 306–306

```
306 Возвращает TSet<FName>()
```

<a id="sym-1392974"></a>

## UWorldPartitionRuntimeCell::AddActorToCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 309 · prototype

```
void UWorldPartitionRuntimeCell::AddActorToCell(const FStreamingGenerationActorDescView & ActorDescView)
```

Явное объявление · строки 309–309

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392975"></a>

## UWorldPartitionRuntimeCell::Fixup

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 311 · prototype

```
void UWorldPartitionRuntimeCell::Fixup()
```

Явное объявление · строки 311–311

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392976"></a>

## UWorldPartitionRuntimeCell::GetActorCount

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 312 · prototype

```
int32 UWorldPartitionRuntimeCell::GetActorCount() const
```

Явное объявление · строки 312–312

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1392977"></a>

## UWorldPartitionRuntimeCell::PrepareCellForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 315 · function

```
bool UWorldPartitionRuntimeCell::PrepareCellForCook(const IWorldPartitionCookPackageContext & InCookContext,UPackage * InGeneratedPackage=nullptr)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 315–315

```
315 Возвращает true
```

<a id="sym-1392978"></a>

## UWorldPartitionRuntimeCell::IsLevelPackage

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 318 · function

```
bool UWorldPartitionRuntimeCell::IsLevelPackage() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 318–318

```
318 Возвращает true
```

<a id="sym-1392979"></a>

## UWorldPartitionRuntimeCell::GetExternalDataLayerAsset

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 319 · function

```
const UExternalDataLayerAsset * UWorldPartitionRuntimeCell::GetExternalDataLayerAsset() const
```

AST · строки 319–319

```
319 Возвращает ExternalDataLayerAsset
```

<a id="sym-1392980"></a>

## UWorldPartitionRuntimeCell::GetPackageNameToCreate

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 320 · function

```
FString UWorldPartitionRuntimeCell::GetPackageNameToCreate() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает FString()
```

<a id="sym-1392981"></a>

## UWorldPartitionRuntimeCell::OnPrepareGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 321 · function

```
bool UWorldPartitionRuntimeCell::OnPrepareGeneratorPackageForCook(TArray<UPackage * > & OutModifiedPackages)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 321–321

```
321 Возвращает true
```

<a id="sym-1392982"></a>

## UWorldPartitionRuntimeCell::OnPopulateGeneratorPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 322 · function

```
bool UWorldPartitionRuntimeCell::OnPopulateGeneratorPackageForCook(const IWorldPartitionCookPackageContext & InCookContext,UPackage * InPackage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 322–322

```
322 Возвращает true
```

<a id="sym-1392983"></a>

## UWorldPartitionRuntimeCell::OnPopulateGeneratedPackageForCook

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 323 · function

```
bool UWorldPartitionRuntimeCell::OnPopulateGeneratedPackageForCook(const IWorldPartitionCookPackageContext & InCookContext,UPackage * InPackage,TArray<UPackage * > & OutModifiedPackages)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 323–323

```
323 Возвращает true
```

<a id="sym-1392984"></a>

## UWorldPartitionRuntimeCell::GetGenerationHash

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 324 · prototype

```
FWorldPartitionPackageHash UWorldPartitionRuntimeCell::GetGenerationHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1392985"></a>

## UWorldPartitionRuntimeCell::DumpStateLog

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 327 · prototype

```
void UWorldPartitionRuntimeCell::DumpStateLog(FHierarchicalLogArchive & Ar) const
```

[Разбор связанной реализации](symbols-1364.md#sym-1363516)

<a id="sym-1392986"></a>

## UWorldPartitionRuntimeCell::SetIsHLOD

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 330 · function

```
void UWorldPartitionRuntimeCell::SetIsHLOD(bool bInIsHLOD)
```

Выполняет присваивание bIsHLOD из bInIsHLOD. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–330

```
330 Записывает в bIsHLOD значение bInIsHLOD
```

<a id="sym-1392987"></a>

## UWorldPartitionRuntimeCell::GetIsHLOD

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 331 · function

```
bool UWorldPartitionRuntimeCell::GetIsHLOD() const
```

AST · строки 331–331

```
331 Возвращает bIsHLOD
```

<a id="sym-1392988"></a>

## UWorldPartitionRuntimeCell::SetIsCustomHLODPlaceholderCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 333 · function

```
void UWorldPartitionRuntimeCell::SetIsCustomHLODPlaceholderCell(bool bInIsCustomHLODPlaceholderCell)
```

Выполняет присваивание bIsCustomHLODPlaceholderCell из bInIsCustomHLODPlaceholderCell. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–333

```
333 Записывает в bIsCustomHLODPlaceholderCell значение bInIsCustomHLODPlaceholderCell
```

<a id="sym-1392989"></a>

## UWorldPartitionRuntimeCell::GetIsCustomHLODPlaceholderCell

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 334 · function

```
bool UWorldPartitionRuntimeCell::GetIsCustomHLODPlaceholderCell() const
```

AST · строки 334–334

```
334 Возвращает bIsCustomHLODPlaceholderCell
```

<a id="sym-1392990"></a>

## UWorldPartitionRuntimeCell::GetGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 336 · function

```
const FGuid & UWorldPartitionRuntimeCell::GetGuid() const
```

Границы Ctags · строки 336–336

```
336 Возвращает CellGuid
```

<a id="sym-1392991"></a>

## UWorldPartitionRuntimeCell::SetGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 337 · function

```
void UWorldPartitionRuntimeCell::SetGuid(const FGuid & InCellGuid)
```

Выполняет присваивание CellGuid из InCellGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 337–337

```
337 Записывает в CellGuid значение InCellGuid
```

<a id="sym-1392992"></a>

## UWorldPartitionRuntimeCell::GetCellDebugColor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 339 · function

```
const FLinearColor & UWorldPartitionRuntimeCell::GetCellDebugColor() const
```

Границы Ctags · строки 339–339

```
339 Возвращает CellDebugColor
```

<a id="sym-1392993"></a>

## UWorldPartitionRuntimeCell::SetCellDebugColor

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 340 · function

```
void UWorldPartitionRuntimeCell::SetCellDebugColor(const FLinearColor & InCellDebugColor)
```

Выполняет присваивание CellDebugColor из InCellDebugColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 340–340

```
340 Записывает в CellDebugColor значение InCellDebugColor
```

<a id="sym-1392994"></a>

## UWorldPartitionRuntimeCell::GetSourceCellGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 342 · function

```
const FGuid & UWorldPartitionRuntimeCell::GetSourceCellGuid() const
```

Границы Ctags · строки 342–342

```
342 Возвращает SourceCellGuid
```

<a id="sym-1392995"></a>

## UWorldPartitionRuntimeCell::SetSourceCellGuid

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 343 · function

```
void UWorldPartitionRuntimeCell::SetSourceCellGuid(const FGuid & InSourceCellGuid)
```

Выполняет присваивание SourceCellGuid из InSourceCellGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 343–343

```
343 Записывает в SourceCellGuid значение InSourceCellGuid
```

<a id="sym-1392996"></a>

## UWorldPartitionRuntimeCell::SetDebugStreamingPriority

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 346 · function

```
void UWorldPartitionRuntimeCell::SetDebugStreamingPriority(float InDebugStreamingPriority)
```

Выполняет присваивание DebugStreamingPriority из InDebugStreamingPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–346

```
346 Записывает в DebugStreamingPriority значение InDebugStreamingPriority
```

<a id="sym-1392997"></a>

## UWorldPartitionRuntimeCell::GetDataLayersInline

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 355 · function

```
const TArray<FName> & UWorldPartitionRuntimeCell::GetDataLayersInline() const
```

Возвращает результат DataLayers.ToArray без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 355–355

```
355 Возвращает DataLayers.ToArray()
```

<a id="sym-1392998"></a>

## UWorldPartitionRuntimeCell::ShouldServerWaitForClientLevelVisibility

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 363 · function

```
bool UWorldPartitionRuntimeCell::ShouldServerWaitForClientLevelVisibility() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 363–363

```
363 Возвращает true
```

<a id="sym-1392999"></a>

## UWorldPartitionRuntimeCell::GetCellEffectiveWantedStateRaw

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 366 · function

```
EDataLayerRuntimeState UWorldPartitionRuntimeCell::GetCellEffectiveWantedStateRaw() const
```

AST · строки 366–371

```
368 Если (!HasDataLayers())
368   Возвращает EDataLayerRuntimeState::Activated
369 Объявляет — UE::TReadScopeLock ReadLock(EffectiveWantedStateLock);
370 Возвращает EffectiveWantedState
```

<a id="sym-1393000"></a>

## UWorldPartitionRuntimeCell::AppendStreamingSourceInfo

Source/Runtime/Engine/Public/WorldPartition/WorldPartitionRuntimeCell.h, строка 429 · function

```
void UWorldPartitionRuntimeCell::AppendStreamingSourceInfo(const FWorldPartitionStreamingSource & Source,const FSphericalSector & SourceShape,const FWorldPartitionStreamingContext & Context) const
```

Передаёт управление RuntimeCellData->AppendStreamingSourceInfo с аргументами Source, SourceShape, Context, bBlockOnSlowLoading. Сам вызов записан как отдельная инструкция.

AST · строки 429–429

```
429 Вызывает RuntimeCellData->AppendStreamingSourceInfo(Source, SourceShape, Context, bBlockOnSlowLoading)
```

