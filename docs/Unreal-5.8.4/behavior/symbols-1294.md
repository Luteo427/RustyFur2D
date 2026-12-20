# Записи 1293001–1294000

[По модулям](README.md) · [Предыдущий том](symbols-1293.md) · [Следующий том](symbols-1295.md)

<a id="sym-1293001"></a>

## UDemoNetDriver::GetCreateReplicationChangelistMgrFlags

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 745 · function

```
ECreateReplicationChangelistMgrFlags UDemoNetDriver::GetCreateReplicationChangelistMgrFlags() const
```

AST · строки 745–748

```
747 Возвращает ECreateReplicationChangelistMgrFlags::SkipDeltaCustomState
```

<a id="sym-1293002"></a>

## UDemoNetDriver::GetLastReplayFrameFidelity

Source/Runtime/Engine/Classes/Engine/DemoNetDriver.h, строка 759 · function

```
float UDemoNetDriver::GetLastReplayFrameFidelity() const
```

AST · строки 759–762

```
761 Возвращает LastReplayFrameFidelity
```

<a id="sym-1293003"></a>

## UDemoPendingNetGame::Tick

Source/Runtime/Engine/Classes/Engine/DemoPendingNetGame.h, строка 20 · prototype

```
void UDemoPendingNetGame::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325238)

Комментарий исходника

```
UPendingNetGame interface.
```

<a id="sym-1293004"></a>

## UDemoPendingNetGame::SendJoin

Source/Runtime/Engine/Classes/Engine/DemoPendingNetGame.h, строка 21 · prototype

```
void UDemoPendingNetGame::SendJoin()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325239)

<a id="sym-1293005"></a>

## UDemoPendingNetGame::LoadMapCompleted

Source/Runtime/Engine/Classes/Engine/DemoPendingNetGame.h, строка 22 · prototype

```
bool UDemoPendingNetGame::LoadMapCompleted(UEngine * Engine,FWorldContext & Context,bool bLoadedMapSuccessfully,const FString & LoadMapError)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325240)

<a id="sym-1293006"></a>

## ADirectionalLight::PostLoad

Source/Runtime/Engine/Classes/Engine/DirectionalLight.h, строка 36 · prototype

```
void ADirectionalLight::PostLoad()
```

[Разбор связанной реализации](symbols-1333.md#sym-1332198)

Комментарий исходника

```
UObject Interface
```

<a id="sym-1293007"></a>

## ADirectionalLight::LoadedFromAnotherClass

Source/Runtime/Engine/Classes/Engine/DirectionalLight.h, строка 38 · prototype

```
void ADirectionalLight::LoadedFromAnotherClass(const FName & OldClassName)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332199)

<a id="sym-1293008"></a>

## ADirectionalLight::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/DirectionalLight.h, строка 39 · prototype

```
void ADirectionalLight::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1333.md#sym-1332200)

<a id="sym-1293009"></a>

## ADirectionalLight::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Classes/Engine/DirectionalLight.h, строка 40 · function

```
bool ADirectionalLight::CanChangeIsSpatiallyLoadedFlag() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-1293010"></a>

## ADirectionalLight::GetStreamingBounds

Source/Runtime/Engine/Classes/Engine/DirectionalLight.h, строка 41 · function

```
void ADirectionalLight::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

AST · строки 41–41

```
41 Вызывает OutRuntimeBounds.Init()
41 Вызывает OutEditorBounds.Init()
```

<a id="sym-1293011"></a>

## ADirectionalLight::GetArrowComponent

Source/Runtime/Engine/Classes/Engine/DirectionalLight.h, строка 48 · function

```
UArrowComponent * ADirectionalLight::GetArrowComponent() const
```

AST · строки 48–48

```
48 Возвращает ArrowComponent
```

<a id="sym-1293012"></a>

## ADirectionalLight::GetComponent

Source/Runtime/Engine/Classes/Engine/DirectionalLight.h, строка 51 · function

```
UDirectionalLightComponent * ADirectionalLight::GetComponent() const
```

AST · строки 51–51

```
51 Возвращает DirectionalLightComponent
```

<a id="sym-1293013"></a>

## ADocumentationActor::OpenDocumentLink

Source/Runtime/Engine/Classes/Engine/DocumentationActor.h, строка 33 · prototype

```
bool ADocumentationActor::OpenDocumentLink() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325780)

Комментарий исходника

```
Open the document link this actor relates to
```

<a id="sym-1293014"></a>

## ADocumentationActor::HasValidDocumentLink

Source/Runtime/Engine/Classes/Engine/DocumentationActor.h, строка 36 · prototype

```
bool ADocumentationActor::HasValidDocumentLink() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325781)

Комментарий исходника

```
Is the document link this actor has valid
```

<a id="sym-1293015"></a>

## ADocumentationActor::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/DocumentationActor.h, строка 40 · prototype

```
void ADocumentationActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1326.md#sym-1325784)

<a id="sym-1293016"></a>

## ADocumentationActor::PostLoad

Source/Runtime/Engine/Classes/Engine/DocumentationActor.h, строка 42 · prototype

```
void ADocumentationActor::PostLoad()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325783)

<a id="sym-1293017"></a>

## ADocumentationActor::GetLinkType

Source/Runtime/Engine/Classes/Engine/DocumentationActor.h, строка 59 · prototype

```
EDocumentationActorType::Type ADocumentationActor::GetLinkType() const
```

[Разбор связанной реализации](symbols-1326.md#sym-1325782)

Комментарий исходника

```
Determine the type of link contained in the DocumentLink member
```

<a id="sym-1293018"></a>

## ADocumentationActor::UpdateLinkType

Source/Runtime/Engine/Classes/Engine/DocumentationActor.h, строка 64 · prototype

```
void ADocumentationActor::UpdateLinkType()
```

[Разбор связанной реализации](symbols-1326.md#sym-1325785)

Комментарий исходника

```
Update the member variable that days what type of link we have
```

<a id="sym-1293019"></a>

## ADocumentationActor::GetBillboard

Source/Runtime/Engine/Classes/Engine/DocumentationActor.h, строка 72 · function

```
class:UMaterialBillboardComponent * ADocumentationActor::GetBillboard() const
```

AST · строки 72–72

```
72 Возвращает Billboard
```

<a id="sym-1293020"></a>

## UDynamicBlueprintBinding::BindDynamicDelegates

Source/Runtime/Engine/Classes/Engine/DynamicBlueprintBinding.h, строка 23 · function

```
void UDynamicBlueprintBinding::BindDynamicDelegates(UObject * InInstance) const
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1293021"></a>

## UDynamicBlueprintBinding::UnbindDynamicDelegates

Source/Runtime/Engine/Classes/Engine/DynamicBlueprintBinding.h, строка 24 · function

```
void UDynamicBlueprintBinding::UnbindDynamicDelegates(UObject * Instance) const
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1293022"></a>

## UDynamicBlueprintBinding::UnbindDynamicDelegatesForProperty

Source/Runtime/Engine/Classes/Engine/DynamicBlueprintBinding.h, строка 25 · function

```
void UDynamicBlueprintBinding::UnbindDynamicDelegatesForProperty(UObject * InInstance,const FObjectProperty * InObjectProperty) const
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1293023"></a>

## FFullyLoadedPackagesInfo::FFullyLoadedPackagesInfo

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 168 · function

```
FFullyLoadedPackagesInfo::FFullyLoadedPackagesInfo()
```

AST · строки 168–171

```
169 Инициализирует — : FullyLoadType(0)
170 Пустое тело функции.
```

<a id="sym-1293024"></a>

## FLevelStreamingStatus::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 180 · prototype

```
FLevelStreamingStatus::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293025"></a>

## FLevelStreamingStatus::FLevelStreamingStatus

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 196 · function

```
FLevelStreamingStatus::FLevelStreamingStatus(FName InPackageName,bool bInShouldBeLoaded,bool bInShouldBeVisible,int32 InLODIndex)
```

AST · строки 196–198

```
197 Инициализирует — : PackageName(InPackageName), bShouldBeLoaded(bInShouldBeLoaded), bShouldBeVisible(bInShouldBeVisible), LODIndex(InLODIndex)
198 Пустое тело функции.
```

<a id="sym-1293026"></a>

## FLevelStreamingStatus::FLevelStreamingStatus

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 199 · function

```
FLevelStreamingStatus::FLevelStreamingStatus()
```

AST · строки 199–203

```
201 Вызывает FMemory::Memzero(this, sizeof(FLevelStreamingStatus))
202 Записывает в LODIndex значение INDEX_NONE
```

<a id="sym-1293027"></a>

## FNetDriverDefinition::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 216 · prototype

```
FNetDriverDefinition::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293028"></a>

## FNetDriverDefinition::FNetDriverDefinition

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 237 · function

```
FNetDriverDefinition::FNetDriverDefinition()
```

AST · строки 237–244

```
237 Инициализирует — : DefName(NAME_None), DriverClassName(NAME_None), DriverClassNameFallback(NAME_None), MaxChannelsOverride(INDEX_NONE), bRunParallelConnectionTick(false)
243 Пустое тело функции.
```

<a id="sym-1293029"></a>

## FNamedNetDriver::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 305 · prototype

```
FNamedNetDriver::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293030"></a>

## FNamedNetDriver::FNamedNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 314 · function

```
FNamedNetDriver::FNamedNetDriver()
```

AST · строки 314–317

```
314 Инициализирует — : NetDriver(nullptr), NetDriverDef(nullptr)
317 Пустое тело функции.
```

<a id="sym-1293031"></a>

## FNamedNetDriver::FNamedNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 319 · function

```
FNamedNetDriver::FNamedNetDriver(class UNetDriver * InNetDriver,FNetDriverDefinition * InNetDriverDef)
```

AST · строки 319–322

```
319 Инициализирует — : NetDriver(InNetDriver), NetDriverDef(InNetDriverDef)
322 Пустое тело функции.
```

<a id="sym-1293032"></a>

## FNamedNetDriver::~FNamedNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 324 · prototype

```
FNamedNetDriver::~FNamedNetDriver()
```

Явное объявление · строки 324–324

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1293033"></a>

## FWorldContext::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 353 · prototype

```
FWorldContext::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293034"></a>

## FWorldContext::AddRef

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 454 · function

```
void FWorldContext::AddRef(UWorld * & WorldPtr)
```

AST · строки 454–457

```
456 Вызывает AddRef(ObjectPtrWrap(WorldPtr))
```

<a id="sym-1293035"></a>

## FWorldContext::AddRef

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 459 · function

```
void FWorldContext::AddRef(TObjectPtr<UWorld> & WorldPtr)
```

AST · строки 459–463

```
461 Записывает в WorldPtr значение ThisCurrentWorld
462 Вызывает ExternalReferences.AddUnique(&WorldPtr)
```

<a id="sym-1293036"></a>

## FWorldContext::RemoveRef

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 466 · function

```
void FWorldContext::RemoveRef(UWorld * & WorldPtr)
```

AST · строки 466–470

```
468 Вызывает ExternalReferences.Remove(&ObjectPtrWrap(WorldPtr))
469 Записывает в WorldPtr значение nullptr
```

<a id="sym-1293037"></a>

## FWorldContext::SetCurrentWorld

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 473 · prototype

```
void FWorldContext::SetCurrentWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358573)

Комментарий исходника

```
Set CurrentWorld and update external reference pointers to reflect this
```

<a id="sym-1293038"></a>

## FWorldContext::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 476 · prototype

```
void FWorldContext::AddReferencedObjects(FReferenceCollector & Collector,const UObject * ReferencingObject)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358574)

Комментарий исходника

```
Collect FWorldContext references for garbage collection
```

<a id="sym-1293039"></a>

## FWorldContext::World

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 478 · function

```
UWorld * FWorldContext::World() const
```

AST · строки 478–481

```
480 Возвращает ThisCurrentWorld
```

<a id="sym-1293040"></a>

## FWorldContext::FWorldContext

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 483 · function

```
FWorldContext::FWorldContext()
```

AST · строки 483–499

```
484 Инициализирует — : WorldType(EWorldType::None) , ContextHandle(NAME_None) , TravelURL() , TravelType(0) , PendingNetGame(nullptr) , bShouldCommitPendingMapChange(0) , GameViewport(nullptr) , OwningGameInstance(nullptr) , PIEInstance(INDEX_NONE) , PIEWorldFeatureLevel(ERHIFeatureLevel::Num) , RunAsDedicated(false) , bWaitingOnOnlineSubsystem(false) , bIsPrimaryPIEInstance(false) , AudioDeviceID(INDEX_NONE) , ThisCurrentWorld(nullptr)
499 Пустое тело функции.
```

<a id="sym-1293041"></a>

## FStatColorMapEntry::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 510 · prototype

```
FStatColorMapEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293042"></a>

## FStatColorMapEntry::FStatColorMapEntry

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 519 · function

```
FStatColorMapEntry::FStatColorMapEntry()
```

AST · строки 519–523

```
520 Инициализирует — : In(0) , Out(ForceInit)
522 Пустое тело функции.
```

<a id="sym-1293043"></a>

## FStatColorMapping::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 531 · prototype

```
FStatColorMapping::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293044"></a>

## FStatColorMapping::FStatColorMapping

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 543 · function

```
FStatColorMapping::FStatColorMapping()
```

AST · строки 543–546

```
544 Инициализирует — : DisableBlend(false)
545 Пустое тело функции.
```

<a id="sym-1293045"></a>

## FDropNoteInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 555 · prototype

```
FDropNoteInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293046"></a>

## FDropNoteInfo::FDropNoteInfo

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 570 · function

```
FDropNoteInfo::FDropNoteInfo()
```

AST · строки 570–574

```
571 Инициализирует — : Location(ForceInit) , Rotation(ForceInit)
573 Пустое тело функции.
```

<a id="sym-1293047"></a>

## FScreenMessageString::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 584 · prototype

```
FScreenMessageString::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293048"></a>

## FScreenMessageString::FScreenMessageString

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 610 · function

```
FScreenMessageString::FScreenMessageString()
```

AST · строки 610–617

```
611 Инициализирует — : Key(0) , DisplayColor(ForceInit) , TimeToDisplay(0) , CurrentTimeDisplayed(0) , TextScale(ForceInit)
616 Пустое тело функции.
```

<a id="sym-1293049"></a>

## FGameNameRedirect::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 624 · prototype

```
FGameNameRedirect::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293050"></a>

## FClassRedirect::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 637 · prototype

```
FClassRedirect::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293051"></a>

## FStructRedirect::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 668 · prototype

```
FStructRedirect::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293052"></a>

## FPluginRedirect::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 681 · prototype

```
FPluginRedirect::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293053"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 696 · prototype

```
DECLARE_DELEGATE_OneParam(FBeginStreamingPauseDelegate,FViewport *)
```

Явное объявление · строки 696–696

```
Объявляет одноадресный делегат. Аргументы объявления — (FBeginStreamingPauseDelegate,FViewport *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1293054"></a>

## DECLARE_DELEGATE

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 697 · prototype

```
DECLARE_DELEGATE(FEndStreamingPauseDelegate)
```

Явное объявление · строки 697–697

```
Объявляет одноадресный делегат. Аргументы объявления — (FEndStreamingPauseDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1293055"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 701 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FEngineHitchDetectedDelegate,EFrameHitchType,float)
```

Явное объявление · строки 701–701

```
Объявляет многоадресный делегат. Аргументы объявления — (FEngineHitchDetectedDelegate,EFrameHitchType,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1293056"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 703 · prototype

```
DECLARE_MULTICAST_DELEGATE(FPreRenderDelegate)
```

Явное объявление · строки 703–703

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreRenderDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1293057"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 704 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPreRenderDelegateEx,class FRDGBuilder &)
```

Явное объявление · строки 704–704

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreRenderDelegateEx,class FRDGBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1293058"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 705 · prototype

```
DECLARE_MULTICAST_DELEGATE(FPostRenderDelegate)
```

Явное объявление · строки 705–705

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostRenderDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1293059"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 706 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPostRenderDelegateEx,class FRDGBuilder &)
```

Явное объявление · строки 706–706

```
Объявляет многоадресный делегат. Аргументы объявления — (FPostRenderDelegateEx,class FRDGBuilder &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1293060"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 708 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(EBrowseReturnVal::Type,FBrowseURL,FWorldContext & WorldContext,FURL URL,FString & Error)
```

Явное объявление · строки 708–708

```
Объявляет одноадресный делегат. Аргументы объявления — (EBrowseReturnVal::Type,FBrowseURL,FWorldContext & WorldContext,FURL URL,FString & Error). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1293061"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 709 · prototype

```
DECLARE_DELEGATE_TwoParams(FPendingLevelUpdate,FWorldContext & Context,float DeltaSeconds)
```

Явное объявление · строки 709–709

```
Объявляет одноадресный делегат. Аргументы объявления — (FPendingLevelUpdate,FWorldContext & Context,float DeltaSeconds). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1293062"></a>

## UEngine::RegisterBeginStreamingPauseRenderingDelegate

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 1947 · prototype

```
void UEngine::RegisterBeginStreamingPauseRenderingDelegate(FBeginStreamingPauseDelegate * InDelegate)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358610)

Комментарий исходника

```
Delegate handling when streaming pause begins. Set initially in FStreamingPauseRenderingModule::StartupModule() but can then be overridden by games.
```

<a id="sym-1293063"></a>

## UEngine::RegisterEndStreamingPauseRenderingDelegate

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 1951 · prototype

```
void UEngine::RegisterEndStreamingPauseRenderingDelegate(FEndStreamingPauseDelegate * InDelegate)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358611)

Комментарий исходника

```
Delegate handling when streaming pause ends. Set initially in FStreamingPauseRenderingModule::StartupModule() but can then be overridden by games.
```

<a id="sym-1293064"></a>

## UEngine::GetPreRenderDelegate

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 1964 · function

```
FPreRenderDelegate & UEngine::GetPreRenderDelegate()
```

Границы Ctags · строки 1964–1964

```
1964 Возвращает PreRenderDelegate
```

<a id="sym-1293065"></a>

## UEngine::GetPreRenderDelegateEx

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 1965 · function

```
FPreRenderDelegateEx & UEngine::GetPreRenderDelegateEx()
```

Границы Ctags · строки 1965–1965

```
1965 Возвращает PreRenderDelegateEx
```

<a id="sym-1293066"></a>

## UEngine::GetPostRenderDelegate

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 1967 · function

```
FPostRenderDelegate & UEngine::GetPostRenderDelegate()
```

Границы Ctags · строки 1967–1967

```
1967 Возвращает PostRenderDelegate
```

<a id="sym-1293067"></a>

## UEngine::GetPostRenderDelegateEx

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 1968 · function

```
FPostRenderDelegateEx & UEngine::GetPostRenderDelegateEx()
```

Границы Ctags · строки 1968–1968

```
1968 Возвращает PostRenderDelegateEx
```

<a id="sym-1293068"></a>

## UEngine::DECLARE_EVENT_ThreeParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 1976 · prototype

```
UEngine::DECLARE_EVENT_ThreeParams(UEngine,FOnTravelFailure,UWorld *,ETravelFailure::Type,const FString &)
```

Явное объявление · строки 1976–1976

```
Объявляет событие. Аргументы объявления — (UEngine,FOnTravelFailure,UWorld *,ETravelFailure::Type,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1293069"></a>

## UEngine::DECLARE_EVENT_FourParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 1986 · prototype

```
UEngine::DECLARE_EVENT_FourParams(UEngine,FOnNetworkFailure,UWorld *,UNetDriver *,ENetworkFailure::Type,const FString &)
```

Явное объявление · строки 1986–1986

```
Объявляет событие. Аргументы объявления — (UEngine,FOnNetworkFailure,UWorld *,UNetDriver *,ENetworkFailure::Type,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:78  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1293070"></a>

## UEngine::DECLARE_EVENT_ThreeParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 1992 · prototype

```
UEngine::DECLARE_EVENT_ThreeParams(UEngine,FOnNetworkLagStateChanged,UWorld *,UNetDriver *,ENetworkLagState::Type)
```

Явное объявление · строки 1992–1992

```
Объявляет событие. Аргументы объявления — (UEngine,FOnNetworkLagStateChanged,UWorld *,UNetDriver *,ENetworkLagState::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1293071"></a>

## UEngine::DECLARE_EVENT_ThreeParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2000 · prototype

```
UEngine::DECLARE_EVENT_ThreeParams(UEngine,FOnNetworkDDoSEscalation,UWorld *,UNetDriver *,FString)
```

Явное объявление · строки 2000–2000

```
Объявляет событие. Аргументы объявления — (UEngine,FOnNetworkDDoSEscalation,UWorld *,UNetDriver *,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1293072"></a>

## UEngine::GetSelectedMaterialColor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2028 · function

```
const FLinearColor & UEngine::GetSelectedMaterialColor() const
```

Выбирает возвращаемое выражение по условию bIsOverridingSelectedColor. При истинном условии вычисляется SelectedMaterialColorOverride, при ложном — SelectedMaterialColor.

Границы Ctags · строки 2028–2028

```
2028 Возвращает bIsOverridingSelectedColor ? SelectedMaterialColorOverride : SelectedMaterialColor
```

<a id="sym-1293073"></a>

## UEngine::GetSelectionOutlineColor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2030 · function

```
const FLinearColor & UEngine::GetSelectionOutlineColor() const
```

Границы Ctags · строки 2030–2030

```
2030 Возвращает SelectionOutlineColor
```

<a id="sym-1293074"></a>

## UEngine::GetSubduedSelectionOutlineColor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2032 · function

```
const FLinearColor & UEngine::GetSubduedSelectionOutlineColor() const
```

Границы Ctags · строки 2032–2032

```
2032 Возвращает SubduedSelectionOutlineColor
```

<a id="sym-1293075"></a>

## UEngine::GetHoveredMaterialColor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2034 · function

```
const FLinearColor & UEngine::GetHoveredMaterialColor() const
```

Возвращает результат GetSelectedMaterialColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2034–2034

```
2034 Возвращает GetSelectedMaterialColor()
```

<a id="sym-1293076"></a>

## UEngine::SetSelectedMaterialColor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2043 · function

```
void UEngine::SetSelectedMaterialColor(const FLinearColor & InSelectedMaterialColor)
```

Выполняет присваивание SelectedMaterialColor из InSelectedMaterialColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2043–2043

```
2043 Записывает в SelectedMaterialColor значение InSelectedMaterialColor
```

<a id="sym-1293077"></a>

## UEngine::SetSelectionOutlineColor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2045 · function

```
void UEngine::SetSelectionOutlineColor(const FLinearColor & InSelectionOutlineColor)
```

Выполняет присваивание SelectionOutlineColor из InSelectionOutlineColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2045–2045

```
2045 Записывает в SelectionOutlineColor значение InSelectionOutlineColor
```

<a id="sym-1293078"></a>

## UEngine::SetSubduedSelectionOutlineColor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2047 · function

```
void UEngine::SetSubduedSelectionOutlineColor(const FLinearColor & InSubduedSelectionOutlineColor)
```

Выполняет присваивание SubduedSelectionOutlineColor из InSubduedSelectionOutlineColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2047–2047

```
2047 Записывает в SubduedSelectionOutlineColor значение InSubduedSelectionOutlineColor
```

<a id="sym-1293079"></a>

## UEngine::OverrideSelectedMaterialColor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2053 · prototype

```
void UEngine::OverrideSelectedMaterialColor(const FLinearColor & OverrideColor)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358983)

Комментарий исходника

```
Sets an override color to use instead of the user setting

@param OverrideColor	The override color to use
```

<a id="sym-1293080"></a>

## UEngine::RestoreSelectedMaterialColor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2058 · prototype

```
void UEngine::RestoreSelectedMaterialColor()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358984)

Комментарий исходника

```
Restores the selected material color back to the user setting
```

<a id="sym-1293081"></a>

## UEngine::GetDynamicResolutionCurrentStateInfos

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2061 · prototype

```
void UEngine::GetDynamicResolutionCurrentStateInfos(FDynamicResolutionStateInfos & OutInfos) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358985)

Комментарий исходника

```
Queries informations about the current state dynamic resolution.
```

<a id="sym-1293082"></a>

## UEngine::PauseDynamicResolution

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2064 · prototype

```
void UEngine::PauseDynamicResolution()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358986)

Комментарий исходника

```
Pause dynamic resolution for this frame.
```

<a id="sym-1293083"></a>

## UEngine::ResumeDynamicResolution

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2067 · function

```
void UEngine::ResumeDynamicResolution()
```

AST · строки 2067–2073

```
2069 Ветка препроцессора — #if WITH_DYNAMIC_RESOLUTION
2070   Записывает в bIsDynamicResolutionPaused значение false
2071   Вызывает UpdateDynamicResolutionStatus()
```

<a id="sym-1293084"></a>

## UEngine::EmitDynamicResolutionEvent

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2076 · prototype

```
void UEngine::EmitDynamicResolutionEvent(EDynamicResolutionStateEvent Event)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358989)

Комментарий исходника

```
Emit an event for dynamic resolution if not already done.
```

<a id="sym-1293085"></a>

## UEngine::GetDynamicResolutionState

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2079 · function

```
class:IDynamicResolutionState * UEngine::GetDynamicResolutionState()
```

AST · строки 2079–2088

```
2081 Ветка препроцессора — #if !WITH_DYNAMIC_RESOLUTION
2082   Возвращает nullptr
2083   Ветка препроцессора — #else
2085     Вызывает check(NextDynamicResolutionState.IsValid() || IsRunningCommandlet() || IsRunningDedicatedServer())
2086     Возвращает NextDynamicResolutionState.Get()
```

<a id="sym-1293086"></a>

## UEngine::ChangeDynamicResolutionStateAtNextFrame

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2093 · prototype

```
void UEngine::ChangeDynamicResolutionStateAtNextFrame(TSharedPtr<class IDynamicResolutionState> NewState)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358990)

Комментарий исходника

```
Override dynamic resolution state for next frame.
Old dynamic resolution state will be disabled, and the new one will be enabled automatically at next frame.
```

<a id="sym-1293087"></a>

## UEngine::GetDynamicResolutionUserSetting

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2096 · function

```
bool UEngine::GetDynamicResolutionUserSetting() const
```

AST · строки 2096–2103

```
2098 Ветка препроцессора — #if !WITH_DYNAMIC_RESOLUTION
2099   Возвращает false
2100   Ветка препроцессора — #else
2101     Возвращает bDynamicResolutionEnableUserSetting
```

<a id="sym-1293088"></a>

## UEngine::SetDynamicResolutionUserSetting

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2106 · function

```
void UEngine::SetDynamicResolutionUserSetting(bool Enable)
```

AST · строки 2106–2112

```
2108 Ветка препроцессора — #if WITH_DYNAMIC_RESOLUTION
2109   Записывает в bDynamicResolutionEnableUserSetting значение Enable
2110   Вызывает UpdateDynamicResolutionStatus()
```

<a id="sym-1293089"></a>

## UEngine::LoadDefaultBloomTexture

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2117 · prototype

```
void UEngine::LoadDefaultBloomTexture()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358654)

Комментарий исходника

```
Delay loading this texture until it is needed by the renderer.
The texture is uncompressed and contains no mips so it can't be streamed.
```

<a id="sym-1293090"></a>

## UEngine::LoadBlueNoiseTexture

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2122 · prototype

```
void UEngine::LoadBlueNoiseTexture(bool LoadVector2BlueNoiseTexture)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358655)

Комментарий исходника

```
Delay loading this texture until it is needed by the renderer.
The texture is uncompressed and contains no mips so it can't be streamed.
```

<a id="sym-1293091"></a>

## UEngine::LoadDefaultFilmGrainTexture

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2125 · prototype

```
void UEngine::LoadDefaultFilmGrainTexture()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358656)

Комментарий исходника

```
Delay loading this texture until it is needed by the renderer.
```

<a id="sym-1293092"></a>

## UEngine::ConditionallyLoadPreIntegratedSkinBRDFTexture

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2128 · prototype

```
void UEngine::ConditionallyLoadPreIntegratedSkinBRDFTexture()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358657)

Комментарий исходника

```
Conditionally load this texture for a platform. Always loaded in Editor
```

<a id="sym-1293093"></a>

## UEngine::LoadLTCTextures

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2131 · prototype

```
void UEngine::LoadLTCTextures()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358658)

Комментарий исходника

```
Delay loading the LTC texture until it is needed by the renderer.
```

<a id="sym-1293094"></a>

## UEngine::LoadEnergyTextures

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2134 · prototype

```
void UEngine::LoadEnergyTextures()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358659)

Комментарий исходника

```
Delay loading the energy shading texture until it is needed by the renderer.
```

<a id="sym-1293095"></a>

## UEngine::LoadGlintTextures

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2139 · prototype

```
void UEngine::LoadGlintTextures()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358660)

Комментарий исходника

```
Delay loading the glint texture until it is needed by the renderer.
This texture is not going to be streamed to be available right away.
```

<a id="sym-1293096"></a>

## UEngine::LoadHairLUTTextures

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2142 · prototype

```
void UEngine::LoadHairLUTTextures()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358661)

Комментарий исходника

```
Delay loading Hair LUT textures until they are needed by the renderer.
```

<a id="sym-1293097"></a>

## UEngine::LoadSimpleVolumeTextures

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2147 · prototype

```
void UEngine::LoadSimpleVolumeTextures()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358662)

Комментарий исходника

```
Delay loading the SimpleVolume texture until it is needed by the renderer.
This texture is not going to be streamed to be available right away.
```

<a id="sym-1293098"></a>

## UEngine::LoadSMAATextures

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2152 · prototype

```
void UEngine::LoadSMAATextures()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358663)

Комментарий исходника

```
Delay loading these textures until they are needed by the renderer.
The textures are uncompressed and contains no mips so they can't be streamed.
```

<a id="sym-1293099"></a>

## UEngine::ShouldEnableDynamicResolutionState

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2172 · prototype

```
bool UEngine::ShouldEnableDynamicResolutionState() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358987)

Комментарий исходника

```
Returns whether should be enabled or not.
```

<a id="sym-1293100"></a>

## UEngine::UpdateDynamicResolutionStatus

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2175 · prototype

```
void UEngine::UpdateDynamicResolutionStatus()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358988)

Комментарий исходника

```
Enable/Disable dynamic resolution state according to ShouldEnableDynamicResolutionState().
```

<a id="sym-1293101"></a>

## UEngine::DrawOnscreenDebugMessages

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2194 · prototype

```
float UEngine::DrawOnscreenDebugMessages(UWorld * World,FViewport * Viewport,FCanvas * Canvas,UCanvas * CanvasObject,float MessageX,float MessageY)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358951)

<a id="sym-1293102"></a>

## UEngine::AddOnScreenDebugMessage

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2197 · prototype

```
void UEngine::AddOnScreenDebugMessage(uint64 Key,float TimeToDisplay,FColor DisplayColor,const FString & DebugMessage,bool bNewerOnTop=true,const FVector2D & TextScale=FVector2D::UnitVector)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358918)

Комментарий исходника

```
Add a FString to the On-screen debug message system. bNewerOnTop only works with Key == INDEX_NONE
```

<a id="sym-1293103"></a>

## UEngine::AddOnScreenDebugMessage

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2200 · prototype

```
void UEngine::AddOnScreenDebugMessage(int32 Key,float TimeToDisplay,FColor DisplayColor,const FString & DebugMessage,bool bNewerOnTop=true,const FVector2D & TextScale=FVector2D::UnitVector)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358926)

Комментарий исходника

```
Add a FString to the On-screen debug message system. bNewerOnTop only works with Key == INDEX_NONE
```

<a id="sym-1293104"></a>

## UEngine::OnScreenDebugMessageExists

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2203 · prototype

```
bool UEngine::OnScreenDebugMessageExists(uint64 Key)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358927)

Комментарий исходника

```
Retrieve the message for the given key
```

<a id="sym-1293105"></a>

## UEngine::ClearOnScreenDebugMessages

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2206 · prototype

```
void UEngine::ClearOnScreenDebugMessages()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358928)

Комментарий исходника

```
Clear any existing debug messages
```

<a id="sym-1293106"></a>

## UEngine::RemoveOnScreenDebugMessage

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2209 · prototype

```
void UEngine::RemoveOnScreenDebugMessage(uint64 Key)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358919)

Комментарий исходника

```
Remove the message for the given key
```

<a id="sym-1293107"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2224 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FWorldAddedEvent,UWorld *)
```

Явное объявление · строки 2224–2224

```
Объявляет событие. Аргументы объявления — (UEngine,FWorldAddedEvent,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293108"></a>

## UEngine::OnWorldAdded

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2227 · function

```
FWorldAddedEvent & UEngine::OnWorldAdded()
```

Границы Ctags · строки 2227–2227

```
2227 Возвращает WorldAddedEvent
```

<a id="sym-1293109"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2230 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FWorldDestroyedEvent,UWorld *)
```

Явное объявление · строки 2230–2230

```
Объявляет событие. Аргументы объявления — (UEngine,FWorldDestroyedEvent,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293110"></a>

## UEngine::OnWorldDestroyed

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2233 · function

```
FWorldDestroyedEvent & UEngine::OnWorldDestroyed()
```

Границы Ctags · строки 2233–2233

```
2233 Возвращает WorldDestroyedEvent
```

<a id="sym-1293111"></a>

## UEngine::WorldAdded

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2236 · prototype

```
void UEngine::WorldAdded(UWorld * World)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358991)

Комментарий исходника

```
Needs to be called when a world is added to broadcast messages.
```

<a id="sym-1293112"></a>

## UEngine::WorldDestroyed

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2239 · prototype

```
void UEngine::WorldDestroyed(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358992)

Комментарий исходника

```
Needs to be called when a world is destroyed to broadcast messages.
```

<a id="sym-1293113"></a>

## UEngine::IsInitialized

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2241 · function

```
bool UEngine::IsInitialized() const
```

AST · строки 2241–2241

```
2241 Возвращает bIsInitialized
```

<a id="sym-1293114"></a>

## UEngine::GetDefaultWorldFeatureLevel

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2244 · prototype

```
ERHIFeatureLevel::Type UEngine::GetDefaultWorldFeatureLevel() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359238)

Комментарий исходника

```
The feature used to create new worlds, by default. Overridden for feature level preview in the editor
```

<a id="sym-1293115"></a>

## UEngine::GetPreviewPlatformName

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2248 · prototype

```
bool UEngine::GetPreviewPlatformName(FName & PlatformName) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359240)

Комментарий исходника

```
Return the ini platform name the current preview platform, or false if there is no preview platform.
```

<a id="sym-1293116"></a>

## UEngine::DECLARE_EVENT

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2251 · prototype

```
UEngine::DECLARE_EVENT(UEngine,FLevelActorListChangedEvent)
```

Явное объявление · строки 2251–2251

```
Объявляет событие. Аргументы объявления — (UEngine,FLevelActorListChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1293117"></a>

## UEngine::OnLevelActorListChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2252 · function

```
FLevelActorListChangedEvent & UEngine::OnLevelActorListChanged()
```

Границы Ctags · строки 2252–2252

```
2252 Возвращает LevelActorListChangedEvent
```

<a id="sym-1293118"></a>

## UEngine::BroadcastLevelActorListChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2255 · function

```
void UEngine::BroadcastLevelActorListChanged()
```

Передаёт управление LevelActorListChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2255–2255

```
2255 Вызывает LevelActorListChangedEvent.Broadcast()
```

<a id="sym-1293119"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2258 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FLevelActorAddedEvent,AActor *)
```

Явное объявление · строки 2258–2258

```
Объявляет событие. Аргументы объявления — (UEngine,FLevelActorAddedEvent,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293120"></a>

## UEngine::OnLevelActorAdded

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2259 · function

```
FLevelActorAddedEvent & UEngine::OnLevelActorAdded()
```

Границы Ctags · строки 2259–2259

```
2259 Возвращает LevelActorAddedEvent
```

<a id="sym-1293121"></a>

## UEngine::BroadcastLevelActorAdded

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2262 · function

```
void UEngine::BroadcastLevelActorAdded(AActor * InActor)
```

Передаёт управление LevelActorAddedEvent.Broadcast с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 2262–2262

```
2262 Вызывает LevelActorAddedEvent.Broadcast(InActor)
```

<a id="sym-1293122"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2265 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FLevelActorDeletedEvent,AActor *)
```

Явное объявление · строки 2265–2265

```
Объявляет событие. Аргументы объявления — (UEngine,FLevelActorDeletedEvent,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293123"></a>

## UEngine::OnLevelActorDeleted

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2266 · function

```
FLevelActorDeletedEvent & UEngine::OnLevelActorDeleted()
```

Границы Ctags · строки 2266–2266

```
2266 Возвращает LevelActorDeletedEvent
```

<a id="sym-1293124"></a>

## UEngine::BroadcastLevelActorDeleted

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2269 · function

```
void UEngine::BroadcastLevelActorDeleted(AActor * InActor)
```

Передаёт управление LevelActorDeletedEvent.Broadcast с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 2269–2269

```
2269 Вызывает LevelActorDeletedEvent.Broadcast(InActor)
```

<a id="sym-1293125"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2272 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FActorFolderAddedEvent,UActorFolder *)
```

Явное объявление · строки 2272–2272

```
Объявляет событие. Аргументы объявления — (UEngine,FActorFolderAddedEvent,UActorFolder *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293126"></a>

## UEngine::OnActorFolderAdded

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2273 · function

```
FActorFolderAddedEvent & UEngine::OnActorFolderAdded()
```

Границы Ctags · строки 2273–2273

```
2273 Возвращает ActorFolderAddedEvent
```

<a id="sym-1293127"></a>

## UEngine::BroadcastActorFolderAdded

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2276 · function

```
void UEngine::BroadcastActorFolderAdded(UActorFolder * InActorFolder)
```

Передаёт управление ActorFolderAddedEvent.Broadcast с аргументами InActorFolder. Сам вызов записан как отдельная инструкция.

AST · строки 2276–2276

```
2276 Вызывает ActorFolderAddedEvent.Broadcast(InActorFolder)
```

<a id="sym-1293128"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2279 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FActorFolderRemovedEvent,UActorFolder *)
```

Явное объявление · строки 2279–2279

```
Объявляет событие. Аргументы объявления — (UEngine,FActorFolderRemovedEvent,UActorFolder *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293129"></a>

## UEngine::OnActorFolderRemoved

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2280 · function

```
FActorFolderRemovedEvent & UEngine::OnActorFolderRemoved()
```

Границы Ctags · строки 2280–2280

```
2280 Возвращает ActorFolderRemovedEvent
```

<a id="sym-1293130"></a>

## UEngine::BroadcastActorFolderRemoved

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2283 · function

```
void UEngine::BroadcastActorFolderRemoved(UActorFolder * InActorFolder)
```

Передаёт управление ActorFolderRemovedEvent.Broadcast с аргументами InActorFolder. Сам вызов записан как отдельная инструкция.

AST · строки 2283–2283

```
2283 Вызывает ActorFolderRemovedEvent.Broadcast(InActorFolder)
```

<a id="sym-1293131"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2286 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FActorFoldersUpdatedEvent,ULevel *)
```

Явное объявление · строки 2286–2286

```
Объявляет событие. Аргументы объявления — (UEngine,FActorFoldersUpdatedEvent,ULevel *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293132"></a>

## UEngine::OnActorFoldersUpdatedEvent

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2287 · function

```
FActorFoldersUpdatedEvent & UEngine::OnActorFoldersUpdatedEvent()
```

Границы Ctags · строки 2287–2287

```
2287 Возвращает ActorFoldersUpdatedEvent
```

<a id="sym-1293133"></a>

## UEngine::BroadcastActorFoldersUpdated

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2290 · function

```
void UEngine::BroadcastActorFoldersUpdated(ULevel * InLevel)
```

Передаёт управление ActorFoldersUpdatedEvent.Broadcast с аргументами InLevel. Сам вызов записан как отдельная инструкция.

AST · строки 2290–2290

```
2290 Вызывает ActorFoldersUpdatedEvent.Broadcast(InLevel)
```

<a id="sym-1293134"></a>

## UEngine::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2293 · prototype

```
UEngine::DECLARE_EVENT_TwoParams(UEngine,FLevelActorOuterChangedEvent,AActor *,UObject *)
```

Явное объявление · строки 2293–2293

```
Объявляет событие. Аргументы объявления — (UEngine,FLevelActorOuterChangedEvent,AActor *,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1293135"></a>

## UEngine::OnLevelActorOuterChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2294 · function

```
FLevelActorOuterChangedEvent & UEngine::OnLevelActorOuterChanged()
```

Границы Ctags · строки 2294–2294

```
2294 Возвращает LevelActorOuterChangedEvent
```

<a id="sym-1293136"></a>

## UEngine::BroadcastLevelActorOuterChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2297 · function

```
void UEngine::BroadcastLevelActorOuterChanged(AActor * InActor,UObject * InOldOuter)
```

Передаёт управление LevelActorOuterChangedEvent.Broadcast с аргументами InActor, InOldOuter. Сам вызов записан как отдельная инструкция.

AST · строки 2297–2297

```
2297 Вызывает LevelActorOuterChangedEvent.Broadcast(InActor, InOldOuter)
```

<a id="sym-1293137"></a>

## UEngine::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2300 · prototype

```
UEngine::DECLARE_EVENT_TwoParams(UEngine,FLevelActorAttachedEvent,AActor *,const AActor *)
```

Явное объявление · строки 2300–2300

```
Объявляет событие. Аргументы объявления — (UEngine,FLevelActorAttachedEvent,AActor *,const AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1293138"></a>

## UEngine::OnLevelActorAttached

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2301 · function

```
FLevelActorAttachedEvent & UEngine::OnLevelActorAttached()
```

Границы Ctags · строки 2301–2301

```
2301 Возвращает LevelActorAttachedEvent
```

<a id="sym-1293139"></a>

## UEngine::BroadcastLevelActorAttached

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2304 · function

```
void UEngine::BroadcastLevelActorAttached(AActor * InActor,const AActor * InParent)
```

Передаёт управление LevelActorAttachedEvent.Broadcast с аргументами InActor, InParent. Сам вызов записан как отдельная инструкция.

AST · строки 2304–2304

```
2304 Вызывает LevelActorAttachedEvent.Broadcast(InActor, InParent)
```

<a id="sym-1293140"></a>

## UEngine::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2307 · prototype

```
UEngine::DECLARE_EVENT_TwoParams(UEngine,FLevelActorDetachedEvent,AActor *,const AActor *)
```

Явное объявление · строки 2307–2307

```
Объявляет событие. Аргументы объявления — (UEngine,FLevelActorDetachedEvent,AActor *,const AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1293141"></a>

## UEngine::OnLevelActorDetached

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2308 · function

```
FLevelActorDetachedEvent & UEngine::OnLevelActorDetached()
```

Границы Ctags · строки 2308–2308

```
2308 Возвращает LevelActorDetachedEvent
```

<a id="sym-1293142"></a>

## UEngine::BroadcastLevelActorDetached

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2311 · function

```
void UEngine::BroadcastLevelActorDetached(AActor * InActor,const AActor * InParent)
```

Передаёт управление LevelActorDetachedEvent.Broadcast с аргументами InActor, InParent. Сам вызов записан как отдельная инструкция.

AST · строки 2311–2311

```
2311 Вызывает LevelActorDetachedEvent.Broadcast(InActor, InParent)
```

<a id="sym-1293143"></a>

## UEngine::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2314 · prototype

```
UEngine::DECLARE_EVENT_TwoParams(UEngine,FLevelActorFolderChangedEvent,const AActor *,FName)
```

Явное объявление · строки 2314–2314

```
Объявляет событие. Аргументы объявления — (UEngine,FLevelActorFolderChangedEvent,const AActor *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1293144"></a>

## UEngine::OnLevelActorFolderChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2315 · function

```
FLevelActorFolderChangedEvent & UEngine::OnLevelActorFolderChanged()
```

Границы Ctags · строки 2315–2315

```
2315 Возвращает LevelActorFolderChangedEvent
```

<a id="sym-1293145"></a>

## UEngine::BroadcastLevelActorFolderChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2318 · function

```
void UEngine::BroadcastLevelActorFolderChanged(const AActor * InActor,FName OldPath)
```

Передаёт управление LevelActorFolderChangedEvent.Broadcast с аргументами InActor, OldPath. Сам вызов записан как отдельная инструкция.

AST · строки 2318–2318

```
2318 Вызывает LevelActorFolderChangedEvent.Broadcast(InActor, OldPath)
```

<a id="sym-1293146"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2321 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FOnActorMovingEvent,AActor *)
```

Явное объявление · строки 2321–2321

```
Объявляет событие. Аргументы объявления — (UEngine,FOnActorMovingEvent,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293147"></a>

## UEngine::OnActorMoving

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2322 · function

```
FOnActorMovingEvent & UEngine::OnActorMoving()
```

Границы Ctags · строки 2322–2322

```
2322 Возвращает OnActorMovingEvent
```

<a id="sym-1293148"></a>

## UEngine::BroadcastOnActorMoving

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2325 · function

```
void UEngine::BroadcastOnActorMoving(AActor * Actor)
```

Передаёт управление OnActorMovingEvent.Broadcast с аргументами Actor. Сам вызов записан как отдельная инструкция.

AST · строки 2325–2325

```
2325 Вызывает OnActorMovingEvent.Broadcast(Actor)
```

<a id="sym-1293149"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2328 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEditorEngine,FOnActorsMovedEvent,TArray<AActor * > &)
```

Явное объявление · строки 2328–2328

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FOnActorsMovedEvent,TArray<AActor * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293150"></a>

## UEngine::OnActorsMoved

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2329 · function

```
FOnActorsMovedEvent & UEngine::OnActorsMoved()
```

Границы Ctags · строки 2329–2329

```
2329 Возвращает OnActorsMovedEvent
```

<a id="sym-1293151"></a>

## UEngine::BroadcastActorsMoved

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2334 · function

```
void UEngine::BroadcastActorsMoved(TArray<AActor * > & Actors) const
```

Передаёт управление OnActorsMovedEvent.Broadcast с аргументами Actors. Сам вызов записан как отдельная инструкция.

AST · строки 2334–2334

```
2334 Вызывает OnActorsMovedEvent.Broadcast(Actors)
```

<a id="sym-1293152"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2337 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FOnActorMovedEvent,AActor *)
```

Явное объявление · строки 2337–2337

```
Объявляет событие. Аргументы объявления — (UEngine,FOnActorMovedEvent,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293153"></a>

## UEngine::OnActorMoved

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2338 · function

```
FOnActorMovedEvent & UEngine::OnActorMoved()
```

Границы Ctags · строки 2338–2338

```
2338 Возвращает OnActorMovedEvent
```

<a id="sym-1293154"></a>

## UEngine::BroadcastOnActorMoved

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2341 · function

```
void UEngine::BroadcastOnActorMoved(AActor * Actor)
```

Передаёт управление OnActorMovedEvent.Broadcast с аргументами  Actor . Сам вызов записан как отдельная инструкция.

AST · строки 2341–2341

```
2341 Вызывает OnActorMovedEvent.Broadcast( Actor )
```

<a id="sym-1293155"></a>

## UEngine::DECLARE_EVENT_TwoParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2344 · prototype

```
UEngine::DECLARE_EVENT_TwoParams(UEngine,FOnComponentTransformChangedEvent,USceneComponent *,ETeleportType)
```

Явное объявление · строки 2344–2344

```
Объявляет событие. Аргументы объявления — (UEngine,FOnComponentTransformChangedEvent,USceneComponent *,ETeleportType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1293156"></a>

## UEngine::OnComponentTransformChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2345 · function

```
FOnComponentTransformChangedEvent & UEngine::OnComponentTransformChanged()
```

Границы Ctags · строки 2345–2345

```
2345 Возвращает OnComponentTransformChangedEvent
```

<a id="sym-1293157"></a>

## UEngine::BroadcastOnComponentTransformChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2348 · function

```
void UEngine::BroadcastOnComponentTransformChanged(USceneComponent * InComponent,ETeleportType InTeleport)
```

Передаёт управление OnComponentTransformChangedEvent.Broadcast с аргументами InComponent, InTeleport. Сам вызов записан как отдельная инструкция.

AST · строки 2348–2348

```
2348 Вызывает OnComponentTransformChangedEvent.Broadcast(InComponent, InTeleport)
```

<a id="sym-1293158"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2351 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FLevelActorRequestRenameEvent,const AActor *)
```

Явное объявление · строки 2351–2351

```
Объявляет событие. Аргументы объявления — (UEngine,FLevelActorRequestRenameEvent,const AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293159"></a>

## UEngine::OnLevelActorRequestRename

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2352 · function

```
FLevelActorRequestRenameEvent & UEngine::OnLevelActorRequestRename()
```

Границы Ctags · строки 2352–2352

```
2352 Возвращает LevelActorRequestRenameEvent
```

<a id="sym-1293160"></a>

## UEngine::BroadcastLevelActorRequestRename

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2355 · function

```
void UEngine::BroadcastLevelActorRequestRename(const AActor * InActor)
```

Передаёт управление LevelActorRequestRenameEvent.Broadcast с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 2355–2355

```
2355 Вызывает LevelActorRequestRenameEvent.Broadcast(InActor)
```

<a id="sym-1293161"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2358 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FLevelComponentRequestRenameEvent,const UActorComponent *)
```

Явное объявление · строки 2358–2358

```
Объявляет событие. Аргументы объявления — (UEngine,FLevelComponentRequestRenameEvent,const UActorComponent *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293162"></a>

## UEngine::OnLevelComponentRequestRename

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2359 · function

```
FLevelComponentRequestRenameEvent & UEngine::OnLevelComponentRequestRename()
```

Границы Ctags · строки 2359–2359

```
2359 Возвращает LevelComponentRequestRenameEvent
```

<a id="sym-1293163"></a>

## UEngine::BroadcastLevelComponentRequestRename

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2362 · function

```
void UEngine::BroadcastLevelComponentRequestRename(const UActorComponent * InComponent)
```

Передаёт управление LevelComponentRequestRenameEvent.Broadcast с аргументами InComponent. Сам вызов записан как отдельная инструкция.

AST · строки 2362–2362

```
2362 Вызывает LevelComponentRequestRenameEvent.Broadcast(InComponent)
```

<a id="sym-1293164"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2365 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEditorEngine,FPostEditorTick,float)
```

Явное объявление · строки 2365–2365

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FPostEditorTick,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293165"></a>

## UEngine::OnPostEditorTick

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2366 · function

```
FPostEditorTick & UEngine::OnPostEditorTick()
```

Границы Ctags · строки 2366–2366

```
2366 Возвращает PostEditorTickEvent
```

<a id="sym-1293166"></a>

## UEngine::BroadcastPostEditorTick

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2369 · function

```
void UEngine::BroadcastPostEditorTick(float DeltaSeconds)
```

Передаёт управление PostEditorTickEvent.Broadcast с аргументами DeltaSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 2369–2369

```
2369 Вызывает PostEditorTickEvent.Broadcast(DeltaSeconds)
```

<a id="sym-1293167"></a>

## UEngine::DECLARE_EVENT

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2372 · prototype

```
UEngine::DECLARE_EVENT(UEditorEngine,FEditorCloseEvent)
```

Явное объявление · строки 2372–2372

```
Объявляет событие. Аргументы объявления — (UEditorEngine,FEditorCloseEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1293168"></a>

## UEngine::OnEditorClose

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2373 · function

```
FEditorCloseEvent & UEngine::OnEditorClose()
```

Границы Ctags · строки 2373–2373

```
2373 Возвращает EditorCloseEvent
```

<a id="sym-1293169"></a>

## UEngine::BroadcastEditorClose

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2376 · function

```
void UEngine::BroadcastEditorClose()
```

Передаёт управление EditorCloseEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2376–2376

```
2376 Вызывает EditorCloseEvent.Broadcast()
```

<a id="sym-1293170"></a>

## UEngine::OnTravelFailure

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2381 · function

```
FOnTravelFailure & UEngine::OnTravelFailure()
```

Границы Ctags · строки 2381–2381

```
2381 Возвращает TravelFailureEvent
```

<a id="sym-1293171"></a>

## UEngine::BroadcastTravelFailure

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2383 · function

```
void UEngine::BroadcastTravelFailure(UWorld * InWorld,ETravelFailure::Type FailureType,const FString & ErrorString=TEXT (""))
```

AST · строки 2383–2387

```
2385 Вызывает UE_LOGSTATUS(Warning, TEXT("Travel failed, type: %s, reason: \"%s\""), *UEnum::GetValueAsString(FailureType), *ErrorString)
2386 Вызывает TravelFailureEvent.Broadcast(InWorld, FailureType, ErrorString)
```

<a id="sym-1293172"></a>

## UEngine::OnNetworkFailure

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2390 · function

```
FOnNetworkFailure & UEngine::OnNetworkFailure()
```

Границы Ctags · строки 2390–2390

```
2390 Возвращает NetworkFailureEvent
```

<a id="sym-1293173"></a>

## UEngine::BroadcastNetworkFailure

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2392 · prototype

```
void UEngine::BroadcastNetworkFailure(UWorld * World,UNetDriver * NetDriver,ENetworkFailure::Type FailureType,const FString & ErrorString=TEXT (""))
```

[Разбор связанной реализации](symbols-1359.md#sym-1358993)

Комментарий исходника

```
Called by internal engine systems after a network failure has occurred
```

<a id="sym-1293174"></a>

## UEngine::OnNetworkLagStateChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2395 · function

```
FOnNetworkLagStateChanged & UEngine::OnNetworkLagStateChanged()
```

Границы Ctags · строки 2395–2395

```
2395 Возвращает NetworkLagStateChangedEvent
```

<a id="sym-1293175"></a>

## UEngine::BroadcastNetworkLagStateChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2397 · function

```
void UEngine::BroadcastNetworkLagStateChanged(UWorld * World,UNetDriver * NetDriver,ENetworkLagState::Type LagType)
```

Передаёт управление NetworkLagStateChangedEvent.Broadcast с аргументами World, NetDriver, LagType. Сам вызов записан как отдельная инструкция.

AST · строки 2397–2400

```
2399 Вызывает NetworkLagStateChangedEvent.Broadcast(World, NetDriver, LagType)
```

<a id="sym-1293176"></a>

## UEngine::OnNetworkDDoSEscalation

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2403 · function

```
FOnNetworkDDoSEscalation & UEngine::OnNetworkDDoSEscalation()
```

Границы Ctags · строки 2403–2403

```
2403 Возвращает NetworkDDoSEscalationEvent
```

<a id="sym-1293177"></a>

## UEngine::BroadcastNetworkDDosSEscalation

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2405 · function

```
void UEngine::BroadcastNetworkDDosSEscalation(UWorld * World,UNetDriver * NetDriver,FString SeverityCategory)
```

Передаёт управление NetworkDDoSEscalationEvent.Broadcast с аргументами World, NetDriver, SeverityCategory. Сам вызов записан как отдельная инструкция.

AST · строки 2405–2408

```
2407 Вызывает NetworkDDoSEscalationEvent.Broadcast(World, NetDriver, SeverityCategory)
```

<a id="sym-1293178"></a>

## UEngine::FinishDestroy

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2411 · prototype

```
void UEngine::FinishDestroy()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358669)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1293179"></a>

## UEngine::Serialize

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2412 · prototype

```
void UEngine::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358670)

<a id="sym-1293180"></a>

## UEngine::AddReferencedObjects

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2413 · prototype

```
void UEngine::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358671)

<a id="sym-1293181"></a>

## UEngine::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2415 · prototype

```
void UEngine::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359239)

<a id="sym-1293182"></a>

## UEngine::Init

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2420 · prototype

```
void UEngine::Init(IEngineLoop * InEngineLoop)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358605)

Комментарий исходника

```
Initialize the game engine.
```

<a id="sym-1293183"></a>

## UEngine::Start

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2423 · prototype

```
void UEngine::Start()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358609)

Комментарий исходника

```
Start the game, separate from the initialize call to allow for post initialize configuration before the game starts.
```

<a id="sym-1293184"></a>

## UEngine::PreExit

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2426 · prototype

```
void UEngine::PreExit()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358614)

Комментарий исходника

```
Called at shutdown, just before the exit purge.
```

<a id="sym-1293185"></a>

## UEngine::ReleaseAudioDeviceManager

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2427 · prototype

```
void UEngine::ReleaseAudioDeviceManager()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358613)

<a id="sym-1293186"></a>

## UEngine::ShutdownHMD

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2429 · prototype

```
void UEngine::ShutdownHMD()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358615)

<a id="sym-1293187"></a>

## UEngine::ParseCommandline

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2432 · prototype

```
void UEngine::ParseCommandline()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358638)

Комментарий исходника

```
Called at startup, in the middle of FEngineLoop::Init.
```

<a id="sym-1293188"></a>

## UEngine::Exec

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2437 · prototype

```
bool UEngine::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Out=* GLog)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358750)

<a id="sym-1293189"></a>

## UEngine::Exec_Dev

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2441 · prototype

```
bool UEngine::Exec_Dev(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Out=* GLog)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358751)

<a id="sym-1293190"></a>

## UEngine::Exec_Editor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2442 · prototype

```
bool UEngine::Exec_Editor(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Out=* GLog)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358752)

<a id="sym-1293191"></a>

## UEngine::HandleFlushLogCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2449 · prototype

```
bool UEngine::HandleFlushLogCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358753)

Комментарий исходника

```
Exec command handlers
```

<a id="sym-1293192"></a>

## UEngine::HandleGameVerCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2450 · prototype

```
bool UEngine::HandleGameVerCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358754)

<a id="sym-1293193"></a>

## UEngine::HandleStatCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2451 · prototype

```
bool UEngine::HandleStatCommand(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358755)

<a id="sym-1293194"></a>

## UEngine::HandleStopMovieCaptureCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2452 · prototype

```
bool UEngine::HandleStopMovieCaptureCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358756)

<a id="sym-1293195"></a>

## UEngine::HandleCrackURLCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2453 · prototype

```
bool UEngine::HandleCrackURLCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358757)

<a id="sym-1293196"></a>

## UEngine::HandleDeferCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2454 · prototype

```
bool UEngine::HandleDeferCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358758)

<a id="sym-1293197"></a>

## UEngine::HandleCeCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2456 · prototype

```
bool UEngine::HandleCeCommand(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358759)

<a id="sym-1293198"></a>

## UEngine::HandleDumpTicksCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2457 · prototype

```
bool UEngine::HandleDumpTicksCommand(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358760)

<a id="sym-1293199"></a>

## UEngine::HandleGammaCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2458 · prototype

```
bool UEngine::HandleGammaCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358761)

<a id="sym-1293200"></a>

## UEngine::HandleShowLogCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2460 · prototype

```
bool UEngine::HandleShowLogCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358762)

<a id="sym-1293201"></a>

## UEngine::HandleDumpParticleMemCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2464 · prototype

```
bool UEngine::HandleDumpParticleMemCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358763)

<a id="sym-1293202"></a>

## UEngine::HandleDumpGPUCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2468 · prototype

```
bool UEngine::HandleDumpGPUCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358783)

<a id="sym-1293203"></a>

## UEngine::HandleGPUDebugCrashCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2472 · prototype

```
bool UEngine::HandleGPUDebugCrashCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358784)

<a id="sym-1293204"></a>

## UEngine::HandleHotReloadCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2477 · prototype

```
bool UEngine::HandleHotReloadCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358764)

<a id="sym-1293205"></a>

## UEngine::HandleDumpConsoleCommandsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2482 · prototype

```
bool UEngine::HandleDumpConsoleCommandsCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358767)

<a id="sym-1293206"></a>

## UEngine::HandleDumpAvailableResolutionsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2483 · prototype

```
bool UEngine::HandleDumpAvailableResolutionsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358768)

<a id="sym-1293207"></a>

## UEngine::HandleAnimSeqStatsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2484 · prototype

```
bool UEngine::HandleAnimSeqStatsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358769)

<a id="sym-1293208"></a>

## UEngine::HandleCountDisabledParticleItemsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2485 · prototype

```
bool UEngine::HandleCountDisabledParticleItemsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358770)

<a id="sym-1293209"></a>

## UEngine::HandleViewnamesCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2486 · prototype

```
bool UEngine::HandleViewnamesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358771)

<a id="sym-1293210"></a>

## UEngine::HandleFreezeStreamingCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2487 · prototype

```
bool UEngine::HandleFreezeStreamingCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358772)

<a id="sym-1293211"></a>

## UEngine::HandleFreezeAllCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2488 · prototype

```
bool UEngine::HandleFreezeAllCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358773)

<a id="sym-1293212"></a>

## UEngine::HandleToggleRenderingThreadCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2490 · prototype

```
bool UEngine::HandleToggleRenderingThreadCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358777)

<a id="sym-1293213"></a>

## UEngine::HandleRecompileShadersCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2491 · prototype

```
bool UEngine::HandleRecompileShadersCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358778)

<a id="sym-1293214"></a>

## UEngine::HandleRecompileGlobalShadersCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2492 · prototype

```
bool UEngine::HandleRecompileGlobalShadersCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358779)

<a id="sym-1293215"></a>

## UEngine::HandleDumpShaderStatsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2493 · prototype

```
bool UEngine::HandleDumpShaderStatsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358780)

<a id="sym-1293216"></a>

## UEngine::HandleDumpMaterialStatsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2494 · prototype

```
bool UEngine::HandleDumpMaterialStatsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358781)

<a id="sym-1293217"></a>

## UEngine::HandleDumpShaderCompileStatsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2496 · prototype

```
bool UEngine::HandleDumpShaderCompileStatsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358782)

<a id="sym-1293218"></a>

## UEngine::HandleShaderComplexityCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2498 · prototype

```
bool UEngine::HandleShaderComplexityCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358776)

<a id="sym-1293219"></a>

## UEngine::HandleFreezeRenderingCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2499 · prototype

```
bool UEngine::HandleFreezeRenderingCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358775)

<a id="sym-1293220"></a>

## UEngine::HandleStartFPSChartCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2500 · prototype

```
bool UEngine::HandleStartFPSChartCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358785)

<a id="sym-1293221"></a>

## UEngine::HandleStopFPSChartCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2501 · prototype

```
bool UEngine::HandleStopFPSChartCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358786)

<a id="sym-1293222"></a>

## UEngine::HandleDumpLevelScriptActorsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2502 · prototype

```
bool UEngine::HandleDumpLevelScriptActorsCommand(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358787)

<a id="sym-1293223"></a>

## UEngine::HandleKismetEventCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2503 · prototype

```
bool UEngine::HandleKismetEventCommand(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358788)

<a id="sym-1293224"></a>

## UEngine::HandleListTexturesCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2504 · prototype

```
bool UEngine::HandleListTexturesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358790)

<a id="sym-1293225"></a>

## UEngine::HandleListStaticMeshesCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2505 · prototype

```
bool UEngine::HandleListStaticMeshesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358791)

<a id="sym-1293226"></a>

## UEngine::HandleListSkeletalMeshesCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2506 · prototype

```
bool UEngine::HandleListSkeletalMeshesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358792)

<a id="sym-1293227"></a>

## UEngine::HandleListAnimsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2507 · prototype

```
bool UEngine::HandleListAnimsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358793)

<a id="sym-1293228"></a>

## UEngine::HandleRemoteTextureStatsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2508 · prototype

```
bool UEngine::HandleRemoteTextureStatsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358794)

<a id="sym-1293229"></a>

## UEngine::HandleListParticleSystemsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2509 · prototype

```
bool UEngine::HandleListParticleSystemsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358795)

<a id="sym-1293230"></a>

## UEngine::HandleListSpawnedActorsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2510 · prototype

```
bool UEngine::HandleListSpawnedActorsCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358796)

<a id="sym-1293231"></a>

## UEngine::HandleLogoutStatLevelsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2511 · prototype

```
bool UEngine::HandleLogoutStatLevelsCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358934)

<a id="sym-1293232"></a>

## UEngine::WriteMemReportMetadata

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2512 · prototype

```
void UEngine::WriteMemReportMetadata(FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358798)

<a id="sym-1293233"></a>

## UEngine::HandleMemReportCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2513 · prototype

```
bool UEngine::HandleMemReportCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358797)

<a id="sym-1293234"></a>

## UEngine::HandleMemReportDeferredCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2514 · prototype

```
bool UEngine::HandleMemReportDeferredCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358799)

<a id="sym-1293235"></a>

## UEngine::HandleSkeletalMeshReportCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2515 · prototype

```
bool UEngine::HandleSkeletalMeshReportCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358800)

<a id="sym-1293236"></a>

## UEngine::HandleParticleMeshUsageCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2516 · prototype

```
bool UEngine::HandleParticleMeshUsageCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358803)

<a id="sym-1293237"></a>

## UEngine::HandleDumpParticleCountsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2517 · prototype

```
bool UEngine::HandleDumpParticleCountsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358807)

<a id="sym-1293238"></a>

## UEngine::HandleListLoadedPackagesCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2518 · prototype

```
bool UEngine::HandleListLoadedPackagesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358808)

<a id="sym-1293239"></a>

## UEngine::HandleMemCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2519 · prototype

```
bool UEngine::HandleMemCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358811)

<a id="sym-1293240"></a>

## UEngine::HandleDebugCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2520 · prototype

```
bool UEngine::HandleDebugCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358812)

<a id="sym-1293241"></a>

## UEngine::HandleMergeMeshCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2521 · prototype

```
bool UEngine::HandleMergeMeshCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358813)

<a id="sym-1293242"></a>

## UEngine::HandleContentComparisonCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2522 · prototype

```
bool UEngine::HandleContentComparisonCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358814)

<a id="sym-1293243"></a>

## UEngine::HandleTogglegtPsysLODCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2523 · prototype

```
bool UEngine::HandleTogglegtPsysLODCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358815)

<a id="sym-1293244"></a>

## UEngine::HandleObjCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2524 · prototype

```
bool UEngine::HandleObjCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358832)

<a id="sym-1293245"></a>

## UEngine::HandleTestslateGameUICommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2525 · prototype

```
bool UEngine::HandleTestslateGameUICommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358848)

<a id="sym-1293246"></a>

## UEngine::HandleDirCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2526 · prototype

```
bool UEngine::HandleDirCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358839)

<a id="sym-1293247"></a>

## UEngine::HandleTrackParticleRenderingStatsCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2527 · prototype

```
bool UEngine::HandleTrackParticleRenderingStatsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358840)

<a id="sym-1293248"></a>

## UEngine::HandleDumpAllocatorStats

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2528 · prototype

```
bool UEngine::HandleDumpAllocatorStats(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358841)

<a id="sym-1293249"></a>

## UEngine::HandleHeapCheckCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2529 · prototype

```
bool UEngine::HandleHeapCheckCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358842)

<a id="sym-1293250"></a>

## UEngine::HandleToggleOnscreenDebugMessageDisplayCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2530 · prototype

```
bool UEngine::HandleToggleOnscreenDebugMessageDisplayCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358843)

<a id="sym-1293251"></a>

## UEngine::HandleToggleOnscreenDebugMessageSystemCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2531 · prototype

```
bool UEngine::HandleToggleOnscreenDebugMessageSystemCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358844)

<a id="sym-1293252"></a>

## UEngine::HandleDisableAllScreenMessagesCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2532 · prototype

```
bool UEngine::HandleDisableAllScreenMessagesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358845)

<a id="sym-1293253"></a>

## UEngine::HandleEnableAllScreenMessagesCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2533 · prototype

```
bool UEngine::HandleEnableAllScreenMessagesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358846)

<a id="sym-1293254"></a>

## UEngine::HandleToggleAllScreenMessagesCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2534 · prototype

```
bool UEngine::HandleToggleAllScreenMessagesCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358847)

<a id="sym-1293255"></a>

## UEngine::HandleConfigHashCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2535 · prototype

```
bool UEngine::HandleConfigHashCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358849)

<a id="sym-1293256"></a>

## UEngine::HandleConfigMemCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2536 · prototype

```
bool UEngine::HandleConfigMemCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358850)

<a id="sym-1293257"></a>

## UEngine::HandleGetIniCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2537 · prototype

```
bool UEngine::HandleGetIniCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358851)

<a id="sym-1293258"></a>

## UEngine::HandleRedirectOutputCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2538 · prototype

```
bool UEngine::HandleRedirectOutputCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358857)

<a id="sym-1293259"></a>

## UEngine::Tick

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2542 · prototype

```
void UEngine::Tick(float DeltaSeconds,bool bIdleMode)
```

Явное объявление · строки 2542–2542

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1293260"></a>

## UEngine::UpdateTimeAndHandleMaxTickRate

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2547 · prototype

```
void UEngine::UpdateTimeAndHandleMaxTickRate()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358632)

Комментарий исходника

```
Update FApp::CurrentTime / FApp::DeltaTime while taking into account max tick rate.
```

<a id="sym-1293261"></a>

## UEngine::SetInputSampleLatencyMarker

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2549 · prototype

```
void UEngine::SetInputSampleLatencyMarker(uint64 FrameNumber)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358624)

<a id="sym-1293262"></a>

## UEngine::SetSimulationLatencyMarkerStart

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2551 · prototype

```
void UEngine::SetSimulationLatencyMarkerStart(uint64 FrameNumber)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358625)

<a id="sym-1293263"></a>

## UEngine::SetSimulationLatencyMarkerEnd

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2552 · prototype

```
void UEngine::SetSimulationLatencyMarkerEnd(uint64 FrameNumber)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358626)

<a id="sym-1293264"></a>

## UEngine::SetPresentLatencyMarkerStart

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2554 · prototype

```
void UEngine::SetPresentLatencyMarkerStart(uint64 FrameNumber)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358627)

<a id="sym-1293265"></a>

## UEngine::SetPresentLatencyMarkerEnd

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2555 · prototype

```
void UEngine::SetPresentLatencyMarkerEnd(uint64 FrameNumber)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358628)

<a id="sym-1293266"></a>

## UEngine::SetRenderSubmitLatencyMarkerStart

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2557 · prototype

```
void UEngine::SetRenderSubmitLatencyMarkerStart(uint64 FrameNumber)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358629)

<a id="sym-1293267"></a>

## UEngine::SetRenderSubmitLatencyMarkerEnd

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2558 · prototype

```
void UEngine::SetRenderSubmitLatencyMarkerEnd(uint64 FrameNumber)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358630)

<a id="sym-1293268"></a>

## UEngine::SetFlashIndicatorLatencyMarker

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2560 · prototype

```
void UEngine::SetFlashIndicatorLatencyMarker(uint64 FrameNumber)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358631)

<a id="sym-1293269"></a>

## UEngine::CorrectNegativeTimeDelta

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2567 · prototype

```
double UEngine::CorrectNegativeTimeDelta(double DeltaRealTime)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358623)

Комментарий исходника

```
Allows games to correct the negative delta

@return new delta
```

<a id="sym-1293270"></a>

## UEngine::ReinitializeCustomTimeStep

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2570 · prototype

```
void UEngine::ReinitializeCustomTimeStep()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358633)

Комментарий исходника

```
Causes the current custom time step to be shut down and then reinitialized.
```

<a id="sym-1293271"></a>

## UEngine::SetCustomTimeStep

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2579 · prototype

```
bool UEngine::SetCustomTimeStep(UEngineCustomTimeStep * InCustomTimeStep)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358634)

Комментарий исходника

```
Set the custom time step that will control the Engine Framerate/Timestep.
It will shutdown the previous custom time step.
The new custom time step will be initialized.

@return	the result of the custom time step initialization.
```

<a id="sym-1293272"></a>

## UEngine::GetCustomTimeStep

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2582 · function

```
UEngineCustomTimeStep * UEngine::GetCustomTimeStep() const
```

AST · строки 2582–2582

```
2582 Возвращает CustomTimeStep
```

<a id="sym-1293273"></a>

## UEngine::OnCustomTimeStepChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2585 · function

```
FSimpleMulticastDelegate & UEngine::OnCustomTimeStepChanged()
```

Границы Ctags · строки 2585–2585

```
2585 Возвращает CustomTimeStepChangedEvent
```

<a id="sym-1293274"></a>

## UEngine::TickDeferredCommands

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2588 · prototype

```
void UEngine::TickDeferredCommands()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358616)

Комментарий исходника

```
Executes the deferred commands
```

<a id="sym-1293275"></a>

## UEngine::GetMaxTickRate

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2591 · prototype

```
float UEngine::GetMaxTickRate(float DeltaTime,bool bAllowFrameRateSmoothing=true) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358907)

Комментарий исходника

```
Get tick rate limiter.
```

<a id="sym-1293276"></a>

## UEngine::GetMaxFPS

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2594 · prototype

```
float UEngine::GetMaxFPS() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358908)

Комментарий исходника

```
Get max fps.
```

<a id="sym-1293277"></a>

## UEngine::SetMaxFPS

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2597 · prototype

```
void UEngine::SetMaxFPS(const float MaxFPS)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358909)

Комментарий исходника

```
Set max fps. Overrides console variable.
```

<a id="sym-1293278"></a>

## UEngine::UpdateRunningAverageDeltaTime

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2600 · prototype

```
void UEngine::UpdateRunningAverageDeltaTime(float DeltaTime,bool bAllowFrameRateSmoothing=true)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358906)

Комментарий исходника

```
Updates the running average delta time
```

<a id="sym-1293279"></a>

## UEngine::IsAllowedFramerateSmoothing

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2603 · prototype

```
bool UEngine::IsAllowedFramerateSmoothing() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358905)

Комментарий исходника

```
Whether we're allowed to do frame rate smoothing
```

<a id="sym-1293280"></a>

## UEngine::IsRenderingSuspended

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2606 · function

```
bool UEngine::IsRenderingSuspended() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2606–2606

```
2606 Возвращает false
```

<a id="sym-1293281"></a>

## UEngine::UpdateTimecode

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2609 · prototype

```
void UEngine::UpdateTimecode()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358637)

Комментарий исходника

```
Update FApp::Timecode.
```

<a id="sym-1293282"></a>

## UEngine::ReinitializeTimecodeProvider

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2612 · prototype

```
void UEngine::ReinitializeTimecodeProvider()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358635)

Комментарий исходника

```
Causes the current timecode provider to be shut down and then reinitialized.
```

<a id="sym-1293283"></a>

## UEngine::SetTimecodeProvider

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2621 · prototype

```
bool UEngine::SetTimecodeProvider(UTimecodeProvider * InTimecodeProvider)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358636)

Комментарий исходника

```
Set the timecode provider that will control the Engine's timecode.
It will shutdown the previous timecode provider.
The new timecode provider will be initialized.

@return	the result value of the new timecode provider initialization.
```

<a id="sym-1293284"></a>

## UEngine::GetTimecodeProvider

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2624 · function

```
UTimecodeProvider * UEngine::GetTimecodeProvider() const
```

AST · строки 2624–2624

```
2624 Возвращает TimecodeProvider
```

<a id="sym-1293285"></a>

## UEngine::OnTimecodeProviderChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2627 · function

```
FSimpleMulticastDelegate & UEngine::OnTimecodeProviderChanged()
```

Границы Ctags · строки 2627–2627

```
2627 Возвращает TimecodeProviderChangedEvent
```

<a id="sym-1293286"></a>

## UEngine::OnLostFocusPause

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2635 · prototype

```
void UEngine::OnLostFocusPause(bool EnablePause)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358903)

Комментарий исходника

```
Pauses / un-pauses the game-play when focus of the game's window gets lost / gained.
@param EnablePause true to pause; false to unpause the game
```

<a id="sym-1293287"></a>

## UEngine::GetAverageUnitTimes

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2640 · prototype

```
void UEngine::GetAverageUnitTimes(TArray<float> & AverageTimes)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358945)

Комментарий исходника

```
Returns the average game/render/gpu/total time since this function was last called
```

<a id="sym-1293288"></a>

## UEngine::SetAverageUnitTimes

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2645 · prototype

```
void UEngine::SetAverageUnitTimes(float FrameTime,float RenderThreadTime,float GameThreadTime,float GPUFrameTime,float RHITFrameTime)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358946)

Комментарий исходника

```
Updates the values used to calculate the average game/render/gpu/total time
```

<a id="sym-1293289"></a>

## UEngine::GetFrameTimeDisplayColor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2650 · prototype

```
FColor UEngine::GetFrameTimeDisplayColor(float FrameTimeMS) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358947)

Комментарий исходника

```
Returns the display color for a given frame time (based on t.TargetFrameTimeThreshold and t.UnacceptableFrameTimeThreshold)
```

<a id="sym-1293290"></a>

## UEngine::ShouldThrottleCPUUsage

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2655 · prototype

```
bool UEngine::ShouldThrottleCPUUsage() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358948)

Комментарий исходника

```
@return true to throttle CPU usage based on current state (usually editor minimized or not in foreground)
```

<a id="sym-1293291"></a>

## UEngine::AreAllWindowsHidden

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2660 · prototype

```
bool UEngine::AreAllWindowsHidden() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358949)

Комментарий исходника

```
@return true if all windows are minimized or hidden (Per OS definition)
```

<a id="sym-1293292"></a>

## UEngine::GetLocalPlayerIterator

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2667 · prototype

```
TArray<class ULocalPlayer * >::TConstIterator UEngine::GetLocalPlayerIterator(UWorld * World)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358995)

<a id="sym-1293293"></a>

## UEngine::GetLocalPlayerIterator

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2668 · prototype

```
TArray<class ULocalPlayer * >::TConstIterator UEngine::GetLocalPlayerIterator(const UGameViewportClient * Viewport)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358996)

<a id="sym-1293294"></a>

## UEngine::GetGamePlayers

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2670 · prototype

```
const TArray<class ULocalPlayer * > & UEngine::GetGamePlayers(UWorld * World) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358998)

<a id="sym-1293295"></a>

## UEngine::GetGamePlayers

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2671 · prototype

```
const TArray<class ULocalPlayer * > & UEngine::GetGamePlayers(const UGameViewportClient * Viewport) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358999)

<a id="sym-1293296"></a>

## UEngine::FindFirstLocalPlayerFromControllerId

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2677 · prototype

```
ULocalPlayer * UEngine::FindFirstLocalPlayerFromControllerId(int32 ControllerId) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1359000)

Комментарий исходника

```
Returns the first ULocalPlayer that matches the given ControllerId. 
 This will search across all world contexts.
```

<a id="sym-1293297"></a>

## UEngine::IsControllerIdUsingPlatformUserId

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2683 · function

```
bool UEngine::IsControllerIdUsingPlatformUserId() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2683–2683

```
2683 Возвращает true
```

<a id="sym-1293298"></a>

## UEngine::FindFirstLocalPlayerFromPlatformUserId

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2689 · prototype

```
ULocalPlayer * UEngine::FindFirstLocalPlayerFromPlatformUserId(FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359001)

Комментарий исходника

```
Returns the first ULocalPlayer that matches the given platform user id, or the first player if the id is invalid
This will search across all world contexts.
```

<a id="sym-1293299"></a>

## UEngine::GetLocalPlayerFromPlatformUserId

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2697 · prototype

```
ULocalPlayer * UEngine::GetLocalPlayerFromPlatformUserId(UWorld * InWorld,const FPlatformUserId PlatformUserId) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359002)

Комментарий исходника

```
Returns the first LocalPlayer that matches the given platform user id

@param	PlatformUserId	Platform user id to search for
@return	The player that has the PlatformUserId specified, or nullptr if no players have that PlatformUserId
```

<a id="sym-1293300"></a>

## UEngine::GetNumGamePlayers

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2702 · prototype

```
int32 UEngine::GetNumGamePlayers(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359003)

Комментарий исходника

```
return the number of entries in the GamePlayers array
```

<a id="sym-1293301"></a>

## UEngine::GetNumGamePlayers

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2703 · prototype

```
int32 UEngine::GetNumGamePlayers(const UGameViewportClient * InViewport)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359004)

<a id="sym-1293302"></a>

## UEngine::GetGamePlayer

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2712 · prototype

```
ULocalPlayer * UEngine::GetGamePlayer(UWorld * InWorld,int32 InPlayer)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359005)

Комментарий исходника

```
return the ULocalPlayer with the given index.

@param	InPlayer		Index of the player required

@returns	pointer to the LocalPlayer with the given index
```

<a id="sym-1293303"></a>

## UEngine::GetGamePlayer

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2713 · prototype

```
ULocalPlayer * UEngine::GetGamePlayer(const UGameViewportClient * InViewport,int32 InPlayer)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359006)

<a id="sym-1293304"></a>

## UEngine::GetFirstGamePlayer

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2720 · prototype

```
ULocalPlayer * UEngine::GetFirstGamePlayer(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359007)

Комментарий исходника

```
return the first ULocalPlayer in the GamePlayers array.

@returns	first ULocalPlayer or nullptr if the array is empty
```

<a id="sym-1293305"></a>

## UEngine::GetFirstGamePlayer

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2721 · prototype

```
ULocalPlayer * UEngine::GetFirstGamePlayer(const UGameViewportClient * InViewport)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359009)

<a id="sym-1293306"></a>

## UEngine::GetFirstGamePlayer

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2722 · prototype

```
ULocalPlayer * UEngine::GetFirstGamePlayer(UPendingNetGame * PendingNetGame)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359008)

<a id="sym-1293307"></a>

## UEngine::GetDebugLocalPlayer

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2732 · prototype

```
ULocalPlayer * UEngine::GetDebugLocalPlayer()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359010)

Комментарий исходника

```
returns the first ULocalPlayer that should be used for debug purposes.
This should only be used in very special cases where no UWorld* is available!
Anything using this will not function properly under multiple worlds.
Always prefer to use GetFirstGamePlayer() or even better - FLocalPlayerIterator

@returns the first ULocalPlayer
```

<a id="sym-1293308"></a>

## UEngine::CleanupGameViewport

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2735 · prototype

```
void UEngine::CleanupGameViewport()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358672)

Комментарий исходника

```
Clean up the GameViewport
```

<a id="sym-1293309"></a>

## UEngine::ShouldDrawBrushWireframe

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2738 · function

```
bool UEngine::ShouldDrawBrushWireframe(class AActor * InActor)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2738–2738

```
2738 Возвращает true
```

<a id="sym-1293310"></a>

## UEngine::GetMapBuildCancelled

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2741 · function

```
bool UEngine::GetMapBuildCancelled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2741–2744

```
2743 Возвращает false
```

<a id="sym-1293311"></a>

## UEngine::SetMapBuildCancelled

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2751 · function

```
void UEngine::SetMapBuildCancelled(bool InCancelled)
```

AST · строки 2751–2754

```
2752 Пустое тело функции.
```

<a id="sym-1293312"></a>

## UEngine::GetStatValueColoration

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2757 · prototype

```
bool UEngine::GetStatValueColoration(const FString & StatName,float Value,FColor & OutColor)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358902)

Комментарий исходника

```
Uses StatColorMappings to find a color for this stat's value.
```

<a id="sym-1293313"></a>

## UEngine::AllowSelectTranslucent

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2760 · function

```
bool UEngine::AllowSelectTranslucent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2760–2764

```
2763 Возвращает true
```

<a id="sym-1293314"></a>

## UEngine::OnlyLoadEditorVisibleLevelsInPIE

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2767 · function

```
bool UEngine::OnlyLoadEditorVisibleLevelsInPIE() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2767–2771

```
2770 Возвращает true
```

<a id="sym-1293315"></a>

## UEngine::GetUnifiedTimeBudgetForStreaming

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2779 · prototype

```
double UEngine::GetUnifiedTimeBudgetForStreaming(float DeltaSeconds,bool bHighPriority)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358910)

Комментарий исходника

```
Computes the amount of time in seconds that should be used for unified asset/level streaming for this frame.
This is only used if UseUnifiedTimeBudgetForStreaming is enabled, and can be overridden by a game engine.
@param DeltaSeconds		How long the last frame tick took
@param bHighPriority		True if this is considered a high priority load such as during a loading screen
```

<a id="sym-1293316"></a>

## UEngine::HandleUnifiedStreaming

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2785 · prototype

```
void UEngine::HandleUnifiedStreaming(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358911)

Комментарий исходника

```
Called once per frame to execute unified async asset and level streaming using the time budget from GetUnifiedTimeBudgetForStreaming.
This is only used if UseUnifiedTimeBudgetForStreaming is enabled, and can be overridden by a game engine.
```

<a id="sym-1293317"></a>

## UEngine::PreferToStreamLevelsInPIE

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2790 · function

```
bool UEngine::PreferToStreamLevelsInPIE() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2790–2793

```
2792 Возвращает false
```

<a id="sym-1293318"></a>

## UEngine::EnableScreenSaver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2800 · prototype

```
void UEngine::EnableScreenSaver(bool bEnable)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358916)

Комментарий исходника

```
Enables or disables the ScreenSaver (PC only)

@param bEnable	If true the enable the screen saver, if false disable it.
```

<a id="sym-1293319"></a>

## UEngine::GetSpriteCategoryIndex

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2809 · function

```
int32 UEngine::GetSpriteCategoryIndex(const FName & InSpriteCategory)
```

AST · строки 2809–2813

```
2812 Возвращает INDEX_NONE
```

<a id="sym-1293320"></a>

## UEngine::PreGarbageCollect

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2815 · prototype

```
void UEngine::PreGarbageCollect()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358592)

<a id="sym-1293321"></a>

## UEngine::ConditionalCollectGarbage

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2820 · prototype

```
void UEngine::ConditionalCollectGarbage()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358601)

Комментарий исходника

```
Collect garbage once per frame driven by World ticks
```

<a id="sym-1293322"></a>

## UEngine::PerformGarbageCollectionAndCleanupActors

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2825 · prototype

```
void UEngine::PerformGarbageCollectionAndCleanupActors()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358603)

Комментарий исходника

```
Interface to allow WorldSettings to request immediate garbage collection
```

<a id="sym-1293323"></a>

## UEngine::ForceGarbageCollection

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2828 · prototype

```
void UEngine::ForceGarbageCollection(bool bFullPurge=false)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358596)

Комментарий исходника

```
Updates the timer between garbage collection such that at the next opportunity garbage collection will be run.
```

<a id="sym-1293324"></a>

## UEngine::DelayGarbageCollection

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2833 · prototype

```
void UEngine::DelayGarbageCollection()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358597)

Комментарий исходника

```
Requests a one frame delay of Garbage Collection
```

<a id="sym-1293325"></a>

## UEngine::SetTimeUntilNextGarbageCollection

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2841 · prototype

```
void UEngine::SetTimeUntilNextGarbageCollection(float MinTimeUntilNextPass)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358598)

Комментарий исходника

```
Updates the timer (as a one-off) that is used to trigger garbage collection; this should only be used for things
like performance tests, using it recklessly can dramatically increase memory usage and cost of the eventual GC.

Note: Things that force a GC will still force a GC after using this method (and they will also reset the timer)
```

<a id="sym-1293326"></a>

## UEngine::GetTimeBetweenGarbageCollectionPasses

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2846 · prototype

```
float UEngine::GetTimeBetweenGarbageCollectionPasses() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358594)

Комментарий исходника

```
Returns the current desired time between garbage collection passes (not the time remaining)
```

<a id="sym-1293327"></a>

## UEngine::PerformanceCapture

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2853 · prototype

```
void UEngine::PerformanceCapture(UWorld * World,const FString & MapName,const FString & SequenceName,float EventTime)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358929)

Комментарий исходника

```
Capture screenshots and performance metrics
@param EventTime time of the Sequencer event
```

<a id="sym-1293328"></a>

## UEngine::LogPerformanceCapture

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2859 · prototype

```
void UEngine::LogPerformanceCapture(UWorld * World,const FString & MapName,const FString & SequenceName,float EventTime)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358930)

Комментарий исходника

```
Logs performance capture for use in automation analytics
@param EventTime time of the Sequencer event
```

<a id="sym-1293329"></a>

## UEngine::StartFPSChart

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2868 · prototype

```
void UEngine::StartFPSChart(const FString & Label,bool bRecordPerFrameTimes)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319153)

Комментарий исходника

```
Starts the FPS chart data capture (if another run is already active then this command is ignored except to change the active label).

@param	Label		Label for this run
@param	bRecordPerFrameTimes	Should we record per-frame times (potentially unbounded memory growth; used when triggered via the console but not when triggered by game code)
```

<a id="sym-1293330"></a>

## UEngine::StopFPSChart

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2873 · prototype

```
void UEngine::StopFPSChart(const FString & MapName)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319154)

Комментарий исходника

```
Stops the FPS chart data capture (if no run is active then this command is ignored).
```

<a id="sym-1293331"></a>

## UEngine::TrimMemory

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2879 · prototype

```
void UEngine::TrimMemory()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359069)

Комментарий исходника

```
Attempts to reclaim any idle memory by performing a garbage collection and broadcasting FCoreDelegates::OnMemoryTrim. Pending rendering commands are first flushed. This is called
between level loads and may be called at other times, but is expensive and should be used sparingly. Do
```

<a id="sym-1293332"></a>

## UEngine::TickPerformanceMonitoring

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2886 · prototype

```
void UEngine::TickPerformanceMonitoring(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319150)

Комментарий исходника

```
Calculates information about the previous frame and passes it to all active performance data consumers.

@param DeltaSeconds	Time in seconds passed since last tick.
```

<a id="sym-1293333"></a>

## UEngine::AddPerformanceDataConsumer

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2889 · prototype

```
void UEngine::AddPerformanceDataConsumer(TSharedPtr<IPerformanceDataConsumer> Consumer)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319151)

Комментарий исходника

```
Register a performance data consumer with the engine; it will be passed performance information each frame
```

<a id="sym-1293334"></a>

## UEngine::RemovePerformanceDataConsumer

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2892 · prototype

```
void UEngine::RemovePerformanceDataConsumer(TSharedPtr<IPerformanceDataConsumer> Consumer)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319152)

Комментарий исходника

```
Remove a previously registered performance data consumer
```

<a id="sym-1293335"></a>

## UEngine::OnExternalUIChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2905 · prototype

```
void UEngine::OnExternalUIChange(bool bInIsOpening)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358612)

Комментарий исходника

```
Callback for external UI being opened.

@param bInIsOpening			true if the UI is opening, false if it is being closed.
```

<a id="sym-1293336"></a>

## UEngine::GetTimeBetweenGarbageCollectionPasses

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2910 · prototype

```
float UEngine::GetTimeBetweenGarbageCollectionPasses(bool bHasPlayersConnected) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358595)

Комментарий исходника

```
Returns GetTimeBetweenGarbageCollectionPasses but tweaked if its an idle server or not
```

<a id="sym-1293337"></a>

## UEngine::ProcessToggleFreezeCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2917 · function

```
void UEngine::ProcessToggleFreezeCommand(UWorld * InWorld)
```

AST · строки 2917–2920

```
2918 Пустое тело функции.
```

<a id="sym-1293338"></a>

## UEngine::ProcessToggleFreezeStreamingCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2923 · function

```
void UEngine::ProcessToggleFreezeStreamingCommand(UWorld * InWorld)
```

AST · строки 2923–2926

```
2924 Пустое тело функции.
```

<a id="sym-1293339"></a>

## UEngine::PerformError

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2934 · prototype

```
bool UEngine::PerformError(const TCHAR * Cmd,FOutputDevice & Out=* GLog)
```

Комментарий исходника

```
Requests that the engine intentionally performs an invalid operation. Used for testing error handling
and external crash reporters

@param Cmd			Error to perform. See implementation for options
```

<a id="sym-1293340"></a>

## UEngine::SendWorldEndOfFrameUpdates

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2939 · prototype

```
void UEngine::SendWorldEndOfFrameUpdates()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358590)

Комментарий исходника

```
Dispatches EndOfFrameUpdates for all UWorlds
```

<a id="sym-1293341"></a>

## UEngine::ShouldForceGarbageCollection

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2944 · prototype

```
EGarbageCollectionType UEngine::ShouldForceGarbageCollection()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358599)

Комментарий исходника

```
Allows derived classes to force garbage collection based on various factors (low on available UObject slots / other resources)
```

<a id="sym-1293342"></a>

## UEngine::GetIncrementalGCTimePerFrame

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2951 · prototype

```
float UEngine::GetIncrementalGCTimePerFrame()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358600)

Комментарий исходника

```
Allows derived classes to set per-frame GC budget depending on various factors.
Default implementation uses gc.IncrementalGCTimePerFrame and gc.LowMemory.IncrementalGCTimePerFrame
depending on current memory usage and value of gc.LowMemory.MemoryThresholdMB
```

<a id="sym-1293343"></a>

## UEngine::IsEditor

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2955 · prototype

```
bool UEngine::IsEditor()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358673)

Комментарий исходника

```
@return the GIsEditor flag setting
```

<a id="sym-1293344"></a>

## UEngine::GetAudioDeviceManager

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2958 · prototype

```
FAudioDeviceManager * UEngine::GetAudioDeviceManager()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358681)

Комментарий исходника

```
@return the audio device manager of the UEngine, this allows the creation and management of multiple audio devices.
```

<a id="sym-1293345"></a>

## UEngine::GetMainAudioDeviceID

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2961 · prototype

```
uint32 UEngine::GetMainAudioDeviceID() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358682)

Комментарий исходника

```
@return the main audio device handle used by the engine.
```

<a id="sym-1293346"></a>

## UEngine::GetMainAudioDevice

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2964 · prototype

```
FAudioDeviceHandle UEngine::GetMainAudioDevice()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358683)

Комментарий исходника

```
@return the main audio device.
```

<a id="sym-1293347"></a>

## UEngine::GetMainAudioDeviceRaw

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2965 · prototype

```
class:FAudioDevice * UEngine::GetMainAudioDeviceRaw()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358684)

<a id="sym-1293348"></a>

## UEngine::GetActiveAudioDevice

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2968 · prototype

```
FAudioDeviceHandle UEngine::GetActiveAudioDevice()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358685)

Комментарий исходника

```
@return the currently active audio device
```

<a id="sym-1293349"></a>

## UEngine::HasMultipleLocalPlayers

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2971 · prototype

```
bool UEngine::HasMultipleLocalPlayers(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358708)

Комментарий исходника

```
@returns whether there are currently multiple local players in the given world
```

<a id="sym-1293350"></a>

## UEngine::IsStereoscopic3D

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2974 · prototype

```
bool UEngine::IsStereoscopic3D(const FViewport * InViewport=nullptr) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358709)

Комментарий исходника

```
@return whether we're currently running with stereoscopic 3D enabled for the specified viewport (or globally, if viewport is nullptr)
```

<a id="sym-1293351"></a>

## UEngine::AddTextureStreamingLoc

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2985 · prototype

```
void UEngine::AddTextureStreamingLoc(FVector InLoc,float BoostFactor,bool bOverrideLocation,float OverrideDuration)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358917)

Комментарий исходника

```
Adds a world location as a secondary view location for purposes of texture streaming.
Lasts one frame, or a specified number of seconds (for overriding locations only).

@param InLoc					Location to add to texture streaming for this frame
@param BoostFactor			A factor that affects all streaming distances for this location. 1.0f is default. Higher means higher-resolution textures and vice versa.
@param bOverrideLocation		Whether this is an override location, which forces the streaming system to ignore all other locations
@param OverrideDuration		How long the streaming system should keep checking this location if bOverrideLocation is true, in seconds. 0 means just for the next Tick.
```

<a id="sym-1293352"></a>

## UEngine::GetWorldFromContextObject

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 2994 · prototype

```
UWorld * UEngine::GetWorldFromContextObject(const UObject * Object,EGetWorldErrorMode ErrorMode) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358994)

Комментарий исходника

```
Obtain a world object pointer from an object with has a world context.

@param Object		Object whose owning world we require.
@param ErrorMode		Controls what happens if the Object cannot be found
@return				The world to which the object belongs or nullptr if it cannot be found.
```

<a id="sym-1293353"></a>

## UEngine::GetWorldFromContextObjectChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3002 · function

```
UWorld * UEngine::GetWorldFromContextObjectChecked(const UObject * Object) const
```

Возвращает результат GetWorldFromContextObject с аргументами Object, EGetWorldErrorMode::Assert. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3002–3005

```
3004 Возвращает GetWorldFromContextObject(Object, EGetWorldErrorMode::Assert)
```

<a id="sym-1293354"></a>

## UEngine::IsSettingUpPlayWorld

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3011 · function

```
bool UEngine::IsSettingUpPlayWorld() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3011–3011

```
3011 Возвращает false
```

<a id="sym-1293355"></a>

## UEngine::GetLocalPlayerFromControllerId

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3019 · prototype

```
ULocalPlayer * UEngine::GetLocalPlayerFromControllerId(const UGameViewportClient * InViewport,const int32 ControllerId) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358711)

Комментарий исходника

```
Retrieves the LocalPlayer for the player which has the ControllerId specified

@param	ControllerId	the game pad index of the player to search for
@return	The player that has the ControllerId specified, or nullptr if no players have that ControllerId
```

<a id="sym-1293356"></a>

## UEngine::GetLocalPlayerFromControllerId

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3020 · prototype

```
ULocalPlayer * UEngine::GetLocalPlayerFromControllerId(UWorld * InWorld,const int32 ControllerId) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358712)

<a id="sym-1293357"></a>

## UEngine::GetLocalPlayerFromInputDevice

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3022 · prototype

```
ULocalPlayer * UEngine::GetLocalPlayerFromInputDevice(const UGameViewportClient * InViewport,const FInputDeviceId InputDevice) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358714)

<a id="sym-1293358"></a>

## UEngine::GetLocalPlayerFromInputDevice

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3023 · prototype

```
ULocalPlayer * UEngine::GetLocalPlayerFromInputDevice(UWorld * InWorld,const FInputDeviceId InputDevice) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358715)

<a id="sym-1293359"></a>

## UEngine::SwapControllerId

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3025 · prototype

```
void UEngine::SwapControllerId(ULocalPlayer * NewPlayer,const int32 CurrentControllerId,const int32 NewControllerID) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358716)

<a id="sym-1293360"></a>

## UEngine::SwapPlatformUserId

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3027 · prototype

```
void UEngine::SwapPlatformUserId(ULocalPlayer * NewPlayer,const FPlatformUserId CurrentUserId,const FPlatformUserId NewUserID) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358717)

<a id="sym-1293361"></a>

## UEngine::GetFirstLocalPlayerController

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3033 · prototype

```
class:APlayerController * UEngine::GetFirstLocalPlayerController(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358718)

Комментарий исходника

```
Find a Local Player Controller, which may not exist at all if this is a server.
@return first found LocalPlayerController. Fine for single player, in split screen, one will be picked.
```

<a id="sym-1293362"></a>

## UEngine::GetAllLocalPlayerControllers

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3039 · prototype

```
void UEngine::GetAllLocalPlayerControllers(TArray<APlayerController * > & PlayerList)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358719)

Комментарий исходника

```
Gets all local players associated with the engine. 
This function should only be used in rare cases where no UWorld* is available to get a player list associated with the world.
 E.g, - use GetFirstLocalPlayerController(UWorld *InWorld) when possible!
```

<a id="sym-1293363"></a>

## UEngine::GetGameViewportWidget

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3042 · function

```
TSharedPtr<class SViewport> UEngine::GetGameViewportWidget() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 3042–3045

```
3044 Возвращает nullptr
```

<a id="sym-1293364"></a>

## UEngine::GetDisplayGamma

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3048 · function

```
float UEngine::GetDisplayGamma() const
```

AST · строки 3048–3048

```
3048 Возвращает DisplayGamma
```

<a id="sym-1293365"></a>

## UEngine::FocusNextPIEWorld

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3050 · function

```
void UEngine::FocusNextPIEWorld(UWorld * CurrentPieWorld,bool previous=false)
```

AST · строки 3050–3050

```
3050 Пустое тело функции.
```

<a id="sym-1293366"></a>

## UEngine::ResetPIEAudioSetting

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3052 · function

```
void UEngine::ResetPIEAudioSetting(UWorld * CurrentPieWorld)
```

AST · строки 3052–3052

```
3052 Пустое тело функции.
```

<a id="sym-1293367"></a>

## UEngine::GetNextPIEViewport

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3054 · function

```
class:UGameViewportClient * UEngine::GetNextPIEViewport(UGameViewportClient * CurrentViewport)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 3054–3054

```
3054 Возвращает nullptr
```

<a id="sym-1293368"></a>

## UEngine::RemapGamepadControllerIdForPIE

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3056 · function

```
void UEngine::RemapGamepadControllerIdForPIE(class UGameViewportClient * InGameViewport,int32 & ControllerId)
```

AST · строки 3056–3056

```
3056 Пустое тело функции.
```

<a id="sym-1293369"></a>

## UEngine::GetServiceLocator

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3063 · function

```
TSharedRef<IPortalServiceLocator> UEngine::GetServiceLocator()
```

Возвращает результат ServiceLocator.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3063–3066

```
3065 Возвращает ServiceLocator.ToSharedRef()
```

<a id="sym-1293370"></a>

## UEngine::PauseGarbageCollection

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3074 · prototype

```
void UEngine::PauseGarbageCollection()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358587)

Комментарий исходника

```
Disables garbage collection until the time limit or free memory threshold are exceeded, or ResumeGarbageCollection is called
Cvars gc.PauseGCTimeLimitSeconds and gc.PauseGCFreeMemThresholdMB can be used to specify time and memory thresholds for
auto-resume.
```

<a id="sym-1293371"></a>

## UEngine::ResumeGarbageCollection

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3081 · prototype

```
bool UEngine::ResumeGarbageCollection()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358588)

Комментарий исходника

```
Re-enables garbage collection following a call to PauseGarbageCollection

@return true if garbage collection was paused or false otherwise
```

<a id="sym-1293372"></a>

## UEngine::IsGarbageCollectionPaused

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3088 · prototype

```
bool UEngine::IsGarbageCollectionPaused()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358589)

Комментарий исходника

```
Checks if GC is paused

@return true if garbage collection is paused or false otherwise
```

<a id="sym-1293373"></a>

## UEngine::GetTinyFont

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3122 · prototype

```
class:UFont * UEngine::GetTinyFont()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358674)

Комментарий исходника

```
Gets the engine's default tiny font.

@return Tiny font.
```

<a id="sym-1293374"></a>

## UEngine::GetSmallFont

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3129 · prototype

```
class:UFont * UEngine::GetSmallFont()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358675)

Комментарий исходника

```
Gets the engine's default small font

@return Small font.
```

<a id="sym-1293375"></a>

## UEngine::GetMediumFont

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3136 · prototype

```
class:UFont * UEngine::GetMediumFont()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358676)

Комментарий исходника

```
Gets the engine's default medium font.

@return Medium font.
```

<a id="sym-1293376"></a>

## UEngine::GetLargeFont

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3143 · prototype

```
class:UFont * UEngine::GetLargeFont()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358677)

Комментарий исходника

```
Gets the engine's default large font.

@return Large font.
```

<a id="sym-1293377"></a>

## UEngine::GetSubtitleFont

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3150 · prototype

```
class:UFont * UEngine::GetSubtitleFont()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358678)

Комментарий исходника

```
Gets the engine's default subtitle font.

@return Subtitle font.
```

<a id="sym-1293378"></a>

## UEngine::GetMonospaceFont

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3157 · prototype

```
class:UFont * UEngine::GetMonospaceFont()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358679)

Комментарий исходника

```
Gets the engine's default monospace font.

@return Monospace font.
```

<a id="sym-1293379"></a>

## UEngine::GetAdditionalFont

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3164 · prototype

```
class:UFont * UEngine::GetAdditionalFont(int32 AdditionalFontIndex)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358680)

Комментарий исходника

```
Gets the specified additional font.

@param AdditionalFontIndex - Index into the AddtionalFonts array.
```

<a id="sym-1293380"></a>

## UEngine::FCopyPropertiesForUnrelatedObjectsParams::FCopyPropertiesForUnrelatedObjectsParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3189 · prototype

```
UEngine::FCopyPropertiesForUnrelatedObjectsParams::FCopyPropertiesForUnrelatedObjectsParams()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359159)

<a id="sym-1293381"></a>

## UEngine::FCopyPropertiesForUnrelatedObjectsParams::FCopyPropertiesForUnrelatedObjectsParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3190 · prototype

```
UEngine::FCopyPropertiesForUnrelatedObjectsParams::FCopyPropertiesForUnrelatedObjectsParams(const FCopyPropertiesForUnrelatedObjectsParams &)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359160)

<a id="sym-1293382"></a>

## UEngine::CopyPropertiesForUnrelatedObjects

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3192 · prototype

```
void UEngine::CopyPropertiesForUnrelatedObjects(UObject * OldObject,UObject * NewObject,FCopyPropertiesForUnrelatedObjectsParams Params=FCopyPropertiesForUnrelatedObjectsParams ())
```

[Разбор связанной реализации](symbols-1360.md#sym-1359164)

<a id="sym-1293383"></a>

## UEngine::NotifyToolsOfObjectReplacement

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3193 · function

```
void UEngine::NotifyToolsOfObjectReplacement(const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

AST · строки 3193–3193

```
3193 Пустое тело функции.
```

<a id="sym-1293384"></a>

## UEngine::UseSound

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3195 · prototype

```
bool UEngine::UseSound() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358687)

<a id="sym-1293385"></a>

## UEngine::CreatePIEWorldByDuplication

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3198 · function

```
UWorld * UEngine::CreatePIEWorldByDuplication(FWorldContext & Context,UWorld * InWorld,FString & PlayWorldMapName)
```

AST · строки 3198–3198

```
3198 Вызывает check(false)
3198 Возвращает nullptr
```

<a id="sym-1293386"></a>

## UEngine::PostCreatePIEWorld

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3199 · function

```
void UEngine::PostCreatePIEWorld(UWorld * InWorld)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 3199–3199

```
3199 Вызывает check(false)
```

<a id="sym-1293387"></a>

## UEngine::Experimental_ShouldPreDuplicateMap

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3207 · function

```
bool UEngine::Experimental_ShouldPreDuplicateMap(const FName MapName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3207–3207

```
3207 Возвращает false
```

<a id="sym-1293388"></a>

## UEngine::InitializeAudioDeviceManager

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3214 · prototype

```
void UEngine::InitializeAudioDeviceManager()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358686)

Комментарий исходника

```
Initialize the audio device manager
```

<a id="sym-1293389"></a>

## UEngine::InitializeHMDDevice

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3221 · prototype

```
bool UEngine::InitializeHMDDevice()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358705)

Комментарий исходника

```
Detects and initializes any attached HMD devices

@return true if there is an initialized device, false otherwise
```

<a id="sym-1293390"></a>

## UEngine::InitializeEyeTrackingDevice

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3228 · prototype

```
bool UEngine::InitializeEyeTrackingDevice()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358706)

Комментарий исходника

```
Detects and initializes any attached eye-tracking devices

@return true if there is an initialized device, false otherwise
```

<a id="sym-1293391"></a>

## UEngine::RecordHMDAnalytics

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3231 · prototype

```
void UEngine::RecordHMDAnalytics()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358707)

Комментарий исходника

```
Record EngineAnalytics information for attached HMD devices.
```

<a id="sym-1293392"></a>

## UEngine::InitializeObjectReferences

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3234 · prototype

```
void UEngine::InitializeObjectReferences()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358648)

Комментарий исходника

```
Loads all Engine object references from their corresponding config entries.
```

<a id="sym-1293393"></a>

## UEngine::InitializePortalServices

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3237 · prototype

```
void UEngine::InitializePortalServices()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358664)

Комментарий исходника

```
Initialize Portal services.
```

<a id="sym-1293394"></a>

## UEngine::InitializeRunningAverageDeltaTime

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3240 · prototype

```
void UEngine::InitializeRunningAverageDeltaTime()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358904)

Комментарий исходника

```
Initializes the running average delta to some good initial framerate.
```

<a id="sym-1293395"></a>

## UEngine::IncrementGlobalNetTravelCount

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3319 · function

```
void UEngine::IncrementGlobalNetTravelCount()
```

AST · строки 3319–3322

```
3321 Операция — GlobalNetTravelCount++
```

<a id="sym-1293396"></a>

## UEngine::GetGlobalNetTravelCount

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3324 · function

```
uint32 UEngine::GetGlobalNetTravelCount() const
```

AST · строки 3324–3327

```
3326 Возвращает GlobalNetTravelCount
```

<a id="sym-1293397"></a>

## UEngine::GetIrisNetDriverConfig

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3345 · prototype

```
const FIrisNetDriverConfig * UEngine::GetIrisNetDriverConfig(FName InNetDriverDefinition,FName InNetDriverName) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359018)

Комментарий исходника

```
Returns the Iris config for the corresponding NetDriver 
Priority order for the IrisNetDriverConfigs are:
	1. NetDriverName exact match
	2. NetDriverName wildcard match
	3. NetDriverDefinition match
```

<a id="sym-1293398"></a>

## UEngine::WillNetDriverUseIris

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3348 · prototype

```
bool UEngine::WillNetDriverUseIris(const FWorldContext & Context,FName InNetDriverDefinition,FName InNetDriverName) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359022)

Комментарий исходника

```
Returns true if the netdriver will run with Iris enable.
```

<a id="sym-1293399"></a>

## UEngine::WillNetDriverUseParallelNetConnectionTick

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3351 · prototype

```
bool UEngine::WillNetDriverUseParallelNetConnectionTick(const FWorldContext & Context,const FName InNetDriverDefinition,const FName InNetDriverName) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359023)

Комментарий исходника

```
Returns true if the netdriver will run server NetConnection::Tick in parallel (only when using Iris)
```

<a id="sym-1293400"></a>

## UEngine::SpawnServerActors

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3366 · prototype

```
void UEngine::SpawnServerActors(UWorld * World)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359042)

Комментарий исходника

```
Spawns all of the registered server actors
```

<a id="sym-1293401"></a>

## UEngine::HandleNetworkFailure

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3376 · prototype

```
void UEngine::HandleNetworkFailure(UWorld * World,UNetDriver * NetDriver,ENetworkFailure::Type FailureType,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359038)

Комментарий исходника

```
Notification of network error messages, allows the engine to handle the failure

@param	World associated with failure
@param	NetDriver associated with failure
@param	FailureType	the type of error
@param	ErrorString	additional string detailing the error
```

<a id="sym-1293402"></a>

## UEngine::HandleTravelFailure

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3386 · prototype

```
void UEngine::HandleTravelFailure(UWorld * InWorld,ETravelFailure::Type FailureType,const FString & ErrorString)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359037)

Комментарий исходника

```
Notification of server travel error messages, generally network connection related (package verification, client server handshaking, etc) 
allows the engine to handle the failure

@param   InWorld     the world we were in when the travel failure occurred
@param	FailureType	the type of error
@param	ErrorString	additional string detailing the error
```

<a id="sym-1293403"></a>

## UEngine::HandleNetworkLagStateChanged

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3396 · prototype

```
void UEngine::HandleNetworkLagStateChanged(UWorld * World,UNetDriver * NetDriver,ENetworkLagState::Type LagType)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359039)

Комментарий исходника

```
Notification of network lag state change messages.

@param	World associated with the lag
@param	NetDriver associated with the lag
@param	LagType	Whether we started lagging or we are no longer lagging
```

<a id="sym-1293404"></a>

## UEngine::ShutdownWorldNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3401 · prototype

```
void UEngine::ShutdownWorldNetDriver(UWorld *)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359013)

Комментарий исходника

```
Shutdown any relevant net drivers
```

<a id="sym-1293405"></a>

## UEngine::ShutdownAllNetDrivers

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3403 · prototype

```
void UEngine::ShutdownAllNetDrivers()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359014)

<a id="sym-1293406"></a>

## UEngine::FindNamedNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3412 · prototype

```
UNetDriver * UEngine::FindNamedNetDriver(const UWorld * InWorld,FName NetDriverName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359016)

Комментарий исходника

```
Finds a UNetDriver based on its name.

@param NetDriverName The name associated with the driver to find.

@return A pointer to the UNetDriver that was found, or nullptr if it wasn't found.
```

<a id="sym-1293407"></a>

## UEngine::FindNamedNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3413 · prototype

```
UNetDriver * UEngine::FindNamedNetDriver(const UPendingNetGame * InPendingNetGame,FName NetDriverName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359017)

<a id="sym-1293408"></a>

## UEngine::GetNetMode

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3423 · prototype

```
ENetMode UEngine::GetNetMode(const UWorld * World) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359035)

Комментарий исходника

```
virtual ENetMode GetNetMode(FName NetDriverName = NAME_GameNetDriver) const;
```

<a id="sym-1293409"></a>

## UEngine::CreateNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3433 · prototype

```
UNetDriver * UEngine::CreateNetDriver(UWorld * InWorld,FName NetDriverDefinition)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359030)

Комментарий исходника

```
Creates a UNetDriver with an engine assigned name

@param InWorld the world context
@param NetDriverDefinition The name of the definition to use

@return new netdriver if successful, nullptr otherwise
```

<a id="sym-1293410"></a>

## UEngine::CreateNamedNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3444 · prototype

```
bool UEngine::CreateNamedNetDriver(UWorld * InWorld,FName NetDriverName,FName NetDriverDefinition)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359031)

Комментарий исходника

```
Creates a UNetDriver and associates a name with it.

@param InWorld the world context
@param NetDriverName The name to associate with the driver.
@param NetDriverDefinition The name of the definition to use

@return True if the driver was created successfully, false if there was an error.
```

<a id="sym-1293411"></a>

## UEngine::CreateNamedNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3455 · prototype

```
bool UEngine::CreateNamedNetDriver(UPendingNetGame * PendingNetGame,FName NetDriverName,FName NetDriverDefinition)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359032)

Комментарий исходника

```
Creates a UNetDriver and associates a name with it.

@param PendingNetGame the pending net game context
@param NetDriverName The name to associate with the driver.
@param NetDriverDefinition The name of the definition to use

@return True if the driver was created successfully, false if there was an error.
```

<a id="sym-1293412"></a>

## UEngine::DestroyNamedNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3462 · prototype

```
void UEngine::DestroyNamedNetDriver(UWorld * InWorld,FName NetDriverName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359033)

Комментарий исходника

```
Destroys a UNetDriver based on its name.

@param NetDriverName The name associated with the driver to destroy.
```

<a id="sym-1293413"></a>

## UEngine::DestroyNamedNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3463 · prototype

```
void UEngine::DestroyNamedNetDriver(UPendingNetGame * PendingNetGame,FName NetDriverName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359034)

<a id="sym-1293414"></a>

## UEngine::NetworkRemapPath

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3465 · function

```
bool UEngine::NetworkRemapPath(UNetConnection * Connection,FString & Str,bool bReading=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3465–3465

```
3465 Возвращает false
```

<a id="sym-1293415"></a>

## UEngine::NetworkRemapPath

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3466 · function

```
bool UEngine::NetworkRemapPath(UPendingNetGame * PendingNetGame,FString & Str,bool bReading=true)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3466–3466

```
3466 Возвращает false
```

<a id="sym-1293416"></a>

## UEngine::HandleOpenCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3468 · prototype

```
bool UEngine::HandleOpenCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359043)

<a id="sym-1293417"></a>

## UEngine::HandleTravelCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3470 · prototype

```
bool UEngine::HandleTravelCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359046)

<a id="sym-1293418"></a>

## UEngine::HandleStreamMapCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3472 · prototype

```
bool UEngine::HandleStreamMapCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359047)

<a id="sym-1293419"></a>

## UEngine::HandleServerTravelCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3475 · prototype

```
bool UEngine::HandleServerTravelCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359048)

<a id="sym-1293420"></a>

## UEngine::HandleDisconnectCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3478 · prototype

```
bool UEngine::HandleDisconnectCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359049)

<a id="sym-1293421"></a>

## UEngine::HandleReconnectCommand

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3480 · prototype

```
bool UEngine::HandleReconnectCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359051)

<a id="sym-1293422"></a>

## UEngine::HandleDisconnect

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3490 · prototype

```
void UEngine::HandleDisconnect(UWorld * InWorld,UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359050)

Комментарий исходника

```
The proper way to disconnect a given World and NetDriver. Travels world if necessary, cleans up pending connects if necessary.

@param InWorld	The world being disconnected (might be nullptr in case of pending net dupl)
@param NetDriver The net driver being disconnect (will be InWorld's net driver if there is a world)
```

<a id="sym-1293423"></a>

## UEngine::MakeSureMapNameIsValid

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3498 · prototype

```
bool UEngine::MakeSureMapNameIsValid(FString & InOutMapName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359052)

Комментарий исходника

```
Makes sure map name is a long package name.

@param InOutMapName Map name. In non-final builds code will attempt to convert to long package name if short name is provided.
@param true if the map name was valid, false otherwise.
```

<a id="sym-1293424"></a>

## UEngine::SetClientTravel

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3500 · prototype

```
void UEngine::SetClientTravel(UWorld * InWorld,const TCHAR * NextURL,ETravelType InTravelType)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359053)

<a id="sym-1293425"></a>

## UEngine::SetClientTravel

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3502 · prototype

```
void UEngine::SetClientTravel(UPendingNetGame * PendingNetGame,const TCHAR * NextURL,ETravelType InTravelType)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359054)

<a id="sym-1293426"></a>

## UEngine::SetClientTravelFromPendingGameNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3504 · prototype

```
void UEngine::SetClientTravelFromPendingGameNetDriver(UNetDriver * PendingGameNetDriverGame,const TCHAR * NextURL,ETravelType InTravelType)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359055)

<a id="sym-1293427"></a>

## UEngine::Browse

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3507 · prototype

```
EBrowseReturnVal::Type UEngine::Browse(FWorldContext & WorldContext,FURL URL,FString & Error)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359056)

Комментарий исходника

```
Browse to a specified URL, relative to the current one.
```

<a id="sym-1293428"></a>

## UEngine::TickWorldTravel

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3509 · prototype

```
void UEngine::TickWorldTravel(FWorldContext & WorldContext,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359064)

<a id="sym-1293429"></a>

## UEngine::BrowseToDefaultMap

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3511 · prototype

```
void UEngine::BrowseToDefaultMap(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359062)

<a id="sym-1293430"></a>

## UEngine::LoadMap

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3513 · prototype

```
bool UEngine::LoadMap(FWorldContext & WorldContext,FURL URL,class UPendingNetGame * Pending,FString & Error)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359065)

<a id="sym-1293431"></a>

## UEngine::RegisterViewport

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3516 · prototype

```
void UEngine::RegisterViewport(TSharedRef<FViewport> Viewport)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358912)

Комментарий исходника

```
Register a viewport to be drawn each frame.
```

<a id="sym-1293432"></a>

## UEngine::UnregisterViewport

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3519 · prototype

```
void UEngine::UnregisterViewport(TSharedRef<FViewport> Viewport)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358913)

Комментарий исходника

```
Unregister a viewport to stop drawing to it.
```

<a id="sym-1293433"></a>

## UEngine::RedrawViewports

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3525 · prototype

```
void UEngine::RedrawViewports(bool bShouldPresent=true)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358915)

Комментарий исходника

```
Redraws all viewports.
@param	bShouldPresent	Whether we want this frame to be presented
```

<a id="sym-1293434"></a>

## UEngine::TriggerStreamingDataRebuild

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3527 · function

```
void UEngine::TriggerStreamingDataRebuild()
```

AST · строки 3527–3527

```
3527 Пустое тело функции.
```

<a id="sym-1293435"></a>

## UEngine::BlockTillLevelStreamingCompleted

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3535 · prototype

```
void UEngine::BlockTillLevelStreamingCompleted(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359071)

Комментарий исходника

```
Updates level streaming state using active game players view and blocks until all sub-levels are loaded/ visible/ hidden
so further calls to UpdateLevelStreaming won't do any work unless state changes.

@param InWorld Target world
```

<a id="sym-1293436"></a>

## UEngine::CleanupPackagesToFullyLoad

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3549 · prototype

```
void UEngine::CleanupPackagesToFullyLoad(FWorldContext & Context,EFullyLoadPackageType FullyLoadType,const FString & Tag)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359072)

Комментарий исходника

```
Removes the PerMapPackages from the RootSet

@param FullyLoadType When to load the packages (based on map, GameMode, etc)
@param Tag Name of the map/game to cleanup packages for
```

<a id="sym-1293437"></a>

## UEngine::LoadMapRedrawViewports

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3554 · function

```
void UEngine::LoadMapRedrawViewports(void)
```

Передаёт управление RedrawViewports с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 3554–3557

```
3556 Вызывает RedrawViewports(false)
```

<a id="sym-1293438"></a>

## UEngine::ClearDebugDisplayProperties

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3559 · prototype

```
void UEngine::ClearDebugDisplayProperties()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359074)

<a id="sym-1293439"></a>

## UEngine::LoadPackagesFully

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3567 · prototype

```
void UEngine::LoadPackagesFully(UWorld * InWorld,EFullyLoadPackageType FullyLoadType,const FString & Tag)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359076)

Комментарий исходника

```
Loads the PerMapPackages for the given map, and adds them to the RootSet

@param FullyLoadType When to load the packages (based on map, GameMode, etc)
@param Tag Name of the map/game to load packages for
```

<a id="sym-1293440"></a>

## UEngine::UpdateTransitionType

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3569 · prototype

```
void UEngine::UpdateTransitionType(UWorld * CurrentWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359077)

<a id="sym-1293441"></a>

## UEngine::PendingNetGameFromWorld

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3571 · prototype

```
UPendingNetGame * UEngine::PendingNetGameFromWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359107)

<a id="sym-1293442"></a>

## UEngine::CancelAllPending

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3574 · prototype

```
void UEngine::CancelAllPending()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359061)

Комментарий исходника

```
Cancel pending level.
```

<a id="sym-1293443"></a>

## UEngine::CancelPending

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3576 · prototype

```
void UEngine::CancelPending(UWorld * InWorld,UPendingNetGame * NewPendingNetGame=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359060)

<a id="sym-1293444"></a>

## UEngine::WorldIsPIEInNewViewport

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3578 · prototype

```
bool UEngine::WorldIsPIEInNewViewport(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359059)

<a id="sym-1293445"></a>

## UEngine::GetWorldContextFromWorld

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3580 · prototype

```
FWorldContext * UEngine::GetWorldContextFromWorld(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359084)

<a id="sym-1293446"></a>

## UEngine::GetWorldContextFromGameViewport

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3581 · prototype

```
FWorldContext * UEngine::GetWorldContextFromGameViewport(const UGameViewportClient * InViewport)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359090)

<a id="sym-1293447"></a>

## UEngine::GetWorldContextFromPendingNetGame

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3582 · prototype

```
FWorldContext * UEngine::GetWorldContextFromPendingNetGame(const UPendingNetGame * InPendingNetGame)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359094)

<a id="sym-1293448"></a>

## UEngine::GetWorldContextFromPendingNetGameNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3583 · prototype

```
FWorldContext * UEngine::GetWorldContextFromPendingNetGameNetDriver(const UNetDriver * InPendingNetGame)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359098)

<a id="sym-1293449"></a>

## UEngine::GetWorldContextFromHandle

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3584 · prototype

```
FWorldContext * UEngine::GetWorldContextFromHandle(const FName WorldContextHandle)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359080)

<a id="sym-1293450"></a>

## UEngine::GetWorldContextFromPIEInstance

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3585 · prototype

```
FWorldContext * UEngine::GetWorldContextFromPIEInstance(const int32 PIEInstance)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359102)

<a id="sym-1293451"></a>

## UEngine::GetWorldContextFromWorld

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3587 · prototype

```
const FWorldContext * UEngine::GetWorldContextFromWorld(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359085)

<a id="sym-1293452"></a>

## UEngine::GetWorldContextFromGameViewport

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3588 · prototype

```
const FWorldContext * UEngine::GetWorldContextFromGameViewport(const UGameViewportClient * InViewport) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359091)

<a id="sym-1293453"></a>

## UEngine::GetWorldContextFromPendingNetGame

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3589 · prototype

```
const FWorldContext * UEngine::GetWorldContextFromPendingNetGame(const UPendingNetGame * InPendingNetGame) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359095)

<a id="sym-1293454"></a>

## UEngine::GetWorldContextFromPendingNetGameNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3590 · prototype

```
const FWorldContext * UEngine::GetWorldContextFromPendingNetGameNetDriver(const UNetDriver * InPendingNetGame) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359099)

<a id="sym-1293455"></a>

## UEngine::GetWorldContextFromHandle

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3591 · prototype

```
const FWorldContext * UEngine::GetWorldContextFromHandle(const FName WorldContextHandle) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359081)

<a id="sym-1293456"></a>

## UEngine::GetWorldContextFromPIEInstance

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3592 · prototype

```
const FWorldContext * UEngine::GetWorldContextFromPIEInstance(const int32 PIEInstance) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359103)

<a id="sym-1293457"></a>

## UEngine::GetWorldContextFromWorldChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3594 · prototype

```
FWorldContext & UEngine::GetWorldContextFromWorldChecked(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359086)

<a id="sym-1293458"></a>

## UEngine::GetWorldContextFromGameViewportChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3595 · prototype

```
FWorldContext & UEngine::GetWorldContextFromGameViewportChecked(const UGameViewportClient * InViewport)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359092)

<a id="sym-1293459"></a>

## UEngine::GetWorldContextFromPendingNetGameChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3596 · prototype

```
FWorldContext & UEngine::GetWorldContextFromPendingNetGameChecked(const UPendingNetGame * InPendingNetGame)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359096)

<a id="sym-1293460"></a>

## UEngine::GetWorldContextFromPendingNetGameNetDriverChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3597 · prototype

```
FWorldContext & UEngine::GetWorldContextFromPendingNetGameNetDriverChecked(const UNetDriver * InPendingNetGame)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359100)

<a id="sym-1293461"></a>

## UEngine::GetWorldContextFromHandleChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3598 · prototype

```
FWorldContext & UEngine::GetWorldContextFromHandleChecked(const FName WorldContextHandle)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359082)

<a id="sym-1293462"></a>

## UEngine::GetWorldContextFromPIEInstanceChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3599 · prototype

```
FWorldContext & UEngine::GetWorldContextFromPIEInstanceChecked(const int32 PIEInstance)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359104)

<a id="sym-1293463"></a>

## UEngine::GetWorldContextFromWorldChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3601 · prototype

```
const FWorldContext & UEngine::GetWorldContextFromWorldChecked(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359087)

<a id="sym-1293464"></a>

## UEngine::GetWorldContextFromGameViewportChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3602 · prototype

```
const FWorldContext & UEngine::GetWorldContextFromGameViewportChecked(const UGameViewportClient * InViewport) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359093)

<a id="sym-1293465"></a>

## UEngine::GetWorldContextFromPendingNetGameChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3603 · prototype

```
const FWorldContext & UEngine::GetWorldContextFromPendingNetGameChecked(const UPendingNetGame * InPendingNetGame) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359097)

<a id="sym-1293466"></a>

## UEngine::GetWorldContextFromPendingNetGameNetDriverChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3604 · prototype

```
const FWorldContext & UEngine::GetWorldContextFromPendingNetGameNetDriverChecked(const UNetDriver * InPendingNetGame) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359101)

<a id="sym-1293467"></a>

## UEngine::GetWorldContextFromHandleChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3605 · prototype

```
const FWorldContext & UEngine::GetWorldContextFromHandleChecked(const FName WorldContextHandle) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359083)

<a id="sym-1293468"></a>

## UEngine::GetWorldContextFromPIEInstanceChecked

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3606 · prototype

```
const FWorldContext & UEngine::GetWorldContextFromPIEInstanceChecked(const int32 PIEInstance) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359105)

<a id="sym-1293469"></a>

## UEngine::GetWorldContexts

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3608 · function

```
const TIndirectArray<FWorldContext> & UEngine::GetWorldContexts() const
```

Границы Ctags · строки 3608–3608

```
3608 Возвращает WorldList
```

<a id="sym-1293470"></a>

## UEngine::GetCurrentPlayWorld

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3617 · prototype

```
UWorld * UEngine::GetCurrentPlayWorld(UWorld * PossiblePlayWorld=nullptr) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359106)

Комментарий исходника

```
Tries to find the currently active primary Game or Play in Editor world, returning null if it is ambiguous.
This should only be called if you do not have a reliable world context object to use.

@param PossiblePlayWorld If set, this will be checked first and returned if valid. If this is not the active play world, null will be returned due to ambiguity
@return either nullptr or a World that is guaranteed to be of type Game or PIE
```

<a id="sym-1293471"></a>

## UEngine::CheckAndHandleStaleWorldObjectReferences

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3624 · prototype

```
void UEngine::CheckAndHandleStaleWorldObjectReferences(FWorldContext * InWorldContext=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359111)

Комментарий исходника

```
Finds any World(s) and related objects that are still referenced after being destroyed by ::LoadMap and logs which objects are holding the references.
May rename packages for the dangling objects to allow the world to be reloaded without conflicting with the existing one.
@param InWorldContext The optional world context for which we want to check references to additional "must-destroy" objects.
```

<a id="sym-1293472"></a>

## UEngine::CreateNewWorldContext

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3626 · prototype

```
FWorldContext & UEngine::CreateNewWorldContext(EWorldType::Type WorldType)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359078)

<a id="sym-1293473"></a>

## UEngine::DestroyWorldContext

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3628 · prototype

```
void UEngine::DestroyWorldContext(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359108)

<a id="sym-1293474"></a>

## UEngine::DECLARE_EVENT_OneParam

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3631 · prototype

```
UEngine::DECLARE_EVENT_OneParam(UEngine,FWorldContextDestroyedEvent,FWorldContext &)
```

Явное объявление · строки 3631–3631

```
Объявляет событие. Аргументы объявления — (UEngine,FWorldContextDestroyedEvent,FWorldContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1293475"></a>

## UEngine::OnWorldContextDestroyed

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3634 · function

```
FWorldContextDestroyedEvent & UEngine::OnWorldContextDestroyed()
```

Границы Ctags · строки 3634–3634

```
3634 Возвращает WorldContextDestroyedEvent
```

<a id="sym-1293476"></a>

## UEngine::GetGlobalFunctionCallspace

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3648 · prototype

```
int32 UEngine::GetGlobalFunctionCallspace(UFunction * Function,UObject * FunctionTarget,FFrame * Stack)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359173)

Комментарий исходника

```
Called from GetFunctionCallspace on specific objects to check for authority/cosmetic function tags using global state

@param	Function		Function to check for network mode flags like AuthorityOnly, cannot be null
@param	FunctionTarget	Object this function will be called on, if not null this may be used to determine context
@param	Stack			Function call stack, if not null this may be used to determine context
```

<a id="sym-1293477"></a>

## UEngine::ShouldAbsorbAuthorityOnlyEvent

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3654 · prototype

```
bool UEngine::ShouldAbsorbAuthorityOnlyEvent()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359174)

Комментарий исходника

```
Returns true if the global context is client-only and authority only events should always be ignored. 
This will return false if it is unknown, use GetCurrentPlayWorld if you have a possible world.
```

<a id="sym-1293478"></a>

## UEngine::ShouldAbsorbCosmeticOnlyEvent

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3660 · prototype

```
bool UEngine::ShouldAbsorbCosmeticOnlyEvent()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359175)

Комментарий исходника

```
Returns true if the global context is dedicated server and cosmetic only events should always be ignored. 
This will return false if it is unknown, use GetCurrentPlayWorld if you have a possible world.
```

<a id="sym-1293479"></a>

## UEngine::GameViewportForWorld

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3662 · prototype

```
UGameViewportClient * UEngine::GameViewportForWorld(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359088)

<a id="sym-1293480"></a>

## UEngine::AreEditorAnalyticsEnabled

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3665 · function

```
bool UEngine::AreEditorAnalyticsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3665–3665

```
3665 Возвращает false
```

<a id="sym-1293481"></a>

## UEngine::CreateStartupAnalyticsAttributes

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3666 · function

```
void UEngine::CreateStartupAnalyticsAttributes(TArray<struct FAnalyticsEventAttribute> & StartSessionAttributes) const
```

AST · строки 3666–3666

```
3666 Пустое тело функции.
```

<a id="sym-1293482"></a>

## UEngine::IsAutosaving

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3669 · function

```
bool UEngine::IsAutosaving(const EPackageAutoSaveType AutoSaveType=EPackageAutoSaveType::Transient) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3669–3669

```
3669 Возвращает false
```

<a id="sym-1293483"></a>

## UEngine::ShouldDoAsyncEndOfFrameTasks

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3671 · function

```
bool UEngine::ShouldDoAsyncEndOfFrameTasks() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3671–3671

```
3671 Возвращает false
```

<a id="sym-1293484"></a>

## UEngine::IsVanillaProduct

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3673 · function

```
bool UEngine::IsVanillaProduct() const
```

AST · строки 3673–3673

```
3673 Возвращает bIsVanillaProduct
```

<a id="sym-1293485"></a>

## UEngine::SetIsVanillaProduct

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3676 · prototype

```
void UEngine::SetIsVanillaProduct(bool bInIsVanillaProduct)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359089)

<a id="sym-1293486"></a>

## UEngine::CancelPending

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3702 · prototype

```
void UEngine::CancelPending(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359058)

<a id="sym-1293487"></a>

## UEngine::CancelPending

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3704 · prototype

```
void UEngine::CancelPending(UNetDriver * PendingNetGameDriver)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359057)

<a id="sym-1293488"></a>

## UEngine::MovePendingLevel

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3706 · prototype

```
void UEngine::MovePendingLevel(FWorldContext & Context)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359075)

<a id="sym-1293489"></a>

## UEngine::ShouldShutdownWorldNetDriver

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3711 · function

```
bool UEngine::ShouldShutdownWorldNetDriver()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 3711–3714

```
3713 Возвращает true
```

<a id="sym-1293490"></a>

## UEngine::WorldHasValidContext

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3716 · prototype

```
bool UEngine::WorldHasValidContext(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359109)

<a id="sym-1293491"></a>

## UEngine::HandleBrowseToDefaultMapFailure

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3723 · prototype

```
void UEngine::HandleBrowseToDefaultMapFailure(FWorldContext & Context,const FString & TextURL,const FString & Error)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359063)

Комментарий исходника

```
Attempts to gracefully handle a failure to travel to the default map.

@param Error the error string result from the LoadMap call that attempted to load the default map.
```

<a id="sym-1293492"></a>

## UEngine::IsWorldDuplicate

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3729 · prototype

```
bool UEngine::IsWorldDuplicate(const UWorld * const InWorld)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359110)

Комментарий исходника

```
Helper function that returns true if InWorld is the outer of a level in a collection of type DynamicDuplicatedLevels.
For internal engine use.
```

<a id="sym-1293493"></a>

## UEngine::CommitMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3742 · prototype

```
bool UEngine::CommitMapChange(FWorldContext & Context)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359120)

Комментарий исходника

```
Finalizes the pending map change that was being kicked off by PrepareMapChange.

@param InCurrentWorld	the world context
@return	true if successful, false if there were errors (use GetMapChangeFailureDescription 
		for error description)
```

<a id="sym-1293494"></a>

## UEngine::IsReadyForMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3749 · prototype

```
bool UEngine::IsReadyForMapChange(FWorldContext & Context)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359116)

Комментарий исходника

```
Returns whether the prepared map change is ready for commit having called.

@return true if we're ready to commit the map change, false otherwise
```

<a id="sym-1293495"></a>

## UEngine::IsPreparingMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3756 · prototype

```
bool UEngine::IsPreparingMapChange(FWorldContext & Context)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359115)

Комментарий исходника

```
Returns whether we are currently preparing for a map change or not.

@return true if we are preparing for a map change, false otherwise
```

<a id="sym-1293496"></a>

## UEngine::PrepareMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3768 · prototype

```
bool UEngine::PrepareMapChange(FWorldContext & WorldContext,const TArray<FName> & LevelNames)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359113)

Комментарий исходника

```
Prepares the engine for a map change by pre-loading level packages in the background.

@param	LevelNames	Array of levels to load in the background; the first level in this
					list is assumed to be the new "persistent" one.

@return	true if all packages were in the package file cache and the operation succeeded,
		false otherwise. false as a return value also indicates that the code has given
		up.
```

<a id="sym-1293497"></a>

## UEngine::GetMapChangeFailureDescription

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3775 · prototype

```
FString UEngine::GetMapChangeFailureDescription(FWorldContext & Context)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359114)

Комментарий исходника

```
Returns the failure description in case of a failed map change request.

@return	Human readable failure description in case of failure, empty string otherwise
```

<a id="sym-1293498"></a>

## UEngine::ConditionalCommitMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3778 · prototype

```
void UEngine::ConditionalCommitMapChange(FWorldContext & WorldContext)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359117)

Комментарий исходника

```
Commit map change if requested and map change is pending. Called every frame.
```

<a id="sym-1293499"></a>

## UEngine::CancelPendingMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3781 · prototype

```
void UEngine::CancelPendingMapChange(FWorldContext & Context)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359073)

Комментарий исходника

```
Cancels pending map change.
```

<a id="sym-1293500"></a>

## UEngine::CommitMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3787 · function

```
bool UEngine::CommitMapChange(UWorld * InWorld)
```

AST · строки 3787–3787

```
3787 Возвращает CommitMapChange(GetWorldContextFromWorldChecked(InWorld))
```

<a id="sym-1293501"></a>

## UEngine::IsReadyForMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3788 · function

```
bool UEngine::IsReadyForMapChange(UWorld * InWorld)
```

AST · строки 3788–3788

```
3788 Возвращает IsReadyForMapChange(GetWorldContextFromWorldChecked(InWorld))
```

<a id="sym-1293502"></a>

## UEngine::IsPreparingMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3789 · function

```
bool UEngine::IsPreparingMapChange(UWorld * InWorld)
```

AST · строки 3789–3789

```
3789 Возвращает IsPreparingMapChange(GetWorldContextFromWorldChecked(InWorld))
```

<a id="sym-1293503"></a>

## UEngine::PrepareMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3790 · function

```
bool UEngine::PrepareMapChange(UWorld * InWorld,const TArray<FName> & LevelNames)
```

AST · строки 3790–3790

```
3790 Возвращает PrepareMapChange(GetWorldContextFromWorldChecked(InWorld), LevelNames)
```

<a id="sym-1293504"></a>

## UEngine::ConditionalCommitMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3791 · function

```
void UEngine::ConditionalCommitMapChange(UWorld * InWorld)
```

AST · строки 3791–3791

```
3791 Возвращает ConditionalCommitMapChange(GetWorldContextFromWorldChecked(InWorld))
```

<a id="sym-1293505"></a>

## UEngine::GetMapChangeFailureDescription

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3793 · function

```
FString UEngine::GetMapChangeFailureDescription(UWorld * InWorld)
```

AST · строки 3793–3793

```
3793 Возвращает GetMapChangeFailureDescription(GetWorldContextFromWorldChecked(InWorld))
```

<a id="sym-1293506"></a>

## UEngine::CancelPendingMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3796 · function

```
void UEngine::CancelPendingMapChange(UWorld * InWorld)
```

AST · строки 3796–3796

```
3796 Возвращает CancelPendingMapChange(GetWorldContextFromWorldChecked(InWorld))
```

<a id="sym-1293507"></a>

## UEngine::AddNewPendingStreamingLevel

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3798 · prototype

```
void UEngine::AddNewPendingStreamingLevel(UWorld * InWorld,FName PackageName,bool bNewShouldBeLoaded,bool bNewShouldBeVisible,int32 LODIndex)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359122)

<a id="sym-1293508"></a>

## UEngine::ShouldCommitPendingMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3800 · prototype

```
bool UEngine::ShouldCommitPendingMapChange(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359123)

<a id="sym-1293509"></a>

## UEngine::SetShouldCommitPendingMapChange

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3801 · prototype

```
void UEngine::SetShouldCommitPendingMapChange(UWorld * InWorld,bool NewShouldCommitPendingMapChange)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359124)

<a id="sym-1293510"></a>

## UEngine::SeamlessTravelHandlerForWorld

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3803 · prototype

```
FSeamlessTravelHandler & UEngine::SeamlessTravelHandlerForWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359125)

<a id="sym-1293511"></a>

## UEngine::LastURLFromWorld

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3805 · prototype

```
FURL & UEngine::LastURLFromWorld(UWorld * World)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359126)

<a id="sym-1293512"></a>

## UEngine::GetGameUserSettings

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3810 · prototype

```
const UGameUserSettings * UEngine::GetGameUserSettings() const
```

[Разбор связанной реализации](symbols-1360.md#sym-1359128)

Комментарий исходника

```
Returns the global instance of the game user settings class.
```

<a id="sym-1293513"></a>

## UEngine::GetGameUserSettings

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3811 · prototype

```
UGameUserSettings * UEngine::GetGameUserSettings()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359129)

<a id="sym-1293514"></a>

## UEngine::CreateGameUserSettings

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3814 · prototype

```
void UEngine::CreateGameUserSettings()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359127)

<a id="sym-1293515"></a>

## UEngine::HandleNetworkFailure_NotifyGameInstance

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3817 · prototype

```
void UEngine::HandleNetworkFailure_NotifyGameInstance(UWorld * World,UNetDriver * NetDriver,ENetworkFailure::Type FailureType)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359040)

Комментарий исходника

```
Allows subclasses to pass the failure to a UGameInstance if possible (mainly for blueprints)
```

<a id="sym-1293516"></a>

## UEngine::HandleTravelFailure_NotifyGameInstance

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3820 · prototype

```
void UEngine::HandleTravelFailure_NotifyGameInstance(UWorld * World,ETravelFailure::Type FailureType)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359041)

Комментарий исходника

```
Allows subclasses to pass the failure to a UGameInstance if possible (mainly for blueprints)
```

<a id="sym-1293517"></a>

## UEngine::BeginTransaction

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3825 · function

```
int32 UEngine::BeginTransaction(const TCHAR * TransactionContext,const FText & Description,UObject * PrimaryObject)
```

AST · строки 3825–3825

```
3825 Возвращает INDEX_NONE
```

<a id="sym-1293518"></a>

## UEngine::EndTransaction

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3826 · function

```
int32 UEngine::EndTransaction()
```

AST · строки 3826–3826

```
3826 Возвращает INDEX_NONE
```

<a id="sym-1293519"></a>

## UEngine::CanTransact

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3827 · function

```
bool UEngine::CanTransact()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3827–3827

```
3827 Возвращает false
```

<a id="sym-1293520"></a>

## UEngine::CancelTransaction

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3828 · function

```
void UEngine::CancelTransaction(int32 Index)
```

AST · строки 3828–3828

```
3828 Пустое тело функции.
```

<a id="sym-1293521"></a>

## UEngine::GetEngineSubsystemBase

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3835 · function

```
UEngineSubsystem * UEngine::GetEngineSubsystemBase(TSubclassOf<UEngineSubsystem> SubsystemClass) const
```

AST с фрагментами · строки 3835–3841

```
3837 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS checkSlow(IsThisNotNull(this, "UEngine::GetEditorSubsystemBase"));
3839 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return EngineSubsystemCollection.GetSubsystem<UEngineSubsystem>(SubsystemClass);
```

<a id="sym-1293522"></a>

## UEngine::GetEngineSubsystem

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3847 · function

```
TSubsystemClass * UEngine::GetEngineSubsystem() const
```

AST с фрагментами · строки 3847–3853

```
3849 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS checkSlow(IsThisNotNull(this, "UEngine::GetEditorSubsystem"));
3851 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return EngineSubsystemCollection.GetSubsystem<TSubsystemClass>(TSubsystemClass::StaticClass());
```

<a id="sym-1293523"></a>

## UEngine::GetEngineSubsystemArrayCopy

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3859 · function

```
TArray<TSubsystemClass * > UEngine::GetEngineSubsystemArrayCopy() const
```

AST · строки 3859–3862

```
3861 Возвращает EngineSubsystemCollection.GetSubsystemArrayCopy<TSubsystemClass>(TSubsystemClass::StaticClass())
```

<a id="sym-1293524"></a>

## UEngine::ForEachEngineSubsystem

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3868 · function

```
void UEngine::ForEachEngineSubsystem(TFunctionRef<void (TSubsystemClass *)> Operation) const
```

AST · строки 3868–3874

```
3870 Операция — static_assert(TIsDerivedFrom<TSubsystemClass, UEngineSubsystem>::IsDerived, "TSubsystemClass must be derived from UEngineSubsystem");
3871 Возвращает EngineSubsystemCollection.ForEachSubsystem([Operation=MoveTemp(Operation)](UEngineSubsystem* Subsystem){ Operation(CastChecked<TSubsystemClass>(Subsystem)); }, TSubsystemClass::StaticClass())
```

<a id="sym-1293525"></a>

## UEngine::ForEachEngineSubsystem::__anon71e8ee0b0102

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3871 · function

```
UEngine::ForEachEngineSubsystem::__anon71e8ee0b0102(UEngineSubsystem* Subsystem)
```

Лямбда AST · строки 3871–3873

```
3871 Захват лямбды — [Operation=MoveTemp(Operation)]
3872 Вызывает Operation(CastChecked<TSubsystemClass>(Subsystem))
```

<a id="sym-1293526"></a>

## UEngine::DECLARE_EVENT_ThreeParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3887 · prototype

```
UEngine::DECLARE_EVENT_ThreeParams(UEngine,FOnNewStatRegistered,const FName &,const FName &,const FText &)
```

Явное объявление · строки 3887–3887

```
Объявляет событие. Аргументы объявления — (UEngine,FOnNewStatRegistered,const FName &,const FName &,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1293527"></a>

## UEngine::ExecEngineStat

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3897 · prototype

```
void UEngine::ExecEngineStat(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359181)

Комментарий исходника

```
Wrapper for firing a simple stat exec.

@param World	The world to apply the exec to.
@param ViewportClient The viewport to apply the exec to.
@param InName The exec string.
```

<a id="sym-1293528"></a>

## UEngine::IsEngineStat

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3905 · prototype

```
bool UEngine::IsEngineStat(const FString & InName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359182)

Комментарий исходника

```
Check to see if the specified stat name is a simple stat.

@param InName The name of the stat we're checking.
@returns true if the stat is a registered simple stat.
```

<a id="sym-1293529"></a>

## UEngine::SetEngineStat

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3915 · prototype

```
void UEngine::SetEngineStat(UWorld * World,FCommonViewportClient * ViewportClient,const FString & InName,const bool bShow)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359183)

Комментарий исходника

```
Set the state of the specified stat.

@param World	The world to apply the exec to.
@param ViewportClient The viewport to apply the exec to.
@param InName The stat name.
@param bShow The state we would like the stat to be in.
```

<a id="sym-1293530"></a>

## UEngine::SetEngineStats

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3925 · prototype

```
void UEngine::SetEngineStats(UWorld * World,FCommonViewportClient * ViewportClient,const TArray<FString> & InNames,const bool bShow)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359184)

Комментарий исходника

```
Set the state of the specified stats (note: array processed in reverse order when !bShow).

@param World	The world to apply the exec to.
@param ViewportClient The viewport to apply the exec to.
@param InNames The stat names.
@param bShow The state we would like the stat to be in.
```

<a id="sym-1293531"></a>

## UEngine::RenderEngineStats

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3940 · prototype

```
void UEngine::RenderEngineStats(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 LHSX,int32 & InOutLHSY,int32 RHSX,int32 & InOutRHSY,const FVector * ViewLocation,const FRotator * ViewRotation)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359185)

Комментарий исходника

```
Function to render all the simple stats

@param World	The world being drawn to.
@param ViewportClient The viewport being drawn to.
@param Canvas The canvas to use when drawing.
@param LHSX The left hand side X position to start drawing from.
@param InOutLHSY The left hand side Y position to start drawing from.
@param RHSX The right hand side X position to start drawing from.
@param InOutRHSY The right hand side Y position to start drawing from.
@param ViewLocation The world space view location.
@param ViewRotation The world space view rotation.
```

<a id="sym-1293532"></a>

## UEngine::RenderNamedEventsEnabled

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3950 · prototype

```
int32 UEngine::RenderNamedEventsEnabled(FCanvas * Canvas,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359198)

Комментарий исходника

```
Function to render text indicating whether named events are enabled.

@param Canvas The canvas to use when drawing.
@param X The X position to start drawing from.
@param Y The Y position to start drawing from.
@return The ending Y position to continue rendering stats at.
```

<a id="sym-1293533"></a>

## UEngine::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3960 · prototype

```
UEngine::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FEngineStatToggle,UWorld *,FCommonViewportClient *,const TCHAR *)
```

Явное объявление · строки 3960–3960

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FEngineStatToggle,UWorld *,FCommonViewportClient *,const TCHAR *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1293534"></a>

## UEngine::RemoveEngineStat

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 3980 · prototype

```
void UEngine::RemoveEngineStat(const FName & InCommandName)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359187)

<a id="sym-1293535"></a>

## UEngine::FEngineStatFuncs::FEngineStatFuncs

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4010 · function

```
UEngine::FEngineStatFuncs::FEngineStatFuncs(const FName & InCommandName,const FName & InCategoryName,const FText & InDescriptionString,FEngineStatRender InRenderFunc,FEngineStatToggle InToggleFunc,const bool bInIsRHS=false)
```

AST · строки 4010–4020

```
4011 Инициализирует — : CommandName(InCommandName) , CommandNameString(InCommandName.ToString()) , CategoryName(InCategoryName) , DescriptionString(InDescriptionString) , RenderFunc(InRenderFunc) , ToggleFunc(InToggleFunc) , bIsRHS(bInIsRHS)
4019 Вызывает CommandNameString.RemoveFromStart(TEXT("STAT_"))
```

<a id="sym-1293536"></a>

## UEngine::ToggleStatFPS

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4040 · prototype

```
bool UEngine::ToggleStatFPS(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359191)

Комментарий исходника

```
Functions for performing other actions when the stat is toggled, should only be used when registering with EngineStats.

@param World	The world being drawn to.
@param ViewportClient The viewport being drawn to.
@param Stream The remaining characters from the Exec call (optional).
```

<a id="sym-1293537"></a>

## UEngine::ToggleStatDetailed

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4041 · prototype

```
bool UEngine::ToggleStatDetailed(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359190)

<a id="sym-1293538"></a>

## UEngine::ToggleStatHitches

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4042 · prototype

```
bool UEngine::ToggleStatHitches(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359193)

<a id="sym-1293539"></a>

## UEngine::ToggleStatNamedEvents

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4043 · prototype

```
bool UEngine::ToggleStatNamedEvents(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359196)

<a id="sym-1293540"></a>

## UEngine::ToggleStatVerboseNamedEvents

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4044 · prototype

```
bool UEngine::ToggleStatVerboseNamedEvents(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359197)

<a id="sym-1293541"></a>

## UEngine::ToggleStatUnit

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4045 · prototype

```
bool UEngine::ToggleStatUnit(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359202)

<a id="sym-1293542"></a>

## UEngine::ToggleStatThermals

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4046 · prototype

```
bool UEngine::ToggleStatThermals(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359204)

<a id="sym-1293543"></a>

## UEngine::PostStatSoundModulatorHelp

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4048 · prototype

```
bool UEngine::PostStatSoundModulatorHelp(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293544"></a>

## UEngine::ToggleStatUnitCriticalPath

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4049 · prototype

```
bool UEngine::ToggleStatUnitCriticalPath(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359207)

<a id="sym-1293545"></a>

## UEngine::ToggleStatUnitMax

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4050 · prototype

```
bool UEngine::ToggleStatUnitMax(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359208)

<a id="sym-1293546"></a>

## UEngine::ToggleStatUnitGraph

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4051 · prototype

```
bool UEngine::ToggleStatUnitGraph(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359209)

<a id="sym-1293547"></a>

## UEngine::ToggleStatUnitTime

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4052 · prototype

```
bool UEngine::ToggleStatUnitTime(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359210)

<a id="sym-1293548"></a>

## UEngine::ToggleStatRaw

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4053 · prototype

```
bool UEngine::ToggleStatRaw(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359211)

<a id="sym-1293549"></a>

## UEngine::ToggleStatParticlePerf

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4054 · prototype

```
bool UEngine::ToggleStatParticlePerf(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359236)

<a id="sym-1293550"></a>

## UEngine::ToggleStatTSR

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4055 · prototype

```
bool UEngine::ToggleStatTSR(UWorld * World,FCommonViewportClient * ViewportClient,const TCHAR * Stream=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359212)

<a id="sym-1293551"></a>

## UEngine::RenderStatVersion

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4070 · prototype

```
int32 UEngine::RenderStatVersion(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359189)

<a id="sym-1293552"></a>

## UEngine::RenderStatFPS

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4072 · prototype

```
int32 UEngine::RenderStatFPS(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359192)

<a id="sym-1293553"></a>

## UEngine::RenderStatHitches

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4073 · prototype

```
int32 UEngine::RenderStatHitches(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359194)

<a id="sym-1293554"></a>

## UEngine::RenderStatSummary

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4074 · prototype

```
int32 UEngine::RenderStatSummary(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359195)

<a id="sym-1293555"></a>

## UEngine::RenderStatColorList

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4075 · prototype

```
int32 UEngine::RenderStatColorList(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359199)

<a id="sym-1293556"></a>

## UEngine::RenderStatLevels

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4076 · prototype

```
int32 UEngine::RenderStatLevels(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359200)

<a id="sym-1293557"></a>

## UEngine::RenderStatLevelMap

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4077 · prototype

```
int32 UEngine::RenderStatLevelMap(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359201)

<a id="sym-1293558"></a>

## UEngine::RenderStatUnit

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4078 · prototype

```
int32 UEngine::RenderStatUnit(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359203)

<a id="sym-1293559"></a>

## UEngine::RenderStatThermals

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4079 · prototype

```
int32 UEngine::RenderStatThermals(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359205)

<a id="sym-1293560"></a>

## UEngine::RenderStatDrawCount

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4080 · prototype

```
int32 UEngine::RenderStatDrawCount(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359206)

<a id="sym-1293561"></a>

## UEngine::RenderStatSoundReverb

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4082 · prototype

```
int32 UEngine::RenderStatSoundReverb(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293562"></a>

## UEngine::RenderStatSoundMixes

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4083 · prototype

```
int32 UEngine::RenderStatSoundMixes(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293563"></a>

## UEngine::RenderStatSoundModulators

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4084 · prototype

```
int32 UEngine::RenderStatSoundModulators(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293564"></a>

## UEngine::RenderStatSoundWaves

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4085 · prototype

```
int32 UEngine::RenderStatSoundWaves(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293565"></a>

## UEngine::RenderStatAudioStreaming

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4086 · prototype

```
int32 UEngine::RenderStatAudioStreaming(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293566"></a>

## UEngine::RenderStatSoundCues

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4087 · prototype

```
int32 UEngine::RenderStatSoundCues(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293567"></a>

## UEngine::RenderStatSounds

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4088 · prototype

```
int32 UEngine::RenderStatSounds(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293568"></a>

## UEngine::RenderStatParticlePerf

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4089 · prototype

```
int32 UEngine::RenderStatParticlePerf(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359237)

<a id="sym-1293569"></a>

## UEngine::RenderStatAI

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4091 · prototype

```
int32 UEngine::RenderStatAI(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359232)

<a id="sym-1293570"></a>

## UEngine::RenderStatTimecode

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4092 · prototype

```
int32 UEngine::RenderStatTimecode(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359233)

<a id="sym-1293571"></a>

## UEngine::RenderStatFrameCounter

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4093 · prototype

```
int32 UEngine::RenderStatFrameCounter(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359234)

<a id="sym-1293572"></a>

## UEngine::RenderStatSlateBatches

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4095 · prototype

```
int32 UEngine::RenderStatSlateBatches(UWorld * World,FViewport * Viewport,FCanvas * Canvas,int32 X,int32 Y,const FVector * ViewLocation=nullptr,const FRotator * ViewRotation=nullptr)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359235)

<a id="sym-1293573"></a>

## UEngine::SetPriorityAndAffinityOnGameThread

Source/Runtime/Engine/Classes/Engine/Engine.h, строка 4102 · prototype

```
void UEngine::SetPriorityAndAffinityOnGameThread()
```

[Разбор связанной реализации](symbols-1360.md#sym-1359228)

Комментарий исходника

```
Set priority and affinity on game thread either from ini file or from FPlatformAffinity::GetGameThreadPriority()
```

<a id="sym-1293574"></a>

## FTickPrerequisite::FTickPrerequisite

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 131 · function

```
FTickPrerequisite::FTickPrerequisite()
```

AST · строки 131–134

```
132 Инициализирует — : PrerequisiteTickFunction(nullptr)
133 Пустое тело функции.
```

<a id="sym-1293575"></a>

## FTickPrerequisite::FTickPrerequisite

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 141 · function

```
FTickPrerequisite::FTickPrerequisite(UObject * TargetObject,struct FTickFunction & TargetTickFunction)
```

AST · строки 141–146

```
142 Инициализирует — : PrerequisiteObject(TargetObject) , PrerequisiteTickFunction(&TargetTickFunction)
145 Вызывает check(PrerequisiteTickFunction)
```

<a id="sym-1293576"></a>

## FTickPrerequisite::operator ==

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 149 · function

```
bool FTickPrerequisite::operator ==(const FTickPrerequisite & Other) const
```

AST · строки 149–153

```
151 Возвращает PrerequisiteObject == Other.PrerequisiteObject && PrerequisiteTickFunction == Other.PrerequisiteTickFunction
```

<a id="sym-1293577"></a>

## FTickPrerequisite::Get

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 156 · function

```
struct:FTickFunction * FTickPrerequisite::Get()
```

AST · строки 156–163

```
158 Если (PrerequisiteObject.IsValid(true))
160   Возвращает PrerequisiteTickFunction
162 Возвращает nullptr
```

<a id="sym-1293578"></a>

## FTickPrerequisite::Get

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 165 · function

```
const struct FTickFunction * FTickPrerequisite::Get() const
```

AST · строки 165–172

```
167 Если (PrerequisiteObject.IsValid(true))
169   Возвращает PrerequisiteTickFunction
171 Возвращает nullptr
```

<a id="sym-1293579"></a>

## FTickFunction::FInternalData::FInternalData

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 280 · prototype

```
FTickFunction::FInternalData::FInternalData()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358026)

<a id="sym-1293580"></a>

## FTickFunction::FTickFunction

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 330 · prototype

```
FTickFunction::FTickFunction()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358025)

Комментарий исходника

```
Default constructor, initializes to disabled.
```

<a id="sym-1293581"></a>

## FTickFunction::~FTickFunction

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 333 · prototype

```
FTickFunction::~FTickFunction()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358027)

Комментарий исходника

```
Destructor, unregisters the tick function if it is still registered.
```

<a id="sym-1293582"></a>

## FTickFunction::RegisterTickFunction

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 341 · prototype

```
void FTickFunction::RegisterTickFunction(class ULevel * Level)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358028)

Комментарий исходника

```
Adds the tick function to the primary list of tick functions for a specific level.
If called during a tick frame, this will tick in the next tick group.

@warning This function is not threadsafe and must be called from the game thread.
```

<a id="sym-1293583"></a>

## FTickFunction::UnRegisterTickFunction

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 349 · prototype

```
void FTickFunction::UnRegisterTickFunction()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358029)

Комментарий исходника

```
Removes the tick function from the list of tick functions to automatically execute.
This does not cancel ticks that have already been scheduled in the current tick frame.

@warning This function is not threadsafe and must be called from the game thread.
```

<a id="sym-1293584"></a>

## FTickFunction::IsTickFunctionRegistered

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 355 · function

```
bool FTickFunction::IsTickFunctionRegistered() const
```

AST · строки 355–355

```
355 Возвращает (InternalData && InternalData->bRegistered)
```

<a id="sym-1293585"></a>

## FTickFunction::SetTickFunctionEnable

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 364 · prototype

```
void FTickFunction::SetTickFunctionEnable(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358030)

Комментарий исходника

```
Enables or disables this tick function. Disabled tick functions will never execute, even if registered.
Enabling during a tick frame will tick it in the next tick group if it has not already ticked this frame.
Disabling during a tick frame will stop it from executing unless it is already in progress.

@warning This function is not threadsafe to call on a registered tick function and must be called from the game thread.
```

<a id="sym-1293586"></a>

## FTickFunction::IsTickFunctionEnabled

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 367 · function

```
bool FTickFunction::IsTickFunctionEnabled() const
```

Результат определяет оператор != для левого операнда TickState и правого операнда ETickState::Disabled.

AST · строки 367–367

```
367 Возвращает TickState != ETickState::Disabled
```

<a id="sym-1293587"></a>

## FTickFunction::UpdateTickIntervalAndCoolDown

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 375 · prototype

```
void FTickFunction::UpdateTickIntervalAndCoolDown(float NewTickInterval)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358031)

Комментарий исходника

```
Update tick interval in the system and overwrite the current cooldown if any.
This may not affect the current tick frame.

@warning This function is not threadsafe to call on a registered tick function and must be called from the game thread.
```

<a id="sym-1293588"></a>

## FTickFunction::IsCompletionHandleValid

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 381 · prototype

```
bool FTickFunction::IsCompletionHandleValid() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358038)

Комментарий исходника

```
Returns true if GetCompletionHandle will return a valid completion handle.
This is only true for functions that are registered and have not finished ticking in the current frame.
```

<a id="sym-1293589"></a>

## FTickFunction::GetCompletionHandle

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 389 · prototype

```
FGraphEventRef FTickFunction::GetCompletionHandle() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358039)

Комментарий исходника

```
Gets the current completion handle of this tick function, so it can be delayed until a later point when some additional
tasks have been completed. Only valid after StartFrame has been called and then only until the TickFunction finishes
execution. This returns a reference so IsCompletionHandleValid must be called first.
The returned handle can be safely accessed on any thread to coordinate with other async tasks.
```

<a id="sym-1293590"></a>

## FTickFunction::CanDispatchManually

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 394 · prototype

```
bool FTickFunction::CanDispatchManually() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358040)

Комментарий исходника

```
Returns true if bDispatchManually is set and this has a task that can be triggered right now.
```

<a id="sym-1293591"></a>

## FTickFunction::DispatchManually

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 400 · prototype

```
bool FTickFunction::DispatchManually()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358041)

Комментарий исходника

```
If bDispatchManually is set, attempt to start the task based on some event during a frame.
It will return true if it worked, which may have executed immediately or may be waiting for a prerequisite.
```

<a id="sym-1293592"></a>

## FTickFunction::GetActualTickGroup

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 406 · function

```
TEnumAsByte<enum ETickingGroup> FTickFunction::GetActualTickGroup() const
```

AST · строки 406–409

```
408 Возвращает (InternalData ? InternalData->ActualStartTickGroup : TickGroup)
```

<a id="sym-1293593"></a>

## FTickFunction::GetActualEndTickGroup

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 415 · function

```
TEnumAsByte<enum ETickingGroup> FTickFunction::GetActualEndTickGroup() const
```

AST · строки 415–418

```
417 Возвращает (InternalData ? InternalData->ActualEndTickGroup : EndTickGroup)
```

<a id="sym-1293594"></a>

## FTickFunction::AddPrerequisite

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 426 · prototype

```
void FTickFunction::AddPrerequisite(UObject * TargetObject,struct FTickFunction & TargetTickFunction)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358032)

Комментарий исходника

```
Adds a tick function to the list of prerequisites. This adds the requirement that TargetTickFunction is called before this tick function.
This prerequisite will only take effect if the TargetTickFunction is registered and enabled, and will not affect the current tick frame.
@param TargetObject - UObject containing TargetTickFunction, only used to verify that the other pointer is still usable.
@param TargetTickFunction - Actual tick function to use as a prerequisite.
```

<a id="sym-1293595"></a>

## FTickFunction::RemovePrerequisite

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 433 · prototype

```
void FTickFunction::RemovePrerequisite(UObject * TargetObject,struct FTickFunction & TargetTickFunction)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358033)

Комментарий исходника

```
Removes a prerequisite that was previously added. This will not affect the current tick frame.
@param TargetObject - UObject containing this tick function, only used to verify that the other pointer is still usable.
@param TargetTickFunction - Actual tick function to use as a prerequisite.
```

<a id="sym-1293596"></a>

## FTickFunction::SetPriorityIncludingPrerequisites

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 440 · prototype

```
void FTickFunction::SetPriorityIncludingPrerequisites(bool bInHighPriority)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358034)

Комментарий исходника

```
Sets this function to normal or high priority, and also modifies all prerequisites recursively.

@warning This only affects current prerequisites, prerequisites that are added later will not inherit the priority.
```

<a id="sym-1293597"></a>

## FTickFunction::GetPrerequisites

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 447 · function

```
TArray<struct FTickPrerequisite> & FTickFunction::GetPrerequisites()
```

Границы Ctags · строки 447–450

```
449 Возвращает Prerequisites
```

<a id="sym-1293598"></a>

## FTickFunction::GetPrerequisites

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 455 · function

```
const TArray<struct FTickPrerequisite> & FTickFunction::GetPrerequisites() const
```

Границы Ctags · строки 455–458

```
457 Возвращает Prerequisites
```

<a id="sym-1293599"></a>

## FTickFunction::GetLastIntervalTickGameTime

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 464 · function

```
double FTickFunction::GetLastIntervalTickGameTime() const
```

AST · строки 464–464

```
464 Возвращает (InternalData ? InternalData->LastIntervalTickSeconds : -1.0)
```

<a id="sym-1293600"></a>

## FTickFunction::GetLastTickGameTime

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 467 · function

```
double FTickFunction::GetLastTickGameTime() const
```

AST · строки 467–467

```
467 Возвращает (InternalData ? InternalData->LastIntervalTickSeconds : -1.0)
```

<a id="sym-1293601"></a>

## FTickFunction::ExecuteNestedTick

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 476 · prototype

```
void FTickFunction::ExecuteNestedTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358042)

Комментарий исходника

```
Correctly call ExecuteTick on a nested function. This will set the completion event properly for the duration of the tick function.
@param DeltaTime - frame time to advance, in seconds
@param TickType - kind of tick for this frame
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created
@param MyCompletionGraphEvent - completion event for this task. Useful for delaying the completion of this task until child tasks are complete.
```

<a id="sym-1293602"></a>

## FTickFunction::GetTaskPointer

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 480 · function

```
void * FTickFunction::GetTaskPointer(ETickTaskState RequiredState) const
```

AST · строки 480–483

```
482 Возвращает (InternalData && InternalData->TaskState == RequiredState ? InternalData->TaskPointer : nullptr)
```

<a id="sym-1293603"></a>

## FTickFunction::SetTaskPointer

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 486 · prototype

```
void FTickFunction::SetTaskPointer(ETickTaskState NewState,void * InTaskPointer)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358044)

Комментарий исходника

```
Directly set the task pointer and state
```

<a id="sym-1293604"></a>

## FTickFunction::QueueTickFunction

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 492 · prototype

```
void FTickFunction::QueueTickFunction(class FTickTaskSequencer & TTS,const FTickContext & TickContext)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358045)

Комментарий исходника

```
Queues a tick function for execution from the game thread
@param TickContext - context to tick in
```

<a id="sym-1293605"></a>

## FTickFunction::QueueTickFunctionParallel

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 499 · prototype

```
void FTickFunction::QueueTickFunctionParallel(const FTickContext & TickContext,TArray<FTickFunction *,TInlineAllocator<8>> & StackForCycleDetection)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358046)

Комментарий исходника

```
Queues a tick function for execution from the game thread
@param TickContext - context to tick in
@param StackForCycleDetection - Stack For Cycle Detection
```

<a id="sym-1293606"></a>

## FTickFunction::CalculateDeltaTime

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 505 · prototype

```
float FTickFunction::CalculateDeltaTime(float DeltaTime,const class UWorld * TickingWorld)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358047)

Комментарий исходника

```
Returns the delta time to use for ExecuteTick using the global delta time and world. This also updates internal tracking data.
```

<a id="sym-1293607"></a>

## FTickFunction::LogTickFunction

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 508 · prototype

```
void FTickFunction::LogTickFunction(ENamedThreads::Type CurrentThread,bool bLogPrerequisites,int32 Indent=0)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358035)

Комментарий исходника

```
Logs the DiagnosticMessage and other function info.
```

<a id="sym-1293608"></a>

## FTickFunction::ShowPrerequistes

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 511 · prototype

```
void FTickFunction::ShowPrerequistes(int32 Indent=1)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358037)

Комментарий исходника

```
Logs the prerequisite info specifically.
```

<a id="sym-1293609"></a>

## FTickFunction::ClearTaskInformation

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 514 · prototype

```
void FTickFunction::ClearTaskInformation()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358043)

Комментарий исходника

```
Clear any current task information such as the completion handle. This must be called after execution.
```

<a id="sym-1293610"></a>

## FTickFunction::ExecuteTick

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 524 · prototype

```
void FTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

Явное объявление · строки 524–524

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1293611"></a>

## FTickFunction::DiagnosticMessage

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 532 · prototype

```
FString FTickFunction::DiagnosticMessage()
```

Явное объявление · строки 532–532

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1293612"></a>

## FTickFunction::DiagnosticContext

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 535 · function

```
FName FTickFunction::DiagnosticContext(bool bDetailed)
```

AST · строки 535–538

```
537 Возвращает NAME_None
```

<a id="sym-1293613"></a>

## FTickFunction::ForEachNestedTick

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 544 · function

```
void FTickFunction::ForEachNestedTick(TFunctionRef<void (FTickFunction &)> InFunc) const
```

AST · строки 544–544

```
544 Пустое тело функции.
```

<a id="sym-1293614"></a>

## FTickFunction::operator =

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 551 · prototype

```
FTickFunction & FTickFunction::operator =(const FTickFunction &)
```

Явное объявление · строки 551–551

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1293615"></a>

## FActorTickFunction::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 568 · prototype

```
FActorTickFunction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293616"></a>

## FActorTickFunction::ExecuteTick

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 584 · prototype

```
void FActorTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311795)

Комментарий исходника

```
Override this function to execute an actor tick.
@param DeltaTime - frame time to advance, in seconds
@param TickType - kind of tick for this frame
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created
@param MyCompletionGraphEvent - completion event for this task. Useful for delaying the completion of this task until child tasks are complete.
```

<a id="sym-1293617"></a>

## FActorTickFunction::DiagnosticMessage

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 587 · prototype

```
FString FActorTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311796)

Комментарий исходника

```
Returns the name of the owning actor, override for other types of ticks.
```

<a id="sym-1293618"></a>

## FActorTickFunction::DiagnosticContext

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 590 · prototype

```
FName FActorTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311797)

Комментарий исходника

```
Returns the name of the owning actor class.
```

<a id="sym-1293619"></a>

## FActorTickFunction::AddStructReferencedObjects

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 594 · prototype

```
void FActorTickFunction::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311798)

Комментарий исходника

```
Exposes references to GC system
```

<a id="sym-1293620"></a>

## FActorComponentTickFunction::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 614 · prototype

```
FActorComponentTickFunction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293621"></a>

## FActorComponentTickFunction::ExecuteTick

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 630 · prototype

```
void FActorComponentTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319862)

Комментарий исходника

```
Override this function to execute an actor component tick
@param DeltaTime - frame time to advance, in seconds
@param TickType - kind of tick for this frame
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created
@param MyCompletionGraphEvent - completion event for this task. Useful for delaying the completion of this task until child tasks are complete.
```

<a id="sym-1293622"></a>

## FActorComponentTickFunction::DiagnosticMessage

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 633 · prototype

```
FString FActorComponentTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1320.md#sym-1319864)

Комментарий исходника

```
Returns the name of the owning componet, override for other types of ticks.
```

<a id="sym-1293623"></a>

## FActorComponentTickFunction::DiagnosticContext

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 636 · prototype

```
FName FActorComponentTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1320.md#sym-1319865)

Комментарий исходника

```
Returns the name of the owning component class.
```

<a id="sym-1293624"></a>

## FActorComponentTickFunction::ExecuteTickHelper

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 648 · prototype

```
void FActorComponentTickFunction::ExecuteTickHelper(UActorComponent * Target,bool bTickInEditor,float DeltaTime,ELevelTick TickType,const ExecuteTickLambda & ExecuteTickFunc)
```

[Разбор связанной реализации](symbols-1301.md#sym-1300709)

Комментарий исходника

```
Helper function for executing component tick functions using the same conditions as FActorTickFunction.
This adds a cycle counter scope which is used for profiling.
@param Target - the actor component we are ticking
@param bTickInEditor - whether the target wants to tick in the editor
@param DeltaTime - The time since the last tick.
@param TickType - Type of tick that we are running
@param ExecuteTickFunc - the lambda that ultimately calls tick on the actor component
```

<a id="sym-1293625"></a>

## FActorComponentTickFunction::AddStructReferencedObjects

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 652 · prototype

```
void FActorComponentTickFunction::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311799)

Комментарий исходника

```
Exposes references to GC system
```

<a id="sym-1293626"></a>

## ENetworkLagState::ToString

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 684 · function

```
const TCHAR * ENetworkLagState::ToString(ENetworkLagState::Type LagType)
```

AST · строки 684–694

```
686 Выбор ветви — switch (LagType)
688   Ветка NotLagging
689     Возвращает TEXT("NotLagging")
690   Ветка Lagging
691     Возвращает TEXT("Lagging")
693 Возвращает TEXT("Unknown lag type occurred.")
```

<a id="sym-1293627"></a>

## ETravelFailure::ToString

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 732 · function

```
const TCHAR * ETravelFailure::ToString(ETravelFailure::Type FailureType)
```

AST · строки 732–762

```
734 Выбор ветви — switch (FailureType)
736   Ветка NoLevel
737     Возвращает TEXT("NoLevel")
738   Ветка LoadMapFailure
739     Возвращает TEXT("LoadMapFailure")
740   Ветка InvalidURL
741     Возвращает TEXT("InvalidURL")
742   Ветка PackageMissing
743     Возвращает TEXT("PackageMissing")
744   Ветка PackageVersion
745     Возвращает TEXT("PackageVersion")
746   Ветка NoDownload
747     Возвращает TEXT("NoDownload")
748   Ветка TravelFailure
749     Возвращает TEXT("TravelFailure")
750   Ветка CheatCommands
751     Возвращает TEXT("CheatCommands")
752   Ветка PendingNetGameCreateFailure
753     Возвращает TEXT("PendingNetGameCreateFailure")
754   Ветка ServerTravelFailure
755     Возвращает TEXT("ServerTravelFailure")
756   Ветка ClientTravelFailure
757     Возвращает TEXT("ClientTravelFailure")
758   Ветка CloudSaveFailure
759     Возвращает TEXT("CloudSaveFailure")
761 Возвращает TEXT("Unknown ETravelFailure error occurred.")
```

<a id="sym-1293628"></a>

## EDemoPlayFailure::ToString

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 809 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const TCHAR * EDemoPlayFailure::ToString(EDemoPlayFailure::Type FailureType)
```

AST · строки 809–834

```
811 Выбор ветви — switch (FailureType)
813   Ветка Generic
814     Возвращает TEXT("Generic")
815   Ветка DemoNotFound
816     Возвращает TEXT("DemoNotFound")
817   Ветка Corrupt
818     Возвращает TEXT("Corrupt")
819   Ветка InvalidVersion
820     Возвращает TEXT("InvalidVersion")
821   Ветка InitBase
822     Возвращает TEXT("InitBase")
823   Ветка GameSpecificHeader
824     Возвращает TEXT("GameSpecificHeader")
825   Ветка ReplayStreamerInternal
826     Возвращает TEXT("ReplayStreamerInternal")
827   Ветка LoadMap
828     Возвращает TEXT("LoadMap")
829   Ветка Serialization
830     Возвращает TEXT("Serialization")
833 Возвращает TEXT("Unknown EDemoPlayFailure error occurred.")
```

<a id="sym-1293629"></a>

## FURL::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 842 · prototype

```
FURL::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293630"></a>

## FURL::FURL

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 882 · function

```
FURL::FURL(ENoInit)
```

AST · строки 882–882

```
882 Пустое тело функции.
```

<a id="sym-1293631"></a>

## FURL::FURL

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 887 · prototype

```
FURL::FURL(const TCHAR * Filename=nullptr)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358361)

Комментарий исходника

```
Construct a purely default, local URL from an optional filename.
```

<a id="sym-1293632"></a>

## FURL::FURL

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 892 · prototype

```
FURL::FURL(FURL * Base,const TCHAR * TextURL,ETravelType Type)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358364)

Комментарий исходника

```
Construct a URL from text and an optional relative base.
```

<a id="sym-1293633"></a>

## FURL::StaticInit

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 894 · prototype

```
void FURL::StaticInit()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358357)

<a id="sym-1293634"></a>

## FURL::StaticExit

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 895 · prototype

```
void FURL::StaticExit()
```

[Разбор связанной реализации](symbols-1359.md#sym-1358358)

<a id="sym-1293635"></a>

## FURL::FilterURLString

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 902 · prototype

```
void FURL::FilterURLString(FString & Str)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358363)

Комментарий исходника

```
Static: Removes any special URL characters from the specified string

@param Str String to be filtered
```

<a id="sym-1293636"></a>

## FURL::IsInternal

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 910 · prototype

```
bool FURL::IsInternal() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358372)

Комментарий исходника

```
Returns whether this URL corresponds to an internal object, i.e. an Unreal
level which this app can try to connect to locally or on the net. If this
is false, the URL refers to an object that a remote application like Internet
Explorer can execute.
```

<a id="sym-1293637"></a>

## FURL::IsLocalInternal

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 916 · prototype

```
bool FURL::IsLocalInternal() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358373)

Комментарий исходника

```
Returns whether this URL corresponds to an internal object on this local 
process. In this case, no Internet use is necessary.
```

<a id="sym-1293638"></a>

## FURL::HasOption

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 921 · prototype

```
bool FURL::HasOption(const TCHAR * Test) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358378)

Комментарий исходника

```
Tests if the URL contains an option string.
```

<a id="sym-1293639"></a>

## FURL::GetOption

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 931 · prototype

```
const TCHAR * FURL::GetOption(const TCHAR * Match,const TCHAR * Default) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358379)

Комментарий исходника

```
Returns the value associated with an option.

@param Match The name of the option to get.
@param Default The value to return if the option wasn't found.

@return The value of the named option, or Default if the option wasn't found.
```

<a id="sym-1293640"></a>

## FURL::LoadURLConfig

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 936 · prototype

```
void FURL::LoadURLConfig(const TCHAR * Section,const FString & Filename=GGameIni)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358376)

Комментарий исходника

```
Load URL from config.
```

<a id="sym-1293641"></a>

## FURL::SaveURLConfig

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 941 · prototype

```
void FURL::SaveURLConfig(const TCHAR * Section,const TCHAR * Item,const FString & Filename=GGameIni) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358377)

Комментарий исходника

```
Save URL to config.
```

<a id="sym-1293642"></a>

## FURL::AddOption

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 946 · prototype

```
void FURL::AddOption(const TCHAR * Str)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358374)

Комментарий исходника

```
Add a unique option to the URL, replacing any existing one.
```

<a id="sym-1293643"></a>

## FURL::RemoveOption

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 951 · prototype

```
void FURL::RemoveOption(const TCHAR * Key,const TCHAR * Section=nullptr,const FString & Filename=GGameIni)
```

[Разбор связанной реализации](symbols-1359.md#sym-1358375)

Комментарий исходника

```
Remove an option from the URL
```

<a id="sym-1293644"></a>

## FURL::ToString

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 956 · prototype

```
FString FURL::ToString(bool FullyQualified=0) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358370)

Комментарий исходника

```
Convert this URL to text.
```

<a id="sym-1293645"></a>

## FURL::GetHostPortString

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 961 · prototype

```
FString FURL::GetHostPortString() const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358371)

Комментарий исходника

```
Prepares the Host and Port values into a standards compliant string
```

<a id="sym-1293646"></a>

## FURL::operator ==

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 971 · prototype

```
bool FURL::operator ==(const FURL & Other) const
```

[Разбор связанной реализации](symbols-1359.md#sym-1358380)

Комментарий исходника

```
Compare two URLs to see if they refer to the same exact thing.
```

<a id="sym-1293647"></a>

## UViewModeUtils::GetViewModeDisplayName

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 1131 · prototype

```
FText UViewModeUtils::GetViewModeDisplayName(const EViewModeIndex ViewModeIndex)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360372)

Комментарий исходника

```
Get the display name associated with a particular EViewModeIndex
```

<a id="sym-1293648"></a>

## UViewModeUtils::GetViewModeDisplayIcon

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 1132 · prototype

```
const FSlateBrush * UViewModeUtils::GetViewModeDisplayIcon(const EViewModeIndex ViewModeIndex)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360375)

<a id="sym-1293649"></a>

## UViewModeUtils::GetViewModeDisplaySlateIcon

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 1133 · prototype

```
FSlateIcon UViewModeUtils::GetViewModeDisplaySlateIcon(const EViewModeIndex InViewModeIndex)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360376)

<a id="sym-1293650"></a>

## FExposureSettings::FExposureSettings

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 1143 · function

```
GENERATED_USTRUCT_BODY () FExposureSettings::FExposureSettings()
```

AST · строки 1143–1145

```
1143 Инициализирует — : FixedEV100(1), bFixed(false)
1144 Пустое тело функции.
```

<a id="sym-1293651"></a>

## FExposureSettings::ToString

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 1147 · function

```
FString FExposureSettings::ToString() const
```

AST · строки 1147–1150

```
1149 Возвращает FString::Printf(TEXT("%f,%d"), FixedEV100, bFixed ? 1 : 0)
```

<a id="sym-1293652"></a>

## FExposureSettings::SetFromString

Source/Runtime/Engine/Classes/Engine/EngineBaseTypes.h, строка 1152 · function

```
void FExposureSettings::SetFromString(const TCHAR * In)
```

AST · строки 1152–1167

```
1155 Записывает в *this значение FExposureSettings()
1157 Объявляет — const TCHAR* Comma = FCString::Strchr(In, TEXT(','));
1158 Вызывает check(Comma)
1160 Объявляет — const int32 BUFFER_SIZE = 128;
1161 Объявляет — TCHAR Buffer[BUFFER_SIZE];
1162 Вызывает check((Comma-In)+1 < BUFFER_SIZE)
1164 Вызывает FCString::Strncpy(Buffer, In, UE_PTRDIFF_TO_INT32((Comma-In)+1))
1165 Записывает в FixedEV100 значение FCString::Atof(Buffer)
1166 Записывает в bFixed значение !!FCString::Atoi(Comma+1)
```

<a id="sym-1293653"></a>

## UEngineCustomTimeStep::Initialize

Source/Runtime/Engine/Classes/Engine/EngineCustomTimeStep.h, строка 41 · prototype

```
bool UEngineCustomTimeStep::Initialize(class UEngine * InEngine)
```

Явное объявление · строки 41–41

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1293654"></a>

## UEngineCustomTimeStep::Shutdown

Source/Runtime/Engine/Classes/Engine/EngineCustomTimeStep.h, строка 44 · prototype

```
void UEngineCustomTimeStep::Shutdown(class UEngine * InEngine)
```

Явное объявление · строки 44–44

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1293655"></a>

## UEngineCustomTimeStep::UpdateTimeStep

Source/Runtime/Engine/Classes/Engine/EngineCustomTimeStep.h, строка 50 · prototype

```
bool UEngineCustomTimeStep::UpdateTimeStep(class UEngine * InEngine)
```

Явное объявление · строки 50–50

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1293656"></a>

## UEngineCustomTimeStep::GetSynchronizationState

Source/Runtime/Engine/Classes/Engine/EngineCustomTimeStep.h, строка 53 · prototype

```
ECustomTimeStepSynchronizationState UEngineCustomTimeStep::GetSynchronizationState() const
```

Явное объявление · строки 53–53

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1293657"></a>

## UEngineCustomTimeStep::GetDisplayName

Source/Runtime/Engine/Classes/Engine/EngineCustomTimeStep.h, строка 56 · function

```
FString UEngineCustomTimeStep::GetDisplayName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает GetName()
```

<a id="sym-1293658"></a>

## UEngineCustomTimeStep::UpdateApplicationLastTime

Source/Runtime/Engine/Classes/Engine/EngineCustomTimeStep.h, строка 60 · prototype

```
void UEngineCustomTimeStep::UpdateApplicationLastTime()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326608)

Комментарий исходника

```
Default behaviour of the engine. Update FApp::LastTime
```

<a id="sym-1293659"></a>

## FAttachmentTransformRules::FAttachmentTransformRules

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 83 · function

```
FAttachmentTransformRules::FAttachmentTransformRules(EAttachmentRule InRule,bool bInWeldSimulatedBodies)
```

AST · строки 83–88

```
84 Инициализирует — : LocationRule(InRule) , RotationRule(InRule) , ScaleRule(InRule) , bWeldSimulatedBodies(bInWeldSimulatedBodies)
88 Пустое тело функции.
```

<a id="sym-1293660"></a>

## FAttachmentTransformRules::FAttachmentTransformRules

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 90 · function

```
FAttachmentTransformRules::FAttachmentTransformRules(EAttachmentRule InLocationRule,EAttachmentRule InRotationRule,EAttachmentRule InScaleRule,bool bInWeldSimulatedBodies)
```

AST · строки 90–95

```
91 Инициализирует — : LocationRule(InLocationRule) , RotationRule(InRotationRule) , ScaleRule(InScaleRule) , bWeldSimulatedBodies(bInWeldSimulatedBodies)
95 Пустое тело функции.
```

<a id="sym-1293661"></a>

## FDetachmentTransformRules::FDetachmentTransformRules

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 128 · function

```
FDetachmentTransformRules::FDetachmentTransformRules(EDetachmentRule InRule,bool bInCallModify)
```

AST · строки 128–133

```
129 Инициализирует — : LocationRule(InRule) , RotationRule(InRule) , ScaleRule(InRule) , bCallModify(bInCallModify)
133 Пустое тело функции.
```

<a id="sym-1293662"></a>

## FDetachmentTransformRules::FDetachmentTransformRules

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 135 · function

```
FDetachmentTransformRules::FDetachmentTransformRules(EDetachmentRule InLocationRule,EDetachmentRule InRotationRule,EDetachmentRule InScaleRule,bool bInCallModify)
```

AST · строки 135–140

```
136 Инициализирует — : LocationRule(InLocationRule) , RotationRule(InRotationRule) , ScaleRule(InScaleRule) , bCallModify(bInCallModify)
140 Пустое тело функции.
```

<a id="sym-1293663"></a>

## FDetachmentTransformRules::FDetachmentTransformRules

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 142 · function

```
FDetachmentTransformRules::FDetachmentTransformRules(const FAttachmentTransformRules & AttachmentRules,bool bInCallModify)
```

AST · строки 142–147

```
143 Инициализирует — : LocationRule(AttachmentRules.LocationRule == EAttachmentRule::KeepRelative ? EDetachmentRule::KeepRelative : EDetachmentRule::KeepWorld) , RotationRule(AttachmentRules.RotationRule == EAttachmentRule::KeepRelative ? EDetachmentRule::KeepRelative : EDetachmentRule::KeepWorld) , ScaleRule(AttachmentRules.ScaleRule == EAttachmentRule::KeepRelative ? EDetachmentRule::KeepRelative : EDetachmentRule::KeepWorld) , bCallModify(bInCallModify)
147 Пустое тело функции.
```

<a id="sym-1293664"></a>

## FLightingChannels::FLightingChannels

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 568 · function

```
FLightingChannels::FLightingChannels()
```

AST · строки 568–572

```
568 Инициализирует — : bChannel0(true), bChannel1(false), bChannel2(false)
572 Пустое тело функции.
```

<a id="sym-1293665"></a>

## GetLightingChannelMaskForStruct

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 588 · function

```
uint8 GetLightingChannelMaskForStruct(FLightingChannels Value)
```

AST · строки 588–592

```
591 Возвращает (uint8)((Value.bChannel0 ? 1 : 0) | (Value.bChannel1 << 1) | (Value.bChannel2 << 2))
```

<a id="sym-1293666"></a>

## GetDefaultLightingChannelMask

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 595 · function

```
uint8 GetDefaultLightingChannelMask()
```

AST · строки 595–598

```
597 Возвращает 1
```

<a id="sym-1293667"></a>

## GetFirstLightingChannelFromMask

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 601 · function

```
int32 GetFirstLightingChannelFromMask(uint8 Mask)
```

AST · строки 601–604

```
603 Возвращает Mask ? FPlatformMath::CountTrailingZeros(Mask) : -1
```

<a id="sym-1293668"></a>

## FViewLightingChannels::FViewLightingChannels

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 612 · function

```
FViewLightingChannels::FViewLightingChannels()
```

AST · строки 612–618

```
612 Инициализирует — : bViewChannel0(true), bViewChannel1(false), bViewChannel2(false), bViewChannel3(false), bViewChannel4(false)
618 Пустое тело функции.
```

<a id="sym-1293669"></a>

## FViewLightingChannels::GetMaskForStruct

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 641 · function

```
uint8 FViewLightingChannels::GetMaskForStruct() const
```

AST · строки 641–644

```
643 Возвращает (uint8)((bViewChannel0 << 0) | (bViewChannel1 << 1) | (bViewChannel2 << 2) | (bViewChannel3 << 3) | (bViewChannel4 << 4))
```

<a id="sym-1293670"></a>

## FViewLightingChannels::GetMaskDefault

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 646 · function

```
uint8 FViewLightingChannels::GetMaskDefault()
```

AST · строки 646–646

```
646 Возвращает 0x1
```

<a id="sym-1293671"></a>

## FMaterialShadingModelField::FMaterialShadingModelField

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 739 · function

```
FMaterialShadingModelField::FMaterialShadingModelField()
```

AST · строки 739–739

```
739 Пустое тело функции.
```

<a id="sym-1293672"></a>

## FMaterialShadingModelField::FMaterialShadingModelField

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 740 · function

```
FMaterialShadingModelField::FMaterialShadingModelField(EMaterialShadingModel InShadingModel)
```

Передаёт управление AddShadingModel с аргументами InShadingModel. Сам вызов записан как отдельная инструкция.

AST · строки 740–740

```
740 Вызывает AddShadingModel(InShadingModel)
```

<a id="sym-1293673"></a>

## FMaterialShadingModelField::AddShadingModel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 742 · function

```
void FMaterialShadingModelField::AddShadingModel(EMaterialShadingModel InShadingModel)
```

AST · строки 742–742

```
742 Вызывает check(InShadingModel < MSM_NUM)
742 Обновляет ShadingModelField операцией |= с (1 << (uint16)InShadingModel)
```

<a id="sym-1293674"></a>

## FMaterialShadingModelField::RemoveShadingModel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 743 · function

```
void FMaterialShadingModelField::RemoveShadingModel(EMaterialShadingModel InShadingModel)
```

AST · строки 743–743

```
743 Обновляет ShadingModelField операцией &= с ~(1 << (uint16)InShadingModel)
```

<a id="sym-1293675"></a>

## FMaterialShadingModelField::ClearShadingModels

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 744 · function

```
void FMaterialShadingModelField::ClearShadingModels()
```

Выполняет присваивание ShadingModelField из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 744–744

```
744 Записывает в ShadingModelField значение 0
```

<a id="sym-1293676"></a>

## FMaterialShadingModelField::HasAnyShadingModel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 747 · function

```
bool FMaterialShadingModelField::HasAnyShadingModel(const TArray<EMaterialShadingModel> & InShadingModels) const
```

AST · строки 747–757

```
749 Перебор — for (EMaterialShadingModel ShadingModel : InShadingModels)
751   Если (HasShadingModel(ShadingModel))
753     Возвращает true
756 Возвращает false
```

<a id="sym-1293677"></a>

## FMaterialShadingModelField::HasShadingModel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 759 · function

```
bool FMaterialShadingModelField::HasShadingModel(EMaterialShadingModel InShadingModel) const
```

AST · строки 759–759

```
759 Возвращает (ShadingModelField & (1 << (uint16)InShadingModel)) != 0
```

<a id="sym-1293678"></a>

## FMaterialShadingModelField::HasOnlyShadingModel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 760 · function

```
bool FMaterialShadingModelField::HasOnlyShadingModel(EMaterialShadingModel InShadingModel) const
```

AST · строки 760–760

```
760 Возвращает ShadingModelField == (1 << (uint16)InShadingModel)
```

<a id="sym-1293679"></a>

## FMaterialShadingModelField::IsUnlit

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 761 · function

```
bool FMaterialShadingModelField::IsUnlit() const
```

Возвращает результат HasShadingModel с аргументами MSM_Unlit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–761

```
761 Возвращает HasShadingModel(MSM_Unlit)
```

<a id="sym-1293680"></a>

## FMaterialShadingModelField::IsLit

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 762 · function

```
bool FMaterialShadingModelField::IsLit() const
```

AST · строки 762–762

```
762 Возвращает !IsUnlit()
```

<a id="sym-1293681"></a>

## FMaterialShadingModelField::IsValid

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 763 · function

```
bool FMaterialShadingModelField::IsValid() const
```

AST · строки 763–763

```
763 Возвращает (ShadingModelField > 0) && (ShadingModelField < (1 << MSM_NUM))
```

<a id="sym-1293682"></a>

## FMaterialShadingModelField::GetShadingModelField

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 764 · function

```
uint16 FMaterialShadingModelField::GetShadingModelField() const
```

AST · строки 764–764

```
764 Возвращает ShadingModelField
```

<a id="sym-1293683"></a>

## FMaterialShadingModelField::SetShadingModelField

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 765 · function

```
void FMaterialShadingModelField::SetShadingModelField(uint16 InShadingModelField)
```

Выполняет присваивание ShadingModelField из InShadingModelField. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 765–765

```
765 Записывает в ShadingModelField значение InShadingModelField
```

<a id="sym-1293684"></a>

## FMaterialShadingModelField::CountShadingModels

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 766 · function

```
int32 FMaterialShadingModelField::CountShadingModels() const
```

Возвращает результат FMath::CountBits с аргументами ShadingModelField. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 766–766

```
766 Возвращает FMath::CountBits(ShadingModelField)
```

<a id="sym-1293685"></a>

## FMaterialShadingModelField::GetFirstShadingModel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 767 · function

```
EMaterialShadingModel FMaterialShadingModelField::GetFirstShadingModel() const
```

AST · строки 767–767

```
767 Вызывает check(IsValid())
767 Возвращает (EMaterialShadingModel)FMath::CountTrailingZeros(ShadingModelField)
```

<a id="sym-1293686"></a>

## FMaterialShadingModelField::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 769 · function

```
bool FMaterialShadingModelField::operator ==(const FMaterialShadingModelField & Other) const
```

AST · строки 769–769

```
769 Возвращает ShadingModelField == Other.GetShadingModelField()
```

<a id="sym-1293687"></a>

## FMaterialShadingModelField::operator !=

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 770 · function

```
bool FMaterialShadingModelField::operator !=(const FMaterialShadingModelField & Other) const
```

AST · строки 770–770

```
770 Возвращает ShadingModelField != Other.GetShadingModelField()
```

<a id="sym-1293688"></a>

## FSubstrateMaterialInfo::FSubstrateMaterialInfo

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 846 · function

```
FSubstrateMaterialInfo::FSubstrateMaterialInfo(bool bGatherGuids=false)
```

Выполняет присваивание bGatherMaterialExpressionGuids из bGatherGuids. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 846–846

```
846 Записывает в bGatherMaterialExpressionGuids значение bGatherGuids
```

<a id="sym-1293689"></a>

## FSubstrateMaterialInfo::FSubstrateMaterialInfo

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 847 · function

```
FSubstrateMaterialInfo::FSubstrateMaterialInfo(ESubstrateShadingModel InShadingModel)
```

Передаёт управление AddShadingModel с аргументами InShadingModel. Сам вызов записан как отдельная инструкция.

AST · строки 847–847

```
847 Вызывает AddShadingModel(InShadingModel)
```

<a id="sym-1293690"></a>

## FSubstrateMaterialInfo::AddShadingModel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 850 · function

```
void FSubstrateMaterialInfo::AddShadingModel(ESubstrateShadingModel InShadingModel)
```

AST · строки 850–850

```
850 Вызывает check(InShadingModel < SSM_NUM)
850 Обновляет ShadingModelField операцией |= с (1u << (uint32)InShadingModel)
```

<a id="sym-1293691"></a>

## FSubstrateMaterialInfo::SetSingleShadingModel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 851 · function

```
void FSubstrateMaterialInfo::SetSingleShadingModel(ESubstrateShadingModel InShadingModel)
```

AST · строки 851–851

```
851 Вызывает check(InShadingModel < SSM_NUM)
851 Записывает в ShadingModelField значение (1u << (uint32)InShadingModel)
```

<a id="sym-1293692"></a>

## FSubstrateMaterialInfo::HasShadingModel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 852 · function

```
bool FSubstrateMaterialInfo::HasShadingModel(ESubstrateShadingModel InShadingModel) const
```

AST · строки 852–852

```
852 Возвращает (ShadingModelField & (1u << (uint32)InShadingModel)) != 0
```

<a id="sym-1293693"></a>

## FSubstrateMaterialInfo::HasOnlyShadingModel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 853 · function

```
bool FSubstrateMaterialInfo::HasOnlyShadingModel(ESubstrateShadingModel InShadingModel) const
```

AST · строки 853–853

```
853 Возвращает ShadingModelField == (1u << (uint32)InShadingModel)
```

<a id="sym-1293694"></a>

## FSubstrateMaterialInfo::GetShadingModelField

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 854 · function

```
uint32 FSubstrateMaterialInfo::GetShadingModelField() const
```

AST · строки 854–854

```
854 Возвращает ShadingModelField
```

<a id="sym-1293695"></a>

## FSubstrateMaterialInfo::CountShadingModels

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 855 · function

```
int32 FSubstrateMaterialInfo::CountShadingModels() const
```

Возвращает результат FMath::CountBits с аргументами ShadingModelField. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–855

```
855 Возвращает FMath::CountBits(ShadingModelField)
```

<a id="sym-1293696"></a>

## FSubstrateMaterialInfo::AddSubsurfaceProfile

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 858 · function

```
void FSubstrateMaterialInfo::AddSubsurfaceProfile(USubsurfaceProfile * InProfile)
```

AST · строки 858–858

```
858 Если (InProfile)
858   Вызывает SubsurfaceProfiles.Add(InProfile)
```

<a id="sym-1293697"></a>

## FSubstrateMaterialInfo::CountSubsurfaceProfiles

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 859 · function

```
int32 FSubstrateMaterialInfo::CountSubsurfaceProfiles() const
```

Возвращает результат SubsurfaceProfiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–859

```
859 Возвращает SubsurfaceProfiles.Num()
```

<a id="sym-1293698"></a>

## FSubstrateMaterialInfo::GetSubsurfaceProfile

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 860 · function

```
USubsurfaceProfile * FSubstrateMaterialInfo::GetSubsurfaceProfile(int32 Index) const
```

AST · строки 860–860

```
860 Возвращает SubsurfaceProfiles.IsValidIndex(Index) ? SubsurfaceProfiles[Index] : nullptr
```

<a id="sym-1293699"></a>

## FSubstrateMaterialInfo::AddSpecularProfile

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 863 · function

```
void FSubstrateMaterialInfo::AddSpecularProfile(USpecularProfile * InProfile)
```

AST · строки 863–863

```
863 Если (InProfile)
863   Вызывает SpecularProfiles.Add(InProfile)
```

<a id="sym-1293700"></a>

## FSubstrateMaterialInfo::CountSpecularProfiles

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 864 · function

```
int32 FSubstrateMaterialInfo::CountSpecularProfiles() const
```

Возвращает результат SpecularProfiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 864–864

```
864 Возвращает SpecularProfiles.Num()
```

<a id="sym-1293701"></a>

## FSubstrateMaterialInfo::GetSpecularProfile

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 865 · function

```
USpecularProfile * FSubstrateMaterialInfo::GetSpecularProfile(int32 Index) const
```

AST · строки 865–865

```
865 Возвращает SpecularProfiles.IsValidIndex(Index) ? SpecularProfiles[Index] : nullptr
```

<a id="sym-1293702"></a>

## FSubstrateMaterialInfo::AddToonProfile

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 868 · function

```
void FSubstrateMaterialInfo::AddToonProfile(UToonProfile * InProfile)
```

AST · строки 868–868

```
868 Если (InProfile)
868   Вызывает ToonProfiles.Add(InProfile)
```

<a id="sym-1293703"></a>

## FSubstrateMaterialInfo::CountToonProfiles

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 869 · function

```
int32 FSubstrateMaterialInfo::CountToonProfiles() const
```

Возвращает результат ToonProfiles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 869–869

```
869 Возвращает ToonProfiles.Num()
```

<a id="sym-1293704"></a>

## FSubstrateMaterialInfo::GetToonProfile

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 870 · function

```
UToonProfile * FSubstrateMaterialInfo::GetToonProfile(int32 Index) const
```

AST · строки 870–870

```
870 Возвращает ToonProfiles.IsValidIndex(Index) ? ToonProfiles[Index] : nullptr
```

<a id="sym-1293705"></a>

## FSubstrateMaterialInfo::SetShadingModelFromExpression

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 873 · function

```
void FSubstrateMaterialInfo::SetShadingModelFromExpression(bool bIn)
```

AST · строки 873–873

```
873 Записывает в bHasShadingModelFromExpression значение bIn ? 1u : 0u
```

<a id="sym-1293706"></a>

## FSubstrateMaterialInfo::HasShadingModelFromExpression

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 874 · function

```
bool FSubstrateMaterialInfo::HasShadingModelFromExpression() const
```

Результат определяет оператор > для левого операнда bHasShadingModelFromExpression и правого операнда 0u.

AST · строки 874–874

```
874 Возвращает bHasShadingModelFromExpression > 0u
```

<a id="sym-1293707"></a>

## FSubstrateMaterialInfo::AddGuid

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 877 · function

```
void FSubstrateMaterialInfo::AddGuid(const FGuid & In)
```

AST · строки 877–877

```
877 Если (bGatherMaterialExpressionGuids)
877   Вызывает MaterialExpressionGuids.Add(In)
```

<a id="sym-1293708"></a>

## FSubstrateMaterialInfo::GetGuids

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 878 · function

```
const TArray<FGuid> & FSubstrateMaterialInfo::GetGuids() const
```

Границы Ctags · строки 878–878

```
878 Возвращает MaterialExpressionGuids
```

<a id="sym-1293709"></a>

## FSubstrateMaterialInfo::GetPropertyConnected

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 880 · function

```
uint64 FSubstrateMaterialInfo::GetPropertyConnected() const
```

AST · строки 880–880

```
880 Возвращает ConnectedPropertyMask
```

<a id="sym-1293710"></a>

## FSubstrateMaterialInfo::AddPropertyConnected

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 881 · function

```
void FSubstrateMaterialInfo::AddPropertyConnected(uint64 In)
```

AST · строки 881–881

```
881 Обновляет ConnectedPropertyMask операцией |= с (1ull << In)
```

<a id="sym-1293711"></a>

## FSubstrateMaterialInfo::HasPropertyConnected

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 882 · function

```
bool FSubstrateMaterialInfo::HasPropertyConnected(uint64 In) const
```

AST · строки 882–882

```
882 Возвращает !!(ConnectedPropertyMask & (1ull << In))
```

<a id="sym-1293712"></a>

## FSubstrateMaterialInfo::HasPropertyConnected

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 883 · function

```
bool FSubstrateMaterialInfo::HasPropertyConnected(uint64 InConnectedPropertyMask,uint64 In)
```

AST · строки 883–883

```
883 Возвращает !!(InConnectedPropertyMask & (1ull << In))
```

<a id="sym-1293713"></a>

## FSubstrateMaterialInfo::IsValid

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 885 · function

```
bool FSubstrateMaterialInfo::IsValid() const
```

AST · строки 885–885

```
885 Возвращает (ShadingModelField > 0) && (ShadingModelField < (1 << SSM_NUM))
```

<a id="sym-1293714"></a>

## FSubstrateMaterialInfo::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 887 · function

```
bool FSubstrateMaterialInfo::operator ==(const FSubstrateMaterialInfo & Other) const
```

AST · строки 887–887

```
887 Возвращает ShadingModelField == Other.GetShadingModelField()
```

<a id="sym-1293715"></a>

## FSubstrateMaterialInfo::operator !=

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 888 · function

```
bool FSubstrateMaterialInfo::operator !=(const FSubstrateMaterialInfo & Other) const
```

AST · строки 888–888

```
888 Возвращает ShadingModelField != Other.GetShadingModelField()
```

<a id="sym-1293716"></a>

## FSubstrateMaterialInfo::PushSubstrateTreeStack

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 892 · function

```
bool FSubstrateMaterialInfo::PushSubstrateTreeStack()
```

AST · строки 892–896

```
894 Записывает в bOutOfStackDepthWhenParsing значение bOutOfStackDepthWhenParsing || (++ParsingStackDepth > SUBSTRATE_TREE_MAX_DEPTH)
895 Возвращает !bOutOfStackDepthWhenParsing
```

<a id="sym-1293717"></a>

## FSubstrateMaterialInfo::PopSubstrateTreeStack

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 897 · function

```
void FSubstrateMaterialInfo::PopSubstrateTreeStack()
```

AST · строки 897–901

```
899 Операция — ParsingStackDepth--
900 Вызывает check(ParsingStackDepth >= 0)
```

<a id="sym-1293718"></a>

## FSubstrateMaterialInfo::GetSubstrateTreeOutOfStackDepthOccurred

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 902 · function

```
bool FSubstrateMaterialInfo::GetSubstrateTreeOutOfStackDepthOccurred()
```

AST · строки 902–905

```
904 Возвращает bOutOfStackDepthWhenParsing
```

<a id="sym-1293719"></a>

## IsVirtualSamplerType

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 972 · function

```
bool IsVirtualSamplerType(EMaterialSamplerType Value)
```

AST · строки 972–975

```
974 Возвращает ((int32)Value >= (int32)SAMPLERTYPE_VirtualColor && (int32)Value <= (int32)SAMPLERTYPE_VirtualLinearGrayscale)
```

<a id="sym-1293720"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1179 · prototype

```
DECLARE_DELEGATE_OneParam(FOnConstraintBroken,int32)
```

Явное объявление · строки 1179–1179

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConstraintBroken,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1293721"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1180 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnConstraintViolated,int32,float,float)
```

Явное объявление · строки 1180–1180

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConstraintViolated,int32,float,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1293722"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1181 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPlasticDeformation,int32)
```

Явное объявление · строки 1181–1181

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPlasticDeformation,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1293723"></a>

## LexToString

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1398 · prototype

```
const TCHAR * LexToString(const EWorldType::Type Value)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326841)

<a id="sym-1293724"></a>

## FResponseChannel::FResponseChannel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1427 · function

```
FResponseChannel::FResponseChannel()
```

AST · строки 1427–1428

```
1428 Инициализирует — : Response(ECR_Block)
1428 Пустое тело функции.
```

<a id="sym-1293725"></a>

## FResponseChannel::FResponseChannel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1430 · function

```
FResponseChannel::FResponseChannel(FName InChannel,ECollisionResponse InResponse)
```

AST · строки 1430–1432

```
1431 Инициализирует — : Channel(InChannel) , Response(InResponse)
1432 Пустое тело функции.
```

<a id="sym-1293726"></a>

## FResponseChannel::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1434 · function

```
bool FResponseChannel::operator ==(const FResponseChannel & Other) const
```

AST · строки 1434–1437

```
1436 Возвращает Channel == Other.Channel && Response == Other.Response
```

<a id="sym-1293727"></a>

## FCollisionResponseContainer::FCollisionResponseContainer

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1749 · prototype

```
FCollisionResponseContainer::FCollisionResponseContainer()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345611)

Комментарий исходника

```
This constructor will set all channels to ECR_Block
```

<a id="sym-1293728"></a>

## FCollisionResponseContainer::FCollisionResponseContainer

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1750 · prototype

```
FCollisionResponseContainer::FCollisionResponseContainer(ECollisionResponse DefaultResponse)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345612)

<a id="sym-1293729"></a>

## FCollisionResponseContainer::SetResponse

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1753 · prototype

```
bool FCollisionResponseContainer::SetResponse(ECollisionChannel Channel,ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345607)

Комментарий исходника

```
Set the response of a particular channel in the structure.
```

<a id="sym-1293730"></a>

## FCollisionResponseContainer::SetAllChannels

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1756 · prototype

```
bool FCollisionResponseContainer::SetAllChannels(ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345608)

Комментарий исходника

```
Set all channels to the specified response
```

<a id="sym-1293731"></a>

## FCollisionResponseContainer::ReplaceChannels

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1759 · prototype

```
bool FCollisionResponseContainer::ReplaceChannels(ECollisionResponse OldResponse,ECollisionResponse NewResponse)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345609)

Комментарий исходника

```
Replace the channels matching the old response with the new response
```

<a id="sym-1293732"></a>

## FCollisionResponseContainer::GetResponse

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1762 · function

```
ECollisionResponse FCollisionResponseContainer::GetResponse(ECollisionChannel Channel) const
```

AST · строки 1762–1762

```
1762 Возвращает (ECollisionResponse)EnumArray[Channel]
```

<a id="sym-1293733"></a>

## FCollisionResponseContainer::UpdateResponsesFromArray

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1765 · prototype

```
void FCollisionResponseContainer::UpdateResponsesFromArray(TArray<FResponseChannel> & ChannelResponses)
```

Комментарий исходника

```
Set all channels from ChannelResponse Array *
```

<a id="sym-1293734"></a>

## FCollisionResponseContainer::FillArrayFromResponses

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1766 · prototype

```
int32 FCollisionResponseContainer::FillArrayFromResponses(TArray<FResponseChannel> & ChannelResponses)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293735"></a>

## FCollisionResponseContainer::CreateMinContainer

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1769 · prototype

```
FCollisionResponseContainer FCollisionResponseContainer::CreateMinContainer(const FCollisionResponseContainer & A,const FCollisionResponseContainer & B)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345610)

Комментарий исходника

```
Take two response containers and create a new container where each element is the 'min' of the two inputs (ie Ignore and Block results in Ignore)
```

<a id="sym-1293736"></a>

## FCollisionResponseContainer::GetDefaultResponseContainer

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1772 · function

```
const struct FCollisionResponseContainer & FCollisionResponseContainer::GetDefaultResponseContainer()
```

Границы Ctags · строки 1772–1772

```
1772 Возвращает DefaultResponseContainer
```

<a id="sym-1293737"></a>

## FCollisionResponseContainer::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1774 · function

```
bool FCollisionResponseContainer::operator ==(const FCollisionResponseContainer & Other) const
```

AST · строки 1774–1777

```
1776 Возвращает FMemory::Memcmp(EnumArray, Other.EnumArray, sizeof(Other.EnumArray)) == 0
```

<a id="sym-1293738"></a>

## FCollisionResponseContainer::operator !=

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1778 · function

```
bool FCollisionResponseContainer::operator !=(const FCollisionResponseContainer & Other) const
```

AST · строки 1778–1781

```
1780 Возвращает FMemory::Memcmp(EnumArray, Other.EnumArray, sizeof(Other.EnumArray)) != 0
```

<a id="sym-1293739"></a>

## FCollisionEnabledMask::FCollisionEnabledMask

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1832 · prototype

```
FCollisionEnabledMask::FCollisionEnabledMask(int8 InBits=0)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345613)

<a id="sym-1293740"></a>

## FCollisionEnabledMask::FCollisionEnabledMask

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1833 · prototype

```
FCollisionEnabledMask::FCollisionEnabledMask(ECollisionEnabled::Type CollisionEnabled)
```

[Разбор связанной реализации](symbols-1346.md#sym-1345614)

<a id="sym-1293741"></a>

## FCollisionEnabledMask::operator int8

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1835 · prototype

```
FCollisionEnabledMask::operator int8() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345615)

<a id="sym-1293742"></a>

## FCollisionEnabledMask::operator bool

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1836 · prototype

```
FCollisionEnabledMask::operator bool() const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345616)

<a id="sym-1293743"></a>

## FCollisionEnabledMask::operator &

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1837 · prototype

```
FCollisionEnabledMask FCollisionEnabledMask::operator &(const FCollisionEnabledMask Other) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345617)

<a id="sym-1293744"></a>

## FCollisionEnabledMask::operator &

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1838 · prototype

```
FCollisionEnabledMask FCollisionEnabledMask::operator &(const ECollisionEnabled::Type Other) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345618)

<a id="sym-1293745"></a>

## FCollisionEnabledMask::operator |

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1839 · prototype

```
FCollisionEnabledMask FCollisionEnabledMask::operator |(const FCollisionEnabledMask Other) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345619)

<a id="sym-1293746"></a>

## FCollisionEnabledMask::operator |

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1840 · prototype

```
FCollisionEnabledMask FCollisionEnabledMask::operator |(const ECollisionEnabled::Type Other) const
```

[Разбор связанной реализации](symbols-1346.md#sym-1345620)

<a id="sym-1293747"></a>

## operator &

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1843 · prototype

```
FCollisionEnabledMask operator &(const ECollisionEnabled::Type A,const ECollisionEnabled::Type B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293748"></a>

## operator &

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1844 · prototype

```
FCollisionEnabledMask operator &(const ECollisionEnabled::Type A,const FCollisionEnabledMask B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293749"></a>

## operator |

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1845 · prototype

```
FCollisionEnabledMask operator |(const ECollisionEnabled::Type A,const ECollisionEnabled::Type B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293750"></a>

## operator |

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1846 · prototype

```
FCollisionEnabledMask operator |(const ECollisionEnabled::Type A,const FCollisionEnabledMask B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1293751"></a>

## CollisionEnabledHasPhysics

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1848 · function

```
bool CollisionEnabledHasPhysics(ECollisionEnabled::Type CollisionEnabled)
```

AST · строки 1848–1852

```
1850 Возвращает (CollisionEnabled == ECollisionEnabled::PhysicsOnly) || (CollisionEnabled == ECollisionEnabled::QueryAndPhysics)
```

<a id="sym-1293752"></a>

## CollisionEnabledHasQuery

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1854 · function

```
bool CollisionEnabledHasQuery(ECollisionEnabled::Type CollisionEnabled)
```

AST · строки 1854–1859

```
1856 Возвращает (CollisionEnabled == ECollisionEnabled::QueryOnly) || (CollisionEnabled == ECollisionEnabled::QueryAndPhysics) || (CollisionEnabled == ECollisionEnabled::QueryAndProbe)
```

<a id="sym-1293753"></a>

## CollisionEnabledHasProbe

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1861 · function

```
bool CollisionEnabledHasProbe(ECollisionEnabled::Type CollisionEnabled)
```

AST · строки 1861–1865

```
1863 Возвращает (CollisionEnabled == ECollisionEnabled::ProbeOnly) || (CollisionEnabled == ECollisionEnabled::QueryAndProbe)
```

<a id="sym-1293754"></a>

## CollisionEnabledIntersection

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1867 · function

```
ECollisionEnabled::Type CollisionEnabledIntersection(ECollisionEnabled::Type CollisionEnabledA,ECollisionEnabled::Type CollisionEnabledB)
```

AST · строки 1867–1906

```
1883 Объявляет — using namespace ECollisionEnabled;
1884 Объявляет — static constexpr ECollisionEnabled::Type IntersectionMatrix[5][5] = { /* | QueryOnly PhysicsOnly QueryAndPhysics ProbeOnly QueryAndProbe */ /*-----------------+------------------------------------------------------------------------------------------*/ /* QueryOnly | */ { QueryOnly, NoCollision, QueryOnly, NoCollision, QueryOnly }, /* PhysicsOnly | */ { NoCollision, PhysicsOnly, PhysicsOnly, ProbeOnly, ProbeOnly }, /* QueryAndPhysics | */ { QueryOnly, PhysicsOnly, QueryAndPhysics, ProbeOnly, QueryAndProbe }, /* ProbeOnly | */ { NoCollision, ProbeOnly, ProbeOnly, ProbeOnly, ProbeOnly }, /* QueryAndProbe | */ { QueryOnly, ProbeOnly, QueryAndProbe, ProbeOnly, QueryAndProbe } };
1897 Объявляет — const int32 IndexA = (int32)CollisionEnabledA - 1;
1898 Объявляет — const int32 IndexB = (int32)CollisionEnabledB - 1;
1899 Если (IndexA >= 0 && IndexB >= 0)
1901   Возвращает IntersectionMatrix[IndexA][IndexB]
1905 Возвращает ECollisionEnabled::NoCollision
```

<a id="sym-1293755"></a>

## CollisionEnabledFromFlags

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1909 · function

```
ECollisionEnabled::Type CollisionEnabledFromFlags(const bool bQuery,const bool bPhysics,const bool bProbe)
```

AST · строки 1909–1933

```
1912 Объявляет — const int32 QueryBit = static_cast<uint32>(bQuery);
1913 Объявляет — const int32 PhysicsBit = static_cast<uint32>(bPhysics);
1914 Объявляет — const int32 ProbeBit = static_cast<uint32>(bProbe);
1929 Возвращает static_cast<ECollisionEnabled::Type>( (QueryBit << 0) | (PhysicsBit & (~ProbeBit)) << 1 | (ProbeBit << 2))
```

<a id="sym-1293756"></a>

## CollisionEnabledToFlags

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 1936 · function

```
void CollisionEnabledToFlags(const ECollisionEnabled::Type CollisionEnabled,bool & bQuery,bool & bPhysics,bool & bProbe)
```

AST · строки 1936–1942

```
1938 Объявляет — const int32 Bits = static_cast<int32>(CollisionEnabled);
1939 Записывает в bQuery значение ((Bits & 0x1) != 0)
1940 Записывает в bPhysics значение ((Bits & 0x2) != 0)
1941 Записывает в bProbe значение ((Bits & 0x4) != 0)
```

<a id="sym-1293757"></a>

## FRigidBodyErrorCorrection::FRigidBodyErrorCorrection

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2019 · function

```
FRigidBodyErrorCorrection::FRigidBodyErrorCorrection()
```

AST · строки 2019–2033

```
2020 Инициализирует — : PingExtrapolation(0.1f) , PingLimit(100.f) , ErrorPerLinearDifference(1.0f) , ErrorPerAngularDifference(1.0f) , MaxRestoredStateError(1.0f) , MaxLinearHardSnapDistance(400.f) , PositionLerp(0.0f) , AngleLerp(0.4f) , LinearVelocityCoefficient(100.0f) , AngularVelocityCoefficient(10.0f) , ErrorAccumulationSeconds(0.5f) , ErrorAccumulationDistanceSq(15.0f) , ErrorAccumulationSimilarity(100.0f)
2033 Пустое тело функции.
```

<a id="sym-1293758"></a>

## FRigidBodyContactInfo::FRigidBodyContactInfo

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2065 · function

```
FRigidBodyContactInfo::FRigidBodyContactInfo()
```

AST · строки 2065–2075

```
2066 Инициализирует — : ContactPosition(ForceInit) , ContactNormal(ForceInit) , ContactPenetration(0) , bContactProbe(false)
2071 Цикл — for (int32 ElementIndex = 0; ElementIndex < 2; ElementIndex++)
2073   Записывает в PhysMaterial[ElementIndex] значение nullptr
```

<a id="sym-1293759"></a>

## FRigidBodyContactInfo::FRigidBodyContactInfo

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2077 · function

```
FRigidBodyContactInfo::FRigidBodyContactInfo(const FVector & InContactPosition,const FVector & InContactNormal,float InPenetration,bool bInProbe,UPhysicalMaterial * InPhysMat0,UPhysicalMaterial * InPhysMat1)
```

AST · строки 2077–2090

```
2083 Инициализирует — : ContactPosition(InContactPosition) , ContactNormal(InContactNormal) , ContactPenetration(InPenetration) , bContactProbe(bInProbe)
2088 Записывает в PhysMaterial[0] значение InPhysMat0
2089 Записывает в PhysMaterial[1] значение InPhysMat1
```

<a id="sym-1293760"></a>

## FRigidBodyContactInfo::SwapOrder

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2093 · prototype

```
void FRigidBodyContactInfo::SwapOrder()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345606)

Комментарий исходника

```
Swap the order of info in this info
```

<a id="sym-1293761"></a>

## FCollisionImpactData::FCollisionImpactData

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2120 · function

```
FCollisionImpactData::FCollisionImpactData()
```

AST · строки 2120–2124

```
2121 Инициализирует — : TotalNormalImpulse(ForceInit) , TotalFrictionImpulse(ForceInit) , bIsVelocityDeltaUnderThreshold(true)
2124 Пустое тело функции.
```

<a id="sym-1293762"></a>

## FCollisionImpactData::SwapContactOrders

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2127 · prototype

```
void FCollisionImpactData::SwapContactOrders()
```

[Разбор связанной реализации](symbols-1346.md#sym-1345605)

Комментарий исходника

```
Iterate over ContactInfos array and swap order of information
```

<a id="sym-1293763"></a>

## FFractureEffect::FFractureEffect

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2144 · function

```
FFractureEffect::FFractureEffect()
```

AST · строки 2144–2147

```
2145 Инициализирует — : ParticleSystem(nullptr) , Sound(nullptr)
2147 Пустое тело функции.
```

<a id="sym-1293764"></a>

## FBasedPosition::FBasedPosition

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2173 · prototype

```
FBasedPosition::FBasedPosition()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318127)

<a id="sym-1293765"></a>

## FBasedPosition::FBasedPosition

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2174 · prototype

```
FBasedPosition::FBasedPosition(class AActor * InBase,const FVector & InPosition)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318128)

<a id="sym-1293766"></a>

## FBasedPosition::operator *

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2177 · prototype

```
FVector FBasedPosition::operator *() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318130)

Комментарий исходника

```
Retrieve world location of this position
```

<a id="sym-1293767"></a>

## FBasedPosition::Set

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2180 · prototype

```
void FBasedPosition::Set(class AActor * InBase,const FVector & InPosition)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318131)

Комментарий исходника

```
Updates base/position
```

<a id="sym-1293768"></a>

## FBasedPosition::Clear

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2183 · prototype

```
void FBasedPosition::Clear()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318132)

Комментарий исходника

```
Clear base/position
```

<a id="sym-1293769"></a>

## FRotationConversionCache::FRotationConversionCache

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2191 · function

```
FRotationConversionCache::FRotationConversionCache()
```

AST · строки 2191–2193

```
2192 Пустое тело функции.
```

<a id="sym-1293770"></a>

## FRotationConversionCache::RotatorToQuat

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2196 · function

```
FQuat FRotationConversionCache::RotatorToQuat(const FRotator & InRotator) const
```

AST · строки 2196–2205

```
2198 Объявляет — FPayload& Payload = GetOrCreatePayload();
2199 Если (LIKELY(Payload.CachedRotator != InRotator))
2201   Записывает в Payload.CachedRotator значение InRotator.GetNormalized()
2202   Записывает в Payload.CachedQuat значение Payload.CachedRotator.Quaternion()
2204 Возвращает Payload.CachedQuat
```

<a id="sym-1293771"></a>

## FRotationConversionCache::RotatorToQuat_ReadOnly

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2208 · function

```
FQuat FRotationConversionCache::RotatorToQuat_ReadOnly(const FRotator & InRotator) const
```

AST · строки 2208–2219

```
2210 Если (LIKELY(PayloadPtr.IsValid()))
2212   Объявляет — FPayload& Payload = *PayloadPtr;
2213   Если (LIKELY(Payload.CachedRotator == InRotator))
2215     Возвращает Payload.CachedQuat
2218 Возвращает InRotator.Quaternion()
```

<a id="sym-1293772"></a>

## FRotationConversionCache::QuatToRotator

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2222 · function

```
FRotator FRotationConversionCache::QuatToRotator(const FQuat & InQuat) const
```

AST · строки 2222–2231

```
2224 Объявляет — FPayload& Payload = GetOrCreatePayload();
2225 Если (LIKELY(Payload.CachedQuat != InQuat))
2227   Записывает в Payload.CachedQuat значение InQuat.GetNormalized()
2228   Записывает в Payload.CachedRotator значение Payload.CachedQuat.Rotator()
2230 Возвращает Payload.CachedRotator
```

<a id="sym-1293773"></a>

## FRotationConversionCache::QuatToRotator_ReadOnly

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2234 · function

```
FRotator FRotationConversionCache::QuatToRotator_ReadOnly(const FQuat & InQuat) const
```

AST · строки 2234–2245

```
2236 Если (LIKELY(PayloadPtr.IsValid()))
2238   Объявляет — FPayload& Payload = *PayloadPtr;
2239   Если (LIKELY(Payload.CachedQuat == InQuat))
2241     Возвращает Payload.CachedRotator
2244 Возвращает InQuat.GetNormalized().Rotator()
```

<a id="sym-1293774"></a>

## FRotationConversionCache::NormalizedQuatToRotator

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2248 · function

```
FRotator FRotationConversionCache::NormalizedQuatToRotator(const FQuat & InNormalizedQuat) const
```

AST · строки 2248–2257

```
2250 Объявляет — FPayload& Payload = GetOrCreatePayload();
2251 Если (LIKELY(Payload.CachedQuat != InNormalizedQuat))
2253   Записывает в Payload.CachedQuat значение InNormalizedQuat
2254   Записывает в Payload.CachedRotator значение InNormalizedQuat.Rotator()
2256 Возвращает Payload.CachedRotator
```

<a id="sym-1293775"></a>

## FRotationConversionCache::NormalizedQuatToRotator_ReadOnly

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2260 · function

```
FRotator FRotationConversionCache::NormalizedQuatToRotator_ReadOnly(const FQuat & InNormalizedQuat) const
```

AST · строки 2260–2271

```
2262 Если (LIKELY(PayloadPtr.IsValid()))
2264   Объявляет — FPayload& Payload = *PayloadPtr;
2265   Если (LIKELY(Payload.CachedQuat == InNormalizedQuat))
2267     Возвращает Payload.CachedRotator
2270 Возвращает InNormalizedQuat.Rotator()
```

<a id="sym-1293776"></a>

## FRotationConversionCache::GetCachedQuat

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2274 · function

```
FQuat FRotationConversionCache::GetCachedQuat() const
```

AST · строки 2274–2281

```
2276 Если (UNLIKELY(!PayloadPtr.IsValid()))
2278   Возвращает FQuat::Identity
2280 Возвращает PayloadPtr->CachedQuat
```

<a id="sym-1293777"></a>

## FRotationConversionCache::GetCachedRotator

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2284 · function

```
FRotator FRotationConversionCache::GetCachedRotator() const
```

AST · строки 2284–2291

```
2286 Если (UNLIKELY(!PayloadPtr.IsValid()))
2288   Возвращает FRotator::ZeroRotator
2290 Возвращает PayloadPtr->CachedRotator
```

<a id="sym-1293778"></a>

## FRotationConversionCache::operator =

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2293 · function

```
FRotationConversionCache & FRotationConversionCache::operator =(const FRotationConversionCache & Other)
```

Границы Ctags · строки 2293–2302

```
2295 Если (LIKELY(PayloadPtr.IsValid() || Other.PayloadPtr.IsValid()))
2297   Объявляет — FPayload& Payload = GetOrCreatePayload();
2298   Записывает в Payload.CachedQuat значение Other.GetCachedQuat()
2299   Записывает в Payload.CachedRotator значение Other.GetCachedRotator()
2301 Возвращает *this
```

<a id="sym-1293779"></a>

## FRotationConversionCache::FPayload::FPayload

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2311 · function

```
FRotationConversionCache::FPayload::FPayload()
```

AST · строки 2311–2314

```
2312 Инициализирует — : CachedQuat(FQuat::Identity) , CachedRotator(FRotator::ZeroRotator)
2314 Пустое тело функции.
```

<a id="sym-1293780"></a>

## FRotationConversionCache::GetOrCreatePayload

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2317 · function

```
FPayload & FRotationConversionCache::GetOrCreatePayload() const
```

Границы Ctags · строки 2317–2324

```
2319 Если (UNLIKELY(!PayloadPtr.IsValid()))
2321   Записывает в PayloadPtr значение MakeUnique<FPayload>()
2323 Возвращает *PayloadPtr
```

<a id="sym-1293781"></a>

## FSubtitleCue::FSubtitleCue

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2343 · function

```
FSubtitleCue::FSubtitleCue()
```

AST · строки 2343–2345

```
2344 Инициализирует — : Time(0)
2345 Пустое тело функции.
```

<a id="sym-1293782"></a>

## FLightmassLightSettings::FLightmassLightSettings

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2369 · function

```
FLightmassLightSettings::FLightmassLightSettings()
```

AST · строки 2369–2373

```
2370 Инициализирует — : IndirectLightingSaturation(1.0f) , ShadowExponent(2.0f) , bUseAreaShadowsForStationaryLight(false)
2373 Пустое тело функции.
```

<a id="sym-1293783"></a>

## FLightmassDirectionalLightSettings::FLightmassDirectionalLightSettings

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2393 · function

```
FLightmassDirectionalLightSettings::FLightmassDirectionalLightSettings()
```

AST · строки 2393–2396

```
2394 Инициализирует — : LightSourceAngle(1.0f)
2395 Пустое тело функции.
```

<a id="sym-1293784"></a>

## FLightmassPrimitiveSettings::FLightmassPrimitiveSettings

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2448 · function

```
FLightmassPrimitiveSettings::FLightmassPrimitiveSettings()
```

AST · строки 2448–2459

```
2450 Записывает в bUseTwoSidedLighting значение false
2451 Записывает в bShadowIndirectOnly значение false
2452 Записывает в bUseEmissiveForStaticLighting значение false
2453 Записывает в bUseVertexNormalForHemisphereGather значение false
2454 Записывает в EmissiveLightFalloffExponent значение 8.0f
2455 Записывает в EmissiveLightExplicitInfluenceRadius значение 0.0f
2456 Записывает в EmissiveBoost значение 1.0f
2457 Записывает в DiffuseBoost значение 1.0f
2458 Записывает в FullyOccludedSamplesFraction значение 1.0f
```

<a id="sym-1293785"></a>

## operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2461 · function

```
bool operator ==(const FLightmassPrimitiveSettings & A,const FLightmassPrimitiveSettings & B)
```

AST · строки 2461–2477

```
2464 Если ((A.bUseTwoSidedLighting != B.bUseTwoSidedLighting) || (A.bShadowIndirectOnly != B.bShadowIndirectOnly) || (A.bUseEmissiveForStaticLighting != B.bUseEmissiveForStaticLighting) || (A.bUseVertexNormalForHemisphereGather != B.bUseVertexNormalForHemisphereGather) || (fabsf(A.EmissiveLightFalloffExponent - B.EmissiveLightFalloffExponent) > UE_SMALL_NUMBER) || (fabsf(A.EmissiveLightExplicitInfluenceRadius - B.EmissiveLightExplicitInfluenceRadius) > UE_SMALL_NUMBER) || (fabsf(A.EmissiveBoost - B.EmissiveBoost) > UE_SMALL_NUMBER) || (fabsf(A.DiffuseBoost - B.DiffuseBoost) > UE_SMALL_NUMBER) || (fabsf(A.FullyOccludedSamplesFraction - B.FullyOccludedSamplesFraction) > UE_SMALL_NUMBER))
2474   Возвращает false
2476 Возвращает true
```

<a id="sym-1293786"></a>

## FLightmassDebugOptions::FLightmassDebugOptions

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2574 · prototype

```
FLightmassDebugOptions::FLightmassDebugOptions()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326836)

<a id="sym-1293787"></a>

## FSwarmDebugOptions::FSwarmDebugOptions

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2602 · function

```
FSwarmDebugOptions::FSwarmDebugOptions()
```

AST · строки 2602–2607

```
2603 Инициализирует — : bDistributionEnabled(true) , bForceContentExport(false) , bInitialized(false)
2606 Пустое тело функции.
```

<a id="sym-1293788"></a>

## FSwarmDebugOptions::Touch

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2611 · prototype

```
void FSwarmDebugOptions::Touch()
```

Комментарий исходника

```
@todo For some reason, the global instance is not initializing to the default settings...
Be sure to update this function to properly set the desired initial values!!!!
```

<a id="sym-1293789"></a>

## TeleportFlagToEnum

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2647 · function

```
ETeleportType TeleportFlagToEnum(bool bTeleport)
```

Выбирает возвращаемое выражение по условию bTeleport. При истинном условии вычисляется ETeleportType::TeleportPhysics, при ложном — ETeleportType::None.

AST · строки 2647–2647

```
2647 Возвращает bTeleport ? ETeleportType::TeleportPhysics : ETeleportType::None
```

<a id="sym-1293790"></a>

## TeleportEnumToFlag

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2648 · function

```
bool TeleportEnumToFlag(ETeleportType Teleport)
```

Результат определяет оператор == для левого операнда ETeleportType::TeleportPhysics и правого операнда Teleport.

AST · строки 2648–2648

```
2648 Возвращает ETeleportType::TeleportPhysics == Teleport
```

<a id="sym-1293791"></a>

## FMTDResult::FMTDResult

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2664 · function

```
FMTDResult::FMTDResult()
```

AST · строки 2664–2667

```
2666 Вызывает FMemory::Memzero(this, sizeof(FMTDResult))
```

<a id="sym-1293792"></a>

## FAnimSlotDesc::FAnimSlotDesc

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2684 · function

```
FAnimSlotDesc::FAnimSlotDesc()
```

AST · строки 2684–2686

```
2685 Инициализирует — : NumChannels(0)
2686 Пустое тело функции.
```

<a id="sym-1293793"></a>

## FAnimUpdateRateParameters::FAnimUpdateRateParameters

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2807 · function

```
FAnimUpdateRateParameters::FAnimUpdateRateParameters()
```

AST · строки 2807–2827

```
2808 Инициализирует — : OptimizeMode(TrailMode) , ShiftBucket(EUpdateRateShiftBucket::ShiftBucket0) , bInterpolateSkippedFrames(false) , bShouldUseLodMap(false) , bShouldUseMinLod(false) , bSkipUpdate(false) , bSkipEvaluation(false) , UpdateRate(1) , EvaluationRate(1) , TickedPoseOffestTime(0.f) , AdditionalTime(0.f) , ThisTickDelta(0.f) , BaseNonRenderedUpdateRate(4) , MaxEvalRateForInterpolation(4) , SkippedUpdateFrames(0) , SkippedEvalFrames(0)
2825 Вызывает BaseVisibleDistanceFactorThesholds.Add(0.24f)
2826 Вызывает BaseVisibleDistanceFactorThesholds.Add(0.12f)
```

<a id="sym-1293794"></a>

## FAnimUpdateRateParameters::SetTrailMode

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2836 · prototype

```
void FAnimUpdateRateParameters::SetTrailMode(float DeltaTime,uint8 UpdateRateShift,int32 NewUpdateRate,int32 NewEvaluationRate,bool bNewInterpSkippedFrames)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322896)

Комментарий исходника

```
Set parameters and verify inputs for Trail Mode (original behaviour - skip frames, track skipped time and then catch up afterwards).
@param : UpdateRateShift. Shift our update frames so that updates across all skinned components are staggered
@param : NewUpdateRate. How often animation will be updated/ticked. 1 = every frame, 2 = every 2 frames, etc.
@param : NewEvaluationRate. How often animation will be evaluated. 1 = every frame, 2 = every 2 frames, etc.
@param : bNewInterpSkippedFrames. When skipping a frame, should it be interpolated or frozen?
```

<a id="sym-1293795"></a>

## FAnimUpdateRateParameters::SetLookAheadMode

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2843 · prototype

```
void FAnimUpdateRateParameters::SetLookAheadMode(float DeltaTime,uint8 UpdateRateShift,float LookAheadAmount)
```

[Разбор связанной реализации](symbols-1323.md#sym-1322897)

Комментарий исходника

```
Set parameters and verify inputs for Lookahead mode, which handles Root Motion
@param : UpdateRateShift. Shift our update frames so that updates across all skinned components are staggered
@param : LookAheadAmount. Amount of time to look ahead and predict movement
```

<a id="sym-1293796"></a>

## FAnimUpdateRateParameters::GetInterpolationAlpha

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2846 · prototype

```
float FAnimUpdateRateParameters::GetInterpolationAlpha() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322898)

Комментарий исходника

```
Amount to interpolate bone transforms
```

<a id="sym-1293797"></a>

## FAnimUpdateRateParameters::GetRootMotionInterp

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2849 · prototype

```
float FAnimUpdateRateParameters::GetRootMotionInterp() const
```

[Разбор связанной реализации](symbols-1323.md#sym-1322899)

Комментарий исходника

```
Amount to interpoilate root motion
```

<a id="sym-1293798"></a>

## FAnimUpdateRateParameters::DoEvaluationRateOptimizations

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2852 · function

```
bool FAnimUpdateRateParameters::DoEvaluationRateOptimizations() const
```

AST · строки 2852–2855

```
2854 Возвращает OptimizeMode == LookAheadMode || EvaluationRate > 1
```

<a id="sym-1293799"></a>

## FAnimUpdateRateParameters::ShouldSkipUpdate

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2858 · function

```
bool FAnimUpdateRateParameters::ShouldSkipUpdate() const
```

AST · строки 2858–2861

```
2860 Возвращает bSkipUpdate
```

<a id="sym-1293800"></a>

## FAnimUpdateRateParameters::ShouldSkipEvaluation

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2864 · function

```
bool FAnimUpdateRateParameters::ShouldSkipEvaluation() const
```

AST · строки 2864–2867

```
2866 Возвращает bSkipEvaluation
```

<a id="sym-1293801"></a>

## FAnimUpdateRateParameters::ShouldInterpolateSkippedFrames

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2870 · function

```
bool FAnimUpdateRateParameters::ShouldInterpolateSkippedFrames() const
```

AST · строки 2870–2873

```
2872 Возвращает bInterpolateSkippedFrames
```

<a id="sym-1293802"></a>

## FAnimUpdateRateParameters::GetTimeAdjustment

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2876 · function

```
float FAnimUpdateRateParameters::GetTimeAdjustment()
```

AST · строки 2876–2879

```
2878 Возвращает AdditionalTime
```

<a id="sym-1293803"></a>

## FAnimUpdateRateParameters::GetUpdateRateDebugColor

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2882 · function

```
FColor FAnimUpdateRateParameters::GetUpdateRateDebugColor() const
```

AST · строки 2882–2902

```
2884 Если (OptimizeMode == TrailMode)
2886   Выбор ветви — switch (UpdateRate)
2888     Ветка 1
2888       Возвращает FColor::Red
2889     Ветка 2
2889       Возвращает FColor::Green
2890     Ветка 3
2890       Возвращает FColor::Blue
2892   Возвращает FColor::Black
2894 Иначе
2896   Если (bSkipUpdate)
2898     Возвращает FColor::Yellow
2900   Возвращает FColor::Green
```

<a id="sym-1293804"></a>

## FPOV::FPOV

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2923 · function

```
FPOV::FPOV()
```

AST · строки 2923–2925

```
2924 Инициализирует — : Location(ForceInit),Rotation(ForceInit), FOV(90.0f)
2925 Пустое тело функции.
```

<a id="sym-1293805"></a>

## FPOV::FPOV

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2927 · function

```
FPOV::FPOV(FVector InLocation,FRotator InRotation,float InFOV)
```

AST · строки 2927–2929

```
2928 Инициализирует — : Location(InLocation), Rotation(InRotation), FOV(InFOV)
2929 Пустое тело функции.
```

<a id="sym-1293806"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 2932 · function

```
FArchive & operator <<(FArchive & Ar,FPOV & POV)
```

Границы Ctags · строки 2932–2935

```
2934 Возвращает Ar << POV.Location << POV.Rotation << POV.FOV
```

<a id="sym-1293807"></a>

## FMeshBuildSettings::FMeshBuildSettings

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3036 · function

```
FMeshBuildSettings::FMeshBuildSettings()
```

AST · строки 3036–3060

```
3037 Инициализирует — : bUseMikkTSpace(true) , bRecomputeNormals(true) , bRecomputeTangents(true) , bComputeWeightedNormals(false) , bRemoveDegenerates(true) , bBuildReversedIndexBuffer(true) , bUseHighPrecisionTangentBasis(false) , bUseFullPrecisionUVs(false) , bUseBackwardsCompatibleF16TruncUVs(false) , bGenerateLightmapUVs(true) , bGenerateDistanceFieldAsIfTwoSided(false) , bSupportFaceRemap(false) , MinLightmapResolution(64) , SrcLightmapIndex(0) , DstLightmapIndex(1) , BuildScale_DEPRECATED(1.0f) , BuildScale3D(1.0f, 1.0f, 1.0f) , DistanceFieldResolutionScale(1.0f) #if WITH_EDITORONLY_DATA , DistanceFieldBias_DEPRECATED(0.0f) #endif , DistanceFieldReplacementMesh(nullptr) , MaxLumenMeshCards(12)
3060 Пустое тело функции.
```

<a id="sym-1293808"></a>

## FMeshBuildSettings::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3063 · function

```
bool FMeshBuildSettings::operator ==(const FMeshBuildSettings & Other) const
```

AST · строки 3063–3083

```
3065 Возвращает bRecomputeNormals == Other.bRecomputeNormals && bRecomputeTangents == Other.bRecomputeTangents && bComputeWeightedNormals == Other.bComputeWeightedNormals && bUseMikkTSpace == Other.bUseMikkTSpace && bRemoveDegenerates == Other.bRemoveDegenerates && bBuildReversedIndexBuffer == Other.bBuildReversedIndexBuffer && bUseHighPrecisionTangentBasis == Other.bUseHighPrecisionTangentBasis && bUseFullPrecisionUVs == Other.bUseFullPrecisionUVs && bUseBackwardsCompatibleF16TruncUVs == Other.bUseBackwardsCompatibleF16TruncUVs && bGenerateLightmapUVs == Other.bGenerateLightmapUVs && MinLightmapResolution == Other.MinLightmapResolution && SrcLightmapIndex == Other.SrcLightmapIndex && DstLightmapIndex == Other.DstLightmapIndex && BuildScale3D == Other.BuildScale3D && DistanceFieldResolutionScale == Other.DistanceFieldResolutionScale && bGenerateDistanceFieldAsIfTwoSided == Other.bGenerateDistanceFieldAsIfTwoSided && DistanceFieldReplacementMesh == Other.DistanceFieldReplacementMesh && MaxLumenMeshCards == Other.MaxLumenMeshCards
```

<a id="sym-1293809"></a>

## FMeshBuildSettings::operator !=

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3086 · function

```
bool FMeshBuildSettings::operator !=(const FMeshBuildSettings & Other) const
```

AST · строки 3086–3089

```
3088 Возвращает !(*this == Other)
```

<a id="sym-1293810"></a>

## FSkeletalMeshBuildSettings::FSkeletalMeshBuildSettings

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3167 · function

```
FSkeletalMeshBuildSettings::FSkeletalMeshBuildSettings()
```

AST · строки 3167–3183

```
3168 Инициализирует — : bRecomputeNormals(true) , bRecomputeTangents(true) , bUseMikkTSpace(true) , bComputeWeightedNormals(false) , bRemoveDegenerates(true) , bUseHighPrecisionTangentBasis(false) , bUseHighPrecisionSkinWeights(false) , bUseFullPrecisionUVs(false) , bUseBackwardsCompatibleF16TruncUVs(false) , bOptimizeForInstancing(false) , ThresholdPosition(0.00002f) , ThresholdTangentNormal(0.00002f) , ThresholdUV(0.0009765625f) , MorphThresholdPosition(0.015f) , BoneInfluenceLimit(0)
3183 Пустое тело функции.
```

<a id="sym-1293811"></a>

## FSkeletalMeshBuildSettings::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3186 · function

```
bool FSkeletalMeshBuildSettings::operator ==(const FSkeletalMeshBuildSettings & Other) const
```

AST · строки 3186–3203

```
3188 Возвращает bRecomputeNormals == Other.bRecomputeNormals && bRecomputeTangents == Other.bRecomputeTangents && bUseMikkTSpace == Other.bUseMikkTSpace && bComputeWeightedNormals == Other.bComputeWeightedNormals && bRemoveDegenerates == Other.bRemoveDegenerates && bUseHighPrecisionTangentBasis == Other.bUseHighPrecisionTangentBasis && bUseHighPrecisionSkinWeights == Other.bUseHighPrecisionSkinWeights && bUseFullPrecisionUVs == Other.bUseFullPrecisionUVs && bUseBackwardsCompatibleF16TruncUVs == Other.bUseBackwardsCompatibleF16TruncUVs && bOptimizeForInstancing == Other.bOptimizeForInstancing && ThresholdPosition == Other.ThresholdPosition && ThresholdTangentNormal == Other.ThresholdTangentNormal && ThresholdUV == Other.ThresholdUV && MorphThresholdPosition == Other.MorphThresholdPosition && BoneInfluenceLimit == Other.BoneInfluenceLimit
```

<a id="sym-1293812"></a>

## FSkeletalMeshBuildSettings::operator !=

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3206 · function

```
bool FSkeletalMeshBuildSettings::operator !=(const FSkeletalMeshBuildSettings & Other) const
```

AST · строки 3206–3209

```
3208 Возвращает !(*this == Other)
```

<a id="sym-1293813"></a>

## FMeshDisplacementMap::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3235 · prototype

```
FMeshDisplacementMap::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293814"></a>

## FMeshDisplacementMap::FMeshDisplacementMap

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3246 · function

```
FMeshDisplacementMap::FMeshDisplacementMap()
```

AST · строки 3246–3247

```
3247 Пустое тело функции.
```

<a id="sym-1293815"></a>

## FMeshDisplacementMap::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3249 · function

```
bool FMeshDisplacementMap::operator ==(const FMeshDisplacementMap & Other) const
```

AST · строки 3249–3254

```
3251 Возвращает Texture == Other.Texture && Magnitude == Other.Magnitude && Center == Other.Center
```

<a id="sym-1293816"></a>

## FMeshDisplacementMap::operator !=

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3256 · function

```
bool FMeshDisplacementMap::operator !=(const FMeshDisplacementMap & Other) const
```

AST · строки 3256–3259

```
3258 Возвращает !(*this == Other)
```

<a id="sym-1293817"></a>

## FMeshNaniteSettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3282 · prototype

```
FMeshNaniteSettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293818"></a>

## FMeshNaniteSettings::FMeshNaniteSettings

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3388 · function

```
FMeshNaniteSettings::FMeshNaniteSettings()
```

AST · строки 3388–3395

```
3389 Инициализирует — : bEnabled(false) , bExplicitTangents(false) // TODO: Should this be the default? , bLerpUVs(true) , bSeparable(false) , bVoxelNDF(true) , bVoxelOpacity(false)
3395 Пустое тело функции.
```

<a id="sym-1293819"></a>

## FMeshNaniteSettings::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3399 · function

```
bool FMeshNaniteSettings::operator ==(const FMeshNaniteSettings & Other) const
```

AST · строки 3399–3434

```
3401 Если ( DisplacementMaps.Num() != Other.DisplacementMaps.Num() )
3402   Возвращает false
3404 Цикл — for( int32 i = 0; i < DisplacementMaps.Num(); i++ )
3406   Если ( DisplacementMaps[i] != Other.DisplacementMaps[i] )
3407     Возвращает false
3410 Возвращает bEnabled == Other.bEnabled && bExplicitTangents == Other.bExplicitTangents && bLerpUVs == Other.bLerpUVs && ShapePreservation == Other.ShapePreservation && PositionPrecision == Other.PositionPrecision && NormalPrecision == Other.NormalPrecision && TangentPrecision == Other.TangentPrecision && BoneWeightPrecision == Other.BoneWeightPrecision && TargetMinimumResidencyInKB == Other.TargetMinimumResidencyInKB && KeepPercentTriangles == Other.KeepPercentTriangles && TrimRelativeError == Other.TrimRelativeError && GenerateFallback == Other.GenerateFallback && FallbackTarget == Other.FallbackTarget && FallbackPercentTriangles == Other.FallbackPercentTriangles && FallbackRelativeError == Other.FallbackRelativeError && MaxEdgeLengthFactor == Other.MaxEdgeLengthFactor && DisplacementUVChannel == Other.DisplacementUVChannel && NumRays == Other.NumRays && VoxelLevel == Other.VoxelLevel && RayBackUp == Other.RayBackUp && bSeparable == Other.bSeparable && bVoxelNDF == Other.bVoxelNDF && bVoxelOpacity == Other.bVoxelOpacity && NaniteAssemblyData == Other.NaniteAssemblyData
```

<a id="sym-1293820"></a>

## FMeshNaniteSettings::operator !=

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3437 · function

```
bool FMeshNaniteSettings::operator !=(const FMeshNaniteSettings & Other) const
```

AST · строки 3437–3440

```
3439 Возвращает !(*this == Other)
```

<a id="sym-1293821"></a>

## FDisplacementScaling::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3446 · prototype

```
FDisplacementScaling::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293822"></a>

## FDisplacementScaling::FDisplacementScaling

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3455 · function

```
FDisplacementScaling::FDisplacementScaling()
```

AST · строки 3455–3459

```
3456 Инициализирует — : Magnitude(4.0f) , Center(0.5f)
3458 Пустое тело функции.
```

<a id="sym-1293823"></a>

## FDisplacementScaling::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3462 · function

```
bool FDisplacementScaling::operator ==(const FDisplacementScaling & Other) const
```

AST · строки 3462–3467

```
3464 Возвращает FMath::Abs(Magnitude - Other.Magnitude) <= UE_SMALL_NUMBER && FMath::Abs(Center - Other.Center) <= UE_SMALL_NUMBER
```

<a id="sym-1293824"></a>

## FDisplacementScaling::operator !=

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3470 · function

```
bool FDisplacementScaling::operator !=(const FDisplacementScaling & Other) const
```

AST · строки 3470–3473

```
3472 Возвращает !(*this == Other)
```

<a id="sym-1293825"></a>

## FDisplacementFadeRange::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3479 · prototype

```
FDisplacementFadeRange::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293826"></a>

## FDisplacementFadeRange::Invalid

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3497 · function

```
FDisplacementFadeRange FDisplacementFadeRange::Invalid()
```

Возвращает результат FDisplacementFadeRange с аргументами 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3497–3500

```
3499 Возвращает FDisplacementFadeRange(0.0f, 0.0f)
```

<a id="sym-1293827"></a>

## FDisplacementFadeRange::FDisplacementFadeRange

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3502 · function

```
FDisplacementFadeRange::FDisplacementFadeRange()
```

AST · строки 3502–3506

```
3503 Инициализирует — : StartSizePixels(4.0f) , EndSizePixels(1.0f)
3505 Пустое тело функции.
```

<a id="sym-1293828"></a>

## FDisplacementFadeRange::FDisplacementFadeRange

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3508 · function

```
FDisplacementFadeRange::FDisplacementFadeRange(float InStartSizePixels,float InEndSizePixels)
```

AST · строки 3508–3512

```
3509 Инициализирует — : StartSizePixels(InStartSizePixels) , EndSizePixels(InEndSizePixels)
3511 Пустое тело функции.
```

<a id="sym-1293829"></a>

## FDisplacementFadeRange::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3515 · function

```
bool FDisplacementFadeRange::operator ==(const FDisplacementFadeRange & Other) const
```

AST · строки 3515–3519

```
3517 Возвращает FMath::IsNearlyEqual(StartSizePixels, Other.StartSizePixels) && FMath::IsNearlyEqual(EndSizePixels, Other.EndSizePixels)
```

<a id="sym-1293830"></a>

## FDisplacementFadeRange::operator !=

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3522 · function

```
bool FDisplacementFadeRange::operator !=(const FDisplacementFadeRange & Other) const
```

AST · строки 3522–3525

```
3524 Возвращает !(*this == Other)
```

<a id="sym-1293831"></a>

## FDisplacementFadeRange::IsValid

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3527 · function

```
bool FDisplacementFadeRange::IsValid() const
```

AST · строки 3527–3530

```
3529 Возвращает StartSizePixels > 0.0f && EndSizePixels > 0.0f
```

<a id="sym-1293832"></a>

## FMeshRayTracingProxySettings::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3536 · prototype

```
FMeshRayTracingProxySettings::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293833"></a>

## FMeshRayTracingProxySettings::FMeshRayTracingProxySettings

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3559 · function

```
FMeshRayTracingProxySettings::FMeshRayTracingProxySettings()
```

AST · строки 3559–3561

```
3560 Инициализирует — : bEnabled(false)
3561 Пустое тело функции.
```

<a id="sym-1293834"></a>

## FMeshRayTracingProxySettings::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3564 · function

```
bool FMeshRayTracingProxySettings::operator ==(const FMeshRayTracingProxySettings & Other) const
```

AST · строки 3564–3571

```
3566 Возвращает bEnabled == Other.bEnabled && Other.FallbackTarget == FallbackTarget && Other.FallbackPercentTriangles == FallbackPercentTriangles && Other.FallbackRelativeError == FallbackRelativeError && Other.FoliageOverOcclusionBias == FoliageOverOcclusionBias
```

<a id="sym-1293835"></a>

## FMeshRayTracingProxySettings::operator !=

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3574 · function

```
bool FMeshRayTracingProxySettings::operator !=(const FMeshRayTracingProxySettings & Other) const
```

AST · строки 3574–3577

```
3576 Возвращает !(*this == Other)
```

<a id="sym-1293836"></a>

## FWalkableSlopeOverride::FWalkableSlopeOverride

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3751 · function

```
FWalkableSlopeOverride::FWalkableSlopeOverride()
```

AST · строки 3751–3756

```
3752 Инициализирует — : WalkableSlopeBehavior(WalkableSlope_Default) , WalkableSlopeAngle(0.f) , CachedSlopeAngle(0.f) , CachedSlopeCos(1.f)
3756 Пустое тело функции.
```

<a id="sym-1293837"></a>

## FWalkableSlopeOverride::FWalkableSlopeOverride

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3758 · function

```
FWalkableSlopeOverride::FWalkableSlopeOverride(EWalkableSlopeBehavior NewSlopeBehavior,float NewSlopeAngle)
```

AST · строки 3758–3764

```
3759 Инициализирует — : WalkableSlopeBehavior(NewSlopeBehavior) , WalkableSlopeAngle(NewSlopeAngle) , CachedSlopeAngle(0.f) , CachedSlopeCos(1.f)
3763 Пустое тело функции.
```

<a id="sym-1293838"></a>

## FWalkableSlopeOverride::GetWalkableSlopeBehavior

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3767 · function

```
EWalkableSlopeBehavior FWalkableSlopeOverride::GetWalkableSlopeBehavior() const
```

AST · строки 3767–3770

```
3769 Возвращает WalkableSlopeBehavior
```

<a id="sym-1293839"></a>

## FWalkableSlopeOverride::GetWalkableSlopeAngle

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3773 · function

```
float FWalkableSlopeOverride::GetWalkableSlopeAngle() const
```

AST · строки 3773–3776

```
3775 Возвращает WalkableSlopeAngle
```

<a id="sym-1293840"></a>

## FWalkableSlopeOverride::SetWalkableSlopeBehavior

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3779 · function

```
void FWalkableSlopeOverride::SetWalkableSlopeBehavior(EWalkableSlopeBehavior NewSlopeBehavior)
```

Выполняет присваивание WalkableSlopeBehavior из NewSlopeBehavior. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3779–3782

```
3781 Записывает в WalkableSlopeBehavior значение NewSlopeBehavior
```

<a id="sym-1293841"></a>

## FWalkableSlopeOverride::SetWalkableSlopeAngle

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3785 · function

```
void FWalkableSlopeOverride::SetWalkableSlopeAngle(float NewSlopeAngle)
```

AST · строки 3785–3788

```
3787 Записывает в WalkableSlopeAngle значение FMath::Clamp(NewSlopeAngle, 0.f, 90.f)
```

<a id="sym-1293842"></a>

## FWalkableSlopeOverride::ModifyWalkableFloorZ

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3791 · function

```
float FWalkableSlopeOverride::ModifyWalkableFloorZ(float InWalkableFloorZ) const
```

AST · строки 3791–3824

```
3793 Выбор ветви — switch(WalkableSlopeBehavior)
3795   Ветка WalkableSlope_Default
3797     Возвращает InWalkableFloorZ
3800   Ветка WalkableSlope_Increase
3802     Вызывает CheckCachedData()
3803     Возвращает FMath::Min(InWalkableFloorZ, CachedSlopeCos)
3806   Ветка WalkableSlope_Decrease
3808     Вызывает CheckCachedData()
3809     Возвращает FMath::Max(InWalkableFloorZ, CachedSlopeCos)
3812   Ветка WalkableSlope_Unwalkable
3815     Возвращает 2.0f
3818   Ветка WalkableSlope_Max
3819   Ветка default
3821     Возвращает InWalkableFloorZ
```

<a id="sym-1293843"></a>

## FWalkableSlopeOverride::CheckCachedData

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3828 · function

```
void FWalkableSlopeOverride::CheckCachedData() const
```

AST · строки 3828–3836

```
3830 Если (CachedSlopeAngle != WalkableSlopeAngle)
3832   Объявляет — const float AngleRads = FMath::DegreesToRadians(WalkableSlopeAngle);
3833   Записывает в CachedSlopeCos значение FMath::Clamp(FMath::Cos(AngleRads), 0.f, 1.f)
3834   Записывает в CachedSlopeAngle значение WalkableSlopeAngle
```

<a id="sym-1293844"></a>

## FReplicationFlags::FReplicationFlags

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3881 · function

```
FReplicationFlags::FReplicationFlags()
```

Выполняет присваивание Value из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3881–3884

```
3883 Записывает в Value значение 0
```

<a id="sym-1293845"></a>

## FBaseComponentReference::FBaseComponentReference

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3908 · function

```
FBaseComponentReference::FBaseComponentReference()
```

AST · строки 3908–3908

```
3908 Пустое тело функции.
```

<a id="sym-1293846"></a>

## FBaseComponentReference::ExtractComponent

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3922 · prototype

```
class:UActorComponent * FBaseComponentReference::ExtractComponent(AActor * SearchActor) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326837)

Комментарий исходника

```
Extract the actual component pointer from this reference given a search actor
```

<a id="sym-1293847"></a>

## FBaseComponentReference::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3925 · function

```
bool FBaseComponentReference::operator ==(const FBaseComponentReference & Other) const
```

AST · строки 3925–3928

```
3927 Возвращает ComponentProperty == Other.ComponentProperty && PathToComponent == Other.PathToComponent && OverrideComponent == Other.OverrideComponent
```

<a id="sym-1293848"></a>

## GetTypeHash

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3931 · function

```
uint32 GetTypeHash(const FBaseComponentReference & Reference)
```

AST · строки 3931–3938

```
3933 Возвращает HashCombineFast( HashCombineFast( GetTypeHash(Reference.ComponentProperty), GetTypeHash(Reference.PathToComponent)), GetTypeHash(Reference.OverrideComponent))
```

<a id="sym-1293849"></a>

## FComponentReference::FComponentReference

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3949 · function

```
FComponentReference::FComponentReference()
```

AST · строки 3949–3949

```
3949 Инициализирует — : OtherActor(nullptr)
3949 Пустое тело функции.
```

<a id="sym-1293850"></a>

## FComponentReference::GetComponent

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3959 · prototype

```
class:UActorComponent * FComponentReference::GetComponent(AActor * OwningActor) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326838)

Комментарий исходника

```
Get the actual component pointer from this reference
```

<a id="sym-1293851"></a>

## FComponentReference::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3962 · function

```
bool FComponentReference::operator ==(const FComponentReference & Other) const
```

AST · строки 3962–3965

```
3964 Возвращает (OtherActor == Other.OtherActor) && (FBaseComponentReference::operator==(Other))
```

<a id="sym-1293852"></a>

## FSoftComponentReference::FSoftComponentReference

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3977 · function

```
FSoftComponentReference::FSoftComponentReference()
```

AST · строки 3977–3977

```
3977 Инициализирует — : OtherActor(nullptr)
3977 Пустое тело функции.
```

<a id="sym-1293853"></a>

## FSoftComponentReference::GetComponent

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3987 · prototype

```
class:UActorComponent * FSoftComponentReference::GetComponent(AActor * OwningActor) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326839)

Комментарий исходника

```
Get the actual component pointer from this reference
```

<a id="sym-1293854"></a>

## FSoftComponentReference::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3990 · function

```
bool FSoftComponentReference::operator ==(const FSoftComponentReference & Other) const
```

AST · строки 3990–3993

```
3992 Возвращает (OtherActor == Other.OtherActor) && (FBaseComponentReference::operator==(Other))
```

<a id="sym-1293855"></a>

## FSoftComponentReference::SerializeFromMismatchedTag

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 3995 · prototype

```
bool FSoftComponentReference::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326840)

<a id="sym-1293856"></a>

## UEngineTypes::ConvertToCollisionChannel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4066 · prototype

```
ECollisionChannel UEngineTypes::ConvertToCollisionChannel(ETraceTypeQuery TraceType)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326832)

Комментарий исходника

```
Convert a trace type to a collision channel.
```

<a id="sym-1293857"></a>

## UEngineTypes::ConvertToCollisionChannel

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4069 · prototype

```
ECollisionChannel UEngineTypes::ConvertToCollisionChannel(EObjectTypeQuery ObjectType)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326833)

Комментарий исходника

```
Convert an object type to a collision channel.
```

<a id="sym-1293858"></a>

## UEngineTypes::ConvertToObjectType

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4072 · prototype

```
EObjectTypeQuery UEngineTypes::ConvertToObjectType(ECollisionChannel CollisionChannel)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326834)

Комментарий исходника

```
Convert a collision channel to an object type. Note: performs a search of object types.
```

<a id="sym-1293859"></a>

## UEngineTypes::ConvertToTraceType

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4075 · prototype

```
ETraceTypeQuery UEngineTypes::ConvertToTraceType(ECollisionChannel CollisionChannel)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326835)

Комментарий исходника

```
Convert a collision channel to a trace type. Note: performs a search of trace types.
```

<a id="sym-1293860"></a>

## FComponentSocketDescription::FComponentSocketDescription

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4104 · function

```
FComponentSocketDescription::FComponentSocketDescription()
```

AST · строки 4104–4108

```
4105 Инициализирует — : Name(NAME_None) , Type(EComponentSocketType::Invalid)
4107 Пустое тело функции.
```

<a id="sym-1293861"></a>

## FComponentSocketDescription::FComponentSocketDescription

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4110 · function

```
FComponentSocketDescription::FComponentSocketDescription(FName SocketName,EComponentSocketType::Type SocketType)
```

AST · строки 4110–4114

```
4111 Инициализирует — : Name(SocketName) , Type(SocketType)
4113 Пустое тело функции.
```

<a id="sym-1293862"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4118 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FConstraintBrokenSignature,int32,ConstraintIndex)
```

Явное объявление · строки 4118–4118

```
Объявляет многоадресный делегат. Аргументы объявления — (FConstraintBrokenSignature,int32,ConstraintIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1293863"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4121 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FPlasticDeformationEventSignature,int32,ConstraintIndex)
```

Явное объявление · строки 4121–4121

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlasticDeformationEventSignature,int32,ConstraintIndex). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1293864"></a>

## FRedirector::FRedirector

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4155 · function

```
FRedirector::FRedirector()
```

AST · строки 4155–4158

```
4156 Инициализирует — : OldName(NAME_None) , NewName(NAME_None)
4158 Пустое тело функции.
```

<a id="sym-1293865"></a>

## FRedirector::FRedirector

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4160 · function

```
FRedirector::FRedirector(FName InOldName,FName InNewName)
```

AST · строки 4160–4163

```
4161 Инициализирует — : OldName(InOldName) , NewName(InNewName)
4163 Пустое тело функции.
```

<a id="sym-1293866"></a>

## FDebugFloatHistory::FDebugFloatHistory

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4196 · function

```
FDebugFloatHistory::FDebugFloatHistory()
```

AST · строки 4196–4201

```
4197 Инициализирует — : MaxSamples(100) , MinValue(0.f) , MaxValue(0.f) , bAutoAdjustMinMax(true)
4201 Пустое тело функции.
```

<a id="sym-1293867"></a>

## FDebugFloatHistory::FDebugFloatHistory

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4203 · function

```
FDebugFloatHistory::FDebugFloatHistory(int32 const & InMaxSamples,float const & InMinValue,float const & InMaxValue,bool const & InbAutoAdjustMinMax)
```

AST · строки 4203–4208

```
4204 Инициализирует — : MaxSamples(InMaxSamples) , MinValue(InMinValue) , MaxValue(InMaxValue) , bAutoAdjustMinMax(InbAutoAdjustMinMax)
4208 Пустое тело функции.
```

<a id="sym-1293868"></a>

## FDebugFloatHistory::AddSample

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4217 · function

```
void FDebugFloatHistory::AddSample(float const & FloatValue)
```

AST · строки 4217–4237

```
4219 Если (bAutoAdjustMinMax)
4222   Записывает в MinValue значение FMath::Min(MinValue, FloatValue)
4223   Записывает в MaxValue значение FMath::Max(MaxValue, FloatValue)
4224   Вызывает Samples.Insert(FloatValue, 0)
4226 Иначе
4229   Вызывает Samples.Insert(FMath::Clamp(FloatValue, MinValue, MaxValue), 0)
4233 Если ( Samples.Num() > MaxSamples )
4235   Вызывает Samples.RemoveAt(MaxSamples, Samples.Num() - MaxSamples)
```

<a id="sym-1293869"></a>

## FDebugFloatHistory::GetMinMaxRange

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4240 · function

```
float FDebugFloatHistory::GetMinMaxRange() const
```

AST · строки 4240–4243

```
4242 Возвращает (MaxValue - MinValue)
```

<a id="sym-1293870"></a>

## FDebugFloatHistory::GetMinValue

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4246 · function

```
float FDebugFloatHistory::GetMinValue() const
```

AST · строки 4246–4249

```
4248 Возвращает MinValue
```

<a id="sym-1293871"></a>

## FDebugFloatHistory::GetMaxValue

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4252 · function

```
float FDebugFloatHistory::GetMaxValue() const
```

AST · строки 4252–4255

```
4254 Возвращает MaxValue
```

<a id="sym-1293872"></a>

## FDebugFloatHistory::GetNumSamples

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4258 · function

```
int FDebugFloatHistory::GetNumSamples() const
```

Возвращает результат Samples.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4258–4261

```
4260 Возвращает Samples.Num()
```

<a id="sym-1293873"></a>

## FDebugFloatHistory::GetSamples

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4264 · function

```
TArray<float> const & FDebugFloatHistory::GetSamples() const
```

Границы Ctags · строки 4264–4267

```
4266 Возвращает Samples
```

<a id="sym-1293874"></a>

## FDepthFieldGlowInfo::FDepthFieldGlowInfo

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4299 · function

```
FDepthFieldGlowInfo::FDepthFieldGlowInfo()
```

AST · строки 4299–4304

```
4300 Инициализирует — : bEnableGlow(false) , GlowColor(ForceInit) , GlowOuterRadius(ForceInit) , GlowInnerRadius(ForceInit)
4304 Пустое тело функции.
```

<a id="sym-1293875"></a>

## FDepthFieldGlowInfo::operator ==

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4306 · function

```
bool FDepthFieldGlowInfo::operator ==(const FDepthFieldGlowInfo & Other) const
```

AST · строки 4306–4321

```
4308 Если (Other.bEnableGlow != bEnableGlow)
4310   Возвращает false
4312 Иначе
4312   Если (!bEnableGlow)
4315     Возвращает true
4317   Иначе
4319     Возвращает (Other.GlowColor == GlowColor && Other.GlowOuterRadius == GlowOuterRadius && Other.GlowInnerRadius == GlowInnerRadius)
```

<a id="sym-1293876"></a>

## FDepthFieldGlowInfo::operator !=

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4323 · function

```
bool FDepthFieldGlowInfo::operator !=(const FDepthFieldGlowInfo & Other) const
```

AST · строки 4323–4326

```
4325 Возвращает !(*this == Other)
```

<a id="sym-1293877"></a>

## FFontRenderInfo::FFontRenderInfo

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4347 · function

```
FFontRenderInfo::FFontRenderInfo()
```

AST · строки 4347–4349

```
4348 Инициализирует — : bClipText(false), bEnableShadow(false)
4349 Пустое тело функции.
```

<a id="sym-1293878"></a>

## FCanvasUVTri::FCanvasUVTri

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4394 · function

```
FCanvasUVTri::FCanvasUVTri()
```

AST · строки 4394–4404

```
4395 Инициализирует — : V0_Pos(ForceInit) , V0_UV(ForceInit) , V0_Color(ForceInit) , V1_Pos(ForceInit) , V1_UV(ForceInit) , V1_Color(ForceInit) , V2_Pos(ForceInit) , V2_UV(ForceInit) , V2_Color(ForceInit)
4404 Пустое тело функции.
```

<a id="sym-1293879"></a>

## FUserActivity::FUserActivity

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4452 · function

```
FUserActivity::FUserActivity()
```

AST · строки 4452–4454

```
4453 Инициализирует — : Context(EUserActivityContext::Game)
4454 Пустое тело функции.
```

<a id="sym-1293880"></a>

## FUserActivity::FUserActivity

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4457 · function

```
FUserActivity::FUserActivity(const FString & InActionName)
```

AST · строки 4457–4460

```
4458 Инициализирует — : ActionName(InActionName) , Context(EUserActivityContext::Game)
4460 Пустое тело функции.
```

<a id="sym-1293881"></a>

## FUserActivity::FUserActivity

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4463 · function

```
FUserActivity::FUserActivity(const FString & InActionName,EUserActivityContext InContext)
```

AST · строки 4463–4466

```
4464 Инициализирует — : ActionName(InActionName) , Context(InContext)
4466 Пустое тело функции.
```

<a id="sym-1293882"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4518 · prototype

```
ENUM_CLASS_FLAGS(EPackageAutoSaveType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1293883"></a>

## SerializeNaniteSettingsForDDC

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4522 · prototype

```
void SerializeNaniteSettingsForDDC(FArchive & Ar,FMeshNaniteSettings & NaniteSettings,bool bIsNaniteForceEnabled)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326842)

<a id="sym-1293884"></a>

## SerializeRayTracingProxySettingsForDDC

Source/Runtime/Engine/Classes/Engine/EngineTypes.h, строка 4523 · prototype

```
void SerializeRayTracingProxySettingsForDDC(FArchive & Ar,FMeshRayTracingProxySettings & Settings)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326843)

<a id="sym-1293885"></a>

## UE_DECLARE_ERROR_MODULE

Source/Runtime/Engine/Classes/Engine/Experimental/StreamableManagerError.h, строка 10 · prototype

```
UE_DECLARE_ERROR_MODULE(UE_API,StreamableManager)
```

[Одноимённые определения макроса](macros.md#macro-1921)

<a id="sym-1293886"></a>

## StreamableManager::GetStreamableError

Source/Runtime/Engine/Classes/Engine/Experimental/StreamableManagerError.h, строка 32 · prototype

```
UE::UnifiedError::FError StreamableManager::GetStreamableError(EAsyncLoadingResult::Type Result)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326892)

<a id="sym-1293887"></a>

## AExponentialHeightFog::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/Engine/ExponentialHeightFog.h, строка 19 · prototype

```
void AExponentialHeightFog::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320846)

<a id="sym-1293888"></a>

## AExponentialHeightFog::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Classes/Engine/ExponentialHeightFog.h, строка 23 · function

```
bool AExponentialHeightFog::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-1293889"></a>

## AExponentialHeightFog::OnRep_bEnabled

Source/Runtime/Engine/Classes/Engine/ExponentialHeightFog.h, строка 38 · prototype

```
void AExponentialHeightFog::OnRep_bEnabled()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320847)

Комментарий исходника

```
Replication Notification Callbacks
```

<a id="sym-1293890"></a>

## AExponentialHeightFog::PostInitializeComponents

Source/Runtime/Engine/Classes/Engine/ExponentialHeightFog.h, строка 42 · prototype

```
void AExponentialHeightFog::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320845)

Комментарий исходника

```
Begin AActor Interface
```

<a id="sym-1293891"></a>

## AExponentialHeightFog::GetComponent

Source/Runtime/Engine/Classes/Engine/ExponentialHeightFog.h, строка 46 · function

```
class:UExponentialHeightFogComponent * AExponentialHeightFog::GetComponent() const
```

AST · строки 46–46

```
46 Возвращает Component
```

<a id="sym-1293892"></a>

## FExternalAssetDependencyGatherer::FExternalAssetDependencyGatherer

Source/Runtime/Engine/Classes/Engine/ExternalAssetDependencyGatherer.h, строка 14 · prototype

```
FExternalAssetDependencyGatherer::FExternalAssetDependencyGatherer()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1293893"></a>

## FExternalAssetDependencyGatherer::~FExternalAssetDependencyGatherer

Source/Runtime/Engine/Classes/Engine/ExternalAssetDependencyGatherer.h, строка 15 · prototype

```
FExternalAssetDependencyGatherer::~FExternalAssetDependencyGatherer()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1293894"></a>

## FExternalAssetDependencyGatherer::GatherDependencies

Source/Runtime/Engine/Classes/Engine/ExternalAssetDependencyGatherer.h, строка 17 · prototype

```
void FExternalAssetDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Context) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326897)

<a id="sym-1293895"></a>

## IExternalAssetPathsProvider::UpdateCache

Source/Runtime/Engine/Classes/Engine/ExternalObjectAndActorDependencyGatherer.h, строка 48 · prototype

```
void IExternalAssetPathsProvider::UpdateCache(const FUpdateCacheContext & Context)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1293896"></a>

## IExternalAssetPathsProvider::GetPathsForPackage

Source/Runtime/Engine/Classes/Engine/ExternalObjectAndActorDependencyGatherer.h, строка 49 · prototype

```
TArray<FName> IExternalAssetPathsProvider::GetPathsForPackage(FName PackagePath)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1293897"></a>

## FExternalObjectAndActorDependencyGatherer::FExternalObjectAndActorDependencyGatherer

Source/Runtime/Engine/Classes/Engine/ExternalObjectAndActorDependencyGatherer.h, строка 57 · prototype

```
FExternalObjectAndActorDependencyGatherer::FExternalObjectAndActorDependencyGatherer()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1293898"></a>

## FExternalObjectAndActorDependencyGatherer::~FExternalObjectAndActorDependencyGatherer

Source/Runtime/Engine/Classes/Engine/ExternalObjectAndActorDependencyGatherer.h, строка 58 · prototype

```
FExternalObjectAndActorDependencyGatherer::~FExternalObjectAndActorDependencyGatherer()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1293899"></a>

## FExternalObjectAndActorDependencyGatherer::SetExternalAssetPathsProvider

Source/Runtime/Engine/Classes/Engine/ExternalObjectAndActorDependencyGatherer.h, строка 60 · prototype

```
void FExternalObjectAndActorDependencyGatherer::SetExternalAssetPathsProvider(IExternalAssetPathsProvider * InProvider)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326900)

<a id="sym-1293900"></a>

## FExternalObjectAndActorDependencyGatherer::GetQueryFilter

Source/Runtime/Engine/Classes/Engine/ExternalObjectAndActorDependencyGatherer.h, строка 62 · prototype

```
FARFilter FExternalObjectAndActorDependencyGatherer::GetQueryFilter(FName PackageName,TArray<FString> * OutQueryDirectories=nullptr)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326899)

<a id="sym-1293901"></a>

## FExternalObjectAndActorDependencyGatherer::GatherDependencies

Source/Runtime/Engine/Classes/Engine/ExternalObjectAndActorDependencyGatherer.h, строка 64 · prototype

```
void FExternalObjectAndActorDependencyGatherer::GatherDependencies(FGatherDependenciesContext & Context) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326898)

<a id="sym-1293902"></a>

## FFontCharacter::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/Font.h, строка 40 · prototype

```
FFontCharacter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293903"></a>

## FFontCharacter::FFontCharacter

Source/Runtime/Engine/Classes/Engine/Font.h, строка 61 · function

```
FFontCharacter::FFontCharacter()
```

AST · строки 61–68

```
62 Инициализирует — : StartU(0) , StartV(0) , USize(0) , VSize(0) , TextureIndex(0) , VerticalOffset(0)
68 Пустое тело функции.
```

<a id="sym-1293904"></a>

## FFontCharacter::Serialize

Source/Runtime/Engine/Classes/Engine/Font.h, строка 75 · function

```
bool FFontCharacter::Serialize(FArchive & Ar)
```

AST · строки 75–79

```
77 Операция — Ar << *this
78 Возвращает true
```

<a id="sym-1293905"></a>

## operator <<

Source/Runtime/Engine/Classes/Engine/Font.h, строка 82 · function

```
FArchive & operator <<(FArchive & Ar,FFontCharacter & Ch)
```

Границы Ctags · строки 82–87

```
84 Операция — Ar << Ch.StartU << Ch.StartV << Ch.USize << Ch.VSize << Ch.TextureIndex
85 Операция — Ar << Ch.VerticalOffset
86 Возвращает Ar
```

<a id="sym-1293906"></a>

## UFont::GetCompositeFont

Source/Runtime/Engine/Classes/Engine/Font.h, строка 198 · prototype

```
const FCompositeFont * UFont::GetCompositeFont() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326965)

Комментарий исходника

```
IFontProviderInterface
```

<a id="sym-1293907"></a>

## UFont::GetInternalCompositeFont

Source/Runtime/Engine/Classes/Engine/Font.h, строка 200 · function

```
const FCompositeFont & UFont::GetInternalCompositeFont() const
```

Границы Ctags с фрагментами · строки 200–205

```
202 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CompositeFont;
204 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1293908"></a>

## UFont::GetMutableInternalCompositeFont

Source/Runtime/Engine/Classes/Engine/Font.h, строка 207 · function

```
FCompositeFont & UFont::GetMutableInternalCompositeFont()
```

Границы Ctags с фрагментами · строки 207–212

```
209 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return CompositeFont;
211 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1293909"></a>

## UFont::GetInternalCompositeFontPropertyName

Source/Runtime/Engine/Classes/Engine/Font.h, строка 214 · function

```
FName UFont::GetInternalCompositeFontPropertyName()
```

AST с фрагментами · строки 214–219

```
216 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GET_MEMBER_NAME_CHECKED(UFont, CompositeFont);
218 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1293910"></a>

## UFont::GetLegacySlateFontInfo

Source/Runtime/Engine/Classes/Engine/Font.h, строка 222 · prototype

```
FSlateFontInfo UFont::GetLegacySlateFontInfo() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326962)

Комментарий исходника

```
Get the info needed to use this UFont with Slate, using the fallback data for legacy Canvas APIs
```

<a id="sym-1293911"></a>

## UFont::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/Font.h, строка 229 · prototype

```
void UFont::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326963)

Комментарий исходника

```
Returns the size of the object/ resource for display to artists/ LDs in the Editor.

@return		Size of resource as to be displayed to artists/ LDs in the Editor.
```

<a id="sym-1293912"></a>

## UFont::RemapChar

Source/Runtime/Engine/Classes/Engine/Font.h, строка 232 · prototype

```
TCHAR UFont::RemapChar(TCHAR CharCode) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326953)

Комментарий исходника

```
~ Begin UFont Interface
```

<a id="sym-1293913"></a>

## UFont::GetCharSize

Source/Runtime/Engine/Classes/Engine/Font.h, строка 241 · prototype

```
void UFont::GetCharSize(TCHAR InCh,float & Width,float & Height) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326954)

Комментарий исходника

```
Calculate the width and height of a single character using this font's default size and scale.

@param	InCh					the character to size
@param	Width					the width of the character (in pixels)
@param	Height					the height of the character (in pixels)
```

<a id="sym-1293914"></a>

## UFont::GetCharKerning

Source/Runtime/Engine/Classes/Engine/Font.h, строка 251 · prototype

```
int8 UFont::GetCharKerning(TCHAR First,TCHAR Second) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326955)

Комментарий исходника

```
Gets the kerning value for a pair of characters

@param FirstChar		The first character in the pair
@param SecondChar	The second character in the pair

@return The kerning value
```

<a id="sym-1293915"></a>

## UFont::GetCharHorizontalOffset

Source/Runtime/Engine/Classes/Engine/Font.h, строка 260 · prototype

```
int16 UFont::GetCharHorizontalOffset(TCHAR InCh) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326956)

Комментарий исходника

```
Gets the horizontal distance from the origin to the left most border of the given character

@param	InCh					the character to get the offset for

@return The offset value
```

<a id="sym-1293916"></a>

## UFont::GetStringSize

Source/Runtime/Engine/Classes/Engine/Font.h, строка 269 · prototype

```
int32 UFont::GetStringSize(const TCHAR * Text) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326957)

Комментарий исходника

```
Calculate the width of the string using this font's default size and scale.

@param	Text					the string to size

@return	the width (in pixels) of the specified text, or 0 if Text was nullptr.
```

<a id="sym-1293917"></a>

## UFont::GetStringHeightSize

Source/Runtime/Engine/Classes/Engine/Font.h, строка 278 · prototype

```
int32 UFont::GetStringHeightSize(const TCHAR * Text) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326958)

Комментарий исходника

```
Calculate the height of the string using this font's default size and scale.

@param	Text					the string to size

@return	the height (in pixels) of the specified text, or 0 if Text was nullptr.
```

<a id="sym-1293918"></a>

## UFont::Serialize

Source/Runtime/Engine/Classes/Engine/Font.h, строка 281 · prototype

```
void UFont::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326949)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1293919"></a>

## UFont::PostLoad

Source/Runtime/Engine/Classes/Engine/Font.h, строка 282 · prototype

```
void UFont::PostLoad()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326950)

<a id="sym-1293920"></a>

## UFont::BeginDestroy

Source/Runtime/Engine/Classes/Engine/Font.h, строка 283 · prototype

```
void UFont::BeginDestroy()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326948)

<a id="sym-1293921"></a>

## UFont::CacheCharacterCountAndMaxCharHeight

Source/Runtime/Engine/Classes/Engine/Font.h, строка 289 · prototype

```
void UFont::CacheCharacterCountAndMaxCharHeight()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326952)

Комментарий исходника

```
Caches the character count and maximum character height for this font (as well as sub-fonts, in the multi-font case)
```

<a id="sym-1293922"></a>

## UFont::SetFontScalingFactor

Source/Runtime/Engine/Classes/Engine/Font.h, строка 296 · function

```
void UFont::SetFontScalingFactor(float InScalingFactor)
```

Выполняет присваивание ScalingFactor из InScalingFactor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–299

```
298 Записывает в ScalingFactor значение InScalingFactor
```

<a id="sym-1293923"></a>

## UFont::GetFontScalingFactor

Source/Runtime/Engine/Classes/Engine/Font.h, строка 306 · function

```
float UFont::GetFontScalingFactor() const
```

AST · строки 306–309

```
308 Возвращает ScalingFactor
```

<a id="sym-1293924"></a>

## UFont::GetMaxCharHeight

Source/Runtime/Engine/Classes/Engine/Font.h, строка 312 · prototype

```
float UFont::GetMaxCharHeight() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326959)

Комментарий исходника

```
Returns the maximum height for any character in this font using this font's default size and scale.
```

<a id="sym-1293925"></a>

## UFont::GetStringHeightAndWidth

Source/Runtime/Engine/Classes/Engine/Font.h, строка 315 · prototype

```
void UFont::GetStringHeightAndWidth(const FString & InString,int32 & Height,int32 & Width) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326960)

Комментарий исходника

```
Determines the height and width for the passed in string.
```

<a id="sym-1293926"></a>

## UFont::GetStringHeightAndWidth

Source/Runtime/Engine/Classes/Engine/Font.h, строка 316 · prototype

```
void UFont::GetStringHeightAndWidth(const TCHAR * Text,int32 & Height,int32 & Width) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326961)

<a id="sym-1293927"></a>

## UFontFace::UFontFace

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 45 · prototype

```
UFontFace::UFontFace()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326969)

Комментарий исходника

```
Default constructor
```

<a id="sym-1293928"></a>

## UFontFace::Serialize

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 48 · prototype

```
void UFontFace::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326970)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1293929"></a>

## UFontFace::GetResourceSizeEx

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 49 · prototype

```
void UFontFace::GetResourceSizeEx(FResourceSizeEx & CumulativeResourceSize)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326971)

<a id="sym-1293930"></a>

## UFontFace::PostLoad

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 50 · prototype

```
void UFontFace::PostLoad()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326972)

<a id="sym-1293931"></a>

## UFontFace::PostEditChangeProperty

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 52 · prototype

```
void UFontFace::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326974)

<a id="sym-1293932"></a>

## UFontFace::PostEditUndo

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 53 · prototype

```
void UFontFace::PostEditUndo()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326975)

<a id="sym-1293933"></a>

## UFontFace::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 54 · prototype

```
void UFontFace::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326977)

<a id="sym-1293934"></a>

## UFontFace::GetAssetRegistryTags

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 56 · prototype

```
void UFontFace::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326976)

<a id="sym-1293935"></a>

## UFontFace::CacheSubFaces

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 61 · prototype

```
void UFontFace::CacheSubFaces()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326979)

<a id="sym-1293936"></a>

## UFontFace::InitializeFromBulkData

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 66 · prototype

```
void UFontFace::InitializeFromBulkData(const FString & InFilename,const EFontHinting InHinting,const void * InBulkDataPtr,const int32 InBulkDataSizeBytes)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326980)

<a id="sym-1293937"></a>

## UFontFace::GetFontFilename

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 68 · prototype

```
const FString & UFontFace::GetFontFilename() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326981)

<a id="sym-1293938"></a>

## UFontFace::GetHinting

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 69 · prototype

```
EFontHinting UFontFace::GetHinting() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326982)

<a id="sym-1293939"></a>

## UFontFace::GetLoadingPolicy

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 70 · prototype

```
EFontLoadingPolicy UFontFace::GetLoadingPolicy() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326983)

<a id="sym-1293940"></a>

## UFontFace::GetLayoutMethod

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 71 · prototype

```
EFontLayoutMethod UFontFace::GetLayoutMethod() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326984)

<a id="sym-1293941"></a>

## UFontFace::IsAscendOverridden

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 72 · prototype

```
bool UFontFace::IsAscendOverridden() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326985)

<a id="sym-1293942"></a>

## UFontFace::GetAscendOverriddenValue

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 73 · prototype

```
int32 UFontFace::GetAscendOverriddenValue() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326986)

<a id="sym-1293943"></a>

## UFontFace::IsDescendOverridden

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 74 · prototype

```
bool UFontFace::IsDescendOverridden() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326987)

<a id="sym-1293944"></a>

## UFontFace::GetDescendOverriddenValue

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 75 · prototype

```
int32 UFontFace::GetDescendOverriddenValue() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326988)

<a id="sym-1293945"></a>

## UFontFace::GetStrikeBrushHeightPercentage

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 76 · prototype

```
int32 UFontFace::GetStrikeBrushHeightPercentage() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326989)

<a id="sym-1293946"></a>

## UFontFace::GetFontFaceData

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 77 · prototype

```
FFontFaceDataConstRef UFontFace::GetFontFaceData() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326990)

<a id="sym-1293947"></a>

## UFontFace::GetRasterizationSettings

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 78 · prototype

```
FFontRasterizationSettings UFontFace::GetRasterizationSettings() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326991)

<a id="sym-1293948"></a>

## UFontFace::GetCookedFilename

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 82 · prototype

```
FString UFontFace::GetCookedFilename() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326992)

<a id="sym-1293949"></a>

## UFontFace::UpdateDeviceRasterizationSettings

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 83 · prototype

```
void UFontFace::UpdateDeviceRasterizationSettings()
```

[Разбор связанной реализации](symbols-1327.md#sym-1326993)

<a id="sym-1293950"></a>

## UFontFace::CookAdditionalFilesOverride

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 86 · prototype

```
void UFontFace::CookAdditionalFilesOverride(const TCHAR * PackageFilename,const ITargetPlatform * TargetPlatform,TFunctionRef<void (const TCHAR * Filename,void * Data,int64 Size)> WriteAdditionalFile)
```

[Разбор связанной реализации](symbols-1327.md#sym-1326978)

<a id="sym-1293951"></a>

## UFontFace::GetStandaloneFilename

Source/Runtime/Engine/Classes/Engine/FontFace.h, строка 92 · prototype

```
FString UFontFace::GetStandaloneFilename() const
```

[Разбор связанной реализации](symbols-1327.md#sym-1326973)

<a id="sym-1293952"></a>

## FFontImportOptionsData::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/Engine/FontImportOptions.h, строка 26 · prototype

```
FFontImportOptionsData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1293953"></a>

## FFontImportOptionsData::FFontImportOptionsData

Source/Runtime/Engine/Classes/Engine/FontImportOptions.h, строка 148 · function

```
FFontImportOptionsData::FFontImportOptionsData()
```

AST · строки 148–174

```
149 Инициализирует — : FontName("Arial") , Height(16.0f) , bEnableAntialiasing(true) , bEnableBold(false) , bEnableItalic(false) , bEnableUnderline(false) , bAlphaOnly(false) , CharacterSet(FontICS_Default) , bCreatePrintableOnly(false) , bIncludeASCIIRange(true) , ForegroundColor(1.0f, 1.0f, 1.0f, 1.0f ) , bEnableDropShadow(false) , TexturePageWidth(256) , TexturePageMaxHeight(256) , XPadding(1) , YPadding(1) , ExtendBoxTop(0) , ExtendBoxBottom(0) , ExtendBoxRight(0) , ExtendBoxLeft(0) , bEnableLegacyMode(false) , Kerning(0) , bUseDistanceFieldAlpha(false) , DistanceFieldScaleFactor(16) , DistanceFieldScanRadiusScale(1.0f)
174 Пустое тело функции.
```

<a id="sym-1293954"></a>

## UGameEngine::CreateGameViewportWidget

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 52 · prototype

```
TSharedRef<SViewport> UGameEngine::CreateGameViewportWidget()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327376)

Комментарий исходника

```
Creates the viewport widget where the games Slate UI is added to.
```

<a id="sym-1293955"></a>

## UGameEngine::CreateGameViewportWidget

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 55 · prototype

```
void UGameEngine::CreateGameViewportWidget(UGameViewportClient * GameViewportClient)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327377)

<a id="sym-1293956"></a>

## UGameEngine::CreateGameViewport

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 62 · prototype

```
void UGameEngine::CreateGameViewport(UGameViewportClient * GameViewportClient)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327378)

Комментарий исходника

```
Creates the game viewport

@param GameViewportClient	The viewport client to use in the game
```

<a id="sym-1293957"></a>

## UGameEngine::CreateGameWindow

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 67 · prototype

```
TSharedRef<SWindow> UGameEngine::CreateGameWindow()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327384)

Комментарий исходника

```
Creates the game window
```

<a id="sym-1293958"></a>

## UGameEngine::SafeFrameChanged

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 69 · prototype

```
void UGameEngine::SafeFrameChanged()
```

Реализация для этой записи пока не установлена.

<a id="sym-1293959"></a>

## UGameEngine::EnableGameWindowSettingsOverride

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 76 · prototype

```
void UGameEngine::EnableGameWindowSettingsOverride(bool bEnabled)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327381)

Комментарий исходника

```
Enables/disables game window resolution setting overrides specified on the command line (true by default) 
@note Does not trigger a refresh of the game window based on the newly effective settings
@note Not thread-safe; must be called from the main thread
```

<a id="sym-1293960"></a>

## UGameEngine::ConditionallyOverrideSettings

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 87 · prototype

```
void UGameEngine::ConditionallyOverrideSettings(int32 & ResolutionX,int32 & ResolutionY,EWindowMode::Type & WindowMode,int32 MonitorIndex=-1)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327382)

Комментарий исходника

```
Modifies the game window resolution settings if any overrides have been specified on the command line
and overrides are enabled (see EnableGameWindowSettingsOverride)

@param ResolutionX	[in/out] Width of the game window, in pixels
@param ResolutionY	[in/out] Height of the game window, in pixels
@param WindowMode	[in/out] What window mode the game should be in
@param MonitorIndex	[in] Index of the entry in FDisplayMetrics::MonitorInfo
```

<a id="sym-1293961"></a>

## UGameEngine::DetermineGameWindowResolution

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 98 · prototype

```
void UGameEngine::DetermineGameWindowResolution(int32 & ResolutionX,int32 & ResolutionY,EWindowMode::Type & WindowMode,bool bUseWorkAreaForWindowed=false,int32 MonitorIndex=-1)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327383)

Комментарий исходника

```
Determines the resolution of the game window, ensuring that the requested size is never bigger than the available desktop size

@param ResolutionX	[in/out] Width of the game window, in pixels
@param ResolutionY	[in/out] Height of the game window, in pixels
@param WindowMode	[in/out] What window mode the game should be in
@param bUseWorkArea	[in] Should we find a resolution that fits within the desktop work area for the windowed mode instead of monitor's full resolution
@param MonitorIndex	[in] Index of the entry in FDisplayMetrics::MonitorInfo
```

<a id="sym-1293962"></a>

## UGameEngine::SwitchGameWindowToUseGameViewport

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 104 · prototype

```
void UGameEngine::SwitchGameWindowToUseGameViewport()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327387)

Комментарий исходника

```
Changes the game window to use the game viewport instead of any loading screen
or movie that might be using it instead
```

<a id="sym-1293963"></a>

## UGameEngine::OnGameWindowClosed

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 109 · prototype

```
void UGameEngine::OnGameWindowClosed(const TSharedRef<SWindow> & WindowBeingClosed)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327388)

Комментарий исходника

```
Called when the game window closes (ends the game)
```

<a id="sym-1293964"></a>

## UGameEngine::OnGameWindowMoved

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 115 · prototype

```
void UGameEngine::OnGameWindowMoved(const TSharedRef<SWindow> & WindowBeingMoved)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327390)

Комментарий исходника

```
Called when the game window is moved
```

<a id="sym-1293965"></a>

## UGameEngine::RedrawViewports

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 121 · prototype

```
void UGameEngine::RedrawViewports(bool bShouldPresent=true)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327391)

Комментарий исходника

```
Redraws all viewports.
@param	bShouldPresent	Whether we want this frame to be presented
```

<a id="sym-1293966"></a>

## UGameEngine::OnViewportResized

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 123 · prototype

```
void UGameEngine::OnViewportResized(FViewport * Viewport,uint32 Unused)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327392)

<a id="sym-1293967"></a>

## UGameEngine::OnGPUCrash

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 128 · prototype

```
void UGameEngine::OnGPUCrash()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327393)

Комментарий исходника

```
Called when the RHI detects a GPU crash. This can be called from any thread.
```

<a id="sym-1293968"></a>

## UGameEngine::FinishDestroy

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 134 · prototype

```
void UGameEngine::FinishDestroy()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327405)

<a id="sym-1293969"></a>

## UGameEngine::Init

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 140 · prototype

```
void UGameEngine::Init(class IEngineLoop * InEngineLoop)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327402)

<a id="sym-1293970"></a>

## UGameEngine::Start

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 141 · prototype

```
void UGameEngine::Start()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327403)

<a id="sym-1293971"></a>

## UGameEngine::PreExit

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 142 · prototype

```
void UGameEngine::PreExit()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327404)

<a id="sym-1293972"></a>

## UGameEngine::Tick

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 143 · prototype

```
void UGameEngine::Tick(float DeltaSeconds,bool bIdleMode)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327415)

<a id="sym-1293973"></a>

## UGameEngine::GetMaxTickRate

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 144 · prototype

```
float UGameEngine::GetMaxTickRate(float DeltaTime,bool bAllowFrameRateSmoothing=true) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327414)

<a id="sym-1293974"></a>

## UGameEngine::ProcessToggleFreezeCommand

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 145 · prototype

```
void UGameEngine::ProcessToggleFreezeCommand(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327418)

<a id="sym-1293975"></a>

## UGameEngine::ProcessToggleFreezeStreamingCommand

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 146 · prototype

```
void UGameEngine::ProcessToggleFreezeStreamingCommand(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327419)

<a id="sym-1293976"></a>

## UGameEngine::NetworkRemapPath

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 147 · prototype

```
bool UGameEngine::NetworkRemapPath(UNetConnection * Connection,FString & Str,bool bReading=true)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327406)

<a id="sym-1293977"></a>

## UGameEngine::ShouldDoAsyncEndOfFrameTasks

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 148 · prototype

```
bool UGameEngine::ShouldDoAsyncEndOfFrameTasks() const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327407)

<a id="sym-1293978"></a>

## UGameEngine::Exec

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 154 · prototype

```
bool UGameEngine::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar=* GLog)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327408)

<a id="sym-1293979"></a>

## UGameEngine::HandleCommand

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 160 · prototype

```
bool UGameEngine::HandleCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

Комментарий исходника

```
Exec command handlers
```

<a id="sym-1293980"></a>

## UGameEngine::HandleExitCommand

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 161 · prototype

```
bool UGameEngine::HandleExitCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327409)

<a id="sym-1293981"></a>

## UGameEngine::HandleMinimizeCommand

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 162 · prototype

```
bool UGameEngine::HandleMinimizeCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327410)

<a id="sym-1293982"></a>

## UGameEngine::HandleGetMaxTickRateCommand

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 163 · prototype

```
bool UGameEngine::HandleGetMaxTickRateCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327411)

<a id="sym-1293983"></a>

## UGameEngine::HandleCancelCommand

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 164 · prototype

```
bool UGameEngine::HandleCancelCommand(const TCHAR * Cmd,FOutputDevice & Ar,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327412)

<a id="sym-1293984"></a>

## UGameEngine::HandleApplyUserSettingsCommand

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 167 · prototype

```
bool UGameEngine::HandleApplyUserSettingsCommand(const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327413)

<a id="sym-1293985"></a>

## UGameEngine::GetGameViewportWidget

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 171 · function

```
TSharedPtr<SViewport> UGameEngine::GetGameViewportWidget() const
```

AST · строки 171–174

```
173 Возвращает GameViewportWidget
```

<a id="sym-1293986"></a>

## UGameEngine::GetGameWorld

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 181 · prototype

```
UWorld * UGameEngine::GetGameWorld()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327420)

Комментарий исходника

```
This is a global, parameterless function used by the online subsystem modules.
It should never be used in gamecode - instead use the appropriate world context function 
in order to properly support multiple concurrent UWorlds.
```

<a id="sym-1293987"></a>

## UGameEngine::GetGameSceneViewport

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 185 · prototype

```
FSceneViewport * UGameEngine::GetGameSceneViewport(UGameViewportClient * ViewportClient) const
```

[Разбор связанной реализации](symbols-1328.md#sym-1327380)

<a id="sym-1293988"></a>

## UGameEngine::HandleBrowseToDefaultMapFailure

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 190 · prototype

```
void UGameEngine::HandleBrowseToDefaultMapFailure(FWorldContext & Context,const FString & TextURL,const FString & Error)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327423)

<a id="sym-1293989"></a>

## UGameEngine::HandleNetworkFailure_NotifyGameInstance

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 194 · prototype

```
void UGameEngine::HandleNetworkFailure_NotifyGameInstance(UWorld * World,UNetDriver * NetDriver,ENetworkFailure::Type FailureType)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327421)

<a id="sym-1293990"></a>

## UGameEngine::HandleTravelFailure_NotifyGameInstance

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 195 · prototype

```
void UGameEngine::HandleTravelFailure_NotifyGameInstance(UWorld * World,ETravelFailure::Type FailureType)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327422)

<a id="sym-1293991"></a>

## UGameEngine::OnGameWindowMoved_SavePosition

Source/Runtime/Engine/Classes/Engine/GameEngine.h, строка 200 · prototype

```
void UGameEngine::OnGameWindowMoved_SavePosition(const TSharedRef<SWindow> & WindowBeingMoved,int32 SaveWinPosIndex)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327389)

Комментарий исходника

```
Called when the game window is moved
```

<a id="sym-1293992"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 57 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnPreClientTravel,const FString &,ETravelType,bool)
```

Явное объявление · строки 57–57

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreClientTravel,const FString &,ETravelType,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1293993"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 59 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnPawnControllerChanged,APawn *,Pawn,AController *,Controller)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPawnControllerChanged,APawn *,Pawn,AController *,Controller). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1293994"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 61 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnUserInputDeviceConnectionChange,EInputDeviceConnectionState,NewConnectionState,FPlatformUserId,PlatformUserId,FInputDeviceId,InputDeviceId)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUserInputDeviceConnectionChange,EInputDeviceConnectionState,NewConnectionState,FPlatformUserId,PlatformUserId,FInputDeviceId,InputDeviceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1293995"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 62 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnUserInputDevicePairingChange,FInputDeviceId,InputDeviceId,FPlatformUserId,NewUserPlatformId,FPlatformUserId,OldUserPlatformId)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUserInputDevicePairingChange,FInputDeviceId,InputDeviceId,FPlatformUserId,NewUserPlatformId,FPlatformUserId,OldUserPlatformId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1293996"></a>

## FGameInstancePIEResult::Success

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 78 · function

```
FGameInstancePIEResult FGameInstancePIEResult::Success()
```

AST · строки 78–81

```
80 Возвращает FGameInstancePIEResult(true, FText::GetEmpty())
```

<a id="sym-1293997"></a>

## FGameInstancePIEResult::Failure

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 83 · function

```
FGameInstancePIEResult FGameInstancePIEResult::Failure(const FText & InReason)
```

Возвращает результат FGameInstancePIEResult с аргументами false, InReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FGameInstancePIEResult(false, InReason)
```

<a id="sym-1293998"></a>

## FGameInstancePIEResult::IsSuccess

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 88 · function

```
bool FGameInstancePIEResult::IsSuccess() const
```

AST · строки 88–91

```
90 Возвращает bSuccess
```

<a id="sym-1293999"></a>

## FGameInstancePIEResult::FGameInstancePIEResult

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 93 · function

```
FGameInstancePIEResult::FGameInstancePIEResult(bool bWasSuccess,const FText & InReason)
```

AST · строки 93–97

```
94 Инициализирует — : FailureReason(InReason) , bSuccess(bWasSuccess)
96 Пустое тело функции.
```

<a id="sym-1294000"></a>

## FGameInstancePIEParameters::FGameInstancePIEParameters

Source/Runtime/Engine/Classes/Engine/GameInstance.h, строка 104 · prototype

```
FGameInstancePIEParameters::FGameInstancePIEParameters()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327883)

