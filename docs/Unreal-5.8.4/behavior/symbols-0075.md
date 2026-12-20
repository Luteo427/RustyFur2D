# Записи 74001–75000

[По модулям](README.md) · [Предыдущий том](symbols-0074.md) · [Следующий том](symbols-0076.md)

<a id="sym-74001"></a>

## FLiveLinkClient::BuildThisTicksSubjectSnapshot

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 243 · prototype

```
TSet<FLiveLinkSubjectKey> FLiveLinkClient::BuildThisTicksSubjectSnapshot(const TSet<FLiveLinkSubjectKey> & ReceivedSubjects)
```

[Разбор связанной реализации](symbols-0074.md#sym-73141)

Комментарий исходника

```
Build subject data so that during the rest of the tick it can be read without
thread locking or mem copying
@return Subjects that were updated by this method.
```

<a id="sym-74002"></a>

## FLiveLinkClient::RebroadcastSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 247 · prototype

```
void FLiveLinkClient::RebroadcastSubjects(const TSet<FLiveLinkSubjectKey> & UpdatedSubjects)
```

[Разбор связанной реализации](symbols-0074.md#sym-73144)

Комментарий исходника

```
Rebroadcast live (if using evaluated data) and virtual subjects.
```

<a id="sym-74003"></a>

## FLiveLinkClient::CacheValues

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 249 · prototype

```
void FLiveLinkClient::CacheValues()
```

[Разбор связанной реализации](symbols-0074.md#sym-73148)

<a id="sym-74004"></a>

## FLiveLinkClient::PushSubjectStaticData_Internal

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 251 · prototype

```
void FLiveLinkClient::PushSubjectStaticData_Internal(FPendingSubjectStatic && SubjectStaticData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73177)

<a id="sym-74005"></a>

## FLiveLinkClient::PushSubjectFrameData_Internal

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 252 · prototype

```
void FLiveLinkClient::PushSubjectFrameData_Internal(FPendingSubjectFrame && SubjectFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73181)

<a id="sym-74006"></a>

## FLiveLinkClient::Shutdown

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 255 · prototype

```
void FLiveLinkClient::Shutdown()
```

[Разбор связанной реализации](symbols-0074.md#sym-73151)

Комментарий исходника

```
Remove all sources.
```

<a id="sym-74007"></a>

## FLiveLinkClient::HandleSubjectRebroadcast

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 258 · prototype

```
bool FLiveLinkClient::HandleSubjectRebroadcast(ILiveLinkSubject * InSubject,const FLiveLinkFrameDataStruct & InFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73152)

Комментарий исходника

```
Process virtual subject for rebroadcast purpose
```

<a id="sym-74008"></a>

## FLiveLinkClient::HandleSubjectRebroadcast

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 263 · prototype

```
bool FLiveLinkClient::HandleSubjectRebroadcast(ILiveLinkSubject * InSubject,FLiveLinkSubjectFrameData && SubjectFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73140)

Комментарий исходника

```
Rebroadcast evaluated livelink data.
@note Calling this method will not apply preprocessors and translators since it's meant to be used to transmit evaluated data.
```

<a id="sym-74009"></a>

## FLiveLinkClient::OnSubjectRemovedCallback

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 266 · prototype

```
void FLiveLinkClient::OnSubjectRemovedCallback(FLiveLinkSubjectKey InSubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73153)

Комментарий исходника

```
Called when a subject is removed. Used to remove rebroadcasted subjects
```

<a id="sym-74010"></a>

## FLiveLinkClient::RemoveRebroadcastedSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 269 · prototype

```
void FLiveLinkClient::RemoveRebroadcastedSubject(FLiveLinkSubjectKey InSubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73154)

Комментарий исходника

```
Removes a subject from the rebroadcast provider and resets it if there are no more subjects
```

<a id="sym-74011"></a>

## FLiveLinkClient::ForEachLiveSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 272 · prototype

```
void FLiveLinkClient::ForEachLiveSubject(TFunctionRef<void (class FLiveLinkSubject *,struct FLiveLinkCollectionSourceItem &,struct FLiveLinkCollectionSubjectItem &)> VisitorFunc)
```

[Разбор связанной реализации](symbols-0074.md#sym-73155)

Комментарий исходника

```
Iterate over every live subject.
```

<a id="sym-74012"></a>

## FLiveLinkClient::ForEachVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 275 · prototype

```
void FLiveLinkClient::ForEachVirtualSubject(TFunctionRef<void (class ULiveLinkVirtualSubject *,struct FLiveLinkCollectionSourceItem &,struct FLiveLinkCollectionSubjectItem &)> VisitorFunc)
```

[Разбор связанной реализации](symbols-0074.md#sym-73157)

Комментарий исходника

```
Iterate over every virtual subject.
```

<a id="sym-74013"></a>

## FLiveLinkClient::BroadcastFrameDataUpdate

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 279 · prototype

```
UE_API void FLiveLinkClient::BroadcastFrameDataUpdate(const FLiveLinkSubjectKey & InSubjectKey,const FLiveLinkFrameDataStruct & InFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73178)

Комментарий исходника

```
Broadcast out to the SubjectFrameAddedHandles a frame data update.
```

<a id="sym-74014"></a>

## FLiveLinkClient::GetRebroadcastLiveLinkProvider

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 282 · prototype

```
UE_API TSharedPtr<ILiveLinkProvider> FLiveLinkClient::GetRebroadcastLiveLinkProvider() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73179)

Комментарий исходника

```
Method that can be overriden in child classes to provide their own rebroadcast provider.
```

<a id="sym-74015"></a>

## FLiveLinkClientReference::GetClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClientReference.h, строка 15 · prototype

```
UE_API ILiveLinkClient * FLiveLinkClientReference::GetClient() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73256)

<a id="sym-74016"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkComponent.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FLiveLinkTickSignature,float,DeltaTime)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FLiveLinkTickSignature,float,DeltaTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-74017"></a>

## ULiveLinkComponent::ULiveLinkComponent

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkComponent.h, строка 26 · prototype

```
UE_API ULiveLinkComponent::ULiveLinkComponent()
```

[Разбор связанной реализации](symbols-0074.md#sym-73257)

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-74018"></a>

## ULiveLinkComponent::OnRegister

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkComponent.h, строка 29 · prototype

```
UE_API void ULiveLinkComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0074.md#sym-73258)

<a id="sym-74019"></a>

## ULiveLinkComponent::TickComponent

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkComponent.h, строка 33 · prototype

```
UE_API void ULiveLinkComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0074.md#sym-73259)

Комментарий исходника

```
Called every frame
```

<a id="sym-74020"></a>

## ULiveLinkComponent::HasLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkComponent.h, строка 39 · prototype

```
bool ULiveLinkComponent::HasLiveLinkClient()
```

[Разбор связанной реализации](symbols-0074.md#sym-73260)

<a id="sym-74021"></a>

## ULiveLinkCustomTimeStep::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 43 · prototype

```
bool ULiveLinkCustomTimeStep::Initialize(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0074.md#sym-73261)

Комментарий исходника

```
~ UFixedFrameRateCustomTimeStep interface
```

<a id="sym-74022"></a>

## ULiveLinkCustomTimeStep::Shutdown

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 44 · prototype

```
void ULiveLinkCustomTimeStep::Shutdown(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0074.md#sym-73262)

<a id="sym-74023"></a>

## ULiveLinkCustomTimeStep::UpdateTimeStep

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 45 · prototype

```
bool ULiveLinkCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0074.md#sym-73263)

<a id="sym-74024"></a>

## ULiveLinkCustomTimeStep::GetSynchronizationState

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 46 · prototype

```
ECustomTimeStepSynchronizationState ULiveLinkCustomTimeStep::GetSynchronizationState() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73264)

<a id="sym-74025"></a>

## ULiveLinkCustomTimeStep::GetFixedFrameRate

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 47 · prototype

```
FFrameRate ULiveLinkCustomTimeStep::GetFixedFrameRate() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73265)

<a id="sym-74026"></a>

## ULiveLinkCustomTimeStep::GetSyncRate

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 48 · prototype

```
FFrameRate ULiveLinkCustomTimeStep::GetSyncRate() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73266)

<a id="sym-74027"></a>

## ULiveLinkCustomTimeStep::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 49 · prototype

```
FString ULiveLinkCustomTimeStep::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73267)

<a id="sym-74028"></a>

## ULiveLinkCustomTimeStep::GetLastSyncCountDelta

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 52 · prototype

```
uint32 ULiveLinkCustomTimeStep::GetLastSyncCountDelta() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73268)

Комментарий исходника

```
~ UGenlockedCustomTimeStep interface
```

<a id="sym-74029"></a>

## ULiveLinkCustomTimeStep::IsLastSyncDataValid

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 53 · prototype

```
bool ULiveLinkCustomTimeStep::IsLastSyncDataValid() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73269)

<a id="sym-74030"></a>

## ULiveLinkCustomTimeStep::WaitForSync

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 54 · prototype

```
bool ULiveLinkCustomTimeStep::WaitForSync()
```

[Разбор связанной реализации](symbols-0074.md#sym-73271)

<a id="sym-74031"></a>

## ULiveLinkCustomTimeStep::GetExpectedSyncCountDelta

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 55 · prototype

```
uint32 ULiveLinkCustomTimeStep::GetExpectedSyncCountDelta() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73270)

<a id="sym-74032"></a>

## ULiveLinkCustomTimeStep::GetGenlockTriggerSceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 58 · prototype

```
FQualifiedFrameTime ULiveLinkCustomTimeStep::GetGenlockTriggerSceneTime() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73272)

Комментарий исходника

```
Returns the SceneTime captured at the most recent genlock trigger point.
```

<a id="sym-74033"></a>

## ULiveLinkCustomTimeStep::BeginDestroy

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 61 · prototype

```
void ULiveLinkCustomTimeStep::BeginDestroy()
```

[Разбор связанной реализации](symbols-0074.md#sym-73273)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-74034"></a>

## ULiveLinkCustomTimeStep::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 63 · prototype

```
void ULiveLinkCustomTimeStep::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73274)

<a id="sym-74035"></a>

## ULiveLinkCustomTimeStep::InitLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 70 · prototype

```
void ULiveLinkCustomTimeStep::InitLiveLinkClient()
```

[Разбор связанной реализации](symbols-0074.md#sym-73275)

Комментарий исходника

```
Initializes the Live Link client (callbacks, etc)
```

<a id="sym-74036"></a>

## ULiveLinkCustomTimeStep::UninitLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 73 · prototype

```
void ULiveLinkCustomTimeStep::UninitLiveLinkClient()
```

[Разбор связанной реализации](symbols-0074.md#sym-73276)

Комментарий исходника

```
Uninitializes the Live Link client (callbacks, etc)
```

<a id="sym-74037"></a>

## ULiveLinkCustomTimeStep::RegisterLiveLinkSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 76 · prototype

```
void ULiveLinkCustomTimeStep::RegisterLiveLinkSubject()
```

[Разбор связанной реализации](symbols-0074.md#sym-73277)

Комментарий исходника

```
Registers the selected subject for data callbacks
```

<a id="sym-74038"></a>

## ULiveLinkCustomTimeStep::UnregisterLiveLinkSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 79 · prototype

```
void ULiveLinkCustomTimeStep::UnregisterLiveLinkSubject()
```

[Разбор связанной реализации](symbols-0074.md#sym-73278)

Комментарий исходника

```
Unregisters the data callbacks related to the live link subject
```

<a id="sym-74039"></a>

## ULiveLinkCustomTimeStep::OnLiveLinkClientRegistered

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 82 · prototype

```
void ULiveLinkCustomTimeStep::OnLiveLinkClientRegistered(const FName & Type,class IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0074.md#sym-73279)

Комментарий исходника

```
Called when a Live Link modular features is registered
```

<a id="sym-74040"></a>

## ULiveLinkCustomTimeStep::OnLiveLinkClientUnregistered

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 85 · prototype

```
void ULiveLinkCustomTimeStep::OnLiveLinkClientUnregistered(const FName & Type,class IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0074.md#sym-73280)

Комментарий исходника

```
Called when a Live Link modular feature is unregistered
```

<a id="sym-74041"></a>

## ULiveLinkCustomTimeStep::OnLiveLinkSubjectAdded

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 88 · prototype

```
void ULiveLinkCustomTimeStep::OnLiveLinkSubjectAdded(FLiveLinkSubjectKey SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73281)

Комментарий исходника

```
Called when a new live link subject is added, so that we can check if is the one we're listening for
```

<a id="sym-74042"></a>

## ULiveLinkCustomTimeStep::OnLiveLinkSubjectRemoved

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 91 · prototype

```
void ULiveLinkCustomTimeStep::OnLiveLinkSubjectRemoved(FLiveLinkSubjectKey SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73282)

Комментарий исходника

```
Called when a live link subject is removed. It may be the one we were listening to
```

<a id="sym-74043"></a>

## ULiveLinkCustomTimeStep::OnLiveLinkFrameDataReceived_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkCustomTimeStep.h, строка 94 · prototype

```
void ULiveLinkCustomTimeStep::OnLiveLinkFrameDataReceived_AnyThread(const FLiveLinkFrameDataStruct & FrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73283)

Комментарий исходника

```
Called when our live link subject has received data. This is equivalent to a genlock sync signal
```

<a id="sym-74044"></a>

## ULiveLinkHubSubjectSettings::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkHubSubjectSettings.h, строка 22 · prototype

```
UE_API void ULiveLinkHubSubjectSettings::Initialize(FLiveLinkSubjectKey InSubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73326)

Комментарий исходника

```
~ Begin ULiveLinkSubjectSettings interface
```

<a id="sym-74045"></a>

## ULiveLinkHubSubjectSettings::GetRebroadcastName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkHubSubjectSettings.h, строка 24 · function

```
FName ULiveLinkHubSubjectSettings::GetRebroadcastName() const
```

AST · строки 24–27

```
26 Возвращает *OutboundName
```

<a id="sym-74046"></a>

## ULiveLinkHubSubjectSettings::PreEditChange

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkHubSubjectSettings.h, строка 32 · prototype

```
UE_API void ULiveLinkHubSubjectSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0074.md#sym-73327)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-74047"></a>

## ULiveLinkHubSubjectSettings::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkHubSubjectSettings.h, строка 33 · prototype

```
UE_API void ULiveLinkHubSubjectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73328)

<a id="sym-74048"></a>

## ULiveLinkHubSubjectSettings::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkHubSubjectSettings.h, строка 36 · prototype

```
ULiveLinkHubSubjectSettings::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPropertyModified,const FName &)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPropertyModified,const FName &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-74049"></a>

## ULiveLinkHubSubjectSettings::OnPropertyModified

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkHubSubjectSettings.h, строка 37 · function

```
FOnPropertyModified ULiveLinkHubSubjectSettings::OnPropertyModified()
```

AST · строки 37–37

```
37 Возвращает OnPropertyModifiedDelegate
```

<a id="sym-74050"></a>

## ULiveLinkHubSubjectSettings::GetOutboundNamePropertyName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkHubSubjectSettings.h, строка 40 · function

```
FName ULiveLinkHubSubjectSettings::GetOutboundNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULiveLinkHubSubjectSettings, OutboundName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает GET_MEMBER_NAME_CHECKED(ULiveLinkHubSubjectSettings, OutboundName)
```

<a id="sym-74051"></a>

## ULiveLinkHubSubjectSettings::GetSubjectNamePropertyName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkHubSubjectSettings.h, строка 45 · function

```
FName ULiveLinkHubSubjectSettings::GetSubjectNamePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULiveLinkHubSubjectSettings, SubjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GET_MEMBER_NAME_CHECKED(ULiveLinkHubSubjectSettings, SubjectName)
```

<a id="sym-74052"></a>

## FLiveLinkMessageBusDiscoveryManager::FLiveLinkMessageBusDiscoveryManager

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusDiscoveryManager.h, строка 20 · prototype

```
UE_API FLiveLinkMessageBusDiscoveryManager::FLiveLinkMessageBusDiscoveryManager()
```

[Разбор связанной реализации](symbols-0074.md#sym-73385)

<a id="sym-74053"></a>

## FLiveLinkMessageBusDiscoveryManager::~FLiveLinkMessageBusDiscoveryManager

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusDiscoveryManager.h, строка 21 · prototype

```
UE_API FLiveLinkMessageBusDiscoveryManager::~FLiveLinkMessageBusDiscoveryManager()
```

[Разбор связанной реализации](symbols-0074.md#sym-73386)

<a id="sym-74054"></a>

## FLiveLinkMessageBusDiscoveryManager::Run

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusDiscoveryManager.h, строка 25 · prototype

```
UE_API uint32 FLiveLinkMessageBusDiscoveryManager::Run()
```

[Разбор связанной реализации](symbols-0074.md#sym-73387)

<a id="sym-74055"></a>

## FLiveLinkMessageBusDiscoveryManager::Stop

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusDiscoveryManager.h, строка 27 · prototype

```
UE_API void FLiveLinkMessageBusDiscoveryManager::Stop()
```

[Разбор связанной реализации](symbols-0074.md#sym-73388)

<a id="sym-74056"></a>

## FLiveLinkMessageBusDiscoveryManager::AddDiscoveryMessageRequest

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusDiscoveryManager.h, строка 31 · prototype

```
UE_API void FLiveLinkMessageBusDiscoveryManager::AddDiscoveryMessageRequest()
```

[Разбор связанной реализации](symbols-0074.md#sym-73389)

<a id="sym-74057"></a>

## FLiveLinkMessageBusDiscoveryManager::RemoveDiscoveryMessageRequest

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusDiscoveryManager.h, строка 32 · prototype

```
UE_API void FLiveLinkMessageBusDiscoveryManager::RemoveDiscoveryMessageRequest()
```

[Разбор связанной реализации](symbols-0074.md#sym-73390)

<a id="sym-74058"></a>

## FLiveLinkMessageBusDiscoveryManager::GetDiscoveryResults

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusDiscoveryManager.h, строка 33 · prototype

```
UE_API TArray<FProviderPollResultPtr> FLiveLinkMessageBusDiscoveryManager::GetDiscoveryResults() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73391)

<a id="sym-74059"></a>

## FLiveLinkMessageBusDiscoveryManager::IsRunning

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusDiscoveryManager.h, строка 35 · prototype

```
UE_API bool FLiveLinkMessageBusDiscoveryManager::IsRunning() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73392)

<a id="sym-74060"></a>

## FLiveLinkMessageBusDiscoveryManager::GetEndpointAddress

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusDiscoveryManager.h, строка 38 · prototype

```
UE_API FMessageAddress FLiveLinkMessageBusDiscoveryManager::GetEndpointAddress() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73393)

Комментарий исходника

```
Get the message bus address for the discovery manager's endpoint.
```

<a id="sym-74061"></a>

## FLiveLinkMessageBusDiscoveryManager::HandlePongMessage

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusDiscoveryManager.h, строка 41 · prototype

```
void FLiveLinkMessageBusDiscoveryManager::HandlePongMessage(const FLiveLinkPongMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0074.md#sym-73394)

<a id="sym-74062"></a>

## LiveLinkMessageBusHelper::CalculateProviderMachineOffset

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 20 · prototype

```
double LiveLinkMessageBusHelper::CalculateProviderMachineOffset(double SourceMachinePlatformSeconds,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0074.md#sym-73395)

<a id="sym-74063"></a>

## FProviderPollResult::FProviderPollResult

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 29 · prototype

```
GENERATED_USTRUCT_BODY () FProviderPollResult::FProviderPollResult()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-74064"></a>

## FProviderPollResult::FProviderPollResult

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 31 · function

```
FProviderPollResult::FProviderPollResult(const FMessageAddress & InAddress,const FString & InName,const FString & InMachineName,double InMachineOffset,bool bInIsValidProvider)
```

AST · строки 31–38

```
32 Инициализирует — : Address(InAddress) , Name(InName) , MachineName(InMachineName) , MachineTimeOffset(InMachineOffset) , bIsValidProvider(bInIsValidProvider) , Annotations()
38 Пустое тело функции.
```

<a id="sym-74065"></a>

## FProviderPollResult::FProviderPollResult

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 40 · function

```
FProviderPollResult::FProviderPollResult(const FMessageAddress & InAddress,const FString & InName,const FString & InMachineName,double InMachineOffset,bool bInIsValidProvider,TMap<FName,FString> InAnnotations)
```

AST · строки 40–47

```
41 Инициализирует — : Address(InAddress) , Name(InName) , MachineName(InMachineName) , MachineTimeOffset(InMachineOffset) , bIsValidProvider(bInIsValidProvider) , Annotations(MoveTemp(InAnnotations))
47 Пустое тело функции.
```

<a id="sym-74066"></a>

## FProviderPollResult::GetAnnotations

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 50 · function

```
const TMap<FName,FString> & FProviderPollResult::GetAnnotations() const
```

Границы Ctags · строки 50–50

```
50 Возвращает Annotations
```

<a id="sym-74067"></a>

## ULiveLinkMessageBusFinder::ULiveLinkMessageBusFinder

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 89 · prototype

```
UE_API ULiveLinkMessageBusFinder::ULiveLinkMessageBusFinder()
```

[Разбор связанной реализации](symbols-0074.md#sym-73396)

<a id="sym-74068"></a>

## ULiveLinkMessageBusFinder::GetAvailableProviders

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 98 · prototype

```
UE_API void ULiveLinkMessageBusFinder::GetAvailableProviders(UObject * WorldContextObject,struct FLatentActionInfo LatentInfo,float Duration,TArray<FProviderPollResult> & AvailableProviders)
```

[Разбор связанной реализации](symbols-0074.md#sym-73397)

Комментарий исходника

```
Broadcasts a message to the network and returns a list of all providers who replied within a set amount of time.

@param AvailableProviders Will contain the collection of found Message Bus Providers.
@param Duration The amount of time to wait for replies in seconds
```

<a id="sym-74069"></a>

## ULiveLinkMessageBusFinder::ConnectToProvider

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 107 · prototype

```
UE_API void ULiveLinkMessageBusFinder::ConnectToProvider(FProviderPollResult & Provider,FLiveLinkSourceHandle & SourceHandle)
```

[Разбор связанной реализации](symbols-0074.md#sym-73401)

Комментарий исходника

```
Connects to a given Message Bus Provider and returns a handle to the created LiveLink Source

@param Provider The provider to connect to.
@param SourceHandle A handle to the created LiveLink Source, lets you query information about the created source and request a shutdown
```

<a id="sym-74070"></a>

## ULiveLinkMessageBusFinder::ConstructMessageBusFinder

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 115 · prototype

```
UE_API ULiveLinkMessageBusFinder * ULiveLinkMessageBusFinder::ConstructMessageBusFinder()
```

[Разбор связанной реализации](symbols-0074.md#sym-73402)

Комментарий исходника

```
Constructs a new Message Bus Finder which enables you to detect available Message Bus Providers on the network

@return The newly constructed Message Bus Finder
```

<a id="sym-74071"></a>

## ULiveLinkMessageBusFinder::PollNetwork

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 118 · prototype

```
UE_API void ULiveLinkMessageBusFinder::PollNetwork()
```

[Разбор связанной реализации](symbols-0074.md#sym-73399)

Комментарий исходника

```
Broadcast a ping message to the network and listen for responses
```

<a id="sym-74072"></a>

## ULiveLinkMessageBusFinder::GetPollResults

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 121 · prototype

```
UE_API void ULiveLinkMessageBusFinder::GetPollResults(TArray<FProviderPollResult> & AvailableProviders)
```

[Разбор связанной реализации](symbols-0074.md#sym-73398)

Комментарий исходника

```
Populates AvailableProviders with the Providers who have responded to the latest poll.
```

<a id="sym-74073"></a>

## ULiveLinkMessageBusFinder::HandlePongMessage

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 125 · prototype

```
void ULiveLinkMessageBusFinder::HandlePongMessage(const FLiveLinkPongMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0074.md#sym-73400)

Комментарий исходника

```
Runs when a Provider responds to the ping from PollNetwork()
```

<a id="sym-74074"></a>

## FLiveLinkMessageBusFinderAction::FLiveLinkMessageBusFinderAction

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 145 · function

```
FLiveLinkMessageBusFinderAction::FLiveLinkMessageBusFinderAction(const FLatentActionInfo & InLatentInfo,ULiveLinkMessageBusFinder * InMessageBusFinder,float Duration,TArray<FProviderPollResult> & InAvailableProviders)
```

AST · строки 145–153

```
146 Инициализирует — : FPendingLatentAction() , ExecutionFunction(InLatentInfo.ExecutionFunction) , OutputLink(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget) , MessageBusFinderWeakPtr(InMessageBusFinder) , OutAvailableProviders(InAvailableProviders) , RemainingTime(Duration)
153 Пустое тело функции.
```

<a id="sym-74075"></a>

## FLiveLinkMessageBusFinderAction::UpdateOperation

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 155 · function

```
void FLiveLinkMessageBusFinderAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 155–166

```
157 Обновляет RemainingTime операцией -= с Response.ElapsedTime()
158 Если (RemainingTime <= 0)
160   Если (ULiveLinkMessageBusFinder* MessageBusFinder = MessageBusFinderWeakPtr.Get())
162     Вызывает MessageBusFinder->GetPollResults(OutAvailableProviders)
164   Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-74076"></a>

## FLiveLinkMessageBusFinderAction::GetDescription

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusFinder.h, строка 169 · function

```
FString FLiveLinkMessageBusFinderAction::GetDescription() const
```

AST · строки 169–172

```
171 Возвращает FString::Printf(TEXT("Searching for LiveLink Message Bus providers."))
```

<a id="sym-74077"></a>

## FLiveLinkMessageBusSource::ValidSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 28 · prototype

```
UE_API FText FLiveLinkMessageBusSource::ValidSourceStatus()
```

[Разбор связанной реализации](symbols-0074.md#sym-73407)

Комментарий исходника

```
Text description for a valid source.
```

<a id="sym-74078"></a>

## FLiveLinkMessageBusSource::InvalidSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 30 · prototype

```
UE_API FText FLiveLinkMessageBusSource::InvalidSourceStatus()
```

[Разбор связанной реализации](symbols-0074.md#sym-73408)

Комментарий исходника

```
Text description for an invalid source.
```

<a id="sym-74079"></a>

## FLiveLinkMessageBusSource::TimeoutSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 32 · prototype

```
UE_API FText FLiveLinkMessageBusSource::TimeoutSourceStatus()
```

[Разбор связанной реализации](symbols-0074.md#sym-73409)

Комментарий исходника

```
Text description for a source that has timed out.
```

<a id="sym-74080"></a>

## FLiveLinkMessageBusSource::FLiveLinkMessageBusSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 34 · prototype

```
UE_API FLiveLinkMessageBusSource::FLiveLinkMessageBusSource(const FText & InSourceType,const FText & InSourceMachineName,const FMessageAddress & InConnectionAddress,double InMachineTimeOffset)
```

[Разбор связанной реализации](symbols-0074.md#sym-73410)

<a id="sym-74081"></a>

## FLiveLinkMessageBusSource::InitializeSettings

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 37 · prototype

```
UE_API void FLiveLinkMessageBusSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

[Разбор связанной реализации](symbols-0074.md#sym-73411)

Комментарий исходника

```
~ Begin ILiveLinkSource interface
```

<a id="sym-74082"></a>

## FLiveLinkMessageBusSource::ReceiveClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 38 · prototype

```
UE_API void FLiveLinkMessageBusSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0074.md#sym-73413)

<a id="sym-74083"></a>

## FLiveLinkMessageBusSource::Update

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 39 · prototype

```
UE_API void FLiveLinkMessageBusSource::Update()
```

[Разбор связанной реализации](symbols-0074.md#sym-73414)

<a id="sym-74084"></a>

## FLiveLinkMessageBusSource::IsSourceStillValid

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 41 · prototype

```
UE_API bool FLiveLinkMessageBusSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73417)

<a id="sym-74085"></a>

## FLiveLinkMessageBusSource::RequestSourceShutdown

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 43 · prototype

```
UE_API bool FLiveLinkMessageBusSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0074.md#sym-73436)

<a id="sym-74086"></a>

## FLiveLinkMessageBusSource::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 45 · function

```
FText FLiveLinkMessageBusSource::GetSourceType() const
```

AST · строки 45–45

```
45 Возвращает SourceType
```

<a id="sym-74087"></a>

## FLiveLinkMessageBusSource::GetSourceMachineName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 46 · function

```
FText FLiveLinkMessageBusSource::GetSourceMachineName() const
```

AST · строки 46–46

```
46 Возвращает SourceMachineName
```

<a id="sym-74088"></a>

## FLiveLinkMessageBusSource::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 48 · prototype

```
UE_API FText FLiveLinkMessageBusSource::GetSourceStatus() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73418)

<a id="sym-74089"></a>

## FLiveLinkMessageBusSource::GetSourceToolTip

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 49 · prototype

```
UE_API FText FLiveLinkMessageBusSource::GetSourceToolTip() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73419)

<a id="sym-74090"></a>

## FLiveLinkMessageBusSource::GetSettingsClass

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 50 · prototype

```
UE_API TSubclassOf<ULiveLinkSourceSettings> FLiveLinkMessageBusSource::GetSettingsClass() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73420)

<a id="sym-74091"></a>

## FLiveLinkMessageBusSource::GetAddress

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 54 · prototype

```
UE_API FMessageAddress FLiveLinkMessageBusSource::GetAddress() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73421)

Комментарий исходника

```
Get this source's message bus address.
```

<a id="sym-74092"></a>

## FLiveLinkMessageBusSource::GetSourceName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 58 · prototype

```
UE_API const FName & FLiveLinkMessageBusSource::GetSourceName() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73437)

Комментарий исходника

```
Returns the source name to uniquely identify it among the FLiveLinkMessageBusSource classes
```

<a id="sym-74093"></a>

## FLiveLinkMessageBusSource::InitializeMessageEndpoint

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 60 · prototype

```
UE_API void FLiveLinkMessageBusSource::InitializeMessageEndpoint(FMessageEndpointBuilder & EndpointBuilder)
```

[Разбор связанной реализации](symbols-0074.md#sym-73438)

Комментарий исходника

```
This lets child classes the opportunity to add custom message handlers to the endpoint builder
```

<a id="sym-74094"></a>

## FLiveLinkMessageBusSource::PostInitializeMessageEndpoint

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 62 · function

```
void FLiveLinkMessageBusSource::PostInitializeMessageEndpoint(const TSharedPtr<FMessageEndpoint> & Endpoint)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-74095"></a>

## FLiveLinkMessageBusSource::AddAnnotations

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 64 · prototype

```
UE_API void FLiveLinkMessageBusSource::AddAnnotations(TMap<FName,FString> & InOutAnnotations) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73447)

Комментарий исходника

```
Add MessageBus annotations.
```

<a id="sym-74096"></a>

## FLiveLinkMessageBusSource::IsMessageEndpointConnected

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 66 · function

```
bool FLiveLinkMessageBusSource::IsMessageEndpointConnected() const
```

AST · строки 66–66

```
66 Возвращает ConnectionAddress.IsValid() && MessageEndpoint.IsValid() && MessageEndpoint->IsConnected()
```

<a id="sym-74097"></a>

## FLiveLinkMessageBusSource::InitializeAndPushStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 69 · prototype

```
UE_API void FLiveLinkMessageBusSource::InitializeAndPushStaticData_AnyThread(FName SubjectName,TSubclassOf<ULiveLinkRole> SubjectRole,const FLiveLinkSubjectKey & SubjectKey,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,UScriptStruct * MessageTypeInfo)
```

[Разбор связанной реализации](symbols-0074.md#sym-73424)

Комментарий исходника

```
Initialize the static data and send it to the clients
```

<a id="sym-74098"></a>

## FLiveLinkMessageBusSource::InitializeAndPushFrameData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 75 · prototype

```
UE_API void FLiveLinkMessageBusSource::InitializeAndPushFrameData_AnyThread(FName SubjectName,const FLiveLinkSubjectKey & SubjectKey,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,UScriptStruct * MessageTypeInfo)
```

[Разбор связанной реализации](symbols-0074.md#sym-73425)

Комментарий исходника

```
Initialize the frame data and send it to the clients
```

<a id="sym-74099"></a>

## FLiveLinkMessageBusSource::GetDeadSourceTimeout

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 81 · prototype

```
UE_API double FLiveLinkMessageBusSource::GetDeadSourceTimeout() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73427)

Комментарий исходника

```
Allows derived classes to provide their own timeout duration before a source is removed because the heartbeat timeout was hit
```

<a id="sym-74100"></a>

## FLiveLinkMessageBusSource::PushClientSubjectStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 84 · prototype

```
UE_API void FLiveLinkMessageBusSource::PushClientSubjectStaticData_AnyThread(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,FLiveLinkStaticDataStruct && StaticData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73428)

Комментарий исходника

```
Send the static data to the clients
```

<a id="sym-74101"></a>

## FLiveLinkMessageBusSource::PushClientSubjectFrameData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 86 · prototype

```
UE_API void FLiveLinkMessageBusSource::PushClientSubjectFrameData_AnyThread(const FLiveLinkSubjectKey & SubjectKey,FLiveLinkFrameDataStruct && FrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73429)

Комментарий исходника

```
Send the frame data to the clients
```

<a id="sym-74102"></a>

## FLiveLinkMessageBusSource::SendConnectMessage

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 89 · prototype

```
UE_API void FLiveLinkMessageBusSource::SendConnectMessage()
```

[Разбор связанной реализации](symbols-0074.md#sym-73435)

Комментарий исходника

```
Send connect message to the provider and start the heartbeat emitter
```

<a id="sym-74103"></a>

## FLiveLinkMessageBusSource::SendMessage

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 93 · function

```
void FLiveLinkMessageBusSource::SendMessage(MessageType * Message,const TMap<FName,FString> & Annotations={})
```

AST · строки 93–101

```
95 Если (!Message || !IsMessageEndpointConnected())
97   Завершает вызов без значения
100 Вызывает MessageEndpoint->Send(Message, EMessageFlags::None, Annotations, nullptr, { ConnectionAddress }, FTimespan::Zero(), FDateTime::MaxValue())
```

<a id="sym-74104"></a>

## FLiveLinkMessageBusSource::StartHeartbeatEmitter

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 104 · prototype

```
UE_API void FLiveLinkMessageBusSource::StartHeartbeatEmitter()
```

[Разбор связанной реализации](symbols-0074.md#sym-73422)

Комментарий исходника

```
Start the heartbeat emitter for this connection
```

<a id="sym-74105"></a>

## FLiveLinkMessageBusSource::CreateAndInitializeMessageEndpoint

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 129 · prototype

```
void FLiveLinkMessageBusSource::CreateAndInitializeMessageEndpoint()
```

[Разбор связанной реализации](symbols-0074.md#sym-73423)

<a id="sym-74106"></a>

## FLiveLinkMessageBusSource::HandleHeartbeat

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 132 · prototype

```
void FLiveLinkMessageBusSource::HandleHeartbeat(const FLiveLinkHeartbeatMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0074.md#sym-73430)

Комментарий исходника

```
~ Message bus message handlers
```

<a id="sym-74107"></a>

## FLiveLinkMessageBusSource::HandleClearSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 133 · prototype

```
void FLiveLinkMessageBusSource::HandleClearSubject(const FLiveLinkClearSubject & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0074.md#sym-73431)

<a id="sym-74108"></a>

## FLiveLinkMessageBusSource::InternalHandleMessage

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 134 · prototype

```
void FLiveLinkMessageBusSource::InternalHandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0074.md#sym-73416)

<a id="sym-74109"></a>

## FLiveLinkMessageBusSource::UpdateConnectionLastActive

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 138 · prototype

```
void FLiveLinkMessageBusSource::UpdateConnectionLastActive()
```

[Разбор связанной реализации](symbols-0074.md#sym-73432)

Комментарий исходника

```
Threadsafe update of the last active time
```

<a id="sym-74110"></a>

## FLiveLinkMessageBusSource::StartDiscovering

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 141 · prototype

```
void FLiveLinkMessageBusSource::StartDiscovering()
```

[Разбор связанной реализации](symbols-0074.md#sym-73433)

Комментарий исходника

```
Start discovering sources
```

<a id="sym-74111"></a>

## FLiveLinkMessageBusSource::StopDiscovering

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 144 · prototype

```
void FLiveLinkMessageBusSource::StopDiscovering()
```

[Разбор связанной реализации](symbols-0074.md#sym-73434)

Комментарий исходника

```
Stop discovering sources
```

<a id="sym-74112"></a>

## FLiveLinkMessageBusSource::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 147 · prototype

```
void FLiveLinkMessageBusSource::Initialize()
```

[Разбор связанной реализации](symbols-0074.md#sym-73415)

Комментарий исходника

```
Initialize (can be used after a shutdown request)
```

<a id="sym-74113"></a>

## FLiveLinkMessageBusSource::ResequenceAndPushFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 150 · prototype

```
void FLiveLinkMessageBusSource::ResequenceAndPushFrame(const FLiveLinkSubjectKey & SubjectKey,FLiveLinkFrameDataStruct && FrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73426)

Комментарий исходника

```
Resequencer for maintaining frame order per subject
```

<a id="sym-74114"></a>

## FLiveLinkMessageBusSource::CacheMessageBusSourceSettings

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 153 · prototype

```
void FLiveLinkMessageBusSource::CacheMessageBusSourceSettings()
```

[Разбор связанной реализации](symbols-0074.md#sym-73412)

Комментарий исходника

```
Cache Message Bus settings
```

<a id="sym-74115"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::AddFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 194 · prototype

```
void FLiveLinkMessageBusSource::FFrameResequencer::AddFrame(FLiveLinkFrameDataStruct && Frame,double CurrentTime)
```

[Разбор связанной реализации](symbols-0074.md#sym-73439)

Комментарий исходника

```
Add a frame to the buffer
```

<a id="sym-74116"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::TryPopNextFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 197 · prototype

```
bool FLiveLinkMessageBusSource::FFrameResequencer::TryPopNextFrame(FLiveLinkFrameDataStruct & OutFrame,double CurrentTime)
```

[Разбор связанной реализации](symbols-0074.md#sym-73441)

Комментарий исходника

```
Try to pop the next ordered frame from buffer
```

<a id="sym-74117"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::Flush

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 200 · prototype

```
void FLiveLinkMessageBusSource::FFrameResequencer::Flush(TArray<FLiveLinkFrameDataStruct> & OutFrames)
```

[Разбор связанной реализации](symbols-0074.md#sym-73444)

Комментарий исходника

```
Flush all buffered frames
```

<a id="sym-74118"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::IsFrameTooLate

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 203 · prototype

```
bool FLiveLinkMessageBusSource::FFrameResequencer::IsFrameTooLate(const FLiveLinkFrameDataStruct & Frame) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73445)

Комментарий исходника

```
Check if a frame should be dropped as too late
```

<a id="sym-74119"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::UpdateLastDelivered

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSource.h, строка 206 · prototype

```
void FLiveLinkMessageBusSource::FFrameResequencer::UpdateLastDelivered(const FLiveLinkFrameDataStruct & Frame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73446)

Комментарий исходника

```
Update last delivered tracking after delivering a frame
```

<a id="sym-74120"></a>

## ULiveLinkMessageBusSourceFactory::GetSourceDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSourceFactory.h, строка 20 · prototype

```
UE_API FText ULiveLinkMessageBusSourceFactory::GetSourceDisplayName() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73448)

<a id="sym-74121"></a>

## ULiveLinkMessageBusSourceFactory::GetSourceTooltip

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSourceFactory.h, строка 21 · prototype

```
UE_API FText ULiveLinkMessageBusSourceFactory::GetSourceTooltip() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73449)

<a id="sym-74122"></a>

## ULiveLinkMessageBusSourceFactory::GetMenuType

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSourceFactory.h, строка 23 · function

```
EMenuType ULiveLinkMessageBusSourceFactory::GetMenuType() const
```

AST · строки 23–23

```
23 Возвращает EMenuType::SubPanel
```

<a id="sym-74123"></a>

## ULiveLinkMessageBusSourceFactory::BuildCreationPanel

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSourceFactory.h, строка 24 · prototype

```
UE_API TSharedPtr<SWidget> ULiveLinkMessageBusSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73450)

<a id="sym-74124"></a>

## ULiveLinkMessageBusSourceFactory::CreateSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSourceFactory.h, строка 25 · prototype

```
UE_API TSharedPtr<ILiveLinkSource> ULiveLinkMessageBusSourceFactory::CreateSource(const FString & ConnectionString) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73452)

<a id="sym-74125"></a>

## ULiveLinkMessageBusSourceFactory::CreateConnectionString

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSourceFactory.h, строка 27 · prototype

```
UE_API FString ULiveLinkMessageBusSourceFactory::CreateConnectionString(const struct FProviderPollResult & Result)
```

[Разбор связанной реализации](symbols-0074.md#sym-73453)

<a id="sym-74126"></a>

## ULiveLinkMessageBusSourceFactory::MakeSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSourceFactory.h, строка 31 · prototype

```
UE_API TSharedPtr<class FLiveLinkMessageBusSource> ULiveLinkMessageBusSourceFactory::MakeSource(const FText & Name,const FText & MachineName,const FMessageAddress & Address,double TimeOffset) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73451)

Комментарий исходника

```
This allows the creation of a message bus source derived from FLiveLinkMessageBusSource
```

<a id="sym-74127"></a>

## ULiveLinkMessageBusSourceFactory::OnSourceSelected

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSourceFactory.h, строка 36 · prototype

```
UE_API void ULiveLinkMessageBusSourceFactory::OnSourceSelected(FProviderPollResultPtr SelectedSource,FOnLiveLinkSourceCreated OnLiveLinkSourceCreated) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73454)

<a id="sym-74128"></a>

## ULiveLinkMessageBusSourceSettings::ULiveLinkMessageBusSourceSettings

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSourceSettings.h, строка 25 · prototype

```
UE_API ULiveLinkMessageBusSourceSettings::ULiveLinkMessageBusSourceSettings()
```

[Разбор связанной реализации](symbols-0074.md#sym-73455)

<a id="sym-74129"></a>

## ULiveLinkMessageBusSourceSettings::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkMessageBusSourceSettings.h, строка 40 · function

```
void ULiveLinkMessageBusSourceSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 40–51

```
42 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
44 Если (PropertyChangedEvent.Property && (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkMessageBusSourceSettings, bEnableFrameResequencing) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkMessageBusSourceSettings, ResequencerMaxBufferSize) || PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkMessageBusSourceSettings, ResequencerMaxWaitTimeSeconds)))
49   Вызывает OnPropertyChangedDelegate.Broadcast()
```

<a id="sym-74130"></a>

## ULiveLinkPreset::~ULiveLinkPreset

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkPreset.h, строка 19 · prototype

```
UE_API ULiveLinkPreset::~ULiveLinkPreset()
```

[Разбор связанной реализации](symbols-0074.md#sym-73504)

<a id="sym-74131"></a>

## ULiveLinkPreset::GetSourcePresets

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkPreset.h, строка 30 · function

```
const TArray<FLiveLinkSourcePreset> & ULiveLinkPreset::GetSourcePresets() const
```

Границы Ctags · строки 30–30

```
30 Возвращает Sources
```

<a id="sym-74132"></a>

## ULiveLinkPreset::GetSubjectPresets

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkPreset.h, строка 33 · function

```
const TArray<FLiveLinkSubjectPreset> & ULiveLinkPreset::GetSubjectPresets() const
```

Границы Ctags · строки 33–33

```
33 Возвращает Subjects
```

<a id="sym-74133"></a>

## ULiveLinkPreset::ApplyToClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkPreset.h, строка 41 · prototype

```
UE_API bool ULiveLinkPreset::ApplyToClient() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73505)

Комментарий исходника

```
Remove all previous sources and subjects and add the sources and subjects from this preset.
@return True is all sources and subjects from this preset could be created and added.
```

<a id="sym-74134"></a>

## ULiveLinkPreset::ApplyToClientLatent

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkPreset.h, строка 48 · prototype

```
UE_API void ULiveLinkPreset::ApplyToClientLatent(UObject * WorldContextObject,FLatentActionInfo LatentInfo)
```

[Разбор связанной реализации](symbols-0074.md#sym-73506)

Комментарий исходника

```
Remove all previous sources and subjects and add the sources and subjects from this preset.
@return True is all sources and subjects from this preset could be created and added.
```

<a id="sym-74135"></a>

## ULiveLinkPreset::ApplyToClientLatent

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkPreset.h, строка 49 · prototype

```
UE_API void ULiveLinkPreset::ApplyToClientLatent(TFunction<void (bool)> CompletionCallback=nullptr)
```

[Разбор связанной реализации](symbols-0074.md#sym-73507)

<a id="sym-74136"></a>

## ULiveLinkPreset::CancelLatentAction

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkPreset.h, строка 52 · prototype

```
UE_API void ULiveLinkPreset::CancelLatentAction()
```

[Разбор связанной реализации](symbols-0074.md#sym-73509)

Комментарий исходника

```
Cancels the current latent action and prevents the callback from firing. Only valid for C++ variant.
```

<a id="sym-74137"></a>

## ULiveLinkPreset::AddToClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkPreset.h, строка 62 · prototype

```
UE_API bool ULiveLinkPreset::AddToClient(const bool bRecreatePresets=true) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73510)

Комментарий исходника

```
Add the sources and subjects from this preset, but leave any existing sources and subjects connected.

@param bRecreatePresets	When true, if subjects and sources from this preset already exist, we will recreate them.

@return True is all sources and subjects from this preset could be created and added.
```

<a id="sym-74138"></a>

## ULiveLinkPreset::BuildFromClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkPreset.h, строка 66 · prototype

```
UE_API void ULiveLinkPreset::BuildFromClient()
```

[Разбор связанной реализации](symbols-0074.md#sym-73511)

Комментарий исходника

```
Reset this preset and build the list of sources and subjects from the client.
```

<a id="sym-74139"></a>

## ULiveLinkPreset::ClearApplyToClientTimer

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkPreset.h, строка 70 · prototype

```
UE_API void ULiveLinkPreset::ClearApplyToClientTimer()
```

[Разбор связанной реализации](symbols-0074.md#sym-73512)

Комментарий исходника

```
Clear the timer registered with the current world.
```

<a id="sym-74140"></a>

## FLiveLinkRoleProjectSetting::FLiveLinkRoleProjectSetting

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 32 · prototype

```
FLiveLinkRoleProjectSetting::FLiveLinkRoleProjectSetting()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-74141"></a>

## FLiveLinkRoleProjectSetting::FLiveLinkRoleProjectSetting

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 33 · prototype

```
UE_API FLiveLinkRoleProjectSetting::FLiveLinkRoleProjectSetting(TSubclassOf<ULiveLinkSubjectSettings> DefaultSettingsClass)
```

[Разбор связанной реализации](symbols-0074.md#sym-73513)

<a id="sym-74142"></a>

## ULiveLinkUserSettings::GetPresetSaveDir

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 64 · function

```
const FDirectoryPath & ULiveLinkUserSettings::GetPresetSaveDir() const
```

Границы Ctags · строки 64–64

```
64 Возвращает PresetSaveDir
```

<a id="sym-74143"></a>

## ULiveLinkSettings::ULiveLinkSettings

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 76 · prototype

```
UE_API ULiveLinkSettings::ULiveLinkSettings()
```

[Разбор связанной реализации](symbols-0074.md#sym-73514)

<a id="sym-74144"></a>

## ULiveLinkSettings::PostInitProperties

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 79 · prototype

```
UE_API void ULiveLinkSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0074.md#sym-73517)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-74145"></a>

## ULiveLinkSettings::GetDefaultSettingForRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 180 · prototype

```
UE_API FLiveLinkRoleProjectSetting ULiveLinkSettings::GetDefaultSettingForRole(TSubclassOf<ULiveLinkRole> Role) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73515)

<a id="sym-74146"></a>

## ULiveLinkSettings::GetTimeWithoutFrameToBeConsiderAsInvalid

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 182 · function

```
double ULiveLinkSettings::GetTimeWithoutFrameToBeConsiderAsInvalid() const
```

AST · строки 182–182

```
182 Возвращает TimeWithoutFrameToBeConsiderAsInvalid
```

<a id="sym-74147"></a>

## ULiveLinkSettings::GetMessageBusPingRequestFrequency

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 183 · function

```
float ULiveLinkSettings::GetMessageBusPingRequestFrequency() const
```

AST · строки 183–183

```
183 Возвращает MessageBusPingRequestFrequency
```

<a id="sym-74148"></a>

## ULiveLinkSettings::GetMessageBusHeartbeatFrequency

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 184 · function

```
float ULiveLinkSettings::GetMessageBusHeartbeatFrequency() const
```

AST · строки 184–184

```
184 Возвращает MessageBusHeartbeatFrequency
```

<a id="sym-74149"></a>

## ULiveLinkSettings::GetMessageBusHeartbeatTimeout

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 185 · function

```
double ULiveLinkSettings::GetMessageBusHeartbeatTimeout() const
```

AST · строки 185–185

```
185 Возвращает MessageBusHeartbeatTimeout
```

<a id="sym-74150"></a>

## ULiveLinkSettings::GetMessageBusTimeBeforeRemovingDeadSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 186 · function

```
double ULiveLinkSettings::GetMessageBusTimeBeforeRemovingDeadSource() const
```

AST · строки 186–186

```
186 Возвращает MessageBusTimeBeforeRemovingInactiveSource
```

<a id="sym-74151"></a>

## ULiveLinkSettings::GetDefaultRoleSettingsPropertyName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSettings.h, строка 189 · function

```
FName ULiveLinkSettings::GetDefaultRoleSettingsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами ULiveLinkSettings, DefaultRoleSettings. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает GET_MEMBER_NAME_CHECKED(ULiveLinkSettings, DefaultRoleSettings)
```

<a id="sym-74152"></a>

## FLiveLinkCollectionSourceItem::FLiveLinkCollectionSourceItem

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 28 · prototype

```
FLiveLinkCollectionSourceItem::FLiveLinkCollectionSourceItem()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-74153"></a>

## FLiveLinkCollectionSourceItem::FLiveLinkCollectionSourceItem

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 29 · prototype

```
FLiveLinkCollectionSourceItem::FLiveLinkCollectionSourceItem(FLiveLinkCollectionSourceItem &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-74154"></a>

## FLiveLinkCollectionSourceItem::operator =

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 30 · prototype

```
FLiveLinkCollectionSourceItem & FLiveLinkCollectionSourceItem::operator =(FLiveLinkCollectionSourceItem &&)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-74155"></a>

## FLiveLinkCollectionSourceItem::FLiveLinkCollectionSourceItem

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 32 · prototype

```
FLiveLinkCollectionSourceItem::FLiveLinkCollectionSourceItem(const FLiveLinkCollectionSourceItem &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-74156"></a>

## FLiveLinkCollectionSourceItem::operator =

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 33 · prototype

```
FLiveLinkCollectionSourceItem & FLiveLinkCollectionSourceItem::operator =(const FLiveLinkCollectionSourceItem &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-74157"></a>

## FLiveLinkCollectionSourceItem::IsVirtualSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 43 · prototype

```
UE_API bool FLiveLinkCollectionSourceItem::IsVirtualSource() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73522)

<a id="sym-74158"></a>

## FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 48 · prototype

```
UE_API FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem(FLiveLinkSubjectKey InKey,TUniquePtr<FLiveLinkSubject> InLiveSubject,ULiveLinkSubjectSettings * InSettings,bool bInEnabled)
```

[Разбор связанной реализации](symbols-0074.md#sym-73523)

<a id="sym-74159"></a>

## FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 49 · prototype

```
UE_API FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem(FLiveLinkSubjectKey InKey,ULiveLinkVirtualSubject * InVirtualSubject,bool bInEnabled)
```

[Разбор связанной реализации](symbols-0074.md#sym-73524)

<a id="sym-74160"></a>

## FLiveLinkCollectionSubjectItem::GetSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 58 · function

```
ILiveLinkSubject * FLiveLinkCollectionSubjectItem::GetSubject()
```

AST · строки 58–58

```
58 Возвращает VirtualSubject ? static_cast<ILiveLinkSubject*>(VirtualSubject.Get()) : static_cast<ILiveLinkSubject*>(LiveSubject.Get())
```

<a id="sym-74161"></a>

## FLiveLinkCollectionSubjectItem::GetVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 59 · function

```
ULiveLinkVirtualSubject * FLiveLinkCollectionSubjectItem::GetVirtualSubject()
```

Возвращает результат VirtualSubject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает VirtualSubject.Get()
```

<a id="sym-74162"></a>

## FLiveLinkCollectionSubjectItem::GetSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 60 · function

```
ILiveLinkSubject * FLiveLinkCollectionSubjectItem::GetSubject() const
```

AST · строки 60–60

```
60 Возвращает VirtualSubject ? VirtualSubject.Get() : static_cast<ILiveLinkSubject*>(LiveSubject.Get())
```

<a id="sym-74163"></a>

## FLiveLinkCollectionSubjectItem::GetVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 61 · function

```
ULiveLinkVirtualSubject * FLiveLinkCollectionSubjectItem::GetVirtualSubject() const
```

Возвращает результат VirtualSubject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает VirtualSubject.Get()
```

<a id="sym-74164"></a>

## FLiveLinkCollectionSubjectItem::GetSettings

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 62 · function

```
UObject * FLiveLinkCollectionSubjectItem::GetSettings() const
```

AST · строки 62–62

```
62 Возвращает VirtualSubject ? static_cast<UObject*>(VirtualSubject.Get()) : static_cast<UObject*>(Setting.Get())
```

<a id="sym-74165"></a>

## FLiveLinkCollectionSubjectItem::GetLinkSettings

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 63 · function

```
ULiveLinkSubjectSettings * FLiveLinkCollectionSubjectItem::GetLinkSettings() const
```

Возвращает результат Setting.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает Setting.Get()
```

<a id="sym-74166"></a>

## FLiveLinkCollectionSubjectItem::GetLiveSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 64 · function

```
FLiveLinkSubject * FLiveLinkCollectionSubjectItem::GetLiveSubject() const
```

Возвращает результат LiveSubject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает LiveSubject.Get()
```

<a id="sym-74167"></a>

## FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 73 · prototype

```
FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem(const FLiveLinkCollectionSubjectItem &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-74168"></a>

## FLiveLinkCollectionSubjectItem::operator =

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 74 · prototype

```
FLiveLinkCollectionSubjectItem & FLiveLinkCollectionSubjectItem::operator =(const FLiveLinkCollectionSubjectItem &)
```

Явное объявление · строки 74–74

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-74169"></a>

## FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 75 · prototype

```
FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem(FLiveLinkCollectionSubjectItem &&)
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-74170"></a>

## FLiveLinkCollectionSubjectItem::operator =

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 76 · prototype

```
FLiveLinkCollectionSubjectItem & FLiveLinkCollectionSubjectItem::operator =(FLiveLinkCollectionSubjectItem &&)
```

Явное объявление · строки 76–76

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-74171"></a>

## FLiveLinkSourceCollection::FLiveLinkSourceCollection

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 87 · prototype

```
UE_API FLiveLinkSourceCollection::FLiveLinkSourceCollection()
```

[Разбор связанной реализации](symbols-0074.md#sym-73525)

<a id="sym-74172"></a>

## FLiveLinkSourceCollection::AddSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 93 · prototype

```
UE_API void FLiveLinkSourceCollection::AddSource(FLiveLinkCollectionSourceItem Source)
```

[Разбор связанной реализации](symbols-0074.md#sym-73526)

<a id="sym-74173"></a>

## FLiveLinkSourceCollection::RemoveSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 94 · prototype

```
UE_API void FLiveLinkSourceCollection::RemoveSource(FGuid SourceGuid)
```

[Разбор связанной реализации](symbols-0074.md#sym-73527)

<a id="sym-74174"></a>

## FLiveLinkSourceCollection::RemoveAllSources

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 95 · prototype

```
UE_API void FLiveLinkSourceCollection::RemoveAllSources()
```

[Разбор связанной реализации](symbols-0074.md#sym-73529)

<a id="sym-74175"></a>

## FLiveLinkSourceCollection::FindSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 96 · prototype

```
UE_API FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindSource(TSharedPtr<ILiveLinkSource> Source)
```

[Разбор связанной реализации](symbols-0074.md#sym-73530)

<a id="sym-74176"></a>

## FLiveLinkSourceCollection::FindSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 97 · prototype

```
UE_API const FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindSource(TSharedPtr<ILiveLinkSource> Source) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73532)

<a id="sym-74177"></a>

## FLiveLinkSourceCollection::FindSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 98 · prototype

```
UE_API FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindSource(FGuid SourceGuid)
```

[Разбор связанной реализации](symbols-0074.md#sym-73533)

<a id="sym-74178"></a>

## FLiveLinkSourceCollection::FindSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 99 · prototype

```
UE_API const FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindSource(FGuid SourceGuid) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73535)

<a id="sym-74179"></a>

## FLiveLinkSourceCollection::FindVirtualSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 100 · prototype

```
UE_API FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindVirtualSource(FName VirtualSourceName)
```

[Разбор связанной реализации](symbols-0074.md#sym-73536)

<a id="sym-74180"></a>

## FLiveLinkSourceCollection::FindVirtualSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 101 · prototype

```
UE_API const FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindVirtualSource(FName VirtualSourceName) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73538)

<a id="sym-74181"></a>

## FLiveLinkSourceCollection::NumSources

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 103 · prototype

```
UE_API int32 FLiveLinkSourceCollection::NumSources() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73539)

Комментарий исходника

```
Get the number of sources in the collection.
```

<a id="sym-74182"></a>

## FLiveLinkSourceCollection::AddSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 105 · prototype

```
UE_API void FLiveLinkSourceCollection::AddSubject(FLiveLinkCollectionSubjectItem Subject)
```

[Разбор связанной реализации](symbols-0074.md#sym-73540)

<a id="sym-74183"></a>

## FLiveLinkSourceCollection::RemoveSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 106 · prototype

```
UE_API void FLiveLinkSourceCollection::RemoveSubject(FLiveLinkSubjectKey SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73541)

<a id="sym-74184"></a>

## FLiveLinkSourceCollection::FindSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 107 · prototype

```
UE_API FLiveLinkCollectionSubjectItem * FLiveLinkSourceCollection::FindSubject(FLiveLinkSubjectKey SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73543)

<a id="sym-74185"></a>

## FLiveLinkSourceCollection::FindSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 108 · prototype

```
UE_API const FLiveLinkCollectionSubjectItem * FLiveLinkSourceCollection::FindSubject(FLiveLinkSubjectKey SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73545)

<a id="sym-74186"></a>

## FLiveLinkSourceCollection::FindSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 109 · prototype

```
UE_API const FLiveLinkCollectionSubjectItem * FLiveLinkSourceCollection::FindSubject(FLiveLinkSubjectName SubjectName) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73546)

<a id="sym-74187"></a>

## FLiveLinkSourceCollection::FindEnabledSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 110 · prototype

```
UE_API const FLiveLinkCollectionSubjectItem * FLiveLinkSourceCollection::FindEnabledSubject(FLiveLinkSubjectName SubjectName) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73548)

<a id="sym-74188"></a>

## FLiveLinkSourceCollection::NumSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 112 · prototype

```
UE_API int32 FLiveLinkSourceCollection::NumSubjects() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73550)

Комментарий исходника

```
Get the number of subjects in the collection.
```

<a id="sym-74189"></a>

## FLiveLinkSourceCollection::IsSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 114 · prototype

```
UE_API bool FLiveLinkSourceCollection::IsSubjectEnabled(FLiveLinkSubjectKey SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73551)

<a id="sym-74190"></a>

## FLiveLinkSourceCollection::SetSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 115 · prototype

```
UE_API void FLiveLinkSourceCollection::SetSubjectEnabled(FLiveLinkSubjectKey SubjectKey,bool bEnabled)
```

[Разбор связанной реализации](symbols-0074.md#sym-73552)

<a id="sym-74191"></a>

## FLiveLinkSourceCollection::RemovePendingKill

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 117 · prototype

```
UE_API void FLiveLinkSourceCollection::RemovePendingKill()
```

[Разбор связанной реализации](symbols-0074.md#sym-73553)

<a id="sym-74192"></a>

## FLiveLinkSourceCollection::RequestShutdown

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 118 · prototype

```
UE_API bool FLiveLinkSourceCollection::RequestShutdown()
```

[Разбор связанной реализации](symbols-0074.md#sym-73554)

<a id="sym-74193"></a>

## FLiveLinkSourceCollection::ForEachSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 123 · prototype

```
UE_API void FLiveLinkSourceCollection::ForEachSubject(TFunctionRef<void (FLiveLinkCollectionSourceItem &,FLiveLinkCollectionSubjectItem &)> VisitorFunc)
```

[Разбор связанной реализации](symbols-0074.md#sym-73555)

Комментарий исходника

```
Thread safe way to apply a method over every subject.
```

<a id="sym-74194"></a>

## FLiveLinkSourceCollection::ForEachSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 128 · prototype

```
UE_API void FLiveLinkSourceCollection::ForEachSubject(TFunctionRef<void (const FLiveLinkCollectionSourceItem &,const FLiveLinkCollectionSubjectItem &)> VisitorFunc) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73556)

Комментарий исходника

```
Thread safe way to apply a method over every subject.
```

<a id="sym-74195"></a>

## FLiveLinkSourceCollection::ForEachSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 133 · prototype

```
UE_API void FLiveLinkSourceCollection::ForEachSource(TFunctionRef<void (FLiveLinkCollectionSourceItem &)> VisitorFunc)
```

[Разбор связанной реализации](symbols-0074.md#sym-73557)

Комментарий исходника

```
Thread safe way to apply a method over every source.
```

<a id="sym-74196"></a>

## FLiveLinkSourceCollection::ForEachSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 138 · prototype

```
UE_API void FLiveLinkSourceCollection::ForEachSource(TFunctionRef<void (const FLiveLinkCollectionSourceItem &)> VisitorFunc) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73558)

Комментарий исходника

```
Thread safe way to apply a method over every source.
```

<a id="sym-74197"></a>

## FLiveLinkSourceCollection::ApplyToSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 143 · prototype

```
UE_API void FLiveLinkSourceCollection::ApplyToSubject(const FLiveLinkSubjectKey & InSubjectKey,TFunctionRef<void (FLiveLinkCollectionSubjectItem &)> VisitorFunc)
```

[Разбор связанной реализации](symbols-0074.md#sym-73559)

Комментарий исходника

```
Thread safe way to apply a method over a subject.
```

<a id="sym-74198"></a>

## FLiveLinkSourceCollection::OnLiveLinkSourcesChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 145 · function

```
FSimpleMulticastDelegate & FLiveLinkSourceCollection::OnLiveLinkSourcesChanged()
```

Границы Ctags · строки 145–145

```
145 Возвращает OnLiveLinkSourcesChangedDelegate
```

<a id="sym-74199"></a>

## FLiveLinkSourceCollection::OnLiveLinkSubjectsChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 146 · function

```
FSimpleMulticastDelegate & FLiveLinkSourceCollection::OnLiveLinkSubjectsChanged()
```

Границы Ctags · строки 146–146

```
146 Возвращает OnLiveLinkSubjectsChangedDelegate
```

<a id="sym-74200"></a>

## FLiveLinkSourceCollection::OnLiveLinkSourceAdded

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 148 · function

```
FOnLiveLinkSourceChangedDelegate & FLiveLinkSourceCollection::OnLiveLinkSourceAdded()
```

Границы Ctags · строки 148–148

```
148 Возвращает OnLiveLinkSourceAddedDelegate
```

<a id="sym-74201"></a>

## FLiveLinkSourceCollection::OnLiveLinkSourceRemoved

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 149 · function

```
FOnLiveLinkSourceChangedDelegate & FLiveLinkSourceCollection::OnLiveLinkSourceRemoved()
```

Границы Ctags · строки 149–149

```
149 Возвращает OnLiveLinkSourceRemovedDelegate
```

<a id="sym-74202"></a>

## FLiveLinkSourceCollection::OnLiveLinkSubjectAdded

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 150 · function

```
FOnLiveLinkSubjectChangedDelegate & FLiveLinkSourceCollection::OnLiveLinkSubjectAdded()
```

Границы Ctags · строки 150–150

```
150 Возвращает OnLiveLinkSubjectAddedDelegate
```

<a id="sym-74203"></a>

## FLiveLinkSourceCollection::OnLiveLinkSubjectRemoved

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 151 · function

```
FOnLiveLinkSubjectChangedDelegate & FLiveLinkSourceCollection::OnLiveLinkSubjectRemoved()
```

Границы Ctags · строки 151–151

```
151 Возвращает OnLiveLinkSubjectRemovedDelegate
```

<a id="sym-74204"></a>

## FLiveLinkSourceCollection::OnLiveLinkSubjectStateChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 152 · function

```
FOnLiveLinkSubjectStateChanged & FLiveLinkSourceCollection::OnLiveLinkSubjectStateChanged()
```

Границы Ctags · строки 152–152

```
152 Возвращает OnLiveLinkSubjectStateChangedDelegate
```

<a id="sym-74205"></a>

## FLiveLinkSourceCollection::OnLiveLinkSubjectEnabledChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 153 · function

```
FOnLiveLinkSubjectEnabledDelegate & FLiveLinkSourceCollection::OnLiveLinkSubjectEnabledChanged()
```

Границы Ctags · строки 153–153

```
153 Возвращает OnLiveLinkSubjectEnabledDelegate
```

<a id="sym-74206"></a>

## FLiveLinkSourceCollection::BroadcastOnGameThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 157 · function

```
void FLiveLinkSourceCollection::BroadcastOnGameThread(DelegateType & InDelegate,ArgTypes &&...InArgs)
```

AST · строки 157–170

```
159 Если (IsInGameThread())
161   Вызывает InDelegate.Broadcast(Forward<ArgTypes>(InArgs)...)
163 Иначе
165   Вызывает AsyncTask(ENamedThreads::GameThread, [&InDelegate, ...Args = InArgs] () mutable { InDelegate.Broadcast(MoveTemp(Args)...); })
```

<a id="sym-74207"></a>

## FLiveLinkSourceCollection::BroadcastOnGameThread::__anon4c0ef37e0102

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 166 · function

```
FLiveLinkSourceCollection::BroadcastOnGameThread::__anon4c0ef37e0102()
```

Лямбда AST · строки 166–168

```
165 Захват лямбды — [&InDelegate, ...Args = InArgs]
167 Вызывает InDelegate.Broadcast(MoveTemp(Args)...)
```

<a id="sym-74208"></a>

## FLiveLinkSourceCollection::HandleSubjectStateChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSourceCollection.h, строка 175 · prototype

```
UE_API void FLiveLinkSourceCollection::HandleSubjectStateChanged(ELiveLinkSubjectState NewState,FLiveLinkSubjectKey SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73560)

Комментарий исходника

```
Handles broadcasting the inner subject state change delegate to all listeners of the collection's delegate.
```

<a id="sym-74209"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 53 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStateChanged,ELiveLinkSubjectState)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStateChanged,ELiveLinkSubjectState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-74210"></a>

## FLiveLinkSubject::FLiveLinkSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 64 · prototype

```
UE_API FLiveLinkSubject::FLiveLinkSubject(TSharedPtr<FLiveLinkTimedDataInput> InTimedDataGroup)
```

[Разбор связанной реализации](symbols-0074.md#sym-73562)

<a id="sym-74211"></a>

## FLiveLinkSubject::FLiveLinkSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 65 · prototype

```
FLiveLinkSubject::FLiveLinkSubject(const FLiveLinkSubject &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-74212"></a>

## FLiveLinkSubject::operator =

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 66 · prototype

```
FLiveLinkSubject & FLiveLinkSubject::operator =(const FLiveLinkSubject &)
```

Явное объявление · строки 66–66

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-74213"></a>

## FLiveLinkSubject::~FLiveLinkSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 67 · prototype

```
UE_API FLiveLinkSubject::~FLiveLinkSubject()
```

[Разбор связанной реализации](symbols-0074.md#sym-73564)

<a id="sym-74214"></a>

## FLiveLinkSubject::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 71 · prototype

```
UE_API void FLiveLinkSubject::Initialize(FLiveLinkSubjectKey SubjectKey,TSubclassOf<ULiveLinkRole> InRole,ILiveLinkClient * LiveLinkClient)
```

[Разбор связанной реализации](symbols-0074.md#sym-73563)

<a id="sym-74215"></a>

## FLiveLinkSubject::Update

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 72 · prototype

```
UE_API void FLiveLinkSubject::Update()
```

[Разбор связанной реализации](symbols-0074.md#sym-73565)

<a id="sym-74216"></a>

## FLiveLinkSubject::ClearFrames

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 73 · prototype

```
UE_API void FLiveLinkSubject::ClearFrames()
```

[Разбор связанной реализации](symbols-0074.md#sym-73566)

<a id="sym-74217"></a>

## FLiveLinkSubject::GetSubjectKey

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 74 · function

```
FLiveLinkSubjectKey FLiveLinkSubject::GetSubjectKey() const
```

AST · строки 74–74

```
74 Возвращает SubjectKey
```

<a id="sym-74218"></a>

## FLiveLinkSubject::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 75 · function

```
TSubclassOf<ULiveLinkRole> FLiveLinkSubject::GetRole() const
```

AST · строки 75–75

```
75 Возвращает Role
```

<a id="sym-74219"></a>

## FLiveLinkSubject::HasValidFrameSnapshot

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 76 · prototype

```
UE_API bool FLiveLinkSubject::HasValidFrameSnapshot() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73568)

<a id="sym-74220"></a>

## FLiveLinkSubject::GetStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 77 · prototype

```
UE_API FLiveLinkStaticDataStruct & FLiveLinkSubject::GetStaticData(bool bGetOverrideData=true)
```

[Разбор связанной реализации](symbols-0074.md#sym-73569)

<a id="sym-74221"></a>

## FLiveLinkSubject::GetStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 78 · prototype

```
UE_API const FLiveLinkStaticDataStruct & FLiveLinkSubject::GetStaticData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73570)

<a id="sym-74222"></a>

## FLiveLinkSubject::GetFrameTimes

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 79 · prototype

```
UE_API TArray<FLiveLinkTime> FLiveLinkSubject::GetFrameTimes() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73571)

<a id="sym-74223"></a>

## FLiveLinkSubject::GetFrameTranslators

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 80 · function

```
const TArray<ULiveLinkFrameTranslator::FWorkerSharedPtr> FLiveLinkSubject::GetFrameTranslators() const
```

AST · строки 80–84

```
82 Объявляет — FScopeLock Lock(&SettingsCriticalSection);
83 Возвращает FrameTranslators
```

<a id="sym-74224"></a>

## FLiveLinkSubject::GetFrameRemapper

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 85 · function

```
const ULiveLinkSubjectRemapper::FWorkerSharedPtr FLiveLinkSubject::GetFrameRemapper() const
```

AST · строки 85–89

```
87 Объявляет — FScopeLock Lock(&SettingsCriticalSection);
88 Возвращает SubjectRemapper
```

<a id="sym-74225"></a>

## FLiveLinkSubject::IsRebroadcasted

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 90 · function

```
bool FLiveLinkSubject::IsRebroadcasted() const
```

AST · строки 90–90

```
90 Возвращает bRebroadcastSubject
```

<a id="sym-74226"></a>

## FLiveLinkSubject::HasStaticDataBeenRebroadcasted

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 91 · function

```
bool FLiveLinkSubject::HasStaticDataBeenRebroadcasted() const
```

AST · строки 91–91

```
91 Возвращает bRebroadcastStaticDataSent
```

<a id="sym-74227"></a>

## FLiveLinkSubject::SetStaticDataAsRebroadcasted

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 92 · function

```
void FLiveLinkSubject::SetStaticDataAsRebroadcasted(const bool bInSent)
```

Выполняет присваивание bRebroadcastStaticDataSent из bInSent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–92

```
92 Записывает в bRebroadcastStaticDataSent значение bInSent
```

<a id="sym-74228"></a>

## FLiveLinkSubject::PreprocessFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 94 · prototype

```
UE_API void FLiveLinkSubject::PreprocessFrame(const FLiveLinkStaticDataStruct & InStaticData,FLiveLinkFrameDataStruct & InOutFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73579)

<a id="sym-74229"></a>

## FLiveLinkSubject::IsPaused

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 95 · prototype

```
UE_API bool FLiveLinkSubject::IsPaused() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73576)

<a id="sym-74230"></a>

## FLiveLinkSubject::PauseSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 96 · prototype

```
UE_API void FLiveLinkSubject::PauseSubject()
```

[Разбор связанной реализации](symbols-0074.md#sym-73577)

<a id="sym-74231"></a>

## FLiveLinkSubject::UnpauseSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 97 · prototype

```
UE_API void FLiveLinkSubject::UnpauseSubject()
```

[Разбор связанной реализации](symbols-0074.md#sym-73578)

<a id="sym-74232"></a>

## FLiveLinkSubject::GetFrameSnapshot

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 100 · function

```
const FLiveLinkSubjectFrameData & FLiveLinkSubject::GetFrameSnapshot() const
```

Границы Ctags · строки 100–100

```
100 Возвращает FrameSnapshot
```

<a id="sym-74233"></a>

## FLiveLinkSubject::EvaluateFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 104 · prototype

```
UE_API bool FLiveLinkSubject::EvaluateFrame(TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73567)

<a id="sym-74234"></a>

## FLiveLinkSubject::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 111 · prototype

```
UE_API FText FLiveLinkSubject::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73609)

<a id="sym-74235"></a>

## FLiveLinkSubject::GetState

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 112 · prototype

```
UE_API ETimedDataInputState FLiveLinkSubject::GetState() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73610)

<a id="sym-74236"></a>

## FLiveLinkSubject::GetOldestDataTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 113 · prototype

```
UE_API FTimedDataChannelSampleTime FLiveLinkSubject::GetOldestDataTime() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73611)

<a id="sym-74237"></a>

## FLiveLinkSubject::GetNewestDataTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 114 · prototype

```
UE_API FTimedDataChannelSampleTime FLiveLinkSubject::GetNewestDataTime() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73613)

<a id="sym-74238"></a>

## FLiveLinkSubject::GetDataTimes

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 115 · prototype

```
UE_API TArray<FTimedDataChannelSampleTime> FLiveLinkSubject::GetDataTimes() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73615)

<a id="sym-74239"></a>

## FLiveLinkSubject::GetNumberOfSamples

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 116 · prototype

```
UE_API int32 FLiveLinkSubject::GetNumberOfSamples() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73617)

<a id="sym-74240"></a>

## FLiveLinkSubject::IsBufferStatsEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 117 · prototype

```
UE_API bool FLiveLinkSubject::IsBufferStatsEnabled() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73618)

<a id="sym-74241"></a>

## FLiveLinkSubject::SetBufferStatsEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 118 · prototype

```
UE_API void FLiveLinkSubject::SetBufferStatsEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0074.md#sym-73619)

<a id="sym-74242"></a>

## FLiveLinkSubject::GetBufferUnderflowStat

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 119 · prototype

```
UE_API int32 FLiveLinkSubject::GetBufferUnderflowStat() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73620)

<a id="sym-74243"></a>

## FLiveLinkSubject::GetBufferOverflowStat

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 120 · prototype

```
UE_API int32 FLiveLinkSubject::GetBufferOverflowStat() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73621)

<a id="sym-74244"></a>

## FLiveLinkSubject::GetFrameDroppedStat

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 121 · prototype

```
UE_API int32 FLiveLinkSubject::GetFrameDroppedStat() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73622)

<a id="sym-74245"></a>

## FLiveLinkSubject::GetLastEvaluationData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 122 · prototype

```
UE_API void FLiveLinkSubject::GetLastEvaluationData(FTimedDataInputEvaluationData & OutEvaluationData) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73623)

<a id="sym-74246"></a>

## FLiveLinkSubject::ResetBufferStats

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 123 · prototype

```
UE_API void FLiveLinkSubject::ResetBufferStats()
```

[Разбор связанной реализации](symbols-0074.md#sym-73624)

<a id="sym-74247"></a>

## FLiveLinkSubject::EvaluateFrameAtWorldTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 127 · prototype

```
UE_API bool FLiveLinkSubject::EvaluateFrameAtWorldTime(double InWorldTime,TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73572)

<a id="sym-74248"></a>

## FLiveLinkSubject::EvaluateFrameAtSceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 128 · prototype

```
UE_API bool FLiveLinkSubject::EvaluateFrameAtSceneTime(const FQualifiedFrameTime & InSceneTime,TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73573)

<a id="sym-74249"></a>

## FLiveLinkSubject::HasStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 130 · prototype

```
UE_API bool FLiveLinkSubject::HasStaticData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73574)

<a id="sym-74250"></a>

## FLiveLinkSubject::SetStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 133 · prototype

```
UE_API void FLiveLinkSubject::SetStaticData(TSubclassOf<ULiveLinkRole> InRole,FLiveLinkStaticDataStruct && InStaticData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73604)

Комментарий исходника

```
Handling setting a new static data. Create role data if not found in map.
```

<a id="sym-74251"></a>

## FLiveLinkSubject::AddFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 136 · prototype

```
UE_API void FLiveLinkSubject::AddFrameData(FLiveLinkFrameDataStruct && InFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73575)

Комментарий исходника

```
Add a frame of data from a FLiveLinkFrameData
```

<a id="sym-74252"></a>

## FLiveLinkSubject::CacheSettings

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 138 · prototype

```
UE_API void FLiveLinkSubject::CacheSettings(ULiveLinkSourceSettings * SourceSetting,ULiveLinkSubjectSettings * SubjectSetting)
```

[Разбор связанной реализации](symbols-0074.md#sym-73605)

<a id="sym-74253"></a>

## FLiveLinkSubject::GetMode

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 140 · prototype

```
UE_API ELiveLinkSourceMode FLiveLinkSubject::GetMode() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73606)

<a id="sym-74254"></a>

## FLiveLinkSubject::GetTimeSyncData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 141 · prototype

```
UE_API FLiveLinkSubjectTimeSyncData FLiveLinkSubject::GetTimeSyncData()
```

[Разбор связанной реализации](symbols-0074.md#sym-73607)

<a id="sym-74255"></a>

## FLiveLinkSubject::IsTimeSynchronized

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 142 · prototype

```
UE_API bool FLiveLinkSubject::IsTimeSynchronized() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73608)

<a id="sym-74256"></a>

## FLiveLinkSubject::GetLastPushTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 145 · function

```
double FLiveLinkSubject::GetLastPushTime() const
```

AST · строки 145–145

```
145 Возвращает LastPushTime
```

<a id="sym-74257"></a>

## FLiveLinkSubject::SetLastPushTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 147 · function

```
void FLiveLinkSubject::SetLastPushTime(double InLastPushTime)
```

Выполняет присваивание LastPushTime из InLastPushTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в LastPushTime значение InLastPushTime
```

<a id="sym-74258"></a>

## FLiveLinkSubject::ValidateFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 150 · prototype

```
UE_API bool FLiveLinkSubject::ValidateFrameData(const FLiveLinkFrameDataStruct & InFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73580)

Комментарий исходника

```
Validates if the incoming frame data is compatible with the static data for this subject.
```

<a id="sym-74259"></a>

## FLiveLinkSubject::ClearOverrideStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 153 · prototype

```
UE_API void FLiveLinkSubject::ClearOverrideStaticData_AnyThread()
```

[Разбор связанной реализации](symbols-0074.md#sym-73581)

Комментарий исходника

```
Clear the override static data for this subject.
```

<a id="sym-74260"></a>

## FLiveLinkSubject::GetLastRebroadcastedFrameId

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 155 · function

```
FLiveLinkFrameIdentifier FLiveLinkSubject::GetLastRebroadcastedFrameId() const
```

AST · строки 155–158

```
157 Возвращает LastRebroadcastFrameId
```

<a id="sym-74261"></a>

## FLiveLinkSubject::SetLastRebroadcastedFrameId

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 160 · function

```
void FLiveLinkSubject::SetLastRebroadcastedFrameId(FLiveLinkFrameIdentifier FrameId)
```

Выполняет присваивание LastRebroadcastFrameId из FrameId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в LastRebroadcastFrameId значение FrameId
```

<a id="sym-74262"></a>

## FLiveLinkSubject::OnStateChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 166 · function

```
FOnStateChanged & FLiveLinkSubject::OnStateChanged()
```

Границы Ctags · строки 166–166

```
166 Возвращает OnStateChangedDelegate
```

<a id="sym-74263"></a>

## FLiveLinkSubject::FindNewFrame_WorldTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 169 · prototype

```
UE_API int32 FLiveLinkSubject::FindNewFrame_WorldTime(const FLiveLinkWorldTime & FrameTime) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73582)

<a id="sym-74264"></a>

## FLiveLinkSubject::FindNewFrame_WorldTimeInternal

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 170 · prototype

```
UE_API int32 FLiveLinkSubject::FindNewFrame_WorldTimeInternal(const FLiveLinkWorldTime & FrameTime) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73583)

<a id="sym-74265"></a>

## FLiveLinkSubject::FindNewFrame_SceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 171 · prototype

```
UE_API int32 FLiveLinkSubject::FindNewFrame_SceneTime(const FQualifiedFrameTime & FrameTime,const FLiveLinkWorldTime & WorldTime) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73584)

<a id="sym-74266"></a>

## FLiveLinkSubject::FindNewFrame_Latest

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 172 · prototype

```
UE_API int32 FLiveLinkSubject::FindNewFrame_Latest(const FLiveLinkWorldTime & FrameTime) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73585)

<a id="sym-74267"></a>

## FLiveLinkSubject::AdjustSubFrame_SceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 175 · prototype

```
UE_API void FLiveLinkSubject::AdjustSubFrame_SceneTime(int32 FrameIndex)
```

[Разбор связанной реализации](symbols-0074.md#sym-73586)

Комментарий исходника

```
Reorder frame with the same timecode and create subframes
```

<a id="sym-74268"></a>

## FLiveLinkSubject::GetFrameAtWorldTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 178 · prototype

```
UE_API bool FLiveLinkSubject::GetFrameAtWorldTime(const double InSeconds,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73588)

Комментарий исходника

```
Populate OutFrame with a frame based off of the supplied time (pre offsetted)
```

<a id="sym-74269"></a>

## FLiveLinkSubject::GetFrameAtWorldTime_Closest

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 179 · prototype

```
UE_API bool FLiveLinkSubject::GetFrameAtWorldTime_Closest(const double InSeconds,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73589)

<a id="sym-74270"></a>

## FLiveLinkSubject::GetFrameAtWorldTime_Interpolated

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 180 · prototype

```
UE_API bool FLiveLinkSubject::GetFrameAtWorldTime_Interpolated(const double InSeconds,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73590)

<a id="sym-74271"></a>

## FLiveLinkSubject::GetFrameAtSceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 183 · prototype

```
UE_API bool FLiveLinkSubject::GetFrameAtSceneTime(const FQualifiedFrameTime & InSceneTime,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73591)

Комментарий исходника

```
Populate OutFrame with a frame based off of the supplied scene time (pre offsetted).
```

<a id="sym-74272"></a>

## FLiveLinkSubject::GetFrameAtSceneTime_Closest

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 184 · prototype

```
UE_API bool FLiveLinkSubject::GetFrameAtSceneTime_Closest(const FQualifiedFrameTime & InSceneTime,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73592)

<a id="sym-74273"></a>

## FLiveLinkSubject::GetFrameAtSceneTime_Interpolated

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 185 · prototype

```
UE_API bool FLiveLinkSubject::GetFrameAtSceneTime_Interpolated(const FQualifiedFrameTime & InSceneTime,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73593)

<a id="sym-74274"></a>

## FLiveLinkSubject::VerifyInterpolationInfo

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 188 · prototype

```
UE_API void FLiveLinkSubject::VerifyInterpolationInfo(const FLiveLinkInterpolationInfo & InterpolationInfo)
```

[Разбор связанной реализации](symbols-0074.md#sym-73594)

Комментарий исходника

```
Verify interpolation result to update our internal statistics
```

<a id="sym-74275"></a>

## FLiveLinkSubject::GetLatestFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 191 · prototype

```
UE_API bool FLiveLinkSubject::GetLatestFrame(FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73595)

Комментарий исходника

```
Populate OutFrame with the latest frame.
```

<a id="sym-74276"></a>

## FLiveLinkSubject::ResetFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 193 · prototype

```
UE_API void FLiveLinkSubject::ResetFrame(FLiveLinkSubjectFrameData & OutFrame) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73596)

<a id="sym-74277"></a>

## FLiveLinkSubject::IncreaseFrameDroppedStat

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 196 · prototype

```
UE_API void FLiveLinkSubject::IncreaseFrameDroppedStat()
```

[Разбор связанной реализации](symbols-0074.md#sym-73597)

Комментарий исходника

```
Update our internal statistics
```

<a id="sym-74278"></a>

## FLiveLinkSubject::IncreaseBufferUnderFlowStat

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 197 · prototype

```
UE_API void FLiveLinkSubject::IncreaseBufferUnderFlowStat()
```

[Разбор связанной реализации](symbols-0074.md#sym-73598)

<a id="sym-74279"></a>

## FLiveLinkSubject::IncreaseBufferOverFlowStat

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 198 · prototype

```
UE_API void FLiveLinkSubject::IncreaseBufferOverFlowStat()
```

[Разбор связанной реализации](symbols-0074.md#sym-73599)

<a id="sym-74280"></a>

## FLiveLinkSubject::UpdateEvaluationData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 199 · prototype

```
UE_API void FLiveLinkSubject::UpdateEvaluationData(const FTimedDataInputEvaluationData & EvaluationData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73600)

<a id="sym-74281"></a>

## FLiveLinkSubject::RemoveFrames

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 202 · prototype

```
UE_API void FLiveLinkSubject::RemoveFrames(int32 Count)
```

[Разбор связанной реализации](symbols-0074.md#sym-73601)

Комментарий исходника

```
Remove frames from our buffer - based on receiving order
```

<a id="sym-74282"></a>

## FLiveLinkSubject::UpdateState

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 205 · prototype

```
UE_API void FLiveLinkSubject::UpdateState()
```

[Разбор связанной реализации](symbols-0074.md#sym-73603)

Комментарий исходника

```
Update the cached state for this subject.
```

<a id="sym-74283"></a>

## FLiveLinkSubject::UpdateCachedOldestDataTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 208 · prototype

```
void FLiveLinkSubject::UpdateCachedOldestDataTime()
```

[Разбор связанной реализации](symbols-0074.md#sym-73612)

Комментарий исходника

```
~ Updates cached timed data monitor information from the LiveLink thread (either Game Thread or dedicated thread in Live Link Hub)
```

<a id="sym-74284"></a>

## FLiveLinkSubject::UpdateCachedNewestDataTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 209 · prototype

```
void FLiveLinkSubject::UpdateCachedNewestDataTime()
```

[Разбор связанной реализации](symbols-0074.md#sym-73614)

<a id="sym-74285"></a>

## FLiveLinkSubject::UdpateCachedDataTimes

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 210 · prototype

```
void FLiveLinkSubject::UdpateCachedDataTimes()
```

[Разбор связанной реализации](symbols-0074.md#sym-73616)

<a id="sym-74286"></a>

## FLiveLinkSubject::FSubjectEvaluationStatistics::FSubjectEvaluationStatistics

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 240 · prototype

```
FLiveLinkSubject::FSubjectEvaluationStatistics::FSubjectEvaluationStatistics()
```

[Разбор связанной реализации](symbols-0074.md#sym-73561)

<a id="sym-74287"></a>

## FLiveLinkSubject::FSubjectEvaluationStatistics::FSubjectEvaluationStatistics

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 241 · prototype

```
FLiveLinkSubject::FSubjectEvaluationStatistics::FSubjectEvaluationStatistics(const FSubjectEvaluationStatistics &)
```

Явное объявление · строки 241–241

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-74288"></a>

## FLiveLinkSubject::FSubjectEvaluationStatistics::operator =

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkSubject.h, строка 242 · prototype

```
FSubjectEvaluationStatistics & FLiveLinkSubject::FSubjectEvaluationStatistics::operator =(const FSubjectEvaluationStatistics &)
```

Явное объявление · строки 242–242

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-74289"></a>

## ULiveLinkTimeSynchronizationSource::ULiveLinkTimeSynchronizationSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 38 · prototype

```
UE_API ULiveLinkTimeSynchronizationSource::ULiveLinkTimeSynchronizationSource()
```

[Разбор связанной реализации](symbols-0074.md#sym-73625)

<a id="sym-74290"></a>

## ULiveLinkTimeSynchronizationSource::GetNewestSampleTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 41 · prototype

```
UE_API FFrameTime ULiveLinkTimeSynchronizationSource::GetNewestSampleTime() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73626)

Комментарий исходника

```
~ Begin TimeSynchronizationSource API
```

<a id="sym-74291"></a>

## ULiveLinkTimeSynchronizationSource::GetOldestSampleTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 42 · prototype

```
UE_API FFrameTime ULiveLinkTimeSynchronizationSource::GetOldestSampleTime() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73627)

<a id="sym-74292"></a>

## ULiveLinkTimeSynchronizationSource::GetFrameRate

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 43 · prototype

```
UE_API FFrameRate ULiveLinkTimeSynchronizationSource::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73628)

<a id="sym-74293"></a>

## ULiveLinkTimeSynchronizationSource::IsReady

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 44 · prototype

```
UE_API bool ULiveLinkTimeSynchronizationSource::IsReady() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73629)

<a id="sym-74294"></a>

## ULiveLinkTimeSynchronizationSource::Open

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 45 · prototype

```
UE_API bool ULiveLinkTimeSynchronizationSource::Open(const FTimeSynchronizationOpenData & OpenData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73630)

<a id="sym-74295"></a>

## ULiveLinkTimeSynchronizationSource::Start

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 46 · prototype

```
UE_API void ULiveLinkTimeSynchronizationSource::Start(const FTimeSynchronizationStartData & StartData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73632)

<a id="sym-74296"></a>

## ULiveLinkTimeSynchronizationSource::Close

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 47 · prototype

```
UE_API void ULiveLinkTimeSynchronizationSource::Close()
```

[Разбор связанной реализации](symbols-0074.md#sym-73633)

<a id="sym-74297"></a>

## ULiveLinkTimeSynchronizationSource::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 48 · prototype

```
UE_API FString ULiveLinkTimeSynchronizationSource::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73634)

<a id="sym-74298"></a>

## ULiveLinkTimeSynchronizationSource::IsCurrentStateValid

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 53 · prototype

```
bool ULiveLinkTimeSynchronizationSource::IsCurrentStateValid() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73635)

<a id="sym-74299"></a>

## ULiveLinkTimeSynchronizationSource::OnModularFeatureRegistered

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 54 · prototype

```
void ULiveLinkTimeSynchronizationSource::OnModularFeatureRegistered(const FName & FeatureName,class IModularFeature * Feature)
```

[Разбор связанной реализации](symbols-0074.md#sym-73636)

<a id="sym-74300"></a>

## ULiveLinkTimeSynchronizationSource::OnModularFeatureUnregistered

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 55 · prototype

```
void ULiveLinkTimeSynchronizationSource::OnModularFeatureUnregistered(const FName & FeatureName,class IModularFeature * Feature)
```

[Разбор связанной реализации](symbols-0074.md#sym-73637)

<a id="sym-74301"></a>

## ULiveLinkTimeSynchronizationSource::UpdateCachedState

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimeSynchronizationSource.h, строка 56 · prototype

```
void ULiveLinkTimeSynchronizationSource::UpdateCachedState() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73638)

<a id="sym-74302"></a>

## ULiveLinkTimecodeProvider::ULiveLinkTimecodeProvider

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 40 · prototype

```
UE_API ULiveLinkTimecodeProvider::ULiveLinkTimecodeProvider()
```

[Разбор связанной реализации](symbols-0074.md#sym-73640)

<a id="sym-74303"></a>

## ULiveLinkTimecodeProvider::GetQualifiedFrameTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 43 · prototype

```
UE_API FQualifiedFrameTime ULiveLinkTimecodeProvider::GetQualifiedFrameTime() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73641)

Комментарий исходника

```
~ Begin UTimecodeProvider Interface
```

<a id="sym-74304"></a>

## ULiveLinkTimecodeProvider::GetSynchronizationState

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 45 · function

```
ETimecodeProviderSynchronizationState ULiveLinkTimecodeProvider::GetSynchronizationState() const
```

AST · строки 45–48

```
47 Возвращает State
```

<a id="sym-74305"></a>

## ULiveLinkTimecodeProvider::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 50 · prototype

```
UE_API bool ULiveLinkTimecodeProvider::Initialize(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0074.md#sym-73645)

<a id="sym-74306"></a>

## ULiveLinkTimecodeProvider::Shutdown

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 51 · prototype

```
UE_API void ULiveLinkTimecodeProvider::Shutdown(class UEngine * InEngine)
```

[Разбор связанной реализации](symbols-0074.md#sym-73646)

<a id="sym-74307"></a>

## ULiveLinkTimecodeProvider::BeginDestroy

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 55 · prototype

```
UE_API void ULiveLinkTimecodeProvider::BeginDestroy()
```

[Разбор связанной реализации](symbols-0074.md#sym-73647)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-74308"></a>

## ULiveLinkTimecodeProvider::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 57 · prototype

```
UE_API void ULiveLinkTimecodeProvider::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73648)

<a id="sym-74309"></a>

## ULiveLinkTimecodeProvider::SetTargetSubjectKey

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 66 · function

```
void ULiveLinkTimecodeProvider::SetTargetSubjectKey(const FLiveLinkSubjectKey & InKey)
```

Выполняет присваивание SubjectKey из InKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в SubjectKey значение InKey
```

<a id="sym-74310"></a>

## ULiveLinkTimecodeProvider::ClearFrameHistory

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 72 · prototype

```
UE_API void ULiveLinkTimecodeProvider::ClearFrameHistory()
```

[Разбор связанной реализации](symbols-0074.md#sym-73642)

Комментарий исходника

```
Clear the frame history. Useful when using Latest/Nearest evaluation type and wanting to accept timecoded frames older than what's currently in the buffer.
```

<a id="sym-74311"></a>

## ULiveLinkTimecodeProvider::ConvertTo

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 75 · prototype

```
UE_API FQualifiedFrameTime ULiveLinkTimecodeProvider::ConvertTo(FQualifiedFrameTime Value) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73643)

<a id="sym-74312"></a>

## ULiveLinkTimecodeProvider::LerpBetweenFrames

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 87 · prototype

```
UE_API FQualifiedFrameTime ULiveLinkTimecodeProvider::LerpBetweenFrames(double Seconds,int32 IndexA,int32 IndexB) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73644)

Комментарий исходника

```
Infers the frame time for the current world time by either interpolating between or extrapolating a frame time value from two subject frames provided via live link.

This method uses the FMath::Lerp function but will intentionally provide an Alpha value greater than 1.0 when extrapolation is required.

@param Seconds The current world time.
@param IndexA The first subject frame index.
@param IndexB The second subject frame index.
@return The inferred frame time.
```

<a id="sym-74313"></a>

## ULiveLinkTimecodeProvider::InitClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 89 · prototype

```
UE_API void ULiveLinkTimecodeProvider::InitClient()
```

[Разбор связанной реализации](symbols-0074.md#sym-73649)

<a id="sym-74314"></a>

## ULiveLinkTimecodeProvider::UninitClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 90 · prototype

```
UE_API void ULiveLinkTimecodeProvider::UninitClient()
```

[Разбор связанной реализации](symbols-0074.md#sym-73650)

<a id="sym-74315"></a>

## ULiveLinkTimecodeProvider::RegisterSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 91 · prototype

```
UE_API void ULiveLinkTimecodeProvider::RegisterSubject()
```

[Разбор связанной реализации](symbols-0074.md#sym-73651)

<a id="sym-74316"></a>

## ULiveLinkTimecodeProvider::UnregisterSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 92 · prototype

```
UE_API void ULiveLinkTimecodeProvider::UnregisterSubject()
```

[Разбор связанной реализации](symbols-0074.md#sym-73652)

<a id="sym-74317"></a>

## ULiveLinkTimecodeProvider::OnLiveLinkClientRegistered

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 93 · prototype

```
UE_API void ULiveLinkTimecodeProvider::OnLiveLinkClientRegistered(const FName & Type,class IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0074.md#sym-73653)

<a id="sym-74318"></a>

## ULiveLinkTimecodeProvider::OnLiveLinkClientUnregistered

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 94 · prototype

```
UE_API void ULiveLinkTimecodeProvider::OnLiveLinkClientUnregistered(const FName & Type,class IModularFeature * ModularFeature)
```

[Разбор связанной реализации](symbols-0074.md#sym-73654)

<a id="sym-74319"></a>

## ULiveLinkTimecodeProvider::OnLiveLinkSubjectAdded

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 95 · prototype

```
UE_API void ULiveLinkTimecodeProvider::OnLiveLinkSubjectAdded(FLiveLinkSubjectKey SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73655)

<a id="sym-74320"></a>

## ULiveLinkTimecodeProvider::OnLiveLinkSubjectRemoved

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 96 · prototype

```
UE_API void ULiveLinkTimecodeProvider::OnLiveLinkSubjectRemoved(FLiveLinkSubjectKey SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73656)

<a id="sym-74321"></a>

## ULiveLinkTimecodeProvider::OnLiveLinkFrameDataReceived_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimecodeProvider.h, строка 97 · prototype

```
UE_API void ULiveLinkTimecodeProvider::OnLiveLinkFrameDataReceived_AnyThread(const FLiveLinkFrameDataStruct & FrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73657)

<a id="sym-74322"></a>

## FLiveLinkTimedDataInput::FLiveLinkTimedDataInput

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 18 · prototype

```
UE_API FLiveLinkTimedDataInput::FLiveLinkTimedDataInput(FLiveLinkClient * Client,FGuid Source)
```

[Разбор связанной реализации](symbols-0074.md#sym-73660)

<a id="sym-74323"></a>

## FLiveLinkTimedDataInput::FLiveLinkTimedDataInput

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 19 · prototype

```
FLiveLinkTimedDataInput::FLiveLinkTimedDataInput(const FLiveLinkTimedDataInput &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-74324"></a>

## FLiveLinkTimedDataInput::operator =

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 20 · prototype

```
FLiveLinkTimedDataInput & FLiveLinkTimedDataInput::operator =(const FLiveLinkTimedDataInput &)
```

Явное объявление · строки 20–20

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-74325"></a>

## FLiveLinkTimedDataInput::~FLiveLinkTimedDataInput

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 21 · prototype

```
UE_API FLiveLinkTimedDataInput::~FLiveLinkTimedDataInput()
```

[Разбор связанной реализации](symbols-0074.md#sym-73661)

<a id="sym-74326"></a>

## FLiveLinkTimedDataInput::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 24 · prototype

```
UE_API FText FLiveLinkTimedDataInput::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73662)

Комментарий исходника

```
~ Begin ITimedDataInput API
```

<a id="sym-74327"></a>

## FLiveLinkTimedDataInput::GetChannels

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 25 · prototype

```
UE_API TArray<ITimedDataInputChannel * > FLiveLinkTimedDataInput::GetChannels() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73663)

<a id="sym-74328"></a>

## FLiveLinkTimedDataInput::GetEvaluationType

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 26 · prototype

```
UE_API ETimedDataInputEvaluationType FLiveLinkTimedDataInput::GetEvaluationType() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73664)

<a id="sym-74329"></a>

## FLiveLinkTimedDataInput::SetEvaluationType

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 27 · prototype

```
UE_API void FLiveLinkTimedDataInput::SetEvaluationType(ETimedDataInputEvaluationType Evaluation)
```

[Разбор связанной реализации](symbols-0074.md#sym-73665)

<a id="sym-74330"></a>

## FLiveLinkTimedDataInput::GetEvaluationOffsetInSeconds

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 28 · prototype

```
UE_API double FLiveLinkTimedDataInput::GetEvaluationOffsetInSeconds() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73666)

<a id="sym-74331"></a>

## FLiveLinkTimedDataInput::SetEvaluationOffsetInSeconds

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 29 · prototype

```
UE_API void FLiveLinkTimedDataInput::SetEvaluationOffsetInSeconds(double Offset)
```

[Разбор связанной реализации](symbols-0074.md#sym-73667)

<a id="sym-74332"></a>

## FLiveLinkTimedDataInput::GetFrameRate

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 30 · prototype

```
UE_API FFrameRate FLiveLinkTimedDataInput::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73668)

<a id="sym-74333"></a>

## FLiveLinkTimedDataInput::GetDataBufferSize

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 31 · prototype

```
UE_API int32 FLiveLinkTimedDataInput::GetDataBufferSize() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73669)

<a id="sym-74334"></a>

## FLiveLinkTimedDataInput::SetDataBufferSize

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 32 · prototype

```
UE_API void FLiveLinkTimedDataInput::SetDataBufferSize(int32 BufferSize)
```

[Разбор связанной реализации](symbols-0074.md#sym-73670)

<a id="sym-74335"></a>

## FLiveLinkTimedDataInput::IsDataBufferSizeControlledByInput

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 33 · function

```
bool FLiveLinkTimedDataInput::IsDataBufferSizeControlledByInput() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 33–33

```
33 Возвращает true
```

<a id="sym-74336"></a>

## FLiveLinkTimedDataInput::AddChannel

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 34 · function

```
void FLiveLinkTimedDataInput::AddChannel(ITimedDataInputChannel * Channel)
```

Передаёт управление Channels.Add с аргументами Channel. Сам вызов записан как отдельная инструкция.

AST · строки 34–34

```
34 Вызывает Channels.Add(Channel)
```

<a id="sym-74337"></a>

## FLiveLinkTimedDataInput::RemoveChannel

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 35 · function

```
void FLiveLinkTimedDataInput::RemoveChannel(ITimedDataInputChannel * Channel)
```

Передаёт управление Channels.RemoveSingleSwap с аргументами Channel. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает Channels.RemoveSingleSwap(Channel)
```

<a id="sym-74338"></a>

## FLiveLinkTimedDataInput::GetSettingsObject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 36 · prototype

```
UE_API UObject * FLiveLinkTimedDataInput::GetSettingsObject() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73671)

<a id="sym-74339"></a>

## FLiveLinkTimedDataInput::GetDisplayIcon

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 38 · prototype

```
UE_API const FSlateBrush * FLiveLinkTimedDataInput::GetDisplayIcon() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73672)

<a id="sym-74340"></a>

## FLiveLinkTimedDataInput::ProcessNewFrameTimingInfo

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 44 · prototype

```
UE_API void FLiveLinkTimedDataInput::ProcessNewFrameTimingInfo(FLiveLinkBaseFrameData & NewFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73673)

Комментарий исходника

```
Tracks clock difference between each frame received and arrival time in engine referential.
```

<a id="sym-74341"></a>

## FLiveLinkTimedDataInput::UpdateSmoothEngineTimeOffset

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkTimedDataInput.h, строка 48 · prototype

```
UE_API void FLiveLinkTimedDataInput::UpdateSmoothEngineTimeOffset(const FLiveLinkBaseFrameData & NewFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73674)

Комментарий исходника

```
Computes the smooth offset based on the average frame time intervals of the source time
```

<a id="sym-74342"></a>

## FLiveLinkVirtualSubjectBoneAttachment::IsValid

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkVirtualSubjectBoneAttachment.h, строка 23 · prototype

```
UE_API bool FLiveLinkVirtualSubjectBoneAttachment::IsValid(const TArray<FLiveLinkSubjectName> & ActiveSubjects) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73693)

Комментарий исходника

```
Returns whether the attachment can be used.
```

<a id="sym-74343"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::FLiveLinkTransformAxisSwitchPreProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 47 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformAxisSwitchPreProcessor::FLiveLinkTransformAxisSwitchPreProcessorWorker::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73702)

<a id="sym-74344"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::FLiveLinkTransformAxisSwitchPreProcessorWorker::PreProcessFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 48 · prototype

```
bool ULiveLinkTransformAxisSwitchPreProcessor::FLiveLinkTransformAxisSwitchPreProcessorWorker::PreProcessFrame(FLiveLinkFrameDataStruct & InOutFrame) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73703)

<a id="sym-74345"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 85 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkTransformAxisSwitchPreProcessor::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73704)

<a id="sym-74346"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 86 · prototype

```
UE_API ULiveLinkFramePreProcessor::FWorkerSharedPtr ULiveLinkTransformAxisSwitchPreProcessor::FetchWorker()
```

[Разбор связанной реализации](symbols-0074.md#sym-73705)

<a id="sym-74347"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::Serialize

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 90 · prototype

```
UE_API void ULiveLinkTransformAxisSwitchPreProcessor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0074.md#sym-73711)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-74348"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::PostEditChangeChainProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 92 · prototype

```
UE_API void ULiveLinkTransformAxisSwitchPreProcessor::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73706)

<a id="sym-74349"></a>

## ULiveLinkAnimationAxisSwitchPreProcessor::FLiveLinkAnimationAxisSwitchPreProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 114 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationAxisSwitchPreProcessor::FLiveLinkAnimationAxisSwitchPreProcessorWorker::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73707)

<a id="sym-74350"></a>

## ULiveLinkAnimationAxisSwitchPreProcessor::FLiveLinkAnimationAxisSwitchPreProcessorWorker::PreProcessFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 115 · prototype

```
bool ULiveLinkAnimationAxisSwitchPreProcessor::FLiveLinkAnimationAxisSwitchPreProcessorWorker::PreProcessFrame(FLiveLinkFrameDataStruct & InOutFrame) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73708)

<a id="sym-74351"></a>

## ULiveLinkAnimationAxisSwitchPreProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 119 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkAnimationAxisSwitchPreProcessor::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73709)

<a id="sym-74352"></a>

## ULiveLinkAnimationAxisSwitchPreProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 120 · prototype

```
UE_API ULiveLinkFramePreProcessor::FWorkerSharedPtr ULiveLinkAnimationAxisSwitchPreProcessor::FetchWorker()
```

[Разбор связанной реализации](symbols-0074.md#sym-73710)

<a id="sym-74353"></a>

## ULiveLinkLocatorAxisSwitchPreProcessor::FLiveLinkLocatorAxisSwitchPreProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 137 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkLocatorAxisSwitchPreProcessor::FLiveLinkLocatorAxisSwitchPreProcessorWorker::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73712)

<a id="sym-74354"></a>

## ULiveLinkLocatorAxisSwitchPreProcessor::FLiveLinkLocatorAxisSwitchPreProcessorWorker::PreProcessFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 138 · prototype

```
bool ULiveLinkLocatorAxisSwitchPreProcessor::FLiveLinkLocatorAxisSwitchPreProcessorWorker::PreProcessFrame(FLiveLinkFrameDataStruct & InOutFrame) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73713)

<a id="sym-74355"></a>

## ULiveLinkLocatorAxisSwitchPreProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 142 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkLocatorAxisSwitchPreProcessor::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73715)

<a id="sym-74356"></a>

## ULiveLinkLocatorAxisSwitchPreProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkAxisSwitchPreProcessor.h, строка 143 · prototype

```
UE_API ULiveLinkFramePreProcessor::FWorkerSharedPtr ULiveLinkLocatorAxisSwitchPreProcessor::FetchWorker()
```

[Разбор связанной реализации](symbols-0074.md#sym-73714)

<a id="sym-74357"></a>

## ULiveLinkTransformDeadbandPreProcessor::FLiveLinkTransformDeadbandPreProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkDeadbandPreProcessor.h, строка 40 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformDeadbandPreProcessor::FLiveLinkTransformDeadbandPreProcessorWorker::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73716)

Комментарий исходника

```
~Begin ILiveLinkFramePreProcessorWorker
```

<a id="sym-74358"></a>

## ULiveLinkTransformDeadbandPreProcessor::FLiveLinkTransformDeadbandPreProcessorWorker::PreProcessFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkDeadbandPreProcessor.h, строка 41 · prototype

```
bool ULiveLinkTransformDeadbandPreProcessor::FLiveLinkTransformDeadbandPreProcessorWorker::PreProcessFrame(FLiveLinkFrameDataStruct & InOutFrame) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73717)

<a id="sym-74359"></a>

## ULiveLinkTransformDeadbandPreProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkDeadbandPreProcessor.h, строка 61 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkTransformDeadbandPreProcessor::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73718)

Комментарий исходника

```
~Begin ULiveLinkFramePreProcessor interface
```

<a id="sym-74360"></a>

## ULiveLinkTransformDeadbandPreProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkDeadbandPreProcessor.h, строка 62 · prototype

```
UE_API ULiveLinkFramePreProcessor::FWorkerSharedPtr ULiveLinkTransformDeadbandPreProcessor::FetchWorker()
```

Реализация для этой записи пока не установлена.

<a id="sym-74361"></a>

## ULiveLinkTransformDeadbandPreProcessor::PostEditChangeChainProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/PreProcessor/LiveLinkDeadbandPreProcessor.h, строка 68 · prototype

```
UE_API void ULiveLinkTransformDeadbandPreProcessor::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73720)

<a id="sym-74362"></a>

## FLiveLinkSkeletonRemapperWorker::RemapStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/Remapper/LiveLinkSkeletonRemapper.h, строка 20 · function

```
void FLiveLinkSkeletonRemapperWorker::RemapStaticData(FLiveLinkStaticDataStruct & InOutStaticData)
```

AST · строки 20–26

```
22 Если (InOutStaticData.GetStruct() && InOutStaticData.GetStruct()->IsChildOf<FLiveLinkSkeletonStaticData>())
24   Вызывает RemapSkeletonStaticData(*InOutStaticData.Cast<FLiveLinkSkeletonStaticData>())
```

<a id="sym-74363"></a>

## FLiveLinkSkeletonRemapperWorker::RemapFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/Remapper/LiveLinkSkeletonRemapper.h, строка 28 · function

```
void FLiveLinkSkeletonRemapperWorker::RemapFrameData(const FLiveLinkStaticDataStruct & InOutStaticData,FLiveLinkFrameDataStruct & InOutFrameData)
```

AST · строки 28–34

```
30 Если (InOutStaticData.GetStruct() && InOutStaticData.GetStruct()->IsChildOf<FLiveLinkSkeletonStaticData>())
32   Вызывает RemapSkeletonFrameData(*InOutStaticData.Cast<FLiveLinkSkeletonStaticData>(), *InOutFrameData.Cast<FLiveLinkAnimationFrameData>())
```

<a id="sym-74364"></a>

## FLiveLinkSkeletonRemapperWorker::RemapSkeletonStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/Remapper/LiveLinkSkeletonRemapper.h, строка 36 · function

```
void FLiveLinkSkeletonRemapperWorker::RemapSkeletonStaticData(FLiveLinkSkeletonStaticData & InOutSkeletonData)
```

AST · строки 36–46

```
38 Объявляет — TArray<FName> SourceBoneNames = InOutSkeletonData.GetBoneNames();
40 Цикл — for (int32 Index = 0; Index < SourceBoneNames.Num(); Index++)
42   Записывает в SourceBoneNames[Index] значение GetRemappedBoneName(SourceBoneNames[Index])
45 Вызывает InOutSkeletonData.SetBoneNames(SourceBoneNames)
```

<a id="sym-74365"></a>

## FLiveLinkSkeletonRemapperWorker::RemapSkeletonFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/Remapper/LiveLinkSkeletonRemapper.h, строка 48 · function

```
void FLiveLinkSkeletonRemapperWorker::RemapSkeletonFrameData(const FLiveLinkSkeletonStaticData & InOutSkeletonData,FLiveLinkAnimationFrameData & InOutFrameData)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-74366"></a>

## FLiveLinkSkeletonRemapperWorker::GetRemappedBoneName

Plugins/Animation/LiveLink/Source/LiveLink/Public/Remapper/LiveLinkSkeletonRemapper.h, строка 52 · function

```
FName FLiveLinkSkeletonRemapperWorker::GetRemappedBoneName(FName BoneName) const
```

AST · строки 52–59

```
54 Если (const FName* RemappedName = BoneNameMap.Find(BoneName))
56   Возвращает *RemappedName
58 Возвращает BoneName
```

<a id="sym-74367"></a>

## ULiveLinkSkeletonRemapper::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Public/Remapper/LiveLinkSkeletonRemapper.h, строка 71 · function

```
void ULiveLinkSkeletonRemapper::Initialize(const FLiveLinkSubjectKey & SubjectKey)
```

AST · строки 71–86

```
73 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
74 Объявляет — const FLiveLinkStaticDataStruct* StaticData = LiveLinkClient.GetSubjectStaticData_AnyThread(SubjectKey);
76 Объявляет — TSubclassOf<ULiveLinkRole> LiveLinkRole = LiveLinkClient.GetSubjectRole_AnyThread(SubjectKey);
79 Если (StaticData && LiveLinkRole && LiveLinkRole->IsChildOf(ULiveLinkAnimationRole::StaticClass()))
81   Перебор — for (FName BoneName : StaticData->Cast<FLiveLinkSkeletonStaticData>()->GetBoneNames())
83     Вызывает BoneNameMap.Add(BoneName, BoneName)
```

<a id="sym-74368"></a>

## ULiveLinkSkeletonRemapper::GetSupportedRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/Remapper/LiveLinkSkeletonRemapper.h, строка 88 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkSkeletonRemapper::GetSupportedRole() const
```

Возвращает результат ULiveLinkAnimationRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает ULiveLinkAnimationRole::StaticClass()
```

<a id="sym-74369"></a>

## ULiveLinkSkeletonRemapper::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/Remapper/LiveLinkSkeletonRemapper.h, строка 94 · function

```
void ULiveLinkSkeletonRemapper::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

Выполняет присваивание bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в bDirty значение true
```

<a id="sym-74370"></a>

## ULiveLinkSkeletonRemapper::IsValidRemapper

Plugins/Animation/LiveLink/Source/LiveLink/Public/Remapper/LiveLinkSkeletonRemapper.h, строка 100 · function

```
bool ULiveLinkSkeletonRemapper::IsValidRemapper() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–103

```
102 Возвращает true
```

<a id="sym-74371"></a>

## ULiveLinkSkeletonRemapper::GetWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/Remapper/LiveLinkSkeletonRemapper.h, строка 105 · function

```
FWorkerSharedPtr ULiveLinkSkeletonRemapper::GetWorker() const
```

AST · строки 105–108

```
107 Возвращает Instance
```

<a id="sym-74372"></a>

## ULiveLinkSkeletonRemapper::CreateWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/Remapper/LiveLinkSkeletonRemapper.h, строка 110 · function

```
FWorkerSharedPtr ULiveLinkSkeletonRemapper::CreateWorker()
```

AST · строки 110–115

```
112 Записывает в Instance значение MakeShared<FLiveLinkSkeletonRemapperWorker>()
113 Записывает в Instance->BoneNameMap значение BoneNameMap
114 Возвращает Instance
```

<a id="sym-74373"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLink/Public/SLiveLinkMessageBusSourceFactory.h, строка 22 · prototype

```
DECLARE_DELEGATE_OneParam(FOnLiveLinkMessageBusSourceSelected,FProviderPollResultPtr)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnLiveLinkMessageBusSourceSelected,FProviderPollResultPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-74374"></a>

## SLiveLinkMessageBusSourceFactory::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLink/Public/SLiveLinkMessageBusSourceFactory.h, строка 26 · function

```
SLiveLinkMessageBusSourceFactory::SLATE_BEGIN_ARGS(SLiveLinkMessageBusSourceFactory)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-74375"></a>

## SLiveLinkMessageBusSourceFactory::SLATE_EVENT

Plugins/Animation/LiveLink/Source/LiveLink/Public/SLiveLinkMessageBusSourceFactory.h, строка 27 · prototype

```
SLiveLinkMessageBusSourceFactory::SLATE_EVENT(FOnLiveLinkMessageBusSourceSelected,OnSourceSelected)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-74376"></a>

## SLiveLinkMessageBusSourceFactory::Construct

Plugins/Animation/LiveLink/Source/LiveLink/Public/SLiveLinkMessageBusSourceFactory.h, строка 33 · prototype

```
UE_API void SLiveLinkMessageBusSourceFactory::Construct(const FArguments & Args)
```

[Разбор связанной реализации](symbols-0074.md#sym-73726)

<a id="sym-74377"></a>

## SLiveLinkMessageBusSourceFactory::GetSelectedSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/SLiveLinkMessageBusSourceFactory.h, строка 35 · function

```
FProviderPollResultPtr SLiveLinkMessageBusSourceFactory::GetSelectedSource() const
```

AST · строки 35–35

```
35 Возвращает SelectedResult
```

<a id="sym-74378"></a>

## SLiveLinkMessageBusSourceFactory::Tick

Plugins/Animation/LiveLink/Source/LiveLink/Public/SLiveLinkMessageBusSourceFactory.h, строка 37 · prototype

```
UE_API void SLiveLinkMessageBusSourceFactory::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0074.md#sym-73727)

<a id="sym-74379"></a>

## SLiveLinkMessageBusSourceFactory::FLiveLinkSource::FLiveLinkSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/SLiveLinkMessageBusSourceFactory.h, строка 46 · function

```
SLiveLinkMessageBusSourceFactory::FLiveLinkSource::FLiveLinkSource(FProviderPollResultPtr InPollResult)
```

AST · строки 46–50

```
47 Инициализирует — : PollResult(MoveTemp(InPollResult)) , LastTimeSincePong(FApp::GetCurrentTime())
49 Пустое тело функции.
```

<a id="sym-74380"></a>

## SLiveLinkMessageBusSourceFactory::MakeSourceListViewWidget

Plugins/Animation/LiveLink/Source/LiveLink/Public/SLiveLinkMessageBusSourceFactory.h, строка 55 · prototype

```
UE_API TSharedRef<ITableRow> SLiveLinkMessageBusSourceFactory::MakeSourceListViewWidget(TSharedPtr<FLiveLinkSource> Source,const TSharedRef<STableViewBase> & OwnerTable) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73731)

Комментарий исходника

```
Create a widget entry in the source list based on a live link source.
```

<a id="sym-74381"></a>

## SLiveLinkMessageBusSourceFactory::OnSourceListSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/SLiveLinkMessageBusSourceFactory.h, строка 58 · prototype

```
UE_API void SLiveLinkMessageBusSourceFactory::OnSourceListSelectionChanged(TSharedPtr<FLiveLinkSource> Source,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-0074.md#sym-73732)

Комментарий исходника

```
Handles selection changing in the list.
```

<a id="sym-74382"></a>

## ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::GetFromRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkAnimationRoleToTransform.h, строка 24 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::GetFromRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73733)

<a id="sym-74383"></a>

## ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::GetToRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkAnimationRoleToTransform.h, строка 25 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::GetToRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73734)

<a id="sym-74384"></a>

## ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::Translate

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkAnimationRoleToTransform.h, строка 26 · prototype

```
bool ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::Translate(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,FLiveLinkSubjectFrameData & OutTranslatedFrame) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73735)

<a id="sym-74385"></a>

## ULiveLinkAnimationRoleToTransform::GetFromRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkAnimationRoleToTransform.h, строка 34 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkAnimationRoleToTransform::GetFromRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73736)

<a id="sym-74386"></a>

## ULiveLinkAnimationRoleToTransform::GetToRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkAnimationRoleToTransform.h, строка 35 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkAnimationRoleToTransform::GetToRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73737)

<a id="sym-74387"></a>

## ULiveLinkAnimationRoleToTransform::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkAnimationRoleToTransform.h, строка 36 · prototype

```
UE_API ULiveLinkFrameTranslator::FWorkerSharedPtr ULiveLinkAnimationRoleToTransform::FetchWorker()
```

[Разбор связанной реализации](symbols-0074.md#sym-73738)

<a id="sym-74388"></a>

## ULiveLinkAnimationRoleToTransform::PostEditChangeChainProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkAnimationRoleToTransform.h, строка 41 · prototype

```
UE_API void ULiveLinkAnimationRoleToTransform::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73739)

<a id="sym-74389"></a>

## ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::GetFromRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkTransformRoleToAnimation.h, строка 24 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::GetFromRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73740)

<a id="sym-74390"></a>

## ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::GetToRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkTransformRoleToAnimation.h, строка 25 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::GetToRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73741)

<a id="sym-74391"></a>

## ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::Translate

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkTransformRoleToAnimation.h, строка 26 · prototype

```
bool ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::Translate(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,FLiveLinkSubjectFrameData & OutTranslatedFrame) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73742)

<a id="sym-74392"></a>

## ULiveLinkTransformRoleToAnimation::GetFromRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkTransformRoleToAnimation.h, строка 35 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkTransformRoleToAnimation::GetFromRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73743)

<a id="sym-74393"></a>

## ULiveLinkTransformRoleToAnimation::GetToRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkTransformRoleToAnimation.h, строка 36 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkTransformRoleToAnimation::GetToRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73744)

<a id="sym-74394"></a>

## ULiveLinkTransformRoleToAnimation::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkTransformRoleToAnimation.h, строка 37 · prototype

```
UE_API ULiveLinkFrameTranslator::FWorkerSharedPtr ULiveLinkTransformRoleToAnimation::FetchWorker()
```

[Разбор связанной реализации](symbols-0074.md#sym-73745)

<a id="sym-74395"></a>

## ULiveLinkTransformRoleToAnimation::PostEditChangeChainProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/Translator/LiveLinkTransformRoleToAnimation.h, строка 42 · prototype

```
UE_API void ULiveLinkTransformRoleToAnimation::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73746)

<a id="sym-74396"></a>

## ULiveLinkBlueprintVirtualSubject::ULiveLinkBlueprintVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 18 · prototype

```
ULiveLinkBlueprintVirtualSubject::ULiveLinkBlueprintVirtualSubject()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-74397"></a>

## ULiveLinkBlueprintVirtualSubject::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 20 · prototype

```
UE_API void ULiveLinkBlueprintVirtualSubject::Initialize(FLiveLinkSubjectKey InSubjectKey,TSubclassOf<ULiveLinkRole> InRole,ILiveLinkClient * InLiveLinkClient)
```

[Разбор связанной реализации](symbols-0074.md#sym-73747)

<a id="sym-74398"></a>

## ULiveLinkBlueprintVirtualSubject::Update

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 21 · prototype

```
UE_API void ULiveLinkBlueprintVirtualSubject::Update()
```

[Разбор связанной реализации](symbols-0074.md#sym-73748)

<a id="sym-74399"></a>

## ULiveLinkBlueprintVirtualSubject::OnInitialize

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 24 · prototype

```
UE_API void ULiveLinkBlueprintVirtualSubject::OnInitialize()
```

Явное объявление · строки 24–24

```
24 Объявляет событие ULiveLinkBlueprintVirtualSubject::OnInitialize для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-74400"></a>

## ULiveLinkBlueprintVirtualSubject::OnUpdate

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 27 · prototype

```
UE_API void ULiveLinkBlueprintVirtualSubject::OnUpdate()
```

Явное объявление · строки 27–27

```
27 Объявляет событие ULiveLinkBlueprintVirtualSubject::OnUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-74401"></a>

## ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 29 · prototype

```
UE_API void ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectStaticData(const FLiveLinkBaseStaticData * InStaticData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73749)

<a id="sym-74402"></a>

## ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 30 · prototype

```
UE_API void ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectFrameData(const FLiveLinkBaseFrameData * InFrameData,bool bInShouldStampCurrentTime)
```

[Разбор связанной реализации](symbols-0074.md#sym-73750)

<a id="sym-74403"></a>

## ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectStaticData_Internal

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 33 · prototype

```
UE_API bool ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectStaticData_Internal(const FLiveLinkBaseStaticData & InStruct)
```

[Разбор связанной реализации](symbols-0074.md#sym-73751)

<a id="sym-74404"></a>

## ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectFrameData_Internal

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 36 · prototype

```
UE_API bool ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectFrameData_Internal(const FLiveLinkBaseFrameData & InStruct,bool bInShouldStampCurrentTime)
```

[Разбор связанной реализации](symbols-0074.md#sym-73752)

<a id="sym-74405"></a>

## ULiveLinkBlueprintVirtualSubject::GetRoleStaticStruct

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 42 · prototype

```
UE_API UScriptStruct * ULiveLinkBlueprintVirtualSubject::GetRoleStaticStruct()
```

[Разбор связанной реализации](symbols-0074.md#sym-73753)

<a id="sym-74406"></a>

## ULiveLinkBlueprintVirtualSubject::GetRoleFrameStruct

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 43 · prototype

```
UE_API UScriptStruct * ULiveLinkBlueprintVirtualSubject::GetRoleFrameStruct()
```

[Разбор связанной реализации](symbols-0074.md#sym-73754)

<a id="sym-74407"></a>

## ULiveLinkBlueprintVirtualSubject::DECLARE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 48 · prototype

```
ULiveLinkBlueprintVirtualSubject::DECLARE_FUNCTION(execUpdateVirtualSubjectStaticData_Internal)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-74408"></a>

## ULiveLinkBlueprintVirtualSubject::DECLARE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Public/VirtualSubjects/LiveLinkBlueprintVirtualSubject.h, строка 49 · prototype

```
ULiveLinkBlueprintVirtualSubject::DECLARE_FUNCTION(execUpdateVirtualSubjectFrameData_Internal)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-74409"></a>

## ALiveLinkDataPreview::ALiveLinkDataPreview

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreview.h, строка 24 · prototype

```
ALiveLinkDataPreview::ALiveLinkDataPreview()
```

[Разбор связанной реализации](symbols-0074.md#sym-73757)

Комментарий исходника

```
Sets default values for this actor's properties
```

<a id="sym-74410"></a>

## ALiveLinkDataPreview::SetEnableLiveLinkData

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreview.h, строка 31 · prototype

```
void ALiveLinkDataPreview::SetEnableLiveLinkData(bool bNewEvaluate)
```

[Разбор связанной реализации](symbols-0074.md#sym-73761)

Комментарий исходника

```
Stop Start animation evaluation.
@param bNewEvaluate Enable Live Link Evaluation
```

<a id="sym-74411"></a>

## ALiveLinkDataPreview::InitializeSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreview.h, строка 64 · prototype

```
void ALiveLinkDataPreview::InitializeSubjects()
```

[Разбор связанной реализации](symbols-0074.md#sym-73762)

Комментарий исходника

```
Initialize all the subjects.
```

<a id="sym-74412"></a>

## ALiveLinkDataPreview::SetMaterialInstance

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreview.h, строка 70 · prototype

```
void ALiveLinkDataPreview::SetMaterialInstance(ULiveLinkDataPreviewComponent * InDataPreviewComponent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73763)

Комментарий исходника

```
Set the material instance on a Live Link data preview component.
@param InDataPreviewComponent Preview component instanced static mesh.
```

<a id="sym-74413"></a>

## ALiveLinkDataPreview::Tick

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreview.h, строка 73 · prototype

```
void ALiveLinkDataPreview::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0074.md#sym-73758)

Комментарий исходника

```
Called every frame
```

<a id="sym-74414"></a>

## ALiveLinkDataPreview::OnConstruction

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreview.h, строка 76 · prototype

```
void ALiveLinkDataPreview::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0074.md#sym-73759)

Комментарий исходника

```
Actor Interface
```

<a id="sym-74415"></a>

## ALiveLinkDataPreview::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreview.h, строка 81 · prototype

```
void ALiveLinkDataPreview::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73760)

<a id="sym-74416"></a>

## ALiveLinkDataPreview::ShouldTickIfViewportsOnly

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreview.h, строка 83 · function

```
bool ALiveLinkDataPreview::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 83–86

```
85 Возвращает true
```

<a id="sym-74417"></a>

## ULiveLinkDataPreviewComponent::ULiveLinkDataPreviewComponent

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 35 · prototype

```
ULiveLinkDataPreviewComponent::ULiveLinkDataPreviewComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0074.md#sym-73764)

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-74418"></a>

## ULiveLinkDataPreviewComponent::TickComponent

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 38 · prototype

```
void ULiveLinkDataPreviewComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0074.md#sym-73765)

Комментарий исходника

```
Called every frame
```

<a id="sym-74419"></a>

## ULiveLinkDataPreviewComponent::SetEvaluateLiveLinkData

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 61 · function

```
void ULiveLinkDataPreviewComponent::SetEvaluateLiveLinkData(bool bNewEvaluateLiveLink)
```

Выполняет присваивание bEvaluateLiveLink из bNewEvaluateLiveLink. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в bEvaluateLiveLink значение bNewEvaluateLiveLink
```

<a id="sym-74420"></a>

## ULiveLinkDataPreviewComponent::SetDrawLabels

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 69 · function

```
void ULiveLinkDataPreviewComponent::SetDrawLabels(bool bNewDrawLabel)
```

Выполняет присваивание bDrawLabels из bNewDrawLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 69–69

```
69 Записывает в bDrawLabels значение bNewDrawLabel
```

<a id="sym-74421"></a>

## ULiveLinkDataPreviewComponent::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 74 · prototype

```
void ULiveLinkDataPreviewComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73766)

<a id="sym-74422"></a>

## ULiveLinkDataPreviewComponent::OnRegister

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 78 · prototype

```
void ULiveLinkDataPreviewComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0074.md#sym-73767)

<a id="sym-74423"></a>

## ULiveLinkDataPreviewComponent::OnUnregister

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 79 · prototype

```
void ULiveLinkDataPreviewComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0074.md#sym-73768)

<a id="sym-74424"></a>

## ULiveLinkDataPreviewComponent::CreateInstances

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 81 · prototype

```
void ULiveLinkDataPreviewComponent::CreateInstances()
```

[Разбор связанной реализации](symbols-0074.md#sym-73770)

<a id="sym-74425"></a>

## ULiveLinkDataPreviewComponent::GetJointTransforms

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 83 · prototype

```
TArray<FTransform> ULiveLinkDataPreviewComponent::GetJointTransforms() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73772)

<a id="sym-74426"></a>

## ULiveLinkDataPreviewComponent::GetBoneTransforms

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 84 · prototype

```
TArray<FTransform> ULiveLinkDataPreviewComponent::GetBoneTransforms() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73771)

<a id="sym-74427"></a>

## ULiveLinkDataPreviewComponent::GetLocatorPositions

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 85 · prototype

```
TArray<FVector> ULiveLinkDataPreviewComponent::GetLocatorPositions() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73773)

<a id="sym-74428"></a>

## ULiveLinkDataPreviewComponent::GetSingleTransform

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 86 · prototype

```
FTransform ULiveLinkDataPreviewComponent::GetSingleTransform() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73774)

<a id="sym-74429"></a>

## ULiveLinkDataPreviewComponent::CacheSkeletalAnimationData

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 91 · prototype

```
void ULiveLinkDataPreviewComponent::CacheSkeletalAnimationData(const FLiveLinkSkeletonStaticData * InStaticData,const FLiveLinkAnimationFrameData * InFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73775)

<a id="sym-74430"></a>

## ULiveLinkDataPreviewComponent::GetTransformRootSpace

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 96 · prototype

```
void ULiveLinkDataPreviewComponent::GetTransformRootSpace(const int32 InTransformIndex,FTransform & OutTransform) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73769)

<a id="sym-74431"></a>

## ULiveLinkDataPreviewComponent::IsValidTransformIndex

Plugins/Animation/LiveLink/Source/LiveLink/Public/Visualizers/LiveLinkDataPreviewComponent.h, строка 100 · prototype

```
bool ULiveLinkDataPreviewComponent::IsValidTransformIndex(int32 InTransformIndex,FLiveLinkAnimationFrameData AnimData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73776)

<a id="sym-74432"></a>

## ULiveLinkCharacterController::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkCharacterController.cpp, строка 13 · function

```
bool ULiveLinkCharacterController::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

AST · строки 13–16

```
15 Возвращает RoleToSupport == ULiveLinkCharacterRole::StaticClass()
```

<a id="sym-74433"></a>

## ULiveLinkCharacterController::Tick

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkCharacterController.cpp, строка 18 · function

```
void ULiveLinkCharacterController::Tick(float DeltaTime,const FLiveLinkSubjectFrameData & SubjectData)
```

AST · строки 18–37

```
20 Объявляет — const FLiveLinkCharacterStaticData* StaticData = SubjectData.StaticData.Cast<FLiveLinkCharacterStaticData>();
21 Объявляет — const FLiveLinkCharacterFrameData* FrameData = SubjectData.FrameData.Cast<FLiveLinkCharacterFrameData>();
23 Если (StaticData && FrameData)
25   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(GetAttachedComponent()))
27     Объявляет — FTransform Transform = OffsetTransform * FrameData->Transform;
29     Объявляет — FLiveLinkTransformStaticData TransformStaticData;
30     Записывает в TransformStaticData.bIsLocationSupported значение StaticData->bIsLocationSupported
31     Записывает в TransformStaticData.bIsRotationSupported значение StaticData->bIsRotationSupported
32     Записывает в TransformStaticData.bIsScaleSupported значение StaticData->bIsScaleSupported
34     Вызывает TransformData.ApplyTransform(SceneComponent, Transform, TransformStaticData)
```

<a id="sym-74434"></a>

## ULiveLinkLightController::Tick

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkLightController.cpp, строка 19 · function

```
void ULiveLinkLightController::Tick(float DeltaTime,const FLiveLinkSubjectFrameData & SubjectData)
```

AST · строки 19–51

```
21 Объявляет — const FLiveLinkLightStaticData* StaticData = SubjectData.StaticData.Cast<FLiveLinkLightStaticData>();
22 Объявляет — const FLiveLinkLightFrameData* FrameData = SubjectData.FrameData.Cast<FLiveLinkLightFrameData>();
24 Если (StaticData && FrameData)
26   Если (ULightComponent* LightComponent = Cast<ULightComponent>(GetAttachedComponent()))
28     Если (StaticData->bIsTemperatureSupported != LightComponent->bUseTemperature)
30       Вызывает LightComponent->SetUseTemperature(StaticData->bIsTemperatureSupported)
32     Если (StaticData->bIsTemperatureSupported)
32       Вызывает LightComponent->SetTemperature(FrameData->Temperature)
33     Если (StaticData->bIsIntensitySupported)
33       Вызывает LightComponent->SetIntensity(FrameData->Intensity)
34     Если (StaticData->bIsLightColorSupported)
34       Вызывает LightComponent->SetLightColor(FrameData->LightColor)
36     Если (UPointLightComponent* PointLightComponent = Cast<UPointLightComponent>(LightComponent))
38       Если (StaticData->bIsAttenuationRadiusSupported)
38         Вызывает PointLightComponent->SetAttenuationRadius(FrameData->AttenuationRadius)
39       Если (StaticData->bIsSourceRadiusSupported)
39         Вызывает PointLightComponent->SetSourceRadius(FrameData->SourceRadius)
40       Если (StaticData->bIsSoftSourceRadiusSupported)
40         Вызывает PointLightComponent->SetSoftSourceRadius(FrameData->SoftSourceRadius)
41       Если (StaticData->bIsSourceLenghtSupported)
41         Вызывает PointLightComponent->SetSourceLength(FrameData->SourceLength)
43       Если (USpotLightComponent* SpotlightComponent = Cast<USpotLightComponent>(LightComponent))
45         Если (StaticData->bIsInnerConeAngleSupported)
45           Вызывает SpotlightComponent->SetInnerConeAngle(FrameData->InnerConeAngle)
46         Если (StaticData->bIsOuterConeAngleSupported)
46           Вызывает SpotlightComponent->SetOuterConeAngle(FrameData->OuterConeAngle)
```

<a id="sym-74435"></a>

## ULiveLinkLightController::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkLightController.cpp, строка 53 · function

```
bool ULiveLinkLightController::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

AST · строки 53–56

```
55 Возвращает RoleToSupport == ULiveLinkLightRole::StaticClass()
```

<a id="sym-74436"></a>

## ULiveLinkLightController::GetDesiredComponentClass

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkLightController.cpp, строка 58 · function

```
TSubclassOf<UActorComponent> ULiveLinkLightController::GetDesiredComponentClass() const
```

Возвращает результат ULightComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает ULightComponent::StaticClass()
```

<a id="sym-74437"></a>

## ULiveLinkLightController::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkLightController.cpp, строка 63 · function

```
void ULiveLinkLightController::PostLoad()
```

AST · строки 63–102

```
65 Вызывает Super::PostLoad()
67 Ветка препроцессора — #if WITH_EDITOR
68   Объявляет — const int32 Version = GetLinkerCustomVersion(FEnterpriseObjectVersion::GUID);
69   Если (Version < FEnterpriseObjectVersion::LiveLinkControllerSplitPerRole)
71     Объявляет — AActor* MyActor = GetOuterActor();
72     Если (MyActor)
75       Вызывает MyActor->ConditionalPostLoad()
77       Объявляет — ULiveLinkComponentController* LiveLinkComponent = Cast<ULiveLinkComponentController>(MyActor->GetComponentByClass(ULiveLinkComponentController::StaticClass()));
78       Если (LiveLinkComponent)
80         Вызывает LiveLinkComponent->ConditionalPostLoad()
83         Если (LiveLinkComponent->ControllerMap.Contains(ULiveLinkTransformRole::StaticClass()))
85           Объявляет — ULiveLinkTransformController* TransformController = Cast<ULiveLinkTransformController>(LiveLinkComponent->ControllerMap[ULiveLinkTransformRole::StaticClass()]);
86           Если (TransformController)
88             Вызывает TransformController->ConditionalPostLoad()
89             Записывает в TransformController->TransformData значение TransformData_DEPRECATED
94         Если (LiveLinkComponent->SubjectRepresentation.Role == ULiveLinkLightRole::StaticClass())
96           Записывает в ComponentPicker значение ComponentToControl_DEPRECATED
```

<a id="sym-74438"></a>

## FLiveLinkTransformControllerData::ApplyTransform

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkTransformController.cpp, строка 21 · function

```
void FLiveLinkTransformControllerData::ApplyTransform(USceneComponent * SceneComponent,const FTransform & Transform,const FLiveLinkTransformStaticData & StaticData) const
```

AST · строки 21–62

```
24 Если (SceneComponent)
26   Если (bUseLocation && StaticData.bIsLocationSupported)
28     Если (bWorldTransform)
30       Вызывает SceneComponent->SetWorldLocation(Transform.GetLocation(), bSweep, nullptr, bTeleport ? ETeleportType::TeleportPhysics : ETeleportType::ResetPhysics)
32     Иначе
34       Вызывает SceneComponent->SetRelativeLocation(Transform.GetLocation(), bSweep, nullptr, bTeleport ? ETeleportType::TeleportPhysics : ETeleportType::ResetPhysics)
38   Если (bUseRotation && StaticData.bIsRotationSupported)
40     Если (bWorldTransform)
42       Вызывает SceneComponent->SetWorldRotation(Transform.GetRotation(), bSweep, nullptr, bTeleport ? ETeleportType::TeleportPhysics : ETeleportType::ResetPhysics)
44     Иначе
46       Вызывает SceneComponent->SetRelativeRotation(Transform.GetRotation(), bSweep, nullptr, bTeleport ? ETeleportType::TeleportPhysics : ETeleportType::ResetPhysics)
50   Если (bUseScale && StaticData.bIsScaleSupported)
52     Если (bWorldTransform)
54       Вызывает SceneComponent->SetWorldScale3D(Transform.GetScale3D())
56     Иначе
58       Вызывает SceneComponent->SetRelativeScale3D(Transform.GetScale3D())
```

<a id="sym-74439"></a>

## FLiveLinkTransformControllerData::CheckForError

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkTransformController.cpp, строка 64 · function

```
void FLiveLinkTransformControllerData::CheckForError(FName OwnerName,USceneComponent * SceneComponent) const
```

AST · строки 64–84

```
66 Если (SceneComponent == nullptr)
68   Вызывает UE_LOGF(LogLiveLinkComponents, Warning, "The component to control is invalid for '%ls'.", *OwnerName.ToString())
69   Ветка препроцессора — #if WITH_EDITOR
70     Объявляет — FNotificationInfo NotificationInfo(LOCTEXT("InvalidComponent", "The component to control is invalid."));
71     Записывает в NotificationInfo.ExpireDuration значение 2.0f
72     Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
75 Иначе
75   Если (SceneComponent->Mobility != EComponentMobility::Movable)
77     Вызывает UE_LOGF(LogLiveLinkComponents, Warning, "The component '%ls' has an invalid mobility.", *OwnerName.ToString())
78     Ветка препроцессора — #if WITH_EDITOR
79       Объявляет — FNotificationInfo NotificationInfo(FText::Format(LOCTEXT("InvalidMobility", "'{0}' has an invalid mobility"), FText::FromName(OwnerName)));
80       Записывает в NotificationInfo.ExpireDuration значение 2.0f
81       Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
```

<a id="sym-74440"></a>

## ULiveLinkTransformController::OnEvaluateRegistered

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkTransformController.cpp, строка 87 · function

```
void ULiveLinkTransformController::OnEvaluateRegistered()
```

AST · строки 87–91

```
89 Объявляет — AActor* OuterActor = GetOuterActor();
90 Вызывает TransformData.CheckForError(OuterActor ? OuterActor->GetFName() : NAME_None, Cast<USceneComponent>(GetAttachedComponent()))
```

<a id="sym-74441"></a>

## ULiveLinkTransformController::Tick

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkTransformController.cpp, строка 93 · function

```
void ULiveLinkTransformController::Tick(float DeltaTime,const FLiveLinkSubjectFrameData & SubjectData)
```

AST · строки 93–106

```
95 Объявляет — const FLiveLinkTransformStaticData* StaticData = SubjectData.StaticData.Cast<FLiveLinkTransformStaticData>();
96 Объявляет — const FLiveLinkTransformFrameData* FrameData = SubjectData.FrameData.Cast<FLiveLinkTransformFrameData>();
98 Если (StaticData && FrameData)
100   Если (USceneComponent* SceneComponent = Cast<USceneComponent>(GetAttachedComponent()))
102     Записывает в CombinedTransform значение OffsetTransform * FrameData->Transform
103     Вызывает TransformData.ApplyTransform(SceneComponent, CombinedTransform, *StaticData)
```

<a id="sym-74442"></a>

## ULiveLinkTransformController::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkTransformController.cpp, строка 108 · function

```
bool ULiveLinkTransformController::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

AST · строки 108–111

```
110 Возвращает RoleToSupport == ULiveLinkTransformRole::StaticClass()
```

<a id="sym-74443"></a>

## ULiveLinkTransformController::GetDesiredComponentClass

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkTransformController.cpp, строка 113 · function

```
TSubclassOf<UActorComponent> ULiveLinkTransformController::GetDesiredComponentClass() const
```

Возвращает результат USceneComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает USceneComponent::StaticClass()
```

<a id="sym-74444"></a>

## ULiveLinkTransformController::SetAttachedComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkTransformController.cpp, строка 118 · function

```
void ULiveLinkTransformController::SetAttachedComponent(UActorComponent * ActorComponent)
```

AST · строки 118–124

```
120 Вызывает Super::SetAttachedComponent(ActorComponent)
122 Объявляет — AActor* OuterActor = GetOuterActor();
123 Вызывает TransformData.CheckForError(OuterActor ? OuterActor->GetFName() : NAME_None, Cast<USceneComponent>(GetAttachedComponent()))
```

<a id="sym-74445"></a>

## ULiveLinkTransformController::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/Controllers/LiveLinkTransformController.cpp, строка 126 · function

```
void ULiveLinkTransformController::PostLoad()
```

AST · строки 126–155

```
128 Вызывает Super::PostLoad()
130 Ветка препроцессора — #if WITH_EDITOR
131   Объявляет — const int32 Version = GetLinkerCustomVersion(FEnterpriseObjectVersion::GUID);
132   Если (Version < FEnterpriseObjectVersion::LiveLinkControllerSplitPerRole)
134     Объявляет — AActor* MyActor = GetOuterActor();
135     Если (MyActor)
138       Вызывает MyActor->ConditionalPostLoad()
140       Объявляет — ULiveLinkComponentController* LiveLinkComponent = Cast<ULiveLinkComponentController>(MyActor->GetComponentByClass(ULiveLinkComponentController::StaticClass()));
141       Если (LiveLinkComponent)
143         Вызывает LiveLinkComponent->ConditionalPostLoad()
146         Если (LiveLinkComponent->SubjectRepresentation.Role == ULiveLinkTransformRole::StaticClass())
148           Записывает в ComponentPicker значение ComponentToControl_DEPRECATED
```

<a id="sym-74446"></a>

## ULiveLinkComponentController::ULiveLinkComponentController

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 38 · function

```
ULiveLinkComponentController::ULiveLinkComponentController()
```

AST · строки 38–50

```
39 Инициализирует — : bUpdateInEditor(true) , bIsDirty(false)
42 Записывает в PrimaryComponentTick.bCanEverTick значение true
43 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
44 Записывает в PrimaryComponentTick.TickGroup значение ETickingGroup::TG_PrePhysics
45 Записывает в bTickInEditor значение true
47 Ветка препроцессора — #if WITH_EDITOR
48   Вызывает FEditorDelegates::EndPIE.AddUObject(this, &ULiveLinkComponentController::OnEndPIE)
```

<a id="sym-74447"></a>

## ULiveLinkComponentController::~ULiveLinkComponentController

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 53 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ULiveLinkComponentController::~ULiveLinkComponentController()
```

AST · строки 53–58

```
55 Ветка препроцессора — #if WITH_EDITOR
56   Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
```

<a id="sym-74448"></a>

## ULiveLinkComponentController::OnSubjectRoleChanged

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 61 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void ULiveLinkComponentController::OnSubjectRoleChanged()
```

AST · строки 61–92

```
64 Вызывает CleanupControllersInMap()
66 Если (SubjectRepresentation.Role == nullptr)
68   Вызывает ControllerMap.Empty()
70 Иначе
72   Объявляет — TArray<TSubclassOf<ULiveLinkRole>> SelectedRoleHierarchy = GetSelectedRoleHierarchyClasses(SubjectRepresentation.Role);
73   Вызывает ControllerMap.Empty(SelectedRoleHierarchy.Num())
74   Перебор — for (const TSubclassOf<ULiveLinkRole>& RoleClass : SelectedRoleHierarchy)
76     Если (RoleClass)
79       Вызывает ControllerMap.FindOrAdd(RoleClass)
81       Объявляет — TSubclassOf<ULiveLinkControllerBase> SelectedControllerClass = GetControllerClassForRoleClass(RoleClass);
82       Вызывает SetControllerClassForRole(RoleClass, SelectedControllerClass)
87 Если (OnControllerMapUpdatedDelegate.IsBound())
89   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
90   Вызывает OnControllerMapUpdatedDelegate.Broadcast()
```

<a id="sym-74449"></a>

## ULiveLinkComponentController::SetSubjectRepresentation

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 94 · function

```
void ULiveLinkComponentController::SetSubjectRepresentation(FLiveLinkSubjectRepresentation InSubjectRepresentation)
```

AST · строки 94–102

```
96 Записывает в SubjectRepresentation значение InSubjectRepresentation
98 Если (IsControllerMapOutdated())
100   Вызывает OnSubjectRoleChanged()
```

<a id="sym-74450"></a>

## ULiveLinkComponentController::SetControllerClassForRole

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 104 · function

```
void ULiveLinkComponentController::SetControllerClassForRole(TSubclassOf<ULiveLinkRole> RoleClass,TSubclassOf<ULiveLinkControllerBase> DesiredControllerClass)
```

AST · строки 104–136

```
106 Если (ControllerMap.Contains(RoleClass))
108   Объявляет — TObjectPtr<ULiveLinkControllerBase>& CurrentController = ControllerMap.FindOrAdd(RoleClass);
109   Если (CurrentController == nullptr || CurrentController->GetClass() != DesiredControllerClass)
112     Если (CurrentController)
114       Вызывает CurrentController->Cleanup()
117     Если (DesiredControllerClass != nullptr)
119       Объявляет — const EObjectFlags ControllerObjectFlags = GetMaskedFlags(RF_Public | RF_Transactional | RF_ArchetypeObject);
120       Записывает в CurrentController значение NewObject<ULiveLinkControllerBase>(this, DesiredControllerClass, NAME_None, ControllerObjectFlags)
121       Вызывает InitializeController(CurrentController)
123       Ветка препроцессора — #if WITH_EDITOR
124         Вызывает CurrentController->InitializeInEditor()
127     Иначе
129       Записывает в CurrentController значение nullptr
135 Записывает в bIsDirty значение true
```

<a id="sym-74451"></a>

## ULiveLinkComponentController::OnRegister

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 138 · function

```
void ULiveLinkComponentController::OnRegister()
```

AST · строки 138–150

```
140 Вызывает Super::OnRegister()
142 Записывает в bIsDirty значение true
144 Объявляет — ILiveLinkComponentsModule& LiveLinkComponentsModule = FModuleManager::GetModuleChecked<ILiveLinkComponentsModule>(TEXT("LiveLinkComponents"));
146 Если (LiveLinkComponentsModule.OnLiveLinkComponentRegistered().IsBound())
148   Вызывает LiveLinkComponentsModule.OnLiveLinkComponentRegistered().Broadcast(this)
```

<a id="sym-74452"></a>

## ULiveLinkComponentController::OnEndPIE

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 153 · function

```
void ULiveLinkComponentController::OnEndPIE(bool bIsSimulating)
```

AST · строки 153–161

```
155 Объявляет — const UWorld* const World = GetWorld();
156 Если (World && World->WorldType == EWorldType::PIE)
159   Вызывает CleanupControllersInMap()
```

<a id="sym-74453"></a>

## ULiveLinkComponentController::DestroyComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 164 · function

```
void ULiveLinkComponentController::DestroyComponent(bool bPromoteChildren)
```

AST · строки 164–170

```
167 Вызывает CleanupControllersInMap()
169 Вызывает Super::DestroyComponent(bPromoteChildren)
```

<a id="sym-74454"></a>

## ULiveLinkComponentController::TickComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 172 · function

```
void ULiveLinkComponentController::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 172–248

```
174 Объявляет — UWorld* OwningWorld = GetWorld();
178 Если (OwningWorld && OwningWorld->WorldType == EWorldType::EditorPreview && bUpdateInPreviewEditor == false)
180   Завершает вызов без значения
184 Если (bIsDirty || !bIsSpawnableCache.IsSet())
186   Объявляет — static const FName SequencerActorTag(TEXT("SequencerActor"));
187   Объявляет — AActor* OwningActor = GetOwner();
189   Записывает в bIsSpawnableCache значение OwningActor && OwningActor->ActorHasTag(SequencerActorTag)
191   Если (*bIsSpawnableCache && bDisableEvaluateLiveLinkWhenSpawnable)
193     Записывает в bEvaluateLiveLink значение false
197 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
199 Если (OwningWorld && OwningWorld->WorldType == EWorldType::PIE)
201   Объявляет — const bool bUpdateImmediatelyInPIE = GetDefault<ULiveLinkComponentSettings>()->bUpdateSubjectsImmediatelyInPIE;
202   Если (bUpdateImmediatelyInPIE && LiveLinkClient.HasPendingSubjectFrames())
204     Вызывает LiveLinkClient.ForceTick()
209 Объявляет — FLiveLinkSubjectFrameData SubjectData;
212 Объявляет — const bool bCanEvaluate = bEvaluateLiveLink && CVarEnableLiveLinkEvaluation.GetValueOnGameThread();
213 Объявляет — const bool bHasValidData = bCanEvaluate ? LiveLinkClient.EvaluateFrame_AnyThread(SubjectRepresentation.Subject, SubjectRepresentation.Role, SubjectData) : false;
216 Перебор — for (auto& ControllerEntry : ControllerMap)
218   Объявляет — ULiveLinkControllerBase* Controller = ControllerEntry.Value;
219   Если (Controller)
221     Если (bIsDirty)
223       Вызывает Controller->SetSelectedSubject(SubjectRepresentation)
224       Вызывает Controller->OnEvaluateRegistered()
227     Если (bHasValidData)
229       Вызывает Controller->Tick(DeltaTime, SubjectData)
234 Если (OnLiveLinkUpdated.IsBound())
236   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
237   Вызывает OnLiveLinkUpdated.Broadcast(DeltaTime)
240 Если (bHasValidData && OnLiveLinkControllersTicked().IsBound())
242   Вызывает OnLiveLinkControllersTicked().Broadcast(this, SubjectData)
245 Записывает в bIsDirty значение false
247 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-74455"></a>

## ULiveLinkComponentController::Serialize

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 251 · function

```
void ULiveLinkComponentController::Serialize(FArchive & Ar)
```

AST · строки 251–266

```
253 Вызывает Super::Serialize(Ar)
255 Ветка препроцессора — #if WITH_EDITOR
256   Вызывает Ar.UsingCustomVersion(FEnterpriseObjectVersion::GUID)
258   Если (Ar.IsLoading())
260     Если (Ar.CustomVer(FEnterpriseObjectVersion::GUID) < FEnterpriseObjectVersion::LiveLinkControllerSplitPerRole)
262       Вызывает ConvertOldControllerSystem()
```

<a id="sym-74456"></a>

## ULiveLinkComponentController::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 268 · function

```
void ULiveLinkComponentController::PostLoad()
```

AST с фрагментами · строки 268–295

```
270 Вызывает Super::PostLoad()
272 Если (HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
274   Завершает вызов без значения
277 Ветка препроцессора — #if WITH_EDITOR
278   Объявляет — const int32 Version = GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID);
279   Если (Version < FUE5MainStreamObjectVersion::LiveLinkComponentPickerPerController)
281     Перебор — for (auto& ControllerEntry : ControllerMap)
283       Объявляет — ULiveLinkControllerBase* Controller = ControllerEntry.Value;
284       Если (Controller)
286         Вызывает Controller->ConditionalPostLoad()
287         Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS UActorComponent* OldAttachedComponent = ComponentToControl_DEPRECATED.GetComponent(GetOwner());
289         Вызывает Controller->SetAttachedComponent(OldAttachedComponent)
290         Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-74457"></a>

## ULiveLinkComponentController::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 299 · function

```
void ULiveLinkComponentController::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 299–308

```
301 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
302 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ULiveLinkComponentController, bUpdateInEditor))
304   Записывает в bTickInEditor значение bUpdateInEditor
307 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-74458"></a>

## ULiveLinkComponentController::ConvertOldControllerSystem

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 310 · function

```
void ULiveLinkComponentController::ConvertOldControllerSystem()
```

AST · строки 310–338

```
312 Если (Controller_DEPRECATED)
314   Объявляет — TArray<TSubclassOf<ULiveLinkRole>> SelectedRoleHierarchy = GetSelectedRoleHierarchyClasses(SubjectRepresentation.Role);
315   Вызывает ControllerMap.Empty(SelectedRoleHierarchy.Num())
316   Перебор — for (const TSubclassOf<ULiveLinkRole>& RoleClass : SelectedRoleHierarchy)
318     Если (RoleClass)
320       Вызывает ControllerMap.FindOrAdd(RoleClass)
323       Если (RoleClass == SubjectRepresentation.Role)
325         Записывает в ControllerMap[RoleClass] значение Controller_DEPRECATED
327       Иначе
330         Объявляет — TSubclassOf<ULiveLinkControllerBase> SelectedControllerClass = GetControllerClassForRoleClass(RoleClass);
331         Вызывает SetControllerClassForRole(RoleClass, SelectedControllerClass)
337 Записывает в Controller_DEPRECATED значение nullptr
```

<a id="sym-74459"></a>

## ULiveLinkComponentController::IsControllerMapOutdated

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 342 · function

```
bool ULiveLinkComponentController::IsControllerMapOutdated() const
```

AST · строки 342–365

```
344 Объявляет — TArray<TSubclassOf<ULiveLinkRole>> SelectedRoleHierarchy = GetSelectedRoleHierarchyClasses(SubjectRepresentation.Role);
347 Если (ControllerMap.Num() != SelectedRoleHierarchy.Num())
349   Возвращает true
353 Перебор — for (const TSubclassOf<ULiveLinkRole>& RoleClass : SelectedRoleHierarchy)
355   Объявляет — TObjectPtr<ULiveLinkControllerBase> const* FoundController = ControllerMap.Find(RoleClass);
358   Если (FoundController == nullptr)
360     Возвращает true
364 Возвращает false
```

<a id="sym-74460"></a>

## ULiveLinkComponentController::GetSelectedRoleHierarchyClasses

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 367 · function

```
TArray<TSubclassOf<ULiveLinkRole>> ULiveLinkComponentController::GetSelectedRoleHierarchyClasses(const TSubclassOf<ULiveLinkRole> InCurrentRoleClass) const
```

AST · строки 367–386

```
369 Объявляет — TArray<TSubclassOf<ULiveLinkRole>> ClassHierarchy;
371 Если (InCurrentRoleClass)
373   Цикл — for (TObjectIterator<UClass> It; It; ++It)
375     Если (!It->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
377       Если (InCurrentRoleClass->IsChildOf(*It))
379         Вызывает ClassHierarchy.AddUnique(*It)
385 Возвращает ClassHierarchy
```

<a id="sym-74461"></a>

## ULiveLinkComponentController::GetControllerClassForRoleClass

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 388 · function

```
TSubclassOf<ULiveLinkControllerBase> ULiveLinkComponentController::GetControllerClassForRoleClass(const TSubclassOf<ULiveLinkRole> RoleClass) const
```

AST · строки 388–407

```
391 Объявляет — TSubclassOf<ULiveLinkControllerBase> SelectedControllerClass = nullptr;
392 Объявляет — const TSubclassOf<ULiveLinkControllerBase>* ControllerClass = GetDefault<ULiveLinkComponentSettings>()->DefaultControllerForRole.Find(RoleClass);
393 Если (ControllerClass == nullptr || ControllerClass->Get() == nullptr)
395   Объявляет — TArray<TSubclassOf<ULiveLinkControllerBase>> NewControllerClasses = ULiveLinkControllerBase::GetControllersForRole(RoleClass);
396   Если (NewControllerClasses.Num() > 0)
398     Записывает в SelectedControllerClass значение NewControllerClasses[0]
401 Иначе
403   Записывает в SelectedControllerClass значение *ControllerClass
406 Возвращает SelectedControllerClass
```

<a id="sym-74462"></a>

## ULiveLinkComponentController::CleanupControllersInMap

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 409 · function

```
void ULiveLinkComponentController::CleanupControllersInMap()
```

AST · строки 409–419

```
412 Перебор — for (auto& ControllerPair : ControllerMap)
414   Если (ControllerPair.Value)
416     Вызывает ControllerPair.Value->Cleanup()
```

<a id="sym-74463"></a>

## ULiveLinkComponentController::InitializeController

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 421 · function

```
void ULiveLinkComponentController::InitializeController(ULiveLinkControllerBase * InController)
```

AST · строки 421–456

```
423 Ветка препроцессора — #if WITH_EDITOR
426   Если (AActor* OuterActor = GetOwner())
428     Объявляет — TInlineComponentArray<UActorComponent*> ActorComponents;
429     Вызывает OuterActor->GetComponents(InController->GetDesiredComponentClass(), ActorComponents)
431     Если (ActorComponents.Num() == 0)
433       Вызывает UE_LOGF(LogLiveLinkComponents, Warning, "The desired component class for %ls is %ls, but %ls does not have a component of that type.", *InController->GetName(), *InController->GetDesiredComponentClass()->GetName(), *OuterActor->GetActorLabel(false))
436     Объявляет — bool bFoundValidComponent = false;
439     Перебор — for (UActorComponent* ActorComponent : ActorComponents)
442       Если (FComponentEditorUtils::CanEditComponentInstance(ActorComponent, Cast<USceneComponent>(ActorComponent), false))
444         Вызывает InController->SetAttachedComponent(ActorComponent)
445         Записывает в bFoundValidComponent значение true
446         Выходит из ближайшего цикла или switch — break;
450     Если (!bFoundValidComponent)
452       Вызывает UE_LOGF(LogLiveLinkComponents, Verbose, "%ls has no editable components of type %ls.", *OuterActor->GetActorLabel(false), *InController->GetDesiredComponentClass()->GetName())
```

<a id="sym-74464"></a>

## ULiveLinkComponentController::GetControlledComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 458 · function

```
UActorComponent * ULiveLinkComponentController::GetControlledComponent(TSubclassOf<ULiveLinkRole> InRoleClass) const
```

AST · строки 458–468

```
460 Если (const TObjectPtr<ULiveLinkControllerBase>* ControllerPtr = ControllerMap.Find(InRoleClass))
462   Если (const TObjectPtr<ULiveLinkControllerBase> Controller = *ControllerPtr)
464     Возвращает Controller->GetAttachedComponent()
467 Возвращает nullptr
```

<a id="sym-74465"></a>

## ULiveLinkComponentController::SetControlledComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentController.cpp, строка 470 · function

```
void ULiveLinkComponentController::SetControlledComponent(TSubclassOf<ULiveLinkRole> InRoleClass,UActorComponent * InComponent)
```

AST · строки 470–479

```
472 Если (TObjectPtr<ULiveLinkControllerBase>* ControllerPtr = ControllerMap.Find(InRoleClass))
474   Если (TObjectPtr<ULiveLinkControllerBase> Controller = *ControllerPtr)
476     Вызывает Controller->SetAttachedComponent(InComponent)
```

<a id="sym-74466"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkComponents)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-74467"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FLiveLinkComponentsModule,LiveLinkComponents)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-74468"></a>

## FLiveLinkComponentsModule::OnLiveLinkComponentRegistered

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentModule.h, строка 10 · function

```
FLiveLinkComponentRegistered & FLiveLinkComponentsModule::OnLiveLinkComponentRegistered()
```

Границы Ctags · строки 10–10

```
10 Возвращает OnLiveLinkComponentRegisteredDelegate
```

<a id="sym-74469"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkComponentPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkComponents,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-74470"></a>

## ULiveLinkControllerBase::SetAttachedComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkControllerBase.cpp, строка 14 · function

```
void ULiveLinkControllerBase::SetAttachedComponent(UActorComponent * ActorComponent)
```

AST · строки 14–22

```
16 Ветка препроцессора — #if WITH_EDITOR
17   Если (GetAttachedComponent() != ActorComponent)
19     Записывает в ComponentPicker значение FComponentEditorUtils::MakeComponentReference(GetOuterActor(), ActorComponent)
```

<a id="sym-74471"></a>

## ULiveLinkControllerBase::SetSelectedSubject

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkControllerBase.cpp, строка 24 · function

```
void ULiveLinkControllerBase::SetSelectedSubject(FLiveLinkSubjectRepresentation LiveLinkSubject)
```

Выполняет присваивание SelectedSubject из LiveLinkSubject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 24–27

```
26 Записывает в SelectedSubject значение LiveLinkSubject
```

<a id="sym-74472"></a>

## ULiveLinkControllerBase::GetOuterActor

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkControllerBase.cpp, строка 29 · function

```
AActor * ULiveLinkControllerBase::GetOuterActor() const
```

AST · строки 29–44

```
31 Цикл — for (UObject* Outer = GetOuter(); Outer != nullptr; Outer = Outer->GetOuter())
33   Если (AActor* Actor = Cast<AActor>(Outer))
35     Возвращает Actor
37   Если (UActorComponent* Component = Cast<UActorComponent>(Outer))
39     Возвращает Component->GetOwner()
43 Возвращает nullptr
```

<a id="sym-74473"></a>

## ULiveLinkControllerBase::GetControllerForRole

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkControllerBase.cpp, строка 46 · function

```
TSubclassOf<ULiveLinkControllerBase> ULiveLinkControllerBase::GetControllerForRole(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

AST · строки 46–55

```
48 Объявляет — TArray<TSubclassOf<ULiveLinkControllerBase>> Controllers = GetControllersForRole(RoleToSupport);
49 Если (Controllers.Num() > 0)
51   Возвращает Controllers[0]
54 Возвращает TSubclassOf<ULiveLinkControllerBase>()
```

<a id="sym-74474"></a>

## ULiveLinkControllerBase::GetControllersForRole

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkControllerBase.cpp, строка 57 · function

```
TArray<TSubclassOf<ULiveLinkControllerBase>> ULiveLinkControllerBase::GetControllersForRole(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

AST · строки 57–73

```
59 Объявляет — TArray<TSubclassOf<ULiveLinkControllerBase>> Controllers;
61 Цикл — for (TObjectIterator<UClass> Itt; Itt; ++Itt)
63   Если (Itt->IsChildOf(ULiveLinkControllerBase::StaticClass()) && !Itt->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated))
65     Если (Itt->GetDefaultObject<ULiveLinkControllerBase>()->IsRoleSupported(RoleToSupport))
67       Вызывает Controllers.Add(TSubclassOf<ULiveLinkControllerBase>(*Itt))
72 Возвращает MoveTemp(Controllers)
```

<a id="sym-74475"></a>

## ULiveLinkControllerBase::GetAttachedComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkControllerBase.cpp, строка 75 · function

```
UActorComponent * ULiveLinkControllerBase::GetAttachedComponent() const
```

AST · строки 75–78

```
77 Возвращает ComponentPicker.GetComponent(GetOuterActor())
```

<a id="sym-74476"></a>

## ULiveLinkControllerBase::OnComponentToControlChanged

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkControllerBase.cpp, строка 80 · function

```
void ULiveLinkControllerBase::OnComponentToControlChanged()
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-74477"></a>

## ULiveLinkControllerBase::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Private/LiveLinkControllerBase.cpp, строка 84 · function

```
void ULiveLinkControllerBase::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает Super::PostLoad()
```

<a id="sym-74478"></a>

## ULiveLinkCharacterController::Tick

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkCharacterController.h, строка 19 · prototype

```
UE_API void ULiveLinkCharacterController::Tick(float DeltaTime,const FLiveLinkSubjectFrameData & SubjectData)
```

[Разбор связанной реализации](symbols-0075.md#sym-74433)

Комментарий исходника

```
~Begin ULiveLinkControllerBase interface
```

<a id="sym-74479"></a>

## ULiveLinkCharacterController::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkCharacterController.h, строка 20 · prototype

```
UE_API bool ULiveLinkCharacterController::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

[Разбор связанной реализации](symbols-0075.md#sym-74432)

<a id="sym-74480"></a>

## ULiveLinkLightController::Tick

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkLightController.h, строка 32 · prototype

```
UE_API void ULiveLinkLightController::Tick(float DeltaTime,const FLiveLinkSubjectFrameData & SubjectData)
```

[Разбор связанной реализации](symbols-0075.md#sym-74434)

Комментарий исходника

```
~ Begin ULiveLinkControllerBase interface
```

<a id="sym-74481"></a>

## ULiveLinkLightController::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkLightController.h, строка 33 · prototype

```
UE_API bool ULiveLinkLightController::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

[Разбор связанной реализации](symbols-0075.md#sym-74435)

<a id="sym-74482"></a>

## ULiveLinkLightController::GetDesiredComponentClass

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkLightController.h, строка 34 · prototype

```
UE_API TSubclassOf<UActorComponent> ULiveLinkLightController::GetDesiredComponentClass() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74436)

<a id="sym-74483"></a>

## ULiveLinkLightController::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkLightController.h, строка 38 · prototype

```
UE_API void ULiveLinkLightController::PostLoad()
```

[Разбор связанной реализации](symbols-0075.md#sym-74437)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-74484"></a>

## FLiveLinkTransformControllerData::ApplyTransform

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkTransformController.h, строка 53 · prototype

```
UE_API void FLiveLinkTransformControllerData::ApplyTransform(USceneComponent * SceneComponent,const FTransform & Transform,const FLiveLinkTransformStaticData & StaticData) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74438)

<a id="sym-74485"></a>

## FLiveLinkTransformControllerData::CheckForError

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkTransformController.h, строка 54 · prototype

```
UE_API void FLiveLinkTransformControllerData::CheckForError(FName OwnerName,USceneComponent * SceneComponent) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74439)

<a id="sym-74486"></a>

## ULiveLinkTransformController::OnEvaluateRegistered

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkTransformController.h, строка 86 · prototype

```
UE_API void ULiveLinkTransformController::OnEvaluateRegistered()
```

[Разбор связанной реализации](symbols-0075.md#sym-74440)

Комментарий исходника

```
~Begin ULiveLinkControllerBase interface
```

<a id="sym-74487"></a>

## ULiveLinkTransformController::Tick

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkTransformController.h, строка 87 · prototype

```
UE_API void ULiveLinkTransformController::Tick(float DeltaTime,const FLiveLinkSubjectFrameData & SubjectData)
```

[Разбор связанной реализации](symbols-0075.md#sym-74441)

<a id="sym-74488"></a>

## ULiveLinkTransformController::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkTransformController.h, строка 88 · prototype

```
UE_API bool ULiveLinkTransformController::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

[Разбор связанной реализации](symbols-0075.md#sym-74442)

<a id="sym-74489"></a>

## ULiveLinkTransformController::GetDesiredComponentClass

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkTransformController.h, строка 89 · prototype

```
UE_API TSubclassOf<UActorComponent> ULiveLinkTransformController::GetDesiredComponentClass() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74443)

<a id="sym-74490"></a>

## ULiveLinkTransformController::SetAttachedComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkTransformController.h, строка 90 · prototype

```
UE_API void ULiveLinkTransformController::SetAttachedComponent(UActorComponent * ActorComponent)
```

[Разбор связанной реализации](symbols-0075.md#sym-74444)

<a id="sym-74491"></a>

## ULiveLinkTransformController::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/Controllers/LiveLinkTransformController.h, строка 94 · prototype

```
UE_API void ULiveLinkTransformController::PostLoad()
```

[Разбор связанной реализации](symbols-0075.md#sym-74445)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-74492"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/ILiveLinkComponentModule.h, строка 11 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FLiveLinkComponentRegistered,ULiveLinkComponentController *)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FLiveLinkComponentRegistered,ULiveLinkComponentController *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-74493"></a>

## ILiveLinkComponentsModule::OnLiveLinkComponentRegistered

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/ILiveLinkComponentModule.h, строка 19 · prototype

```
FLiveLinkComponentRegistered & ILiveLinkComponentsModule::OnLiveLinkComponentRegistered()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-74494"></a>

## ILiveLinkComponentsModule::~ILiveLinkComponentsModule

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/ILiveLinkComponentModule.h, строка 23 · prototype

```
ILiveLinkComponentsModule::~ILiveLinkComponentsModule()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-74495"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FLiveLinkTickDelegate,float,DeltaTime)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FLiveLinkTickDelegate,float,DeltaTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-74496"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnControllerMapUpdatedDelegate)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControllerMapUpdatedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-74497"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 17 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FLiveLinkControllersTicked,const ULiveLinkComponentController * const,const FLiveLinkSubjectFrameData &)
```

Явное объявление · строки 17–17

```
Объявляет многоадресный делегат. Аргументы объявления — (FLiveLinkControllersTicked,const ULiveLinkComponentController * const,const FLiveLinkSubjectFrameData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-74498"></a>

## ULiveLinkComponentController::ULiveLinkComponentController

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 27 · prototype

```
UE_API ULiveLinkComponentController::ULiveLinkComponentController()
```

[Разбор связанной реализации](symbols-0075.md#sym-74446)

<a id="sym-74499"></a>

## ULiveLinkComponentController::~ULiveLinkComponentController

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 28 · prototype

```
UE_API ULiveLinkComponentController::~ULiveLinkComponentController()
```

[Разбор связанной реализации](symbols-0075.md#sym-74447)

<a id="sym-74500"></a>

## ULiveLinkComponentController::SetControllerClassForRole

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 82 · prototype

```
UE_API void ULiveLinkComponentController::SetControllerClassForRole(TSubclassOf<ULiveLinkRole> RoleClass,TSubclassOf<ULiveLinkControllerBase> DesiredControllerClass)
```

[Разбор связанной реализации](symbols-0075.md#sym-74450)

Комментарий исходника

```
Creates an instance of the desired controller class for a specified Role class
```

<a id="sym-74501"></a>

## ULiveLinkComponentController::GetSubjectRepresentation

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 86 · function

```
FLiveLinkSubjectRepresentation ULiveLinkComponentController::GetSubjectRepresentation() const
```

AST · строки 86–86

```
86 Возвращает SubjectRepresentation
```

<a id="sym-74502"></a>

## ULiveLinkComponentController::SetSubjectRepresentation

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 90 · prototype

```
UE_API void ULiveLinkComponentController::SetSubjectRepresentation(FLiveLinkSubjectRepresentation InSubjectRepresentation)
```

[Разбор связанной реализации](symbols-0075.md#sym-74449)

Комментарий исходника

```
Set Representation of Subject that is used in the controller and update the controller map
```

<a id="sym-74503"></a>

## ULiveLinkComponentController::IsControllerMapOutdated

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 93 · prototype

```
UE_API bool ULiveLinkComponentController::IsControllerMapOutdated() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74459)

Комментарий исходника

```
Returns true if ControllerMap needs to be updated for the current Role. Useful for customization or C++ modification to the Role
```

<a id="sym-74504"></a>

## ULiveLinkComponentController::OnSubjectRoleChanged

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 96 · prototype

```
UE_API void ULiveLinkComponentController::OnSubjectRoleChanged()
```

[Разбор связанной реализации](symbols-0075.md#sym-74448)

Комментарий исходника

```
Used to notify that the subject role has changed. Mainly from Customization or C++ modification to the subject's Role
```

<a id="sym-74505"></a>

## ULiveLinkComponentController::GetControlledComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 100 · prototype

```
UE_API UActorComponent * ULiveLinkComponentController::GetControlledComponent(TSubclassOf<ULiveLinkRole> InRoleClass) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74464)

Комментарий исходника

```
Returns the component controlled by the LiveLink controller of the input Role. Returns null if there is no controller for that Role
```

<a id="sym-74506"></a>

## ULiveLinkComponentController::SetControlledComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 104 · prototype

```
UE_API void ULiveLinkComponentController::SetControlledComponent(TSubclassOf<ULiveLinkRole> InRoleClass,UActorComponent * InComponent)
```

[Разбор связанной реализации](symbols-0075.md#sym-74465)

Комментарий исходника

```
Set the component to control for the LiveLink controller of the input Role
```

<a id="sym-74507"></a>

## ULiveLinkComponentController::OnLiveLinkControllersTicked

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 107 · function

```
FLiveLinkControllersTicked & ULiveLinkComponentController::OnLiveLinkControllersTicked()
```

Границы Ctags · строки 107–107

```
107 Возвращает LiveLinkControllersTickedDelegate
```

<a id="sym-74508"></a>

## ULiveLinkComponentController::OnEndPIE

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 111 · prototype

```
UE_API void ULiveLinkComponentController::OnEndPIE(bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0075.md#sym-74452)

Комментарий исходника

```
Used to cleanup controllers when exiting PIE
```

<a id="sym-74509"></a>

## ULiveLinkComponentController::OnRegister

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 115 · prototype

```
UE_API void ULiveLinkComponentController::OnRegister()
```

[Разбор связанной реализации](symbols-0075.md#sym-74451)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-74510"></a>

## ULiveLinkComponentController::DestroyComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 116 · prototype

```
UE_API void ULiveLinkComponentController::DestroyComponent(bool bPromoteChildren=false)
```

[Разбор связанной реализации](symbols-0075.md#sym-74453)

<a id="sym-74511"></a>

## ULiveLinkComponentController::TickComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 117 · prototype

```
UE_API void ULiveLinkComponentController::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0075.md#sym-74454)

<a id="sym-74512"></a>

## ULiveLinkComponentController::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 121 · prototype

```
UE_API void ULiveLinkComponentController::PostLoad()
```

[Разбор связанной реализации](symbols-0075.md#sym-74456)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-74513"></a>

## ULiveLinkComponentController::Serialize

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 122 · prototype

```
UE_API void ULiveLinkComponentController::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0075.md#sym-74455)

<a id="sym-74514"></a>

## ULiveLinkComponentController::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 124 · prototype

```
UE_API void ULiveLinkComponentController::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0075.md#sym-74457)

<a id="sym-74515"></a>

## ULiveLinkComponentController::GetSelectedRoleHierarchyClasses

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 131 · prototype

```
UE_API TArray<TSubclassOf<ULiveLinkRole>> ULiveLinkComponentController::GetSelectedRoleHierarchyClasses(const TSubclassOf<ULiveLinkRole> InCurrentRoleClass) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74460)

Комментарий исходника

```
Returns an array representing the class hierarchy of the given class
```

<a id="sym-74516"></a>

## ULiveLinkComponentController::GetControllerClassForRoleClass

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 132 · prototype

```
UE_API TSubclassOf<ULiveLinkControllerBase> ULiveLinkComponentController::GetControllerClassForRoleClass(const TSubclassOf<ULiveLinkRole> RoleClass) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74461)

<a id="sym-74517"></a>

## ULiveLinkComponentController::CleanupControllersInMap

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 135 · prototype

```
UE_API void ULiveLinkComponentController::CleanupControllersInMap()
```

[Разбор связанной реализации](symbols-0075.md#sym-74462)

Комментарий исходника

```
Loops through the controller map and calls Cleanup() on each entry
```

<a id="sym-74518"></a>

## ULiveLinkComponentController::InitializeController

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 138 · prototype

```
UE_API void ULiveLinkComponentController::InitializeController(ULiveLinkControllerBase * InController)
```

[Разбор связанной реализации](symbols-0075.md#sym-74463)

Комментарий исходника

```
Initializes the component that the newly created input controller should control based on its specified desired component class
```

<a id="sym-74519"></a>

## ULiveLinkComponentController::ConvertOldControllerSystem

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkComponentController.h, строка 142 · prototype

```
UE_API void ULiveLinkComponentController::ConvertOldControllerSystem()
```

[Разбор связанной реализации](symbols-0075.md#sym-74458)

Комментарий исходника

```
Called during loading to convert old data to new scheme.
```

<a id="sym-74520"></a>

## ULiveLinkControllerBase::PostLoad

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 26 · prototype

```
UE_API void ULiveLinkControllerBase::PostLoad()
```

[Разбор связанной реализации](symbols-0075.md#sym-74477)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-74521"></a>

## ULiveLinkControllerBase::OnEvaluateRegistered

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 30 · function

```
void ULiveLinkControllerBase::OnEvaluateRegistered()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-74522"></a>

## ULiveLinkControllerBase::Tick

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 33 · function

```
void ULiveLinkControllerBase::Tick(float DeltaTime,const FLiveLinkSubjectRepresentation & SubjectRepresentation)
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-74523"></a>

## ULiveLinkControllerBase::Tick

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 38 · function

```
void ULiveLinkControllerBase::Tick(float DeltaTime,const FLiveLinkSubjectFrameData & SubjectData)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-74524"></a>

## ULiveLinkControllerBase::IsRoleSupported

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 44 · function

```
bool ULiveLinkControllerBase::IsRoleSupported(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-74525"></a>

## ULiveLinkControllerBase::GetDesiredComponentClass

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 49 · function

```
TSubclassOf<UActorComponent> ULiveLinkControllerBase::GetDesiredComponentClass() const
```

Возвращает результат UActorComponent::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает UActorComponent::StaticClass()
```

<a id="sym-74526"></a>

## ULiveLinkControllerBase::SetAttachedComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 54 · prototype

```
UE_API void ULiveLinkControllerBase::SetAttachedComponent(UActorComponent * ActorComponent)
```

[Разбор связанной реализации](symbols-0075.md#sym-74470)

Комментарий исходника

```
Sets the component this controller is driving
```

<a id="sym-74527"></a>

## ULiveLinkControllerBase::SetSelectedSubject

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 59 · prototype

```
UE_API void ULiveLinkControllerBase::SetSelectedSubject(FLiveLinkSubjectRepresentation LiveLinkSubject)
```

[Разбор связанной реализации](symbols-0075.md#sym-74471)

Комментарий исходника

```
Sets the live link subject from which this controller is receiving data
```

<a id="sym-74528"></a>

## ULiveLinkControllerBase::Cleanup

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 64 · function

```
void ULiveLinkControllerBase::Cleanup()
```

Границы Ctags · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-74529"></a>

## ULiveLinkControllerBase::InitializeInEditor

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 67 · function

```
void ULiveLinkControllerBase::InitializeInEditor()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-74530"></a>

## ULiveLinkControllerBase::GetSelectedSubject

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 71 · function

```
FLiveLinkSubjectRepresentation ULiveLinkControllerBase::GetSelectedSubject()
```

AST · строки 71–71

```
71 Возвращает SelectedSubject
```

<a id="sym-74531"></a>

## ULiveLinkControllerBase::GetAttachedComponent

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 76 · prototype

```
UE_API UActorComponent * ULiveLinkControllerBase::GetAttachedComponent() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74475)

Комментарий исходника

```
Returns the component controlled by this controller
```

<a id="sym-74532"></a>

## ULiveLinkControllerBase::OnComponentToControlChanged

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 81 · prototype

```
UE_API void ULiveLinkControllerBase::OnComponentToControlChanged()
```

[Разбор связанной реализации](symbols-0075.md#sym-74476)

Комментарий исходника

```
Callback to reset the AttachedComponent when the value of the ComponentPicker is changed
```

<a id="sym-74533"></a>

## ULiveLinkControllerBase::GetOuterActor

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 84 · prototype

```
UE_API AActor * ULiveLinkControllerBase::GetOuterActor() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74472)

<a id="sym-74534"></a>

## ULiveLinkControllerBase::GetControllerForRole

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 89 · prototype

```
UE_API TSubclassOf<ULiveLinkControllerBase> ULiveLinkControllerBase::GetControllerForRole(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

[Разбор связанной реализации](symbols-0075.md#sym-74473)

<a id="sym-74535"></a>

## ULiveLinkControllerBase::GetControllersForRole

Plugins/Animation/LiveLink/Source/LiveLinkComponents/Public/LiveLinkControllerBase.h, строка 94 · prototype

```
UE_API TArray<TSubclassOf<ULiveLinkControllerBase>> ULiveLinkControllerBase::GetControllersForRole(const TSubclassOf<ULiveLinkRole> & RoleToSupport)
```

[Разбор связанной реализации](symbols-0075.md#sym-74474)

Комментарий исходника

```
Returns the list of ULiveLinkControllerBase classes that support the given role
```

<a id="sym-74536"></a>

## UAssetDefinition_LiveLinkBlueprintVirtualSubject::GetAssetDisplayName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/AssetDefinition/AssetDefinition_LiveLinkBlueprintVirtualSubject.h, строка 14 · function

```
FText UAssetDefinition_LiveLinkBlueprintVirtualSubject::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_LiveLinkBlueprintVirtualSubject", "Blueprint Virtual Subject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_LiveLinkBlueprintVirtualSubject", "Blueprint Virtual Subject")
```

<a id="sym-74537"></a>

## UAssetDefinition_LiveLinkBlueprintVirtualSubject::GetAssetClass

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/AssetDefinition/AssetDefinition_LiveLinkBlueprintVirtualSubject.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_LiveLinkBlueprintVirtualSubject::GetAssetClass() const
```

Возвращает результат ULiveLinkBlueprintVirtualSubject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает ULiveLinkBlueprintVirtualSubject::StaticClass()
```

<a id="sym-74538"></a>

## UAssetDefinition_LiveLinkBlueprintVirtualSubject::GetAssetCategories

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/AssetDefinition/AssetDefinition_LiveLinkBlueprintVirtualSubject.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_LiveLinkBlueprintVirtualSubject::GetAssetCategories() const
```

AST · строки 16–26

```
18 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath( FAssetCategoryPath(NSLOCTEXT("AssetDefinition", "LiveLinkBlueprintVirtualSubject_AssetCategory", "Virtual Production")), NSLOCTEXT("AssetDefinition", "LiveLinkBlueprintVirtualSubject_CategorySection", "Live Link"), ECategoryMenuType::Section) };
25 Возвращает Categories
```

<a id="sym-74539"></a>

## FLiveLinkBoneAttachmentDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 23 · function

```
TSharedRef<IPropertyTypeCustomization> FLiveLinkBoneAttachmentDetailCustomization::MakeInstance()
```

AST · строки 23–26

```
25 Возвращает MakeShared<FLiveLinkBoneAttachmentDetailCustomization>()
```

<a id="sym-74540"></a>

## FLiveLinkBoneAttachmentDetailCustomization::CustomizeHeader

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 28 · function

```
void FLiveLinkBoneAttachmentDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 28–59

```
30 Записывает в StructPropertyHandle значение InPropertyHandle
31 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
33 Вызывает check(CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty())->Struct == FLiveLinkVirtualSubjectBoneAttachment::StaticStruct())
35 Вызывает HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreatePropertyValueWidget() ] + SHorizontalBox::Slot() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FLiveLinkEditorPrivate::GetStyleSet()->GetBrush("LiveLinkController.WarningIcon")) .ToolTipText_Raw(this, &FLiveLinkBoneAttachmentDetailCustomization::GetWarningTooltip) .Visibility_Raw(this, &FLiveLinkBoneAttachmentDetailCustomization::HandleWarningVisibility) ] ].IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-74541"></a>

## FLiveLinkBoneAttachmentDetailCustomization::CustomizeHeader::__anon8b005e380102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 58 · function

```
FLiveLinkBoneAttachmentDetailCustomization::CustomizeHeader::__anon8b005e380102
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [=]
58 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-74542"></a>

## FLiveLinkBoneAttachmentDetailCustomization::CustomizeChildren

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 61 · function

```
void FLiveLinkBoneAttachmentDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 61–118

```
63 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
64 Объявляет — uint32 NumberOfChild;
66 Объявляет — FName ParentSubjectPropertyName = GET_MEMBER_NAME_CHECKED(FLiveLinkVirtualSubjectBoneAttachment, ParentSubject);
67 Объявляет — FName ParentBonePropertyName = GET_MEMBER_NAME_CHECKED(FLiveLinkVirtualSubjectBoneAttachment, ParentBone);
68 Объявляет — FName ChildSubjectPropertyName = GET_MEMBER_NAME_CHECKED(FLiveLinkVirtualSubjectBoneAttachment, ChildSubject);
69 Объявляет — FName ChildBonePropertyName = GET_MEMBER_NAME_CHECKED(FLiveLinkVirtualSubjectBoneAttachment, ChildBone);
71 Объявляет — TSharedPtr<IPropertyHandle> ParentSubjectHandle = PropertyHandle->GetChildHandle(ParentSubjectPropertyName);
72 Объявляет — TSharedPtr<IPropertyHandle> ParentBoneHandle = PropertyHandle->GetChildHandle(ParentBonePropertyName);
73 Объявляет — TSharedPtr<IPropertyHandle> ChildSubjectHandle = PropertyHandle->GetChildHandle(ChildSubjectPropertyName);
74 Объявляет — TSharedPtr<IPropertyHandle> ChildBoneHandle = PropertyHandle->GetChildHandle(ChildBonePropertyName);
77 Вызывает ParentSubjectHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateLambda([ParentBoneHandle]() { if (ParentBoneHandle) { ParentBoneHandle->ResetToDefault(); } }))
85 Вызывает ChildSubjectHandle->SetOnPropertyResetToDefault(FSimpleDelegate::CreateLambda([ChildBoneHandle]() { if (ChildBoneHandle) { ChildBoneHandle->ResetToDefault(); } }))
93 Если (PropertyHandle->GetNumChildren(NumberOfChild) == FPropertyAccess::Success)
95   Цикл — for (uint32 Index = 0; Index < NumberOfChild; ++Index)
97     Объявляет — TSharedRef<IPropertyHandle> ChildPropertyHandle = PropertyHandle->GetChildHandle(Index).ToSharedRef();
99     Если (ChildPropertyHandle->GetProperty()->GetFName() != ParentBonePropertyName && ChildPropertyHandle->GetProperty()->GetFName() != ChildBonePropertyName)
102       Объявляет — IDetailPropertyRow& DetailRow = ChildBuilder.AddProperty(ChildPropertyHandle) .ShowPropertyButtons(true) .IsEnabled(MakeAttributeLambda([=] { return !PropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }));
106       Если (ChildPropertyHandle->GetProperty()->GetFName() == ParentSubjectPropertyName)
109         Вызывает CustomizeSubjectRow(ChildPropertyHandle, ParentBoneHandle, DetailRow, CustomizationUtils, BonePickerWidgets.ParentWidget)
111       Иначе
111         Если (ChildPropertyHandle->GetProperty()->GetFName() == ChildSubjectPropertyName)
113           Вызывает CustomizeSubjectRow(ChildPropertyHandle, ChildBoneHandle, DetailRow, CustomizationUtils, BonePickerWidgets.ChildWidget)
```

<a id="sym-74543"></a>

## FLiveLinkBoneAttachmentDetailCustomization::CustomizeChildren::__anon8b005e380202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 78 · function

```
FLiveLinkBoneAttachmentDetailCustomization::CustomizeChildren::__anon8b005e380202()
```

Лямбда AST · строки 78–83

```
77 Захват лямбды — [ParentBoneHandle]
79 Если (ParentBoneHandle)
81   Вызывает ParentBoneHandle->ResetToDefault()
```

<a id="sym-74544"></a>

## FLiveLinkBoneAttachmentDetailCustomization::CustomizeChildren::__anon8b005e380302

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 86 · function

```
FLiveLinkBoneAttachmentDetailCustomization::CustomizeChildren::__anon8b005e380302()
```

Лямбда AST · строки 86–91

```
85 Захват лямбды — [ChildBoneHandle]
87 Если (ChildBoneHandle)
89   Вызывает ChildBoneHandle->ResetToDefault()
```

<a id="sym-74545"></a>

## FLiveLinkBoneAttachmentDetailCustomization::CustomizeChildren::__anon8b005e380402

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 104 · function

```
FLiveLinkBoneAttachmentDetailCustomization::CustomizeChildren::__anon8b005e380402
```

Лямбда AST · строки 104–104

```
104 Захват лямбды — [=]
104 Возвращает !PropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-74546"></a>

## FLiveLinkBoneAttachmentDetailCustomization::CustomizeSubjectRow

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 120 · function

```
void FLiveLinkBoneAttachmentDetailCustomization::CustomizeSubjectRow(TSharedPtr<IPropertyHandle> SubjectPropertyHandle,TSharedPtr<IPropertyHandle> BonePropertyHandle,IDetailPropertyRow & PropertyRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils,TSharedPtr<SLiveLinkBoneSelectionWidget> & BonePickerWidget)
```

AST · строки 120–190

```
122 Объявляет — FLiveLinkSubjectKey SubjectKey;
124 Объявляет — TArray<const void*> RawData;
125 Вызывает SubjectPropertyHandle->AccessRawData(RawData)
126 Если (RawData.Num() && RawData[0])
128   Объявляет — const FLiveLinkSubjectName* SubjectName = reinterpret_cast<const FLiveLinkSubjectName*>(RawData[0]);
130   Объявляет — constexpr bool bIncludeDisabledSubject = false;
131   Объявляет — constexpr bool bIncludeVirtualSubject = true;
133   Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
134   Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys = LiveLinkClient.GetSubjects(bIncludeDisabledSubject, bIncludeVirtualSubject);
136   Если (FLiveLinkSubjectKey* Subject = SubjectKeys.FindByPredicate([Name = *SubjectName](const FLiveLinkSubjectKey& Other) { return Other.SubjectName.Name == Name; }))
138     Записывает в SubjectKey значение *Subject
142 Записывает в BonePickerWidget значение SNew(SLiveLinkBoneSelectionWidget, SubjectKey) .OnBoneSelectionChanged(this, &FLiveLinkBoneAttachmentDetailCustomization::OnBoneSelected, BonePropertyHandle) .OnGetSelectedBone(this, &FLiveLinkBoneAttachmentDetailCustomization::GetSelectedBone, BonePropertyHandle)
146 Операция — PropertyRow .CustomWidget() .NameContent() [ SubjectPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(0.0f, 2.0f) .VAlign(VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Font(StructCustomizationUtils.GetRegularFont()) .Text(LOCTEXT("SubjectLabel", "Subject")) ] + SHorizontalBox::Slot() .Padding(4.0f, 2.0f) .AutoWidth() [ SNew(SLiveLinkSubjectRepresentationPicker) .Font(StructCustomizationUtils.GetRegularFont()) .Value(this, &FLiveLinkBoneAttachmentDetailCustomization::GetValue, SubjectPropertyHandle) .OnValueChanged(this, &FLiveLinkBoneAttachmentDetailCustomization::SetValue, SubjectPropertyHandle, BonePickerWidget) .OnGetSubjects(this, &FLiveLinkBoneAttachmentDetailCustomization::GetSubjectsForPicker) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5.0f, 2.0f, 2.0f, 2.0f) .AutoWidth() [ SNew(STextBlock) .Font(StructCustomizationUtils.GetRegularFont()) .Text(LOCTEXT("BoneLabel", "Bone")) ] + SHorizontalBox::Slot() .Padding(4.0f, 2.0f) .AutoWidth() [ BonePickerWidget.ToSharedRef() ] ]
```

<a id="sym-74547"></a>

## FLiveLinkBoneAttachmentDetailCustomization::CustomizeSubjectRow::__anon8b005e380502

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 136 · function

```
FLiveLinkBoneAttachmentDetailCustomization::CustomizeSubjectRow::__anon8b005e380502(const FLiveLinkSubjectKey& Other)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [Name = *SubjectName]
136 Возвращает Other.SubjectName.Name == Name
```

<a id="sym-74548"></a>

## FLiveLinkBoneAttachmentDetailCustomization::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 192 · function

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole FLiveLinkBoneAttachmentDetailCustomization::GetValue(TSharedPtr<IPropertyHandle> Handle) const
```

AST · строки 192–207

```
194 Объявляет — TArray<const void*> RawData;
195 Вызывает Handle->AccessRawData(RawData)
197 Перебор — for (const void* RawPtr : RawData)
199   Если (RawPtr)
201     Объявляет — FLiveLinkSubjectName SubjectName = *reinterpret_cast<const FLiveLinkSubjectName*>(RawPtr);
202     Возвращает SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole(FGuid(), SubjectName, nullptr)
206 Возвращает SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole()
```

<a id="sym-74549"></a>

## FLiveLinkBoneAttachmentDetailCustomization::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 209 · function

```
void FLiveLinkBoneAttachmentDetailCustomization::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue,TSharedPtr<IPropertyHandle> Handle,TSharedPtr<SLiveLinkBoneSelectionWidget> BonePickerWidget)
```

AST · строки 209–232

```
211 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(Handle->GetProperty());
213 Объявляет — FProperty* Property = Handle->GetProperty();
215 Объявляет — TArray<void*> RawData;
216 Вызывает Handle->AccessRawData(RawData)
217 Объявляет — FLiveLinkSubjectKey NewSubjectKey = NewValue.ToSubjectKey();
219 Если (BonePickerWidget)
221   Вызывает BonePickerWidget->SetSubject(NewSubjectKey)
224 Объявляет — TArray<UObject*> Objects;
225 Вызывает Handle->GetOuterObjects(Objects)
227 Если (Objects.Num() == 1)
229   Объявляет — FLiveLinkSubjectName* Key = (FLiveLinkSubjectName*) Handle->GetValueBaseAddress((uint8*)Objects[0]);
230   Записывает в *Key значение NewSubjectKey.SubjectName
```

<a id="sym-74550"></a>

## FLiveLinkBoneAttachmentDetailCustomization::GetWarningTooltip

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 234 · function

```
FText FLiveLinkBoneAttachmentDetailCustomization::GetWarningTooltip() const
```

AST · строки 234–252

```
236 Если (StructPropertyHandle)
238   Объявляет — TArray<const void*> RawData;
239   Вызывает StructPropertyHandle->AccessRawData(RawData)
241   Перебор — for (const void* RawPtr : RawData)
243     Если (RawPtr)
245       Объявляет — const FLiveLinkVirtualSubjectBoneAttachment* Attachment = reinterpret_cast<const FLiveLinkVirtualSubjectBoneAttachment*>(RawPtr);
246       Возвращает Attachment->LastError
251 Возвращает FText::GetEmpty()
```

<a id="sym-74551"></a>

## FLiveLinkBoneAttachmentDetailCustomization::HandleWarningVisibility

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 254 · function

```
EVisibility FLiveLinkBoneAttachmentDetailCustomization::HandleWarningVisibility() const
```

AST · строки 254–272

```
256 Если (StructPropertyHandle)
258   Объявляет — TArray<const void*> RawData;
259   Вызывает StructPropertyHandle->AccessRawData(RawData)
261   Перебор — for (const void* RawPtr : RawData)
263     Если (RawPtr)
265       Объявляет — const FLiveLinkVirtualSubjectBoneAttachment* Attachment = reinterpret_cast<const FLiveLinkVirtualSubjectBoneAttachment*>(RawPtr);
266       Возвращает Attachment->LastError.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
271 Возвращает EVisibility::Collapsed
```

<a id="sym-74552"></a>

## FLiveLinkBoneAttachmentDetailCustomization::GetSubjectsForPicker

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 274 · function

```
void FLiveLinkBoneAttachmentDetailCustomization::GetSubjectsForPicker(TArray<FLiveLinkSubjectKey> & OutSubjectKeys)
```

AST · строки 274–329

```
276 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
278 Объявляет — constexpr bool bIncludeDisabledSubject = true;
279 Объявляет — constexpr bool bIncludeVirtualSubject = true;
280 Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys = LiveLinkClient.GetSubjects(bIncludeDisabledSubject, bIncludeVirtualSubject);
281 Объявляет — TArray<FLiveLinkSubjectKey> FilteredSubjectKeys;
283 Объявляет — FLiveLinkSubjectName ParentSubjectName;
284 Объявляет — FLiveLinkSubjectName ChildSubjectName;
287 Объявляет — FLiveLinkSubjectKey VirtualSubjectKey;
289 Если (StructPropertyHandle)
291   Объявляет — TArray<UObject*> Objects;
292   Вызывает StructPropertyHandle->GetOuterObjects(Objects)
294   Если (Objects.Num() && Objects[0])
296     Записывает в VirtualSubjectKey значение Cast<ULiveLinkVirtualSubject>(Objects[0])->GetSubjectKey()
299   Объявляет — TArray<const void*> RawData;
300   Вызывает StructPropertyHandle->AccessRawData(RawData)
302   Если (RawData.Num() && RawData[0])
304     Объявляет — const FLiveLinkVirtualSubjectBoneAttachment* Attachment = reinterpret_cast<const FLiveLinkVirtualSubjectBoneAttachment*>(RawData[0]);
305     Записывает в ParentSubjectName значение Attachment->ParentSubject
306     Записывает в ChildSubjectName значение Attachment->ChildSubject
310 Перебор — for (const FLiveLinkSubjectKey& SubjectKey : SubjectKeys)
312   Объявляет — bool bAddKey = true;
314   Если (!LiveLinkClient.DoesSubjectSupportsRole_AnyThread(SubjectKey, ULiveLinkAnimationRole::StaticClass()))
316     Записывает в bAddKey значение false
319   Записывает в bAddKey значение bAddKey && SubjectKey != VirtualSubjectKey
321   Записывает в bAddKey значение bAddKey && SubjectKey.SubjectName != ChildSubjectName && SubjectKey.SubjectName != ParentSubjectName
324   Если (bAddKey)
326     Вызывает OutSubjectKeys.Add(SubjectKey)
```

<a id="sym-74553"></a>

## FLiveLinkBoneAttachmentDetailCustomization::OnBoneSelected

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 331 · function

```
void FLiveLinkBoneAttachmentDetailCustomization::OnBoneSelected(FName SelectedBone,TSharedPtr<IPropertyHandle> BonePropertyHandle) const
```

AST · строки 331–337

```
333 Если (BonePropertyHandle)
335   Вызывает BonePropertyHandle->SetValue(SelectedBone.ToString())
```

<a id="sym-74554"></a>

## FLiveLinkBoneAttachmentDetailCustomization::GetSelectedBone

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.cpp, строка 339 · function

```
FName FLiveLinkBoneAttachmentDetailCustomization::GetSelectedBone(TSharedPtr<IPropertyHandle> BonePropertyHandle) const
```

AST · строки 339–350

```
341 Объявляет — FName BoneName;
342 Если (BonePropertyHandle)
344   Объявляет — FString BoneNameStr;
345   Вызывает BonePropertyHandle->GetValueAsFormattedString(BoneNameStr)
346   Записывает в BoneName значение *BoneNameStr
349 Возвращает BoneName
```

<a id="sym-74555"></a>

## FLiveLinkBoneAttachmentDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.h, строка 14 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLiveLinkBoneAttachmentDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0075.md#sym-74539)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-74556"></a>

## FLiveLinkBoneAttachmentDetailCustomization::CustomizeHeader

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.h, строка 18 · prototype

```
void FLiveLinkBoneAttachmentDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0075.md#sym-74540)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-74557"></a>

## FLiveLinkBoneAttachmentDetailCustomization::CustomizeChildren

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.h, строка 19 · prototype

```
void FLiveLinkBoneAttachmentDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0075.md#sym-74542)

<a id="sym-74558"></a>

## FLiveLinkBoneAttachmentDetailCustomization::CustomizeSubjectRow

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.h, строка 23 · prototype

```
void FLiveLinkBoneAttachmentDetailCustomization::CustomizeSubjectRow(TSharedPtr<IPropertyHandle> SubjectPropertyHandle,TSharedPtr<IPropertyHandle> BonePropertyHandle,class IDetailPropertyRow & PropertyRow,class IPropertyTypeCustomizationUtils & StructCustomizationUtils,TSharedPtr<SLiveLinkBoneSelectionWidget> & BonePickerWidget)
```

[Разбор связанной реализации](symbols-0075.md#sym-74546)

Комментарий исходника

```
Customize a subject row to combine the subject and bone pickers.
```

<a id="sym-74559"></a>

## FLiveLinkBoneAttachmentDetailCustomization::GetWarningTooltip

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.h, строка 25 · prototype

```
FText FLiveLinkBoneAttachmentDetailCustomization::GetWarningTooltip() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74550)

Комментарий исходника

```
When the warning icon is visible, returns the text that will be shown in its tooltip.
```

<a id="sym-74560"></a>

## FLiveLinkBoneAttachmentDetailCustomization::HandleWarningVisibility

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.h, строка 27 · prototype

```
EVisibility FLiveLinkBoneAttachmentDetailCustomization::HandleWarningVisibility() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74551)

Комментарий исходника

```
Returns whether the warning symbol should be visible according to the status of the attachment.
```

<a id="sym-74561"></a>

## FLiveLinkBoneAttachmentDetailCustomization::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.h, строка 29 · prototype

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole FLiveLinkBoneAttachmentDetailCustomization::GetValue(TSharedPtr<IPropertyHandle> Handle) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74548)

Комментарий исходника

```
Retrieves the value of a subject property on the attachment.
```

<a id="sym-74562"></a>

## FLiveLinkBoneAttachmentDetailCustomization::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.h, строка 31 · prototype

```
void FLiveLinkBoneAttachmentDetailCustomization::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue,TSharedPtr<IPropertyHandle> Handle,TSharedPtr<SLiveLinkBoneSelectionWidget> BonePickerWidget)
```

[Разбор связанной реализации](symbols-0075.md#sym-74549)

Комментарий исходника

```
Sets the value of a subject property on the attachment.
```

<a id="sym-74563"></a>

## FLiveLinkBoneAttachmentDetailCustomization::GetSubjectsForPicker

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.h, строка 33 · prototype

```
void FLiveLinkBoneAttachmentDetailCustomization::GetSubjectsForPicker(TArray<FLiveLinkSubjectKey> & OutSubjectKeys)
```

[Разбор связанной реализации](symbols-0075.md#sym-74552)

Комментарий исходника

```
Populate a filtered list of subjects for the subject representation.
```

<a id="sym-74564"></a>

## FLiveLinkBoneAttachmentDetailCustomization::OnBoneSelected

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.h, строка 35 · prototype

```
void FLiveLinkBoneAttachmentDetailCustomization::OnBoneSelected(FName SelectedBone,TSharedPtr<IPropertyHandle> BonePropertyHandle) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74553)

Комментарий исходника

```
Update a bone attachment after a bone is selected.
```

<a id="sym-74565"></a>

## FLiveLinkBoneAttachmentDetailCustomization::GetSelectedBone

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBoneAttachmentDetailCustomization.h, строка 37 · prototype

```
FName FLiveLinkBoneAttachmentDetailCustomization::GetSelectedBone(TSharedPtr<IPropertyHandle> BonePropertyHandle) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74554)

Комментарий исходника

```
Returns the bone from the property handle.
```

<a id="sym-74566"></a>

## FLiveLinkBroadcastComponentDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBroadcastComponentDetailCustomization.cpp, строка 9 · function

```
void FLiveLinkBroadcastComponentDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 9–40

```
11 Записывает в DetailLayout значение &DetailBuilder
13 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailBuilder.GetSelectedObjects();
16 Если (SelectedObjects.Num() != 1 || !SelectedObjects[0].IsValid())
18   Завершает вызов без значения
21 Объявляет — ULiveLinkBroadcastComponent* Component = CastChecked<ULiveLinkBroadcastComponent>(SelectedObjects[0].Get());
23 Объявляет — TSharedRef<IPropertyHandle> RoleProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkBroadcastComponent, Role));
24 Вызывает RoleProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateRaw(DetailLayout, &IDetailLayoutBuilder::ForceRefreshDetails))
26 Объявляет — TSharedRef<IPropertyHandle> SourceMeshProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkBroadcastComponent, SourceMesh));
27 Объявляет — TSharedRef<IPropertyHandle> AllowedBonesProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkBroadcastComponent, AllowedBoneNames));
28 Объявляет — TSharedRef<IPropertyHandle> AllowedCurvesProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkBroadcastComponent, AllowedCurveNames));
30 Если (Component->Role == ULiveLinkAnimationRole::StaticClass())
32   Вызывает SourceMeshProperty->SetInstanceMetaData("AllowedClasses", TEXT("/Script/Engine.SkeletalMeshComponent"))
34 Иначе
36   Вызывает AllowedBonesProperty->MarkHiddenByCustomization()
37   Вызывает AllowedCurvesProperty->MarkHiddenByCustomization()
38   Вызывает SourceMeshProperty->SetInstanceMetaData("AllowedClasses", TEXT(""))
```

<a id="sym-74567"></a>

## FLiveLinkBroadcastComponentDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBroadcastComponentDetailCustomization.h, строка 16 · function

```
TSharedRef<IDetailCustomization> FLiveLinkBroadcastComponentDetailCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FLiveLinkBroadcastComponentDetailCustomization>()
```

<a id="sym-74568"></a>

## FLiveLinkBroadcastComponentDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkBroadcastComponentDetailCustomization.h, строка 22 · prototype

```
void FLiveLinkBroadcastComponentDetailCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0075.md#sym-74566)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-74569"></a>

## FLiveLinkClientCommands::FLiveLinkClientCommands

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientCommands.cpp, строка 7 · function

```
FLiveLinkClientCommands::FLiveLinkClientCommands()
```

AST · строки 7–10

```
8 Инициализирует — : TCommands<FLiveLinkClientCommands>("LiveLinkClient.Common", LOCTEXT("LiveLinkCommandsLabel", "Live Link"), NAME_None, FName(TEXT("LiveLinkStyle")))
9 Пустое тело функции.
```

<a id="sym-74570"></a>

## FLiveLinkClientCommands::RegisterCommands

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientCommands.cpp, строка 12 · function

```
void FLiveLinkClientCommands::RegisterCommands()
```

AST · строки 12–19

```
14 Вызывает UI_COMMAND(RemoveSource, "Remove Selected Source(s)", "Remove selected live link source", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(RemoveAllSources, "Remove All Sources", "Remove all live link sources", EUserInterfaceActionType::Button, FInputChord())
16 Вызывает UI_COMMAND(RemoveSubject, "Remove Subject", "Remove selected live link subject", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(RemoveDevice, "Remove Device", "Remove selected live link device", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(PauseSubject, "Pause/Unpause Subject", "Pause or unpause selected live link subject", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-74571"></a>

## FLiveLinkClientCommands::FLiveLinkClientCommands

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientCommands.h, строка 10 · prototype

```
FLiveLinkClientCommands::FLiveLinkClientCommands()
```

[Разбор связанной реализации](symbols-0075.md#sym-74569)

<a id="sym-74572"></a>

## FLiveLinkClientCommands::RegisterCommands

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientCommands.h, строка 19 · prototype

```
void FLiveLinkClientCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0075.md#sym-74570)

Комментарий исходника

```
Initialize commands
```

<a id="sym-74573"></a>

## SLiveLinkClientPanel::~SLiveLinkClientPanel

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.cpp, строка 27 · function

```
SLiveLinkClientPanel::~SLiveLinkClientPanel()
```

Передаёт управление GEditor->UnregisterForUndo с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает GEditor->UnregisterForUndo(this)
```

<a id="sym-74574"></a>

## SLiveLinkClientPanel::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.cpp, строка 32 · function

```
void SLiveLinkClientPanel::Construct(const FArguments & Args,FLiveLinkClient * InClient)
```

AST · строки 32–142

```
34 Вызывает GEditor->RegisterForUndo(this)
36 Вызывает check(InClient)
37 Записывает в Client значение InClient
39 Записывает в DetailWidgetIndex значение 0
41 Записывает в PanelController значение MakeShared<FLiveLinkPanelController>(TAttribute<bool>::CreateSP(this, &SLiveLinkClientPanel::IsInReadOnlyMode))
43 Объявляет — const FName LogName = "Live Link";
44 Объявляет — TSharedPtr<class IMessageLogListing> MessageLogListing;
46 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
47 Если (MessageLogModule.IsRegisteredLogListing(LogName))
49   Записывает в MessageLogListing значение MessageLogModule.GetLogListing(LogName)
52 Объявляет — TSharedRef<class SWidget> MessageLogListingWidget = MessageLogListing.IsValid() ? MessageLogModule.CreateLogListingWidget(MessageLogListing.ToSharedRef()) : SNullWidget::NullWidget;
54 Объявляет — FProperty* PerformanceThrottlingProperty = FindFieldChecked<FProperty>(UEditorPerformanceSettings::StaticClass(), GET_MEMBER_NAME_CHECKED(UEditorPerformanceSettings, bThrottleCPUWhenNotForeground));
55 Вызывает PerformanceThrottlingProperty->GetDisplayNameText()
56 Объявляет — FFormatNamedArguments Arguments;
57 Вызывает Arguments.Add(TEXT("PropertyName"), PerformanceThrottlingProperty->GetDisplayNameText())
58 Объявляет — FText PerformanceWarningText = FText::Format(LOCTEXT("LiveLinkPerformanceWarningMessage", "Warning: The editor setting '{PropertyName}' is currently enabled.  This will stop editor windows from updating in realtime while the editor is not in focus."), Arguments);
60 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("MessageLog.ListBorder")) // set panel background color to same color as message log at the bottom [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SLiveLinkClientPanelToolbar, Client) .Visibility(this, &SLiveLinkClientPanel::GetVisibilityBasedOnReadOnly) ] +SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SSplitter) .Orientation(EOrientation::Orient_Vertical) +SSplitter::Slot() .Value(0.6f) [ SNew(SBorder) .Clipping(EWidgetClipping::ClipToBounds) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(FMargin(4.0f, 4.0f)) [ PanelController->SubjectsView->GetWidget() ] ] + SSplitter::Slot() .Value(0.3f) [ PanelController->GetCombinedDetailsWidget() ] +SSplitter::Slot() .Value(0.1f) [ SNew(SOverlay) +SOverlay::Slot() [ MessageLogListingWidget ] +SOverlay::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Bottom) [ SNew(SBox) .Padding(FMargin(100, 4, 4, 10)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &SLiveLinkClientPanel::GetMessageCountText) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(this, &SLiveLinkClientPanel::GetSelectedMessageOccurrenceText) ] ] ] ] ] +SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 8.0f, 0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .Visibility(this, &SLiveLinkClientPanel::ShowEditorPerformanceThrottlingWarning) .MessageStyle(EMessageStyle::Warning) .Message(PerformanceWarningText) [ SNew(SButton) .OnClicked(this, &SLiveLinkClientPanel::DisableEditorPerformanceThrottling) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("LiveLinkPerformanceWarningDisable", "Disable")) ] ] ] ]
```

<a id="sym-74575"></a>

## SLiveLinkClientPanel::AddReferencedObjects

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.cpp, строка 144 · function

```
void SLiveLinkClientPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами DetailsPanelEditorObjects. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает Collector.AddReferencedObjects(DetailsPanelEditorObjects)
```

<a id="sym-74576"></a>

## SLiveLinkClientPanel::IsInReadOnlyMode

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.cpp, строка 149 · function

```
bool SLiveLinkClientPanel::IsInReadOnlyMode() const
```

AST · строки 149–152

```
151 Возвращает GetDefault<ULiveLinkEditorSettings>()->bReadOnly
```

<a id="sym-74577"></a>

## SLiveLinkClientPanel::GetVisibilityBasedOnReadOnly

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.cpp, строка 154 · function

```
EVisibility SLiveLinkClientPanel::GetVisibilityBasedOnReadOnly() const
```

AST · строки 154–157

```
156 Возвращает IsInReadOnlyMode() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-74578"></a>

## SLiveLinkClientPanel::PostUndo

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.cpp, строка 159 · function

```
void SLiveLinkClientPanel::PostUndo(bool bSuccess)
```

Передаёт управление PanelController->SourcesDetailsView->ForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает PanelController->SourcesDetailsView->ForceRefresh()
```

<a id="sym-74579"></a>

## SLiveLinkClientPanel::PostRedo

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.cpp, строка 164 · function

```
void SLiveLinkClientPanel::PostRedo(bool bSuccess)
```

Передаёт управление PanelController->SourcesDetailsView->ForceRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает PanelController->SourcesDetailsView->ForceRefresh()
```

<a id="sym-74580"></a>

## SLiveLinkClientPanel::ShowEditorPerformanceThrottlingWarning

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.cpp, строка 169 · function

```
EVisibility SLiveLinkClientPanel::ShowEditorPerformanceThrottlingWarning() const
```

AST · строки 169–173

```
171 Объявляет — const UEditorPerformanceSettings* Settings = GetDefault<UEditorPerformanceSettings>();
172 Возвращает Settings->bThrottleCPUWhenNotForeground ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-74581"></a>

## SLiveLinkClientPanel::DisableEditorPerformanceThrottling

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.cpp, строка 175 · function

```
FReply SLiveLinkClientPanel::DisableEditorPerformanceThrottling()
```

AST · строки 175–182

```
177 Объявляет — UEditorPerformanceSettings* Settings = GetMutableDefault<UEditorPerformanceSettings>();
178 Записывает в Settings->bThrottleCPUWhenNotForeground значение false
179 Вызывает Settings->PostEditChange()
180 Вызывает Settings->SaveConfig()
181 Возвращает FReply::Handled()
```

<a id="sym-74582"></a>

## SLiveLinkClientPanel::GetMessageCountText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.cpp, строка 184 · function

```
FText SLiveLinkClientPanel::GetMessageCountText() const
```

AST · строки 184–189

```
186 Объявляет — int32 ErrorCount, WarningCount, InfoCount;
187 Вызывает FLiveLinkLog::GetInstance()->GetLogCount(ErrorCount, WarningCount, InfoCount)
188 Возвращает FText::Format(LOCTEXT("MessageCountText", "{0} Error(s)  {1} Warning(s)"), FText::AsNumber(ErrorCount), FText::AsNumber(WarningCount))
```

<a id="sym-74583"></a>

## SLiveLinkClientPanel::GetSelectedMessageOccurrenceText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.cpp, строка 191 · function

```
FText SLiveLinkClientPanel::GetSelectedMessageOccurrenceText() const
```

AST · строки 191–199

```
193 Объявляет — TPair<int32, FTimespan> Occurrence = FLiveLinkLog::GetInstance()->GetSelectedOccurrence();
194 Если (Occurrence.Get<0>() > 1)
196   Возвращает FText::Format(LOCTEXT("SelectedMessageOccurrenceText", "Last selected occurrence: {0}"), FText::FromString(Occurrence.Get<1>().ToString()))
198 Возвращает FText::GetEmpty()
```

<a id="sym-74584"></a>

## SLiveLinkClientPanel::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 31 · function

```
SLiveLinkClientPanel::SLATE_BEGIN_ARGS(SLiveLinkClientPanel)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-74585"></a>

## SLiveLinkClientPanel::SLATE_END_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 32 · prototype

```
SLiveLinkClientPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-74586"></a>

## SLiveLinkClientPanel::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 36 · prototype

```
UE_API void SLiveLinkClientPanel::Construct(const FArguments & Args,FLiveLinkClient * InClient)
```

[Разбор связанной реализации](symbols-0075.md#sym-74574)

<a id="sym-74587"></a>

## SLiveLinkClientPanel::AddReferencedObjects

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 39 · prototype

```
UE_API void SLiveLinkClientPanel::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0075.md#sym-74575)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-74588"></a>

## SLiveLinkClientPanel::GetReferencerName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 40 · function

```
FString SLiveLinkClientPanel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SLiveLinkClientPanel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TEXT("SLiveLinkClientPanel")
```

<a id="sym-74589"></a>

## SLiveLinkClientPanel::PostUndo

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 47 · prototype

```
UE_API void SLiveLinkClientPanel::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0075.md#sym-74578)

Комментарий исходника

```
FEditorUndoClient interface
```

<a id="sym-74590"></a>

## SLiveLinkClientPanel::PostRedo

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 48 · prototype

```
UE_API void SLiveLinkClientPanel::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0075.md#sym-74579)

<a id="sym-74591"></a>

## SLiveLinkClientPanel::ShowEditorPerformanceThrottlingWarning

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 53 · prototype

```
EVisibility SLiveLinkClientPanel::ShowEditorPerformanceThrottlingWarning() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74580)

Комментарий исходника

```
Controls whether the editor performance throttling warning should be visible
```

<a id="sym-74592"></a>

## SLiveLinkClientPanel::DisableEditorPerformanceThrottling

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 56 · prototype

```
FReply SLiveLinkClientPanel::DisableEditorPerformanceThrottling()
```

[Разбор связанной реализации](symbols-0075.md#sym-74581)

Комментарий исходника

```
Handle disabling of editor performance throttling
```

<a id="sym-74593"></a>

## SLiveLinkClientPanel::GetMessageCountText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 59 · prototype

```
FText SLiveLinkClientPanel::GetMessageCountText() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74582)

Комментарий исходника

```
Return the message count text
```

<a id="sym-74594"></a>

## SLiveLinkClientPanel::GetSelectedMessageOccurrenceText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 62 · prototype

```
FText SLiveLinkClientPanel::GetSelectedMessageOccurrenceText() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74583)

Комментарий исходника

```
Return the occurrence count and last time occurred text
```

<a id="sym-74595"></a>

## SLiveLinkClientPanel::IsInReadOnlyMode

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 65 · prototype

```
bool SLiveLinkClientPanel::IsInReadOnlyMode() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74576)

Комментарий исходника

```
Returns whether the panel is in read only mode or not.
```

<a id="sym-74596"></a>

## SLiveLinkClientPanel::GetVisibilityBasedOnReadOnly

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanel.h, строка 68 · prototype

```
EVisibility SLiveLinkClientPanel::GetVisibilityBasedOnReadOnly() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74577)

Комментарий исходника

```
Get widget visibility according to whether the panel is in read-only mode.
```

<a id="sym-74597"></a>

## SLiveLinkClientPanelToolbar::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 52 · function

```
void SLiveLinkClientPanelToolbar::Construct(const FArguments & Args,FLiveLinkClient * InClient)
```

AST · строки 52–181

```
54 Записывает в Client значение InClient
56 Записывает в ParentWindowOverride значение Args._ParentWindow
58 Объявляет — const int32 ButtonBoxSize = 28;
59 Объявляет — FMargin ButtonPadding(4.f);
61 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(.0f) .HAlign(HAlign_Left) .AutoWidth() [ Args._CustomHeader ? Args._CustomHeader.ToSharedRef() : SNullWidget::NullWidget ] + SHorizontalBox::Slot() .Padding(.0f) .HAlign(Args._SourceButtonAlignment) .FillWidth(1.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(8.f, 0.f, 0.f, 0.f) .AutoWidth() [ SNew(SComboButton) .ContentPadding(4.f) .ComboButtonStyle(FLiveLinkEditorPrivate::GetStyleSet(), "ComboButton") .OnGetMenuContent(this, &SLiveLinkClientPanelToolbar::OnPresetGeneratePresetsMenu) .ForegroundColor(FSlateColor::UseForeground()) .Visibility(Args._ShowPresetPicker ? EVisibility::Visible : EVisibility::Collapsed) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.f, 0.f, 4.f, 0.f) .AutoWidth() [ SNew(SImage) .Image(FSlateIconFinder::FindIconBrushForClass(ULiveLinkPreset::StaticClass())) ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(LOCTEXT("PresetsToolbarButton", "Presets")) ] ] ] + SHorizontalBox::Slot() .Padding(8.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SButton) //.ContentPadding(FMargin(8.f, 0.f, 0.f, 0.f)) .ToolTipText(LOCTEXT("RevertChanges_Text", "Revert all changes made to this take back its original state (either its original preset, or an empty preset).")) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SLiveLinkClientPanelToolbar::OnRevertChanges) .Visibility(Args._ShowPresetPicker ? EVisibility::Visible : EVisibility::Collapsed) .IsEnabled(this, &SLiveLinkClientPanelToolbar::HasLoadedLiveLinkPreset) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Undo) ] ] // Save preset button + SHorizontalBox::Slot() .Padding(8.f, 0.f, 0.f, 0.f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .AutoWidth() [ SNew(SButton) .ToolTipText(LOCTEXT("SavePreset_Tip", "Save the current Live Link preset")) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SLiveLinkClientPanelToolbar::OnSavePreset) .IsEnabled_Lambda([this]() { return !Client->GetSources().IsEmpty(); }) .Visibility(Args._ShowPresetPicker ? EVisibility::Visible : EVisibility::Collapsed) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(FEditorFontGlyphs::Floppy_O) ] ] + SHorizontalBox::Slot() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .Padding(.0f) .AutoWidth() .HAlign(HAlign_Right) [ SNew(SBox) .WidthOverride(ButtonBoxSize) .Visibility(Args._ShowSettings ? EVisibility::Visible : EVisibility::Collapsed) .HeightOverride(ButtonBoxSize) [ SNew(SCheckBox) .Padding(4.f) .ToolTipText(LOCTEXT("ShowUserSettings_Tip", "Show/Hide the general user settings for Live Link")) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .ForegroundColor(FSlateColor::UseForeground()) .IsChecked_Lambda([]() { return ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([](ECheckBoxState CheckState){ FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Plugins", "Live Link"); }) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Toolbar.Settings").GetIcon()) ] ] ] ] ]
```

<a id="sym-74598"></a>

## SLiveLinkClientPanelToolbar::Construct::__anon0afb99610102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 139 · function

```
SLiveLinkClientPanelToolbar::Construct::__anon0afb99610102()
```

Лямбда AST · строки 139–141

```
138 Захват лямбды — [this]
140 Возвращает !Client->GetSources().IsEmpty()
```

<a id="sym-74599"></a>

## SLiveLinkClientPanelToolbar::Construct::__anon0afb99610202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 170 · function

```
SLiveLinkClientPanelToolbar::Construct::__anon0afb99610202()
```

Лямбда AST · строки 170–170

```
170 Захват лямбды — []
170 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-74600"></a>

## SLiveLinkClientPanelToolbar::Construct::__anon0afb99610302

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 171 · function

```
SLiveLinkClientPanelToolbar::Construct::__anon0afb99610302(ECheckBoxState CheckState)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Вызывает FModuleManager::LoadModuleChecked<ISettingsModule>("Settings").ShowViewer("Project", "Plugins", "Live Link")
```

<a id="sym-74601"></a>

## SLiveLinkClientPanelToolbar::OnPresetGeneratePresetsMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 183 · function

```
TSharedRef<SWidget> SLiveLinkClientPanelToolbar::OnPresetGeneratePresetsMenu()
```

AST · строки 183–231

```
185 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
187 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
189 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("SaveAsPreset_Text", "Save As Preset"), LOCTEXT("SaveAsPreset_Tip", "Save the current setup as a new preset that can be imported at a later date"), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAsset"), FUIAction( FExecuteAction::CreateSP(this, &SLiveLinkClientPanelToolbar::OnSaveAsPreset) ) )
198 Объявляет — FAssetPickerConfig AssetPickerConfig;
200 Записывает в AssetPickerConfig.SelectionMode значение ESelectionMode::Single
201 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::Column
202 Записывает в AssetPickerConfig.bFocusSearchBoxWhenOpened значение true
203 Записывает в AssetPickerConfig.bAllowNullSelection значение false
204 Записывает в AssetPickerConfig.bShowBottomToolbar значение true
205 Записывает в AssetPickerConfig.bAutohideSearchBar значение false
206 Записывает в AssetPickerConfig.bAllowDragging значение false
207 Записывает в AssetPickerConfig.bCanShowClasses значение false
208 Записывает в AssetPickerConfig.bShowPathInColumnView значение true
209 Записывает в AssetPickerConfig.bShowTypeInColumnView значение false
210 Записывает в AssetPickerConfig.bSortByPathInColumnView значение false
212 Записывает в AssetPickerConfig.AssetShowWarningText значение LOCTEXT("NoPresets_Warning", "No Presets Found")
213 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(ULiveLinkPreset::StaticClass()->GetClassPathName())
214 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SLiveLinkClientPanelToolbar::OnImportPreset)
217 Вызывает MenuBuilder.BeginSection(NAME_None, LOCTEXT("ImportPreset_MenuSection", "Import Preset"))
219 Объявляет — TSharedRef<SWidget> PresetPicker = SNew(SBox) .MinDesiredWidth(400.f) .MinDesiredHeight(400.f) [ ContentBrowser.CreateAssetPicker(AssetPickerConfig) ];
226 Вызывает MenuBuilder.AddWidget(PresetPicker, FText(), true, false)
228 Вызывает MenuBuilder.EndSection()
230 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-74602"></a>

## OpenSaveDialog

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 233 · function

```
bool OpenSaveDialog(const FString & InDefaultPath,const FString & InNewNameSuggestion,TSharedPtr<SWindow> InParentWindowOverride,FString & OutPackageName)
```

AST · строки 233–255

```
235 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
237 Записывает в SaveAssetDialogConfig.DefaultPath значение InDefaultPath
238 Записывает в SaveAssetDialogConfig.DefaultAssetName значение InNewNameSuggestion
239 Вызывает SaveAssetDialogConfig.AssetClassNames.Add(ULiveLinkPreset::StaticClass()->GetClassPathName())
240 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
241 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("SaveLiveLinkPresetDialogTitle", "Save Live Link Preset")
242 Записывает в SaveAssetDialogConfig.WindowOverride значение InParentWindowOverride
245 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
246 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
248 Если (!SaveObjectPath.IsEmpty())
250   Записывает в OutPackageName значение FPackageName::ObjectPathToPackageName(SaveObjectPath)
251   Возвращает true
254 Возвращает false
```

<a id="sym-74603"></a>

## GetSavePresetPackageName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 257 · function

```
bool GetSavePresetPackageName(TSharedPtr<SWindow> InParentWindowOverride,FString & OutName)
```

AST · строки 257–309

```
259 Объявляет — ULiveLinkUserSettings* ConfigSettings = GetMutableDefault<ULiveLinkUserSettings>();
261 Объявляет — FDateTime Today = FDateTime::Now();
263 Объявляет — TMap<FString, FStringFormatArg> FormatArgs;
264 Вызывает FormatArgs.Add(TEXT("date"), Today.ToString())
267 Объявляет — const FString DefaultSaveDirectory = FString::Format(*ConfigSettings->GetPresetSaveDir().Path, FormatArgs);
269 Объявляет — FString DialogStartPath;
270 Вызывает FPackageName::TryConvertFilenameToLongPackageName(DefaultSaveDirectory, DialogStartPath)
271 Если (DialogStartPath.IsEmpty())
273   Записывает в DialogStartPath значение TEXT("/Game")
277 Объявляет — FString DefaultName = LOCTEXT("NewLiveLinkPreset", "NewLiveLinkPreset").ToString();
279 Объявляет — FString UniquePackageName;
280 Объявляет — FString UniqueAssetName;
282 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
283 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DialogStartPath / DefaultName, TEXT(""), UniquePackageName, UniqueAssetName)
285 Объявляет — FString DialogStartName = FPaths::GetCleanFilename(UniqueAssetName);
287 Объявляет — FString UserPackageName;
288 Объявляет — FString NewPackageName;
291 Объявляет — bool bFilenameValid = false;
292 Цикл с условием — while (!bFilenameValid)
294   Если (!OpenSaveDialog(DialogStartPath, DialogStartName, InParentWindowOverride, UserPackageName))
296     Возвращает false
299   Записывает в NewPackageName значение FString::Format(*UserPackageName, FormatArgs)
301   Объявляет — FText OutError;
302   Записывает в bFilenameValid значение FFileHelper::IsFilenameValidForSaving(NewPackageName, OutError)
305 Записывает в ConfigSettings->PresetSaveDir.Path значение FPackageName::GetLongPackagePath(UserPackageName)
306 Вызывает ConfigSettings->SaveConfig()
307 Записывает в OutName значение MoveTemp(NewPackageName)
308 Возвращает true
```

<a id="sym-74604"></a>

## SLiveLinkClientPanelToolbar::OnSaveAsPreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 311 · function

```
void SLiveLinkClientPanelToolbar::OnSaveAsPreset()
```

AST · строки 311–336

```
313 Объявляет — FString PackageName;
314 Если (!GetSavePresetPackageName(ParentWindowOverride, PackageName))
316   Завершает вызов без значения
319 Объявляет — FScopedTransaction Transaction(LOCTEXT("SaveAsPreset", "Save As Preset"));
322 Объявляет — const FString NewAssetName = FPackageName::GetLongPackageAssetName(PackageName);
323 Объявляет — UPackage* NewPackage = CreatePackage(*PackageName);
324 Объявляет — ULiveLinkPreset* NewPreset = NewObject<ULiveLinkPreset>(NewPackage, *NewAssetName, RF_Public | RF_Standalone | RF_Transactional);
326 Если (NewPreset)
328   Вызывает NewPreset->BuildFromClient()
330   Вызывает NewPreset->MarkPackageDirty()
331   Вызывает FAssetRegistryModule::AssetCreated(NewPreset)
333   Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ NewPackage }, false, false)
335 Вызывает Client->SetLastSavedPreset(NewPreset)
```

<a id="sym-74605"></a>

## SLiveLinkClientPanelToolbar::OnImportPreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 339 · function

```
void SLiveLinkClientPanelToolbar::OnImportPreset(const FAssetData & InPreset)
```

AST · строки 339–362

```
341 Вызывает FSlateApplication::Get().DismissAllMenus()
343 Объявляет — UObject* PresetAssetData = InPreset.GetAsset();
344 Если (!PresetAssetData)
346   Объявляет — FNotificationInfo Info(LOCTEXT("LoadPresetFailed", "Failed to load preset"));
347   Записывает в Info.ExpireDuration значение 5.0f
348   Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic([]() { FMessageLog("LoadErrors").Open(EMessageSeverity::Info, true); })
349   Записывает в Info.HyperlinkText значение LOCTEXT("LoadObjectHyperlink", "Show Message Log")
351   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
352   Завершает вызов без значения
355 Объявляет — ULiveLinkPreset* ImportedPreset = Cast<ULiveLinkPreset>(PresetAssetData);
356 Если (ImportedPreset)
358   Объявляет — FScopedTransaction Transaction(LOCTEXT("ImportPreset_Transaction", "Import Live Link Preset"));
359   Вызывает ImportedPreset->ApplyToClientLatent()
361 Вызывает Client->SetLastSavedPreset(ImportedPreset)
```

<a id="sym-74606"></a>

## SLiveLinkClientPanelToolbar::OnImportPreset::__anon0afb99610402

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 348 · function

```
SLiveLinkClientPanelToolbar::OnImportPreset::__anon0afb99610402()
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — []
348 Вызывает FMessageLog("LoadErrors").Open(EMessageSeverity::Info, true)
```

<a id="sym-74607"></a>

## SLiveLinkClientPanelToolbar::OnSavePreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 364 · function

```
FReply SLiveLinkClientPanelToolbar::OnSavePreset()
```

AST · строки 364–379

```
366 Объявляет — ULiveLinkPreset* CurrentPreset = Client->GetLastSavedPreset();
367 Если (!CurrentPreset)
369   Вызывает OnSaveAsPreset()
370   Возвращает FReply::Handled()
373 Объявляет — FScopedTransaction Transaction(LOCTEXT("SavePreset", "Save Preset"));
374 Вызывает CurrentPreset->BuildFromClient()
375 Вызывает CurrentPreset->MarkPackageDirty()
376 Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ CurrentPreset->GetPackage() }, false, false)
378 Возвращает FReply::Handled()
```

<a id="sym-74608"></a>

## SLiveLinkClientPanelToolbar::OnRevertChanges

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 381 · function

```
FReply SLiveLinkClientPanelToolbar::OnRevertChanges()
```

AST · строки 381–397

```
383 Объявляет — FText WarningMessage(LOCTEXT("Warning_RevertChanges", "Are you sure you want to revert changes? Your current changes will be discarded."));
384 Если (EAppReturnType::No == FMessageDialog::Open(EAppMsgType::YesNo, WarningMessage))
386   Возвращает FReply::Handled()
389 Объявляет — FScopedTransaction Transaction(LOCTEXT("RevertChanges_Transaction", "Revert Changes"));
390 Объявляет — ULiveLinkPreset* CurrentPreset = Client->GetLastSavedPreset();
391 Если (CurrentPreset)
393   Вызывает CurrentPreset->ApplyToClientLatent()
396 Возвращает FReply::Handled()
```

<a id="sym-74609"></a>

## SLiveLinkClientPanelToolbar::HasLoadedLiveLinkPreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelToolbar.cpp, строка 399 · function

```
bool SLiveLinkClientPanelToolbar::HasLoadedLiveLinkPreset() const
```

AST · строки 399–402

```
401 Возвращает Client->GetLastSavedPreset() != nullptr
```

<a id="sym-74610"></a>

## SLiveLinkFilterBar::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 70 · function

```
SLiveLinkFilterBar::SLATE_BEGIN_ARGS(SLiveLinkFilterBar)
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-74611"></a>

## SLiveLinkFilterBar::SLATE_EVENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 73 · function

```
SLiveLinkFilterBar::SLATE_EVENT(SLiveLinkFilterBar<TFilterType>::FOnFilterChanged,OnFilterChanged)
```

Границы Ctags · строки 73–85

```
79 Объявляет — typename SBasicFilterBar<TFilterType>::FArguments Args;
80 Записывает в Args._OnFilterChanged значение InArgs._OnFilterChanged
81 Записывает в Args._CustomFilters значение InArgs._CustomFilters
82 Записывает в Args._UseSectionsForCategories значение true
84 Вызывает SBasicFilterBar<TFilterType>::Construct(Args.FilterPillStyle(EFilterPillStyle::Basic))
```

<a id="sym-74612"></a>

## SLiveLinkFilterBar::MakeAddFilterMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 88 · function

```
TSharedRef<SWidget> SLiveLinkFilterBar::MakeAddFilterMenu()
```

AST · строки 88–116

```
90 Объявляет — const FName FilterMenuName = "LiveLinkFilterBar.FilterMenu";
91 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
93   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
94   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
95   Записывает в Menu->bCloseSelfOnly значение true
97   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>()) { Context->PopulateFilterMenu.ExecuteIfBound(InMenu); Context->OnExtendAddFilterMenu.ExecuteIfBound(InMenu); } }))
107 Объявляет — UFilterBarContext* FilterBarContext = NewObject<UFilterBarContext>();
108 Записывает в FilterBarContext->PopulateFilterMenu значение FOnPopulateAddFilterMenu::CreateLambda([this](UToolMenu* Menu) { Super::PopulateCommonFilterSections(Menu); Super::PopulateCustomFilters(Menu); })
113 Объявляет — FToolMenuContext ToolMenuContext(FilterBarContext);
115 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, ToolMenuContext)
```

<a id="sym-74613"></a>

## SLiveLinkFilterBar::MakeAddFilterMenu::__anon764cac5c0102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 98 · function

```
SLiveLinkFilterBar::MakeAddFilterMenu::__anon764cac5c0102(UToolMenu* InMenu)
```

Лямбда AST · строки 98–104

```
97 Захват лямбды — []
99 Если (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>())
101   Вызывает Context->PopulateFilterMenu.ExecuteIfBound(InMenu)
102   Вызывает Context->OnExtendAddFilterMenu.ExecuteIfBound(InMenu)
```

<a id="sym-74614"></a>

## SLiveLinkFilterBar::MakeAddFilterMenu::__anon764cac5c0202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 109 · function

```
SLiveLinkFilterBar::MakeAddFilterMenu::__anon764cac5c0202(UToolMenu* Menu)
```

Лямбда AST · строки 109–112

```
108 Захват лямбды — [this]
110 Вызывает Super::PopulateCommonFilterSections(Menu)
111 Вызывает Super::PopulateCustomFilters(Menu)
```

<a id="sym-74615"></a>

## SVirtualSubjectCreateDialog::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 124 · function

```
SVirtualSubjectCreateDialog::SLATE_BEGIN_ARGS(SVirtualSubjectCreateDialog)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-74616"></a>

## SVirtualSubjectCreateDialog::SLATE_ARGUMENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 127 · function

```
SVirtualSubjectCreateDialog::SLATE_ARGUMENT(FLiveLinkClient *,LiveLinkClient)
```

Границы Ctags · строки 127–228

```
135 Объявляет — static const FName DefaultVirtualSubjectName = TEXT("Virtual");
137 Записывает в bOkClicked значение false
138 Записывает в VirtualSubjectClass значение InArgs._DefaultClass
139 Записывает в bCreatedWithDefaultClass значение InArgs._DefaultClass != nullptr
140 Записывает в LiveLinkClient значение InArgs._LiveLinkClient
142 Вызывает check(LiveLinkClient)
144 Объявляет — int32 NumVirtualSubjects = Algo::TransformAccumulate(LiveLinkClient->GetSubjects(true, true), [this](const FLiveLinkSubjectKey& SubjectKey) { return LiveLinkClient->IsVirtualSubject(SubjectKey) ? 1 : 0; }, 0);
148 Записывает в VirtualSubjectName значение DefaultVirtualSubjectName
150 Если (NumVirtualSubjects > 0)
152   Записывает в VirtualSubjectName значение *FString::Printf(TEXT("%s %d"), *DefaultVirtualSubjectName.ToString(), NumVirtualSubjects + 1)
155 Объявляет — TArray<FGuid> Sources = LiveLinkClient->GetVirtualSources();
156 Вызывает check(Sources.Num() > 0)
157 Записывает в VirtualSourceGuid значение Sources[0]
159 Объявляет — TSharedPtr<STextEntryPopup> TextEntry;
160 Вызывает SAssignNew(TextEntry, STextEntryPopup) .Label(LOCTEXT("AddVirtualSubjectName", "New Virtual Subject Name")) .DefaultText(FText::FromName(VirtualSubjectName)) .OnTextChanged(this, &SVirtualSubjectCreateDialog::HandleAddVirtualSubjectChanged)
165 Записывает в VirtualSubjectTextWidget значение TextEntry
167 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) [ SNew(SBox) [ SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) .AutoHeight() [ TextEntry->AsShared() ] + SVerticalBox::Slot() .FillHeight(VirtualSubjectClass == nullptr ? 1.0 : 0.0) [ SNew(SBorder) .Visibility(VirtualSubjectClass == nullptr ? EVisibility::Visible : EVisibility::Collapsed) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Content() [ SAssignNew(RoleClassPicker, SVerticalBox) ] ] // Ok/Cancel buttons + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .VAlign(VAlign_Bottom) .Padding(8) [ SNew(SUniformGridPanel) .SlotPadding(FAppStyle::GetMargin("StandardDialog.SlotPadding")) .MinDesiredSlotWidth(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotWidth")) .MinDesiredSlotHeight(FAppStyle::GetFloat("StandardDialog.MinDesiredSlotHeight")) + SUniformGridPanel::Slot(0, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SVirtualSubjectCreateDialog::OkClicked) .Text(LOCTEXT("AddVirtualSubjectAdd", "Add")) .IsEnabled(this, &SVirtualSubjectCreateDialog::IsVirtualSubjectClassSelected) ] + SUniformGridPanel::Slot(1, 0) [ SNew(SButton) .HAlign(HAlign_Center) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .OnClicked(this, &SVirtualSubjectCreateDialog::CancelClicked) .Text(LOCTEXT("AddVirtualSubjectCancel", "Cancel")) ] ] ] ] ]
227 Вызывает MakeRoleClassPicker()
```

<a id="sym-74617"></a>

## SVirtualSubjectCreateDialog::SLATE_ARGUMENT::__anon764cac5c0302

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 145 · function

```
SVirtualSubjectCreateDialog::SLATE_ARGUMENT::__anon764cac5c0302(const FLiveLinkSubjectKey& SubjectKey)
```

Лямбда AST · строки 145–147

```
144 Захват лямбды — [this]
146 Возвращает LiveLinkClient->IsVirtualSubject(SubjectKey) ? 1 : 0
```

<a id="sym-74618"></a>

## SVirtualSubjectCreateDialog::IsVirtualSubjectClassSelected

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 230 · function

```
bool SVirtualSubjectCreateDialog::IsVirtualSubjectClassSelected() const
```

Результат определяет оператор != для левого операнда VirtualSubjectClass и правого операнда nullptr.

AST · строки 230–233

```
232 Возвращает VirtualSubjectClass != nullptr
```

<a id="sym-74619"></a>

## SVirtualSubjectCreateDialog::ConfigureVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 235 · function

```
bool SVirtualSubjectCreateDialog::ConfigureVirtualSubject()
```

AST · строки 235–252

```
237 Объявляет — const double WindowHeight = bCreatedWithDefaultClass ? 100 : 300;
238 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("CreateVirtualSubjectCreation", "Create Virtual Subject")) .ClientSize(FVector2D(400, WindowHeight)) .SupportsMinimize(false) .SupportsMaximize(false) [ AsShared() ];
247 Записывает в PickerWindow значение Window
249 Вызывает GEditor->EditorAddModalWindow(Window)
251 Возвращает bOkClicked
```

<a id="sym-74620"></a>

## SVirtualSubjectCreateDialog::FLiveLinkRoleClassFilter::FLiveLinkRoleClassFilter

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 260 · prototype

```
SVirtualSubjectCreateDialog::FLiveLinkRoleClassFilter::FLiveLinkRoleClassFilter()
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-74621"></a>

## SVirtualSubjectCreateDialog::FLiveLinkRoleClassFilter::IsClassAllowed

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 262 · function

```
bool SVirtualSubjectCreateDialog::FLiveLinkRoleClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 262–269

```
264 Если (InClass->IsChildOf(ULiveLinkVirtualSubject::StaticClass()))
266   Возвращает InClass->GetDefaultObject<ULiveLinkVirtualSubject>()->GetRole() != nullptr && !InClass->HasAnyClassFlags(CLASS_Abstract | CLASS_HideDropDown | CLASS_Deprecated)
268 Возвращает false
```

<a id="sym-74622"></a>

## SVirtualSubjectCreateDialog::FLiveLinkRoleClassFilter::IsUnloadedClassAllowed

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 271 · function

```
bool SVirtualSubjectCreateDialog::FLiveLinkRoleClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 271–274

```
273 Возвращает InUnloadedClassData->IsChildOf(ULiveLinkVirtualSubject::StaticClass())
```

<a id="sym-74623"></a>

## SVirtualSubjectCreateDialog::MakeRoleClassPicker

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 278 · function

```
void SVirtualSubjectCreateDialog::MakeRoleClassPicker()
```

AST · строки 278–302

```
281 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
284 Объявляет — FClassViewerInitializationOptions Options;
285 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
287 Вызывает Options.ClassFilters.Add(MakeShared<FLiveLinkRoleClassFilter>())
289 Вызывает RoleClassPicker->ClearChildren()
290 Операция — RoleClassPicker->AddSlot() .AutoHeight() [ SNew(STextBlock) .Text(LOCTEXT("VirtualSubjectRole", "Virtual Subject Role:")) .ShadowOffset(FVector2D(1.0f, 1.0f)) ]
298 Операция — RoleClassPicker->AddSlot() [ ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateSP(this, &SVirtualSubjectCreateDialog::OnClassPicked)) ]
```

<a id="sym-74624"></a>

## SVirtualSubjectCreateDialog::OnClassPicked

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 305 · function

```
void SVirtualSubjectCreateDialog::OnClassPicked(UClass * ChosenClass)
```

Выполняет присваивание VirtualSubjectClass из ChosenClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в VirtualSubjectClass значение ChosenClass
```

<a id="sym-74625"></a>

## SVirtualSubjectCreateDialog::OkClicked

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 311 · function

```
FReply SVirtualSubjectCreateDialog::OkClicked()
```

AST · строки 311–322

```
313 Если (LiveLinkClient)
315   Объявляет — const FLiveLinkSubjectKey NewVirtualSubjectKey(VirtualSourceGuid, VirtualSubjectName);
316   Вызывает LiveLinkClient->AddVirtualSubject(NewVirtualSubjectKey, VirtualSubjectClass)
319 Вызывает CloseDialog(true)
321 Возвращает FReply::Handled()
```

<a id="sym-74626"></a>

## SVirtualSubjectCreateDialog::CloseDialog

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 325 · function

```
void SVirtualSubjectCreateDialog::CloseDialog(bool bWasPicked=false)
```

AST · строки 325–332

```
327 Записывает в bOkClicked значение bWasPicked
328 Если (PickerWindow.IsValid())
330   Вызывает PickerWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-74627"></a>

## SVirtualSubjectCreateDialog::CancelClicked

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 335 · function

```
FReply SVirtualSubjectCreateDialog::CancelClicked()
```

AST · строки 335–339

```
337 Вызывает CloseDialog()
338 Возвращает FReply::Handled()
```

<a id="sym-74628"></a>

## SVirtualSubjectCreateDialog::OnKeyDown

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 342 · function

```
FReply SVirtualSubjectCreateDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 342–350

```
344 Если (InKeyEvent.GetKey() == EKeys::Escape)
346   Вызывает CloseDialog()
347   Возвращает FReply::Handled()
349 Возвращает SWidget::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-74629"></a>

## SVirtualSubjectCreateDialog::HandleAddVirtualSubjectChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 353 · function

```
void SVirtualSubjectCreateDialog::HandleAddVirtualSubjectChanged(const FText & NewSubjectName)
```

AST · строки 353–376

```
355 Объявляет — TSharedPtr<STextEntryPopup> VirtualSubjectTextWidgetPin = VirtualSubjectTextWidget.Pin();
356 Если (VirtualSubjectTextWidgetPin.IsValid())
358   Объявляет — TArray<FLiveLinkSubjectKey> SubjectKey = LiveLinkClient->GetSubjects(true, true);
359   Объявляет — FName SubjectName = *NewSubjectName.ToString();
360   Объявляет — const FLiveLinkSubjectKey ThisSubjectKey(VirtualSourceGuid, SubjectName);
362   Если (SubjectName.IsNone())
364     Вызывает VirtualSubjectTextWidgetPin->SetError(LOCTEXT("VirtualInvalidName", "Invalid Virtual Subject"))
366   Иначе
366     Если (SubjectKey.FindByPredicate([ThisSubjectKey](const FLiveLinkSubjectKey& Key) { return Key == ThisSubjectKey; }))
368       Вызывает VirtualSubjectTextWidgetPin->SetError(LOCTEXT("VirtualExistingName", "Subject already exist"))
370     Иначе
372       Записывает в VirtualSubjectName значение SubjectName
373       Вызывает VirtualSubjectTextWidgetPin->SetError(FText::GetEmpty())
```

<a id="sym-74630"></a>

## SVirtualSubjectCreateDialog::HandleAddVirtualSubjectChanged::__anon764cac5c0402

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 366 · function

```
SVirtualSubjectCreateDialog::HandleAddVirtualSubjectChanged::__anon764cac5c0402(const FLiveLinkSubjectKey& Key)
```

Лямбда AST · строки 366–366

```
366 Захват лямбды — [ThisSubjectKey]
366 Возвращает Key == ThisSubjectKey
```

<a id="sym-74631"></a>

## UE::LiveLink::CreateSourcesDetailsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 414 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<IDetailsView> UE::LiveLink::CreateSourcesDetailsView(const TSharedPtr<FLiveLinkSourcesView> & InSourcesView,const TAttribute<bool> & bInReadOnly)
```

AST · строки 414–433

```
416 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
418 Объявляет — FDetailsViewArgs DetailsViewArgs;
419 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
420 Записывает в DetailsViewArgs.bLockable значение false
421 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
422 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
423 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
424 Объявляет — TSharedPtr<IDetailsView> SettingsDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
426 Вызывает SettingsDetailsView->OnFinishedChangingProperties().AddRaw(InSourcesView.Get(), &FLiveLinkSourcesView::OnPropertyChanged)
427 Вызывает SettingsDetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda( [bInReadOnly]() { return !bInReadOnly.Get(); }))
432 Возвращает SettingsDetailsView
```

<a id="sym-74632"></a>

## UE::LiveLink::CreateSourcesDetailsView::__anon764cac5c0502

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 428 · function

```
UE::LiveLink::CreateSourcesDetailsView::__anon764cac5c0502()
```

Лямбда AST · строки 428–430

```
428 Захват лямбды — [bInReadOnly]
429 Возвращает !bInReadOnly.Get()
```

<a id="sym-74633"></a>

## UE::LiveLink::CreateSourcesDetailsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 436 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TSharedPtr<IDetailsView> UE::LiveLink::CreateSourcesDetailsView(FOnFinishedChangingProperties InChangedPropertiesDelegate,const TAttribute<bool> & bInReadOnly)
```

AST · строки 436–455

```
438 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
440 Объявляет — FDetailsViewArgs DetailsViewArgs;
441 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
442 Записывает в DetailsViewArgs.bLockable значение false
443 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
444 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
445 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
446 Объявляет — TSharedPtr<IDetailsView> SettingsDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
448 Записывает в SettingsDetailsView->OnFinishedChangingProperties() значение InChangedPropertiesDelegate
449 Вызывает SettingsDetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda( [bInReadOnly](){ return !bInReadOnly.Get(); }))
454 Возвращает SettingsDetailsView
```

<a id="sym-74634"></a>

## UE::LiveLink::CreateSourcesDetailsView::__anon764cac5c0602

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 450 · function

```
UE::LiveLink::CreateSourcesDetailsView::__anon764cac5c0602()
```

Лямбда AST · строки 450–452

```
450 Захват лямбды — [bInReadOnly]
451 Возвращает !bInReadOnly.Get()
```

<a id="sym-74635"></a>

## UE::LiveLink::CreateSubjectsDetailsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 457 · function

```
TSharedPtr<SLiveLinkDataView> UE::LiveLink::CreateSubjectsDetailsView(FLiveLinkClient * InLiveLinkClient,const TAttribute<bool> & bInReadOnly)
```

AST · строки 457–461

```
459 Возвращает SNew(SLiveLinkDataView, InLiveLinkClient) .ReadOnly(bInReadOnly)
```

<a id="sym-74636"></a>

## UE::LiveLink::CreateDevicesDetailsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 463 · function

```
TSharedPtr<IDetailsView> UE::LiveLink::CreateDevicesDetailsView(FOnFinishedChangingProperties OnFinishedChangingProperties,const TAttribute<bool> & bInReadOnly)
```

AST · строки 463–482

```
465 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
467 Объявляет — FDetailsViewArgs DetailsViewArgs;
468 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
469 Записывает в DetailsViewArgs.bLockable значение false
470 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
471 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
472 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
473 Объявляет — TSharedPtr<IDetailsView> SettingsDetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
475 Записывает в SettingsDetailsView->OnFinishedChangingProperties() значение OnFinishedChangingProperties
476 Вызывает SettingsDetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda( [bInReadOnly]() { return !bInReadOnly.Get(); }))
481 Возвращает SettingsDetailsView
```

<a id="sym-74637"></a>

## UE::LiveLink::CreateDevicesDetailsView::__anon764cac5c0702

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 477 · function

```
UE::LiveLink::CreateDevicesDetailsView::__anon764cac5c0702()
```

Лямбда AST · строки 477–479

```
477 Захват лямбды — [bInReadOnly]
478 Возвращает !bInReadOnly.Get()
```

<a id="sym-74638"></a>

## UE::LiveLink::OnSourceCreated

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 484 · function

```
void UE::LiveLink::OnSourceCreated(TSharedPtr<ILiveLinkSource> NewSource,FString ConnectionString,TSubclassOf<ULiveLinkSourceFactory> Factory)
```

AST · строки 484–506

```
486 Объявляет — FLiveLinkClient* LiveLinkClient = (FLiveLinkClient*)&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
488 Если (NewSource.IsValid())
490   Объявляет — FGuid NewSourceGuid = LiveLinkClient->AddSource(NewSource);
491   Если (NewSourceGuid.IsValid())
493     Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(NewSourceGuid))
495       Записывает в Settings->ConnectionString значение ConnectionString
496       Записывает в Settings->Factory значение Factory
501 Если (SourceCreationWindow)
503   Вызывает SourceCreationWindow->RequestDestroyWindow()
504   Вызывает SourceCreationWindow.Reset()
```

<a id="sym-74639"></a>

## UE::LiveLink::OpenCreateMenuWindow

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 508 · function

```
void UE::LiveLink::OpenCreateMenuWindow(TArray<TObjectPtr<ULiveLinkSourceFactory>> Factories,int32 FactoryIndex)
```

AST · строки 508–532

```
510 Если (Factories.IsValidIndex(FactoryIndex))
512   Если (ULiveLinkSourceFactory* FactoryInstance = Factories[FactoryIndex])
514     Объявляет — TSharedPtr<SWidget> Widget = FactoryInstance->BuildCreationPanel(ULiveLinkSourceFactory::FOnLiveLinkSourceCreated::CreateStatic(&OnSourceCreated, TSubclassOf<ULiveLinkSourceFactory>(FactoryInstance->GetClass())));
515     Если (Widget.IsValid())
517       Объявляет — FText CreateText = FText::Format(LOCTEXT("CreateSourceLabel", "Create {0} connection"), FactoryInstance->GetSourceDisplayName());
518       Записывает в SourceCreationWindow значение SNew(SWindow) .Title(CreateText) .ClientSize(FVector2D(400, 150)) .SizingRule(ESizingRule::Autosized) .SupportsMinimize(false) .SupportsMaximize(false) [ Widget.ToSharedRef() ]
528       Вызывает GEditor->EditorAddModalWindow(SourceCreationWindow.ToSharedRef())
```

<a id="sym-74640"></a>

## UE::LiveLink::ExecuteCreateSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 534 · function

```
void UE::LiveLink::ExecuteCreateSource(TArray<TObjectPtr<ULiveLinkSourceFactory>> Factories,int32 FactoryIndex)
```

AST · строки 534–543

```
536 Если (Factories.IsValidIndex(FactoryIndex))
538   Если (ULiveLinkSourceFactory* FactoryInstance = Factories[FactoryIndex])
540     Вызывает OnSourceCreated(FactoryInstance->CreateSource(FString()), FString(), FactoryInstance->GetClass())
```

<a id="sym-74641"></a>

## UE::LiveLink::AddVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 545 · function

```
void UE::LiveLink::AddVirtualSubject()
```

AST · строки 545–557

```
547 Объявляет — FLiveLinkClient* LiveLinkClient = (FLiveLinkClient*)&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
549 Объявляет — const TSubclassOf<ULiveLinkVirtualSubject> Subclass = GetDefault<ULiveLinkSettings>()->DefaultVirtualSubjectClass;
551 Объявляет — TSharedRef<SVirtualSubjectCreateDialog> Dialog = SNew(SVirtualSubjectCreateDialog) .DefaultClass(Subclass) .LiveLinkClient(LiveLinkClient);
556 Вызывает Dialog->ConfigureVirtualSubject()
```

<a id="sym-74642"></a>

## UE::LiveLink::GetAllSourceFactories

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 559 · function

```
TArray<TObjectPtr<ULiveLinkSourceFactory>> UE::LiveLink::GetAllSourceFactories()
```

AST · строки 559–579

```
561 Объявляет — TArray<TObjectPtr<ULiveLinkSourceFactory>> Factories;
563 Объявляет — TArray<UClass*> Results;
564 Вызывает GetDerivedClasses(ULiveLinkSourceFactory::StaticClass(), Results, true)
565 Перебор — for (UClass* SourceFactory : Results)
567   Если (!SourceFactory->HasAllClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists) && CastChecked<ULiveLinkSourceFactory>(SourceFactory->GetDefaultObject())->IsEnabled())
569     Вызывает Factories.Add(NewObject<ULiveLinkSourceFactory>(GetTransientPackage(), SourceFactory))
573 Вызывает Algo::StableSort(Factories, [](ULiveLinkSourceFactory* LHS, ULiveLinkSourceFactory* RHS) { return LHS->GetSourceDisplayName().CompareTo(RHS->GetSourceDisplayName()) <= 0; })
578 Возвращает Factories
```

<a id="sym-74643"></a>

## UE::LiveLink::GetAllSourceFactories::__anon764cac5c0802

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 574 · function

```
UE::LiveLink::GetAllSourceFactories::__anon764cac5c0802(ULiveLinkSourceFactory* LHS, ULiveLinkSourceFactory* RHS)
```

Лямбда AST · строки 574–576

```
573 Захват лямбды — []
575 Возвращает LHS->GetSourceDisplayName().CompareTo(RHS->GetSourceDisplayName()) <= 0
```

<a id="sym-74644"></a>

## UE::LiveLink::GenerateSourceMenuEntries

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 581 · function

```
void UE::LiveLink::GenerateSourceMenuEntries(const TArray<TObjectPtr<ULiveLinkSourceFactory>> & Factories,FMenuBuilder & MenuBuilder)
```

AST · строки 581–647

```
583 Вызывает MenuBuilder.BeginSection("SourceSection", LOCTEXT("Sources", "Live Link Sources"))
585 Цикл — for (int32 FactoryIndex = 0; FactoryIndex < Factories.Num(); ++FactoryIndex)
587   Объявляет — ULiveLinkSourceFactory* FactoryInstance = Factories[FactoryIndex];
588   Если (FactoryInstance)
590     Объявляет — ULiveLinkSourceFactory::EMenuType MenuType = FactoryInstance->GetMenuType();
592     Если (MenuType == ULiveLinkSourceFactory::EMenuType::SubPanel)
594       Вызывает MenuBuilder.AddMenuEntry( FactoryInstance->GetSourceDisplayName(), FactoryInstance->GetSourceTooltip(), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(OpenCreateMenuWindow, Factories, FactoryIndex) ), NAME_None, EUserInterfaceActionType::Button)
604     Иначе
604       Если (MenuType == ULiveLinkSourceFactory::EMenuType::MenuEntry)
606         Вызывает MenuBuilder.AddMenuEntry( FactoryInstance->GetSourceDisplayName(), FactoryInstance->GetSourceTooltip(), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(ExecuteCreateSource, Factories, FactoryIndex) ), NAME_None, EUserInterfaceActionType::Button)
616       Иначе
618         Вызывает MenuBuilder.AddMenuEntry( FactoryInstance->GetSourceDisplayName(), FactoryInstance->GetSourceTooltip(), FSlateIcon(), FUIAction( FExecuteAction(), FCanExecuteAction::CreateLambda([]() { return false; }) ), NAME_None, EUserInterfaceActionType::Button)
632 Вызывает MenuBuilder.EndSection()
634 Вызывает MenuBuilder.BeginSection("VirtualSourceSection", LOCTEXT("VirtualSources", "Live Link VirtualSubject Sources"))
636 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AddVirtualSubject", "Add Virtual Subject"), LOCTEXT("AddVirtualSubject_Tooltip", "Adds a new virtual subject to Live Link. Instead of coming from a source a virtual subject is a combination of 2 or more real subjects"), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&AddVirtualSubject) ), NAME_None, EUserInterfaceActionType::Button)
646 Вызывает MenuBuilder.EndSection()
```

<a id="sym-74645"></a>

## UE::LiveLink::GenerateSourceMenuEntries::__anon764cac5c0902

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 624 · function

```
UE::LiveLink::GenerateSourceMenuEntries::__anon764cac5c0902()
```

Лямбда AST · строки 624–624

```
624 Захват лямбды — []
624 Возвращает false
```

<a id="sym-74646"></a>

## FLiveLinkSourceUIEntry::GetGuid

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 651 · function

```
FGuid FLiveLinkSourceUIEntry::GetGuid() const
```

AST · строки 651–654

```
653 Возвращает EntryGuid
```

<a id="sym-74647"></a>

## FLiveLinkSourceUIEntry::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 655 · function

```
FText FLiveLinkSourceUIEntry::GetSourceType() const
```

Возвращает результат Client->GetSourceType с аргументами EntryGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает Client->GetSourceType(EntryGuid)
```

<a id="sym-74648"></a>

## FLiveLinkSourceUIEntry::GetMachineName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 659 · function

```
FText FLiveLinkSourceUIEntry::GetMachineName() const
```

Возвращает результат Client->GetSourceMachineName с аргументами EntryGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–662

```
661 Возвращает Client->GetSourceMachineName(EntryGuid)
```

<a id="sym-74649"></a>

## FLiveLinkSourceUIEntry::GetStatus

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 663 · function

```
FText FLiveLinkSourceUIEntry::GetStatus() const
```

Возвращает результат Client->GetSourceStatus с аргументами EntryGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–666

```
665 Возвращает Client->GetSourceStatus(EntryGuid)
```

<a id="sym-74650"></a>

## FLiveLinkSourceUIEntry::GetSourceSettings

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 667 · function

```
ULiveLinkSourceSettings * FLiveLinkSourceUIEntry::GetSourceSettings() const
```

Возвращает результат Client->GetSourceSettings с аргументами EntryGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает Client->GetSourceSettings(EntryGuid)
```

<a id="sym-74651"></a>

## FLiveLinkSourceUIEntry::RemoveFromClient

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 671 · function

```
void FLiveLinkSourceUIEntry::RemoveFromClient() const
```

Передаёт управление Client->RemoveSource с аргументами EntryGuid. Сам вызов записан как отдельная инструкция.

AST · строки 671–674

```
673 Вызывает Client->RemoveSource(EntryGuid)
```

<a id="sym-74652"></a>

## FLiveLinkSourceUIEntry::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 675 · function

```
FText FLiveLinkSourceUIEntry::GetDisplayName() const
```

Возвращает результат GetSourceType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–678

```
677 Возвращает GetSourceType()
```

<a id="sym-74653"></a>

## FLiveLinkSourceUIEntry::GetToolTip

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 679 · function

```
FText FLiveLinkSourceUIEntry::GetToolTip() const
```

Возвращает результат Client->GetSourceToolTip с аргументами EntryGuid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает Client->GetSourceToolTip(EntryGuid)
```

<a id="sym-74654"></a>

## FLiveLinkSubjectUIEntry::FLiveLinkSubjectUIEntry

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 684 · function

```
FLiveLinkSubjectUIEntry::FLiveLinkSubjectUIEntry(const FLiveLinkSubjectKey & InSubjectKey,FLiveLinkClient * InClient,bool bInIsSource)
```

AST · строки 684–698

```
685 Инициализирует — : SubjectKey(InSubjectKey) , Client(InClient)
688 Если (Client)
690   Записывает в bIsVirtualSubject значение Client->IsVirtualSubject(InSubjectKey)
694   Записывает в bIsPlaybackSource значение IsSource() && Client->GetSourceSettings(SubjectKey.Source)->GetName().Contains(TEXT("Playback"))
697 Записывает в Type значение bInIsSource ? ELiveLinkEntryType::Source : ELiveLinkEntryType::Subject
```

<a id="sym-74655"></a>

## FLiveLinkSubjectUIEntry::FLiveLinkSubjectUIEntry

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 700 · function

```
FLiveLinkSubjectUIEntry::FLiveLinkSubjectUIEntry(FLiveLinkClient * InClient,ELiveLinkEntryType InType)
```

AST · строки 700–710

```
701 Инициализирует — : Client(InClient) , Type(InType)
704 Если (Client)
708   Записывает в bIsPlaybackSource значение IsSource() && Client->GetSourceSettings(SubjectKey.Source)->GetName().Contains(TEXT("Playback"))
```

<a id="sym-74656"></a>

## FLiveLinkSubjectUIEntry::IsSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 712 · function

```
bool FLiveLinkSubjectUIEntry::IsSubject() const
```

Результат определяет оператор == для левого операнда Type и правого операнда ELiveLinkEntryType::Subject.

AST · строки 712–715

```
714 Возвращает Type == ELiveLinkEntryType::Subject
```

<a id="sym-74657"></a>

## FLiveLinkSubjectUIEntry::IsSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 717 · function

```
bool FLiveLinkSubjectUIEntry::IsSource() const
```

Результат определяет оператор == для левого операнда Type и правого операнда ELiveLinkEntryType::Source.

AST · строки 717–720

```
719 Возвращает Type == ELiveLinkEntryType::Source
```

<a id="sym-74658"></a>

## FLiveLinkSubjectUIEntry::IsDevice

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 722 · function

```
bool FLiveLinkSubjectUIEntry::IsDevice() const
```

Результат определяет оператор == для левого операнда Type и правого операнда ELiveLinkEntryType::Device.

AST · строки 722–725

```
724 Возвращает Type == ELiveLinkEntryType::Device
```

<a id="sym-74659"></a>

## FLiveLinkSubjectUIEntry::IsVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 727 · function

```
bool FLiveLinkSubjectUIEntry::IsVirtualSubject() const
```

AST · строки 727–730

```
729 Возвращает IsSubject() && bIsVirtualSubject
```

<a id="sym-74660"></a>

## FLiveLinkSubjectUIEntry::GetSettings

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 732 · function

```
UObject * FLiveLinkSubjectUIEntry::GetSettings() const
```

AST · строки 732–746

```
734 Если (IsSource())
736   Возвращает Client->GetSourceSettings(SubjectKey.Source)
738 Иначе
738   Если (IsSubject())
740     Возвращает Client->GetSubjectSettings(SubjectKey)
742   Иначе
744     Возвращает WeakDevice.Get()
```

<a id="sym-74661"></a>

## FLiveLinkSubjectUIEntry::IsSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 748 · function

```
bool FLiveLinkSubjectUIEntry::IsSubjectEnabled() const
```

AST · строки 748–751

```
750 Возвращает IsSubject() ? Client->IsSubjectEnabled(SubjectKey, false) : false
```

<a id="sym-74662"></a>

## FLiveLinkSubjectUIEntry::IsSubjectValid

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 753 · function

```
bool FLiveLinkSubjectUIEntry::IsSubjectValid() const
```

AST · строки 753–756

```
755 Возвращает IsSubject() ? Client->IsSubjectValid(SubjectKey) : false
```

<a id="sym-74663"></a>

## FLiveLinkSubjectUIEntry::IsPlaybackSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 758 · function

```
bool FLiveLinkSubjectUIEntry::IsPlaybackSource() const
```

AST · строки 758–761

```
760 Возвращает bIsPlaybackSource
```

<a id="sym-74664"></a>

## FLiveLinkSubjectUIEntry::SetSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 763 · function

```
void FLiveLinkSubjectUIEntry::SetSubjectEnabled(bool bIsEnabled)
```

AST · строки 763–769

```
765 Если (IsSubject())
767   Вызывает Client->SetSubjectEnabled(SubjectKey, bIsEnabled)
```

<a id="sym-74665"></a>

## FLiveLinkSubjectUIEntry::GetItemText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 771 · function

```
FText FLiveLinkSubjectUIEntry::GetItemText() const
```

AST · строки 771–796

```
773 Выбор ветви — switch (Type)
775   Ветка ELiveLinkEntryType::SourcesHeader
776     Возвращает LOCTEXT("SourcesLabel", "Sources")
777   Ветка ELiveLinkEntryType::DevicesHeader
778     Возвращает LOCTEXT("DevicesLabel", "Devices")
779   Ветка ELiveLinkEntryType::Subject
780     Возвращает Client->GetSubjectDisplayName(SubjectKey)
781   Ветка ELiveLinkEntryType::Source
782     Возвращает Client->GetSourceNameOverride(SubjectKey)
783   Ветка ELiveLinkEntryType::Device
785     Объявляет — FText Name;
786     Если (TStrongObjectPtr<ULiveLinkDevice> Device = WeakDevice.Pin())
788       Записывает в Name значение Device->GetDisplayName()
790     Возвращает Name
792   Ветка default
793     Вызывает checkNoEntry()
794     Возвращает FText::GetEmpty()
```

<a id="sym-74666"></a>

## FLiveLinkSubjectUIEntry::GetMachineName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 798 · function

```
FText FLiveLinkSubjectUIEntry::GetMachineName() const
```

AST · строки 798–806

```
800 Если (IsSource())
802   Возвращает Client->GetSourceMachineName(SubjectKey.Source)
805 Возвращает FText::GetEmpty()
```

<a id="sym-74667"></a>

## FLiveLinkSubjectUIEntry::GetItemRole

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 808 · function

```
TSubclassOf<ULiveLinkRole> FLiveLinkSubjectUIEntry::GetItemRole() const
```

AST · строки 808–811

```
810 Возвращает IsSubject() ? Client->GetSubjectRole_AnyThread(SubjectKey) : TSubclassOf<ULiveLinkRole>()
```

<a id="sym-74668"></a>

## FLiveLinkSubjectUIEntry::GetItemTranslatedRole

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 813 · function

```
TSubclassOf<ULiveLinkRole> FLiveLinkSubjectUIEntry::GetItemTranslatedRole() const
```

AST · строки 813–816

```
815 Возвращает IsSubject() ? Client->GetSubjectTranslatedRole_AnyThread(SubjectKey) : TSubclassOf<ULiveLinkRole>()
```

<a id="sym-74669"></a>

## FLiveLinkSubjectUIEntry::RemoveFromClient

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 818 · function

```
void FLiveLinkSubjectUIEntry::RemoveFromClient() const
```

AST · строки 818–838

```
820 Выбор ветви — switch (Type)
822   Ветка ELiveLinkEntryType::Subject
823     Вызывает Client->RemoveSubject_AnyThread(SubjectKey)
824     Выходит из ближайшего цикла или switch — break;
825   Ветка ELiveLinkEntryType::Source
826     Вызывает Client->RemoveSource(SubjectKey.Source)
827     Выходит из ближайшего цикла или switch — break;
828   Ветка ELiveLinkEntryType::Device
830     Если (ULiveLinkDevice* Device = WeakDevice.Get())
832       Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
833       Вызывает Subsystem->RemoveDevice(Device)
835     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-74670"></a>

## FLiveLinkSubjectUIEntry::PauseSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 840 · function

```
void FLiveLinkSubjectUIEntry::PauseSubject()
```

AST · строки 840–850

```
842 Если (IsPaused())
844   Вызывает Client->UnpauseSubject_AnyThread(SubjectKey.SubjectName)
846 Иначе
848   Вызывает Client->PauseSubject_AnyThread(SubjectKey.SubjectName)
```

<a id="sym-74671"></a>

## FLiveLinkSubjectUIEntry::IsPaused

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 852 · function

```
bool FLiveLinkSubjectUIEntry::IsPaused() const
```

AST · строки 852–855

```
854 Возвращает Client->GetSubjectState(SubjectKey.SubjectName) == ELiveLinkSubjectState::Paused
```

<a id="sym-74672"></a>

## FLiveLinkSubjectUIEntry::GetFilterText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 857 · function

```
void FLiveLinkSubjectUIEntry::GetFilterText(TArray<FString> & OutStrings) const
```

AST · строки 857–860

```
859 Вызывает OutStrings.Add(GetItemText().ToString())
```

<a id="sym-74673"></a>

## SLiveLinkClientPanelSubjectRow::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 865 · function

```
SLiveLinkClientPanelSubjectRow::SLATE_BEGIN_ARGS(SLiveLinkClientPanelSubjectRow)
```

AST · строки 865–865

```
865 Пустое тело функции.
```

<a id="sym-74674"></a>

## SLiveLinkClientPanelSubjectRow::SLATE_ARGUMENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 867 · function

```
SLiveLinkClientPanelSubjectRow::SLATE_ARGUMENT(FLiveLinkSubjectUIEntryPtr,Entry)
```

Границы Ctags · строки 867–889

```
874 Записывает в EntryPtr значение Args._Entry
875 Записывает в bReadOnly значение Args._ReadOnly
877 Объявляет — TSharedPtr<FSlateStyleSet> StyleSet = ILiveLinkModule::Get().GetStyle();
879 Записывает в OkayIcon значение StyleSet->GetBrush("LiveLink.Subject.Okay")
880 Записывает в WarningIcon значение StyleSet->GetBrush("LiveLink.Subject.Warning")
881 Записывает в PauseIcon значение StyleSet->GetBrush("LiveLink.Subject.Pause")
883 Вызывает SMultiColumnTableRow<FLiveLinkSubjectUIEntryPtr>::Construct( FSuperRowType::FArguments() .Style(&FAppStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) .Padding(1.0f), OwnerTableView )
```

<a id="sym-74675"></a>

## SLiveLinkClientPanelSubjectRow::GenerateWidgetForColumn

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 892 · function

```
TSharedRef<SWidget> SLiveLinkClientPanelSubjectRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 892–1063

```
894 Объявляет — TDelegate<bool()> IsRowSelected = TDelegate<bool()>::CreateLambda([WeakRow = TWeakPtr<SLiveLinkClientPanelSubjectRow>(StaticCastSharedRef<SLiveLinkClientPanelSubjectRow>(AsShared()))]() -> bool { if (TSharedPtr<SLiveLinkClientPanelSubjectRow> Row = WeakRow.Pin()) { return Row->IsSelected(); } return false; });
903 Объявляет — constexpr double BaseIndent = 12.0f;
904 Если (ColumnName == UE::LiveLink::DefaultColumn::Action)
906   Если (EntryPtr->IsSubject())
908     Возвращает SNew(SCheckBox) .Visibility(this, &SLiveLinkClientPanelSubjectRow::GetVisibilityFromReadOnly) .IsChecked(MakeAttributeSP(this, &SLiveLinkClientPanelSubjectRow::GetSubjectEnabled)) .OnCheckStateChanged(this, &SLiveLinkClientPanelSubjectRow::OnEnabledChanged)
913   Иначе
913     Если (EntryPtr->IsDevice())
915       Если (TStrongObjectPtr<ULiveLinkDevice> Device = EntryPtr->WeakDevice.Pin())
917         Объявляет — FLiveLinkDeviceWidgetArguments Args;
918         Записывает в Args.IsRowSelected значение IsRowSelected
919         Возвращает Device->GenerateWidgetForColumn(UE::LiveLink::DefaultColumn::Action, Args)
922     Иначе
924       Объявляет — const float IndentAmount = EntryPtr->IsSource() ? BaseIndent : 0.f;
925       Возвращает SNew(SBox) .Padding(2.f, 0.f, 0.f, 0.f) .HAlign(HAlign_Left) [ SNew(SExpanderArrow, SharedThis(this)).IndentAmount(IndentAmount) ]
933 Иначе
933   Если (ColumnName == UE::LiveLink::DefaultColumn::Name)
935     Объявляет — FMargin Padding = EntryPtr->IsSource() || EntryPtr->IsDevice() ? FMargin(BaseIndent, 0, 0, 0) : FMargin(0);
936     Если (EntryPtr->IsSubject())
938       Записывает в Padding значение FMargin(BaseIndent * 2, 0, 0, 0)
941     Объявляет — TAttribute<FSlateFontInfo> Font;
942     Если (EntryPtr->Type == ELiveLinkEntryType::SourcesHeader || EntryPtr->Type == ELiveLinkEntryType::DevicesHeader)
944       Записывает в Font значение FCoreStyle::GetDefaultFontStyle("Bold", 10)
947     Если (EntryPtr->IsPlaybackSource())
949       Записывает в Font значение FCoreStyle::GetDefaultFontStyle("Italic", 10)
952     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(Padding) .FillWidth(1.0f) [ SNew(STextBlock) .Font(Font) .ColorAndOpacity(this, &SLiveLinkClientPanelSubjectRow::GetSubjectTextColor) .Text(MakeAttributeSP(this, &SLiveLinkClientPanelSubjectRow::GetItemText)) ]
963   Иначе
963     Если (ColumnName == UE::LiveLink::DefaultColumn::Machine)
965       Если (EntryPtr->IsSource())
967         Возвращает SNew(STextBlock) .ColorAndOpacity(this, &SLiveLinkClientPanelSubjectRow::GetSubjectTextColor) .Text(MakeAttributeSP(this, &SLiveLinkClientPanelSubjectRow::GetItemMachineName))
971       Иначе
971         Если (EntryPtr->IsDevice())
973           Если (TStrongObjectPtr<ULiveLinkDevice> Device = EntryPtr->WeakDevice.Pin())
975             Объявляет — FLiveLinkDeviceWidgetArguments Args;
976             Записывает в Args.IsRowSelected значение IsRowSelected
977             Возвращает Device->GenerateWidgetForColumn(UE::LiveLink::DefaultColumn::Machine, Args)
981     Иначе
981       Если (ColumnName == UE::LiveLink::DefaultColumn::Role)
983         Объявляет — TAttribute<FText> RoleAttribute;
985         Если (EntryPtr->IsSubject())
987           Записывает в RoleAttribute значение MakeAttributeSP(this, &SLiveLinkClientPanelSubjectRow::GetItemRole)
989         Иначе
989           Если (EntryPtr->IsPlaybackSource())
991             Записывает в RoleAttribute значение LOCTEXT("Playback", "Playback")
993           Иначе
995             Записывает в RoleAttribute значение FText::GetEmpty()
998         Объявляет — TAttribute<FSlateColor> TextColorAttribute = MakeAttributeSP(this, &SLiveLinkClientPanelSubjectRow::GetSubjectTextColor);
999         Если (EntryPtr->IsPlaybackSource())
1001           Записывает в TextColorAttribute значение FSlateColor::UseSubduedForeground()
1004         Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(TextColorAttribute) .Text(RoleAttribute) ]
1013       Иначе
1013         Если (ColumnName == UE::LiveLink::DefaultColumn::TranslatedRole)
1015           Объявляет — TAttribute<FText> TranslatedRoleAttribute = MakeAttributeSP(this, &SLiveLinkClientPanelSubjectRow::GetItemTranslatedRole);
1017           Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .ColorAndOpacity(this, &SLiveLinkClientPanelSubjectRow::GetSubjectTextColor) .Text(EntryPtr->IsSubject() ? TranslatedRoleAttribute : FText::GetEmpty()) ]
1026         Иначе
1026           Если (ColumnName == UE::LiveLink::DefaultColumn::Status)
1028             Если (EntryPtr->IsDevice())
1030               Если (TStrongObjectPtr<ULiveLinkDevice> Device = EntryPtr->WeakDevice.Pin())
1032                 Объявляет — FLiveLinkDeviceWidgetArguments Args;
1033                 Записывает в Args.IsRowSelected значение IsRowSelected
1034                 Возвращает Device->GenerateWidgetForColumn(UE::LiveLink::DefaultColumn::Status, Args)
1037             Иначе
1037               Если (EntryPtr->IsPlaybackSource())
1039                 Возвращает SNew(SBox) .WidthOverride(12.0) .HeightOverride(12.0) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .ToolTipText(LOCTEXT("PlaybackSourceToolTip", "This source is being driven by a recording.")) .Image(FAppStyle::Get().GetBrush("Animation.Forward")) ]
1049               Иначе
1051                 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SLiveLinkClientPanelSubjectRow::GetSubjectIcon) .ToolTipText(this, &SLiveLinkClientPanelSubjectRow::GetSubjectIconToolTip) ]
1062 Возвращает SNullWidget::NullWidget
```

<a id="sym-74676"></a>

## SLiveLinkClientPanelSubjectRow::GenerateWidgetForColumn::__anon764cac5c0a02

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 895 · function

```
bool SLiveLinkClientPanelSubjectRow::GenerateWidgetForColumn::__anon764cac5c0a02()
```

Лямбда AST · строки 895–901

```
894 Захват лямбды — [WeakRow = TWeakPtr<SLiveLinkClientPanelSubjectRow>(StaticCastSharedRef<SLiveLinkClientPanelSubjectRow>(AsShared()))]
896 Если (TSharedPtr<SLiveLinkClientPanelSubjectRow> Row = WeakRow.Pin())
898   Возвращает Row->IsSelected()
900 Возвращает false
```

<a id="sym-74677"></a>

## SLiveLinkClientPanelSubjectRow::GetSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1066 · function

```
ECheckBoxState SLiveLinkClientPanelSubjectRow::GetSubjectEnabled() const
```

AST · строки 1066–1066

```
1066 Возвращает EntryPtr->IsSubjectEnabled() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-74678"></a>

## SLiveLinkClientPanelSubjectRow::OnEnabledChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1067 · function

```
void SLiveLinkClientPanelSubjectRow::OnEnabledChanged(ECheckBoxState NewState)
```

Передаёт управление EntryPtr->SetSubjectEnabled с аргументами NewState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 1067–1067

```
1067 Вызывает EntryPtr->SetSubjectEnabled(NewState == ECheckBoxState::Checked)
```

<a id="sym-74679"></a>

## SLiveLinkClientPanelSubjectRow::GetItemText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1068 · function

```
FText SLiveLinkClientPanelSubjectRow::GetItemText() const
```

Возвращает результат EntryPtr->GetItemText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1068–1068

```
1068 Возвращает EntryPtr->GetItemText()
```

<a id="sym-74680"></a>

## SLiveLinkClientPanelSubjectRow::GetItemMachineName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1069 · function

```
FText SLiveLinkClientPanelSubjectRow::GetItemMachineName() const
```

Возвращает результат EntryPtr->GetMachineName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1069–1069

```
1069 Возвращает EntryPtr->GetMachineName()
```

<a id="sym-74681"></a>

## SLiveLinkClientPanelSubjectRow::GetItemRole

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1070 · function

```
FText SLiveLinkClientPanelSubjectRow::GetItemRole() const
```

AST · строки 1070–1078

```
1072 Объявляет — TSubclassOf<ULiveLinkRole> Role = EntryPtr->GetItemRole();
1073 Если (Role)
1075   Возвращает Role->GetDefaultObject<ULiveLinkRole>()->GetDisplayName()
1077 Возвращает FText::GetEmpty()
```

<a id="sym-74682"></a>

## SLiveLinkClientPanelSubjectRow::GetItemTranslatedRole

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1081 · function

```
FText SLiveLinkClientPanelSubjectRow::GetItemTranslatedRole() const
```

AST · строки 1081–1090

```
1083 Объявляет — TSubclassOf<ULiveLinkRole> TranslatedRole = EntryPtr->GetItemTranslatedRole();
1085 Если (TranslatedRole.Get())
1087   Возвращает TranslatedRole->GetDefaultObject<ULiveLinkRole>()->GetDisplayName()
1089 Возвращает FText::GetEmpty()
```

<a id="sym-74683"></a>

## SLiveLinkClientPanelSubjectRow::GetVisibilityFromReadOnly

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1093 · function

```
EVisibility SLiveLinkClientPanelSubjectRow::GetVisibilityFromReadOnly() const
```

AST · строки 1093–1096

```
1095 Возвращает bReadOnly.Get() ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-74684"></a>

## SLiveLinkClientPanelSubjectRow::GetSubjectIcon

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1099 · function

```
const FSlateBrush * SLiveLinkClientPanelSubjectRow::GetSubjectIcon() const
```

AST · строки 1099–1120

```
1101 Объявляет — const FSlateBrush* IconBrush = nullptr;
1103 Если (EntryPtr->IsSubjectEnabled())
1105   Если (!EntryPtr->IsPaused())
1107     Записывает в IconBrush значение EntryPtr->IsSubjectValid() ? OkayIcon : WarningIcon
1109   Иначе
1111     Записывает в IconBrush значение PauseIcon
1114 Иначе
1119 Возвращает IconBrush
```

<a id="sym-74685"></a>

## SLiveLinkClientPanelSubjectRow::GetSubjectIconToolTip

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1123 · function

```
FText SLiveLinkClientPanelSubjectRow::GetSubjectIconToolTip() const
```

AST · строки 1123–1137

```
1125 Объявляет — FText IconToolTip;
1127 Если (EntryPtr->IsSubjectEnabled())
1129   Записывает в IconToolTip значение EntryPtr->IsSubjectValid() ? LOCTEXT("ValidSubjectToolTip", "Subject is operating normally.") : LOCTEXT("InvalidSubjectToolTip", "Subject is invalid.")
1131 Иначе
1133   Записывает в IconToolTip значение LOCTEXT("SubjectDisabledToolTip", "Subject is disabled.")
1136 Возвращает IconToolTip
```

<a id="sym-74686"></a>

## SLiveLinkClientPanelSubjectRow::GetSubjectTextColor

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1140 · function

```
FSlateColor SLiveLinkClientPanelSubjectRow::GetSubjectTextColor() const
```

AST · строки 1140–1150

```
1142 Объявляет — FSlateColor TextColor = FSlateColor::UseForeground();
1144 Если (EntryPtr->IsSubject() && !EntryPtr->IsSubjectEnabled())
1146   Записывает в TextColor значение FSlateColor::UseSubduedForeground()
1149 Возвращает TextColor
```

<a id="sym-74687"></a>

## SLiveLinkClientPanelSourcesRow::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1166 · function

```
SLiveLinkClientPanelSourcesRow::SLATE_BEGIN_ARGS(SLiveLinkClientPanelSourcesRow)
```

AST · строки 1166–1166

```
1166 Пустое тело функции.
```

<a id="sym-74688"></a>

## SLiveLinkClientPanelSourcesRow::SLATE_ARGUMENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1168 · function

```
SLiveLinkClientPanelSourcesRow::SLATE_ARGUMENT(FLiveLinkSourceUIEntryPtr,Entry)
```

Границы Ctags · строки 1168–1183

```
1174 Записывает в EntryPtr значение Args._Entry
1175 Записывает в bReadOnly значение Args._ReadOnly
1177 Вызывает SMultiColumnTableRow<FLiveLinkSourceUIEntryPtr>::Construct( FSuperRowType::FArguments() .Style(&FAppStyle().GetWidgetStyle<FTableRowStyle>("TableView.AlternatingRow")) .Padding(1.0f), OwnerTableView )
```

<a id="sym-74689"></a>

## SLiveLinkClientPanelSourcesRow::GenerateWidgetForColumn

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1186 · function

```
TSharedRef<SWidget> SLiveLinkClientPanelSourcesRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1186–1223

```
1188 Если (ColumnName == SourceListUI::TypeColumnName)
1190   Возвращает SNew(STextBlock) .Text(EntryPtr->GetSourceType())
1193 Иначе
1193   Если (ColumnName == SourceListUI::MachineColumnName)
1195     Возвращает SNew(STextBlock) .Text(MakeAttributeSP(this, &SLiveLinkClientPanelSourcesRow::GetMachineName))
1198   Иначе
1198     Если (ColumnName == SourceListUI::StatusColumnName)
1200       Возвращает SNew(STextBlock) .Text(MakeAttributeSP(this, &SLiveLinkClientPanelSourcesRow::GetSourceStatus))
1203     Иначе
1203       Если (ColumnName == SourceListUI::ActionsColumnName)
1205         Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SLiveLinkClientPanelSourcesRow::GetVisibilityFromReadOnly) .OnClicked(this, &SLiveLinkClientPanelSourcesRow::OnRemoveClicked) .ToolTipText(LOCTEXT("RemoveSource", "Remove selected live link source")) .ContentPadding(0.f) .ForegroundColor(FSlateColor::UseForeground()) .IsFocusable(false) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.Delete")) .ColorAndOpacity(FSlateColor::UseForeground()) ]
1222 Возвращает SNullWidget::NullWidget
```

<a id="sym-74690"></a>

## SLiveLinkClientPanelSourcesRow::GetToolTipText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1225 · function

```
FText SLiveLinkClientPanelSourcesRow::GetToolTipText() const
```

Возвращает результат EntryPtr->GetToolTip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1225–1228

```
1227 Возвращает EntryPtr->GetToolTip()
```

<a id="sym-74691"></a>

## SLiveLinkClientPanelSourcesRow::GetMachineName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1231 · function

```
FText SLiveLinkClientPanelSourcesRow::GetMachineName() const
```

Возвращает результат EntryPtr->GetMachineName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1231–1234

```
1233 Возвращает EntryPtr->GetMachineName()
```

<a id="sym-74692"></a>

## SLiveLinkClientPanelSourcesRow::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1236 · function

```
FText SLiveLinkClientPanelSourcesRow::GetSourceStatus() const
```

Возвращает результат EntryPtr->GetStatus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1236–1239

```
1238 Возвращает EntryPtr->GetStatus()
```

<a id="sym-74693"></a>

## SLiveLinkClientPanelSourcesRow::OnRemoveClicked

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1241 · function

```
FReply SLiveLinkClientPanelSourcesRow::OnRemoveClicked()
```

AST · строки 1241–1245

```
1243 Вызывает EntryPtr->RemoveFromClient()
1244 Возвращает FReply::Handled()
```

<a id="sym-74694"></a>

## SLiveLinkClientPanelSourcesRow::GetVisibilityFromReadOnly

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1248 · function

```
EVisibility SLiveLinkClientPanelSourcesRow::GetVisibilityFromReadOnly() const
```

AST · строки 1248–1251

```
1250 Возвращает bReadOnly.Get() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-74695"></a>

## FLiveLinkSourcesView::FLiveLinkSourcesView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1260 · function

```
FLiveLinkSourcesView::FLiveLinkSourcesView(FLiveLinkClient * InLiveLinkClient,TSharedPtr<FUICommandList> InCommandList,TAttribute<bool> bInReadOnly,FOnSourceSelectionChanged InOnSourceSelectionChanged)
```

AST · строки 1260–1267

```
1261 Инициализирует — : Client(InLiveLinkClient) , OnSourceSelectionChangedDelegate(MoveTemp(InOnSourceSelectionChanged)) , bReadOnly(MoveTemp(bInReadOnly))
1265 Записывает в Factories значение UE::LiveLink::GetAllSourceFactories()
1266 Вызывает CreateSourcesListView(InCommandList)
```

<a id="sym-74696"></a>

## FLiveLinkSourcesView::~FLiveLinkSourcesView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1269 · function

```
FLiveLinkSourcesView::~FLiveLinkSourcesView()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами TickHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1269–1272

```
1271 Вызывает FTSTicker::RemoveTicker(TickHandle)
```

<a id="sym-74697"></a>

## FLiveLinkSourcesView::MakeSourceListViewWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1274 · function

```
TSharedRef<ITableRow> FLiveLinkSourcesView::MakeSourceListViewWidget(FLiveLinkSourceUIEntryPtr Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 1274–1280

```
1276 Возвращает SNew(SLiveLinkClientPanelSourcesRow, OwnerTable) .Entry(Entry) .ReadOnly(bReadOnly) .ToolTipText_Lambda([Entry]() { return Entry->GetToolTip(); })
```

<a id="sym-74698"></a>

## FLiveLinkSourcesView::MakeSourceListViewWidget::__anon764cac5c0b02

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1279 · function

```
FLiveLinkSourcesView::MakeSourceListViewWidget::__anon764cac5c0b02()
```

Лямбда AST · строки 1279–1279

```
1279 Захват лямбды — [Entry]
1279 Возвращает Entry->GetToolTip()
```

<a id="sym-74699"></a>

## FLiveLinkSourcesView::OnSourceListSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1282 · function

```
void FLiveLinkSourcesView::OnSourceListSelectionChanged(FLiveLinkSourceUIEntryPtr Entry,ESelectInfo::Type SelectionType) const
```

Передаёт управление OnSourceSelectionChangedDelegate.Execute с аргументами Entry, SelectionType. Сам вызов записан как отдельная инструкция.

AST · строки 1282–1285

```
1284 Вызывает OnSourceSelectionChangedDelegate.Execute(Entry, SelectionType)
```

<a id="sym-74700"></a>

## FLiveLinkSourcesView::CreateSourcesListView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1287 · function

```
void FLiveLinkSourcesView::CreateSourcesListView(const TSharedPtr<FUICommandList> & InCommandList)
```

AST · строки 1287–1346

```
1289 Операция — SAssignNew(HostWidget, SVerticalBox) +SVerticalBox::Slot() .Padding(FMargin(4.0, 4.0, 4.0, 6.0)) .MinHeight(29) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.0, 2.0)) .FillWidth(1.0f) [ SAssignNew(FilterSearchBox, SLiveLinkFilterSearchBox<FLiveLinkSourceUIEntryPtr>) .ItemSource(&SourceData) .OnUpdateFilteredList_Lambda([this](const TArray<FLiveLinkSourceUIEntryPtr>& FilteredItems) { FilteredList = FilteredItems; SourcesListView->RequestListRefresh(); }) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0, 2.0)) .AutoWidth() [ SNew(SPositiveActionButton) .OnGetMenuContent_Raw(this, &FLiveLinkSourcesView::OnGenerateSourceMenu) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddSource", "Add Source")) .ToolTipText(LOCTEXT("AddSource_ToolTip", "Add a new Live Link source")) ] ] +SVerticalBox::Slot() .VAlign(VAlign_Fill) [ SAssignNew(SourcesListView, SLiveLinkSourceListView, bReadOnly) .ListItemsSource(&FilteredList) .SelectionMode(ESelectionMode::Single) .ScrollbarVisibility(EVisibility::Visible) .OnGenerateRow_Raw(this, &FLiveLinkSourcesView::MakeSourceListViewWidget) .OnContextMenuOpening_Raw(this, &FLiveLinkSourcesView::OnSourceConstructContextMenu, InCommandList) .OnSelectionChanged_Raw(this, &FLiveLinkSourcesView::OnSourceListSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(SourceListUI::TypeColumnName) .FillWidth(25.f) .DefaultLabel(LOCTEXT("TypeColumnHeaderName", "Source Type")) + SHeaderRow::Column(SourceListUI::MachineColumnName) .FillWidth(25.f) .DefaultLabel(LOCTEXT("MachineColumnHeaderName", "Source Machine")) + SHeaderRow::Column(SourceListUI::StatusColumnName) .FillWidth(50.f) .DefaultLabel(LOCTEXT("StatusColumnHeaderName", "Status")) + SHeaderRow::Column(SourceListUI::ActionsColumnName) .ManualWidth(20.f) .DefaultLabel(FText()) ) ]
```

<a id="sym-74701"></a>

## FLiveLinkSourcesView::CreateSourcesListView::__anon764cac5c0c02

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1303 · function

```
FLiveLinkSourcesView::CreateSourcesListView::__anon764cac5c0c02(const TArray<FLiveLinkSourceUIEntryPtr>& FilteredItems)
```

Лямбда AST · строки 1303–1306

```
1302 Захват лямбды — [this]
1304 Записывает в FilteredList значение FilteredItems
1305 Вызывает SourcesListView->RequestListRefresh()
```

<a id="sym-74702"></a>

## FLiveLinkSourcesView::OnSourceConstructContextMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1348 · function

```
TSharedPtr<SWidget> FLiveLinkSourcesView::OnSourceConstructContextMenu(TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 1348–1369

```
1350 Если (bReadOnly.Get())
1352   Возвращает nullptr
1355 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1356 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
1358 Вызывает MenuBuilder.BeginSection(TEXT("Remove"))
1360 Если (CanRemoveSource())
1362   Вызывает MenuBuilder.AddMenuEntry(FLiveLinkClientCommands::Get().RemoveSource)
1364 Вызывает MenuBuilder.AddMenuEntry(FLiveLinkClientCommands::Get().RemoveAllSources)
1366 Вызывает MenuBuilder.EndSection()
1368 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-74703"></a>

## FLiveLinkSourcesView::GetWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1371 · function

```
TSharedRef<SWidget> FLiveLinkSourcesView::GetWidget()
```

Возвращает результат HostWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1371–1374

```
1373 Возвращает HostWidget.ToSharedRef()
```

<a id="sym-74704"></a>

## FLiveLinkSourcesView::RefreshSourceData

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1376 · function

```
void FLiveLinkSourcesView::RefreshSourceData(bool bRefreshUI)
```

AST · строки 1376–1391

```
1378 Вызывает SourceData.Reset()
1379 Вызывает FilteredList.Reset()
1381 Перебор — for (FGuid SourceGuid : Client->GetDisplayableSources())
1383   Вызывает SourceData.Add(MakeShared<FLiveLinkSourceUIEntry>(SourceGuid, Client))
1385 Вызывает SourceData.Sort([](const FLiveLinkSourceUIEntryPtr& LHS, const FLiveLinkSourceUIEntryPtr& RHS) { return LHS->GetMachineName().CompareTo(RHS->GetMachineName()) < 0; })
1387 Если (bRefreshUI && FilterSearchBox)
1389   Вызывает FilterSearchBox->Update()
```

<a id="sym-74705"></a>

## FLiveLinkSourcesView::RefreshSourceData::__anon764cac5c0d02

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1385 · function

```
FLiveLinkSourcesView::RefreshSourceData::__anon764cac5c0d02(const FLiveLinkSourceUIEntryPtr& LHS, const FLiveLinkSourceUIEntryPtr& RHS)
```

Лямбда AST · строки 1385–1385

```
1385 Захват лямбды — []
1385 Возвращает LHS->GetMachineName().CompareTo(RHS->GetMachineName()) < 0
```

<a id="sym-74706"></a>

## FLiveLinkSourcesView::HandleRemoveSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1393 · function

```
void FLiveLinkSourcesView::HandleRemoveSource()
```

AST · строки 1393–1402

```
1395 Объявляет — TArray<FLiveLinkSourceUIEntryPtr> Selected;
1396 Вызывает SourcesListView->GetSelectedItems(Selected)
1398 Если (Selected.Num() > 0)
1400   Вызывает Selected[0]->RemoveFromClient()
```

<a id="sym-74707"></a>

## FLiveLinkSourcesView::CanRemoveSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1404 · function

```
bool FLiveLinkSourcesView::CanRemoveSource()
```

AST · строки 1404–1407

```
1406 Возвращает SourcesListView->GetNumItemsSelected() > 0
```

<a id="sym-74708"></a>

## FLiveLinkSourcesView::OnPropertyChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1409 · function

```
void FLiveLinkSourcesView::OnPropertyChanged(const FPropertyChangedEvent & InEvent)
```

AST · строки 1409–1417

```
1411 Объявляет — TArray<FLiveLinkSourceUIEntryPtr> Selected;
1412 Вызывает SourcesListView->GetSelectedItems(Selected)
1413 Перебор — for (FLiveLinkSourceUIEntryPtr Item : Selected)
1415   Вызывает Client->OnPropertyChanged(Item->GetGuid(), InEvent)
```

<a id="sym-74709"></a>

## FLiveLinkSubjectsView::FLiveLinkSubjectsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1419 · function

```
FLiveLinkSubjectsView::FLiveLinkSubjectsView(FOnSubjectSelectionChanged InOnSubjectSelectionChanged,const TSharedPtr<FUICommandList> & InCommandList,TAttribute<bool> bInReadOnly)
```

AST · строки 1419–1425

```
1420 Инициализирует — : SubjectSelectionChangedDelegate(InOnSubjectSelectionChanged) , bReadOnly(MoveTemp(bInReadOnly)) , bShowDevices(false)
1424 Вызывает CreateCombinedTreeView(InCommandList)
```

<a id="sym-74710"></a>

## FLiveLinkSubjectsView::FLiveLinkSubjectsView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1427 · function

```
FLiveLinkSubjectsView::FLiveLinkSubjectsView(FOnSubjectSelectionChanged InOnSubjectSelectionChanged,const TSharedPtr<FUICommandList> & InCommandList,const FSubjectsViewArgs & InArgs)
```

AST · строки 1427–1433

```
1428 Инициализирует — : SubjectSelectionChangedDelegate(InOnSubjectSelectionChanged) , bReadOnly(InArgs.bInReadOnly) , bShowDevices(InArgs.bInShowDevices)
1432 Вызывает CreateCombinedTreeView(InCommandList)
```

<a id="sym-74711"></a>

## FLiveLinkSubjectsView::OnSubjectSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1435 · function

```
void FLiveLinkSubjectsView::OnSubjectSelectionChanged(FLiveLinkSubjectUIEntryPtr SubjectEntry,ESelectInfo::Type SelectInfo)
```

Передаёт управление SubjectSelectionChangedDelegate.Execute с аргументами SubjectEntry, SelectInfo. Сам вызов записан как отдельная инструкция.

AST · строки 1435–1438

```
1437 Вызывает SubjectSelectionChangedDelegate.Execute(SubjectEntry, SelectInfo)
```

<a id="sym-74712"></a>

## FLiveLinkSubjectsView::OnCombinedListOpenContextMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1440 · function

```
TSharedPtr<SWidget> FLiveLinkSubjectsView::OnCombinedListOpenContextMenu(TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 1440–1480

```
1442 Если (bReadOnly.Get())
1444   Возвращает nullptr
1447 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
1448 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
1450 Вызывает MenuBuilder.BeginSection(TEXT("Remove"))
1452 Если (CanRemoveSubject())
1454   Вызывает MenuBuilder.AddMenuEntry(FLiveLinkClientCommands::Get().RemoveSubject)
1457 Если (CanRemoveDevice())
1459   Вызывает MenuBuilder.AddMenuEntry(FLiveLinkClientCommands::Get().RemoveDevice)
1462 Если (CanRemoveSource())
1464   Вызывает MenuBuilder.AddMenuEntry(FLiveLinkClientCommands::Get().RemoveSource)
1467 Если (HasAnySources())
1469   Вызывает MenuBuilder.AddMenuEntry(FLiveLinkClientCommands::Get().RemoveAllSources)
1472 Вызывает MenuBuilder.EndSection()
1474 Если (CanPauseSubject())
1476   Вызывает MenuBuilder.AddMenuEntry(FLiveLinkClientCommands::Get().PauseSubject, NAME_None, TAttribute<FText>::CreateSP(this, &FLiveLinkSubjectsView::GetPauseSubjectLabel), TAttribute<FText>::CreateSP(this, &FLiveLinkSubjectsView::GetPauseSubjectToolTip))
1479 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-74713"></a>

## FLiveLinkSubjectsView::MakeTreeRowWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1482 · function

```
TSharedRef<ITableRow> FLiveLinkSubjectsView::MakeTreeRowWidget(FLiveLinkSubjectUIEntryPtr InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1482–1487

```
1484 Возвращает SNew(SLiveLinkClientPanelSubjectRow, OwnerTable) .Entry(InInfo) .ReadOnly(bReadOnly)
```

<a id="sym-74714"></a>

## FLiveLinkSubjectsView::GetChildrenForInfo

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1489 · function

```
void FLiveLinkSubjectsView::GetChildrenForInfo(FLiveLinkSubjectUIEntryPtr InInfo,TArray<FLiveLinkSubjectUIEntryPtr> & OutChildren)
```

AST · строки 1489–1503

```
1491 Если (InInfo)
1493   Вызывает OutChildren.Reserve(InInfo->Children.Num())
1495   Перебор — for (const FLiveLinkSubjectUIEntryPtr& Entry : InInfo->Children)
1497     Если (Entry && !Entry->bFilteredOut)
1499       Вызывает OutChildren.Add(Entry)
```

<a id="sym-74715"></a>

## FLiveLinkSubjectsView::OnOpenVirtualSubjectContextMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1505 · function

```
TSharedPtr<SWidget> FLiveLinkSubjectsView::OnOpenVirtualSubjectContextMenu(TSharedPtr<FUICommandList> InCommandList)
```

AST · строки 1505–1527

```
1507 Если (bReadOnly.Get())
1509   Возвращает nullptr
1512 Объявляет — constexpr bool bShouldCloseWindowAfterMenuSelection = true;
1513 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, InCommandList);
1515 Вызывает MenuBuilder.BeginSection(TEXT("Remove"))
1517 Если (CanRemoveSubject())
1519   Вызывает MenuBuilder.AddMenuEntry(FLiveLinkClientCommands::Get().RemoveSubject)
1522 Вызывает MenuBuilder.EndSection()
1524 Вызывает MenuBuilder.AddMenuEntry(FLiveLinkClientCommands::Get().PauseSubject, NAME_None, TAttribute<FText>::CreateSP(this, &FLiveLinkSubjectsView::GetPauseSubjectLabel), TAttribute<FText>::CreateSP(this, &FLiveLinkSubjectsView::GetPauseSubjectToolTip))
1526 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-74716"></a>

## FLiveLinkSubjectsView::CanRemoveSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1529 · function

```
bool FLiveLinkSubjectsView::CanRemoveSubject() const
```

AST · строки 1529–1543

```
1531 Объявляет — TArray<FLiveLinkSubjectUIEntryPtr> Selected;
1532 Вызывает SubjectsTreeView->GetSelectedItems(Selected)
1534 Перебор — for (const FLiveLinkSubjectUIEntryPtr& Entry : Selected)
1536   Если (Entry && Entry->IsVirtualSubject())
1538     Возвращает true
1542 Возвращает false
```

<a id="sym-74717"></a>

## FLiveLinkSubjectsView::CanRemoveDevice

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1545 · function

```
bool FLiveLinkSubjectsView::CanRemoveDevice() const
```

AST · строки 1545–1559

```
1547 Объявляет — TArray<FLiveLinkSubjectUIEntryPtr> Selected;
1548 Вызывает SubjectsTreeView->GetSelectedItems(Selected)
1550 Перебор — for (const FLiveLinkSubjectUIEntryPtr& Entry : Selected)
1552   Если (Entry && Entry->IsDevice())
1554     Возвращает true
1558 Возвращает false
```

<a id="sym-74718"></a>

## FLiveLinkSubjectsView::CanRemoveSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1561 · function

```
bool FLiveLinkSubjectsView::CanRemoveSource() const
```

AST · строки 1561–1576

```
1563 Объявляет — TArray<FLiveLinkSubjectUIEntryPtr> Selected;
1564 Вызывает SubjectsTreeView->GetSelectedItems(Selected)
1566 Перебор — for (const FLiveLinkSubjectUIEntryPtr& Entry : Selected)
1569   Если (Entry && (Entry->IsSubject() || Entry->IsSource()))
1571     Возвращает true
1575 Возвращает false
```

<a id="sym-74719"></a>

## FLiveLinkSubjectsView::HasAnySources

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1579 · function

```
bool FLiveLinkSubjectsView::HasAnySources() const
```

AST · строки 1579–1590

```
1581 Перебор — for (const FLiveLinkSubjectUIEntryPtr& Entry : FilteredList)
1583   Если (Entry && Entry->IsSource())
1585     Возвращает true
1589 Возвращает false
```

<a id="sym-74720"></a>

## FLiveLinkSubjectsView::RefreshSubjects

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1592 · function

```
void FLiveLinkSubjectsView::RefreshSubjects()
```

AST · строки 1592–1690

```
1594 Объявляет — TArray<FSavedSelection> SavedSelection;
1595 Вызывает SaveSelection(SavedSelection)
1597 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
1599   Если (ILiveLinkClient* Client = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName))
1601     Объявляет — FLiveLinkSubjectUIEntryPtr SourcesHeader;
1602     Объявляет — FLiveLinkSubjectUIEntryPtr DevicesHeader;
1604     Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys = Client->GetSubjects(true, true);
1605     Объявляет — TArray<FGuid> Sources = Client->GetSources();
1607     Объявляет — TMap<FGuid, FLiveLinkSubjectUIEntryPtr> SourceItems;
1608     Объявляет — FLiveLinkClient* ClientPtr = static_cast<FLiveLinkClient*>(Client);
1610     Вызывает SubjectData.Reset()
1613     Объявляет — auto AddChildUnderHeader = [this](FLiveLinkSubjectUIEntryPtr& Header, ELiveLinkEntryType HeaderType, FLiveLinkClient* InClient, const FLiveLinkSubjectUIEntryPtr& Child) { if (!Header) { Header = MakeShared<FLiveLinkSubjectUIEntry>(InClient, HeaderType); SubjectData.Add(Header); } Header->Children.Add(Child); };
1624     Объявляет — auto GetOrCreateSource = [&](const FGuid& SourceGuid, const FLiveLinkSubjectKey& SubjectKey) -> FLiveLinkSubjectUIEntryPtr { if (FLiveLinkSubjectUIEntryPtr* Existing = SourceItems.Find(SourceGuid)) { return *Existing; } constexpr bool bIsSource = true; FLiveLinkSubjectUIEntryPtr Source = MakeShared<FLiveLinkSubjectUIEntry>(SubjectKey, ClientPtr, bIsSource); AddChildUnderHeader(SourcesHeader, ELiveLinkEntryType::SourcesHeader, ClientPtr, Source); SourceItems.Add(SourceGuid, Source); SubjectsTreeView->SetItemExpansion(Source, true); return Source; };
1639     Перебор — for (const FLiveLinkSubjectKey& SubjectKey : SubjectKeys)
1641       Объявляет — FLiveLinkSubjectUIEntryPtr Source = GetOrCreateSource(SubjectKey.Source, SubjectKey);
1643       Объявляет — FLiveLinkSubjectUIEntryPtr SubjectEntry = MakeShared<FLiveLinkSubjectUIEntry>(SubjectKey, ClientPtr);
1644       Вызывает Source->Children.Add(SubjectEntry)
1650     Перебор — for (const FGuid& SourceId : Sources)
1652       Вызывает GetOrCreateSource(SourceId, FLiveLinkSubjectKey{ SourceId, NAME_None })
1656     Если (bShowDevices)
1658       Если (ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>())
1660         Объявляет — const TMap<FGuid, TObjectPtr<ULiveLinkDevice>>& DeviceMap = Subsystem->GetDeviceMap();
1661         Перебор — for (const TPair<FGuid, TObjectPtr<ULiveLinkDevice>>& DevicePair : DeviceMap)
1663           Объявляет — FLiveLinkSubjectUIEntryPtr Entry = MakeShared<FLiveLinkSubjectUIEntry>(ClientPtr, ELiveLinkEntryType::Device);
1664           Записывает в Entry->WeakDevice значение DevicePair.Value
1665           Вызывает AddChildUnderHeader(DevicesHeader, ELiveLinkEntryType::DevicesHeader, ClientPtr, Entry)
1671     Объявляет — auto SortPredicate = [](const FLiveLinkSubjectUIEntryPtr& LHS, const FLiveLinkSubjectUIEntryPtr& RHS) { return LHS->GetItemText().CompareTo(RHS->GetItemText()) < 0; };
1672     Вызывает SubjectData.Sort(SortPredicate)
1673     Перебор — for (FLiveLinkSubjectUIEntryPtr& Header : SubjectData)
1675       Вызывает Header->Children.Sort(SortPredicate)
1676       Перебор — for (const FLiveLinkSubjectUIEntryPtr& Child : Header->Children)
1678         Вызывает Child->Children.Sort(SortPredicate)
1682     Вызывает RestoreSelection(SavedSelection)
1684     Если (FilterSearchBox)
1686       Вызывает FilterSearchBox->Update()
```

<a id="sym-74721"></a>

## FLiveLinkSubjectsView::RefreshSubjects::__anon764cac5c0e02

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1614 · function

```
FLiveLinkSubjectsView::RefreshSubjects::__anon764cac5c0e02(FLiveLinkSubjectUIEntryPtr& Header, ELiveLinkEntryType HeaderType, FLiveLinkClient* InClient, const FLiveLinkSubjectUIEntryPtr& Child)
```

Лямбда AST · строки 1614–1621

```
1613 Захват лямбды — [this]
1615 Если (!Header)
1617   Записывает в Header значение MakeShared<FLiveLinkSubjectUIEntry>(InClient, HeaderType)
1618   Вызывает SubjectData.Add(Header)
1620 Вызывает Header->Children.Add(Child)
```

<a id="sym-74722"></a>

## FLiveLinkSubjectsView::RefreshSubjects::__anon764cac5c0f02

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1625 · function

```
FLiveLinkSubjectUIEntryPtr FLiveLinkSubjectsView::RefreshSubjects::__anon764cac5c0f02(const FGuid& SourceGuid, const FLiveLinkSubjectKey& SubjectKey)
```

Лямбда AST · строки 1625–1636

```
1624 Захват лямбды — [&]
1626 Если (FLiveLinkSubjectUIEntryPtr* Existing = SourceItems.Find(SourceGuid))
1628   Возвращает *Existing
1630 Объявляет — constexpr bool bIsSource = true;
1631 Объявляет — FLiveLinkSubjectUIEntryPtr Source = MakeShared<FLiveLinkSubjectUIEntry>(SubjectKey, ClientPtr, bIsSource);
1632 Вызывает AddChildUnderHeader(SourcesHeader, ELiveLinkEntryType::SourcesHeader, ClientPtr, Source)
1633 Вызывает SourceItems.Add(SourceGuid, Source)
1634 Вызывает SubjectsTreeView->SetItemExpansion(Source, true)
1635 Возвращает Source
```

<a id="sym-74723"></a>

## FLiveLinkSubjectsView::RefreshSubjects::__anon764cac5c1002

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1671 · function

```
FLiveLinkSubjectsView::RefreshSubjects::__anon764cac5c1002(const FLiveLinkSubjectUIEntryPtr& LHS, const FLiveLinkSubjectUIEntryPtr& RHS)
```

Лямбда AST · строки 1671–1671

```
1671 Захват лямбды — []
1671 Возвращает LHS->GetItemText().CompareTo(RHS->GetItemText()) < 0
```

<a id="sym-74724"></a>

## FLiveLinkSubjectsView::SaveSelection

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1692 · function

```
void FLiveLinkSubjectsView::SaveSelection(TArray<FSavedSelection> & OutSavedSelection) const
```

AST · строки 1692–1704

```
1694 Объявляет — TArray<FLiveLinkSubjectUIEntryPtr> SelectedItems = SubjectsTreeView->GetSelectedItems();
1695 Вызывает OutSavedSelection.Reserve(SelectedItems.Num())
1696 Перебор — for (const FLiveLinkSubjectUIEntryPtr& SelectedItem : SelectedItems)
1698   Объявляет — FSavedSelection Entry;
1699   Записывает в Entry.SubjectKey значение SelectedItem->SubjectKey
1700   Записывает в Entry.Type значение SelectedItem->Type
1701   Записывает в Entry.WeakDevice значение SelectedItem->WeakDevice
1702   Вызывает OutSavedSelection.Add(MoveTemp(Entry))
```

<a id="sym-74725"></a>

## FLiveLinkSubjectsView::RestoreSelection

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1706 · function

```
void FLiveLinkSubjectsView::RestoreSelection(const TArray<FSavedSelection> & InSavedSelection)
```

AST · строки 1706–1721

```
1708 Вызывает SubjectsTreeView->ClearSelection()
1710 Перебор — for (const FLiveLinkSubjectUIEntryPtr& HeaderEntry : SubjectData)
1712   Перебор — for (const FLiveLinkSubjectUIEntryPtr& Child : HeaderEntry->Children)
1714     Вызывает RestoreSelectionForItem(Child, InSavedSelection)
1715     Перебор — for (const FLiveLinkSubjectUIEntryPtr& GrandChild : Child->Children)
1717       Вызывает RestoreSelectionForItem(GrandChild, InSavedSelection)
```

<a id="sym-74726"></a>

## FLiveLinkSubjectsView::RestoreSelectionForItem

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1723 · function

```
void FLiveLinkSubjectsView::RestoreSelectionForItem(const FLiveLinkSubjectUIEntryPtr & Item,const TArray<FSavedSelection> & InSavedSelection)
```

AST · строки 1723–1752

```
1725 Перебор — for (const FSavedSelection& Selection : InSavedSelection)
1727   Если (Item->Type != Selection.Type)
1729     Переходит к следующей итерации — continue;
1732   Объявляет — bool bMatch = false;
1733   Если (Item->IsSubject())
1735     Записывает в bMatch значение (Item->SubjectKey == Selection.SubjectKey)
1737   Иначе
1737     Если (Item->IsSource())
1739       Записывает в bMatch значение (Item->SubjectKey.Source == Selection.SubjectKey.Source)
1741     Иначе
1741       Если (Item->IsDevice())
1743         Записывает в bMatch значение (Item->WeakDevice == Selection.WeakDevice)
1746   Если (bMatch)
1748     Вызывает SubjectsTreeView->SetItemSelection(Item, true)
1749     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-74727"></a>

## FLiveLinkSubjectsView::CanPauseSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1754 · function

```
bool FLiveLinkSubjectsView::CanPauseSubject() const
```

AST · строки 1754–1768

```
1756 Объявляет — TArray<FLiveLinkSubjectUIEntryPtr> Selected;
1757 Вызывает SubjectsTreeView->GetSelectedItems(Selected)
1759 Перебор — for (const FLiveLinkSubjectUIEntryPtr& Entry : Selected)
1761   Если (Entry && Entry->IsSubjectValid() && Entry->IsSubjectEnabled())
1763     Возвращает true
1767 Возвращает false
```

<a id="sym-74728"></a>

## FLiveLinkSubjectsView::HandlePauseSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1770 · function

```
void FLiveLinkSubjectsView::HandlePauseSubject()
```

AST · строки 1770–1782

```
1772 Объявляет — TArray<FLiveLinkSubjectUIEntryPtr> Selected;
1773 Вызывает SubjectsTreeView->GetSelectedItems(Selected)
1775 Перебор — for (const FLiveLinkSubjectUIEntryPtr& Entry : Selected)
1777   Если (Entry && Entry->IsSubjectValid() && Entry->IsSubjectEnabled())
1779     Вызывает Entry->PauseSubject()
```

<a id="sym-74729"></a>

## FLiveLinkSubjectsView::GetWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1784 · function

```
TSharedRef<SWidget> FLiveLinkSubjectsView::GetWidget()
```

AST · строки 1784–1847

```
1786 Вызывает InitializeFilters()
1788 Объявляет — TSharedPtr<SLayeredImage> FilterImage = SNew(SLayeredImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground());
1792 Записывает в FilterBar значение SNew(SLiveLinkFilterBar<FFilterType>) .CustomFilters(CustomFilters) .OnFilterChanged(this, &FLiveLinkSubjectsView::OnFilterChanged)
1796 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(FMargin(4.0, 8.0, 4.0, 6.0)) .MinHeight(29) .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(4.0, 2.0)) .AutoWidth() [ SNew(SPositiveActionButton) .OnGetMenuContent(this, &FLiveLinkSubjectsView::OnGenerateAddMenuEntries) .Icon(FAppStyle::Get().GetBrush("Icons.Plus")) .Text(LOCTEXT("AddButtonLabel", "Add")) .ToolTipText(LOCTEXT("AddButton_ToolTip", "Add a new Live Link data device.")) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0, 2.0)) .FillWidth(1.0f) [ SAssignNew(FilterSearchBox, SLiveLinkFilterSearchBox<FLiveLinkSubjectUIEntryPtr>, FilterBar) .ItemSource(&SubjectData) .OnUpdateFilteredList_Lambda([this](const TArray<FLiveLinkSubjectUIEntryPtr>& FilteredItems) { FilteredList = FilteredItems; for (const FLiveLinkSubjectUIEntryPtr& Item : FilteredList) { SubjectsTreeView->SetItemExpansion(Item, true); for (const FLiveLinkSubjectUIEntryPtr& Child : Item->Children) { SubjectsTreeView->SetItemExpansion(Child, true); } } SubjectsTreeView->RequestListRefresh(); }) ] + SHorizontalBox::Slot() .Padding(FMargin(4.0, 2.0)) .AutoWidth() [ SLiveLinkFilterBar<FFilterType>::MakeAddFilterButton(FilterBar.ToSharedRef()) ] ] + SVerticalBox::Slot() .VAlign(VAlign_Fill) [ SubjectsTreeView.ToSharedRef() ]
```

<a id="sym-74730"></a>

## FLiveLinkSubjectsView::GetWidget::__anon764cac5c1102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1820 · function

```
FLiveLinkSubjectsView::GetWidget::__anon764cac5c1102(const TArray<FLiveLinkSubjectUIEntryPtr>& FilteredItems)
```

Лямбда AST · строки 1820–1833

```
1819 Захват лямбды — [this]
1821 Записывает в FilteredList значение FilteredItems
1823 Перебор — for (const FLiveLinkSubjectUIEntryPtr& Item : FilteredList)
1825   Вызывает SubjectsTreeView->SetItemExpansion(Item, true)
1826   Перебор — for (const FLiveLinkSubjectUIEntryPtr& Child : Item->Children)
1828     Вызывает SubjectsTreeView->SetItemExpansion(Child, true)
1832 Вызывает SubjectsTreeView->RequestListRefresh()
```

<a id="sym-74731"></a>

## FLiveLinkSubjectsView::CreateCombinedTreeView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1849 · function

```
void FLiveLinkSubjectsView::CreateCombinedTreeView(const TSharedPtr<FUICommandList> & InCommandList)
```

AST · строки 1849–1889

```
1851 Вызывает SAssignNew(SubjectsTreeView, SLiveLinkSubjectsTreeView, bReadOnly) .TreeItemsSource(&FilteredList) .OnGenerateRow_Raw(this, &FLiveLinkSubjectsView::MakeTreeRowWidget) .OnGetChildren_Raw(this, &FLiveLinkSubjectsView::GetChildrenForInfo) .OnSelectionChanged_Raw(this, &FLiveLinkSubjectsView::OnSubjectSelectionChanged) .OnContextMenuOpening_Raw(this, &FLiveLinkSubjectsView::OnCombinedListOpenContextMenu, InCommandList) .SelectionMode(ESelectionMode::Multi) .HeaderRow ( SNew(SHeaderRow) .CanSelectGeneratedColumn(true) .HiddenColumnsList({ UE::LiveLink::DefaultColumn::TranslatedRole }) + SHeaderRow::Column(UE::LiveLink::DefaultColumn::Action) .DefaultTooltip(LOCTEXT("ActionWidgetToolTip", "Action that can be applied to the device or subject.")) .DefaultLabel(FText()) .FixedWidth(28) + SHeaderRow::Column(UE::LiveLink::DefaultColumn::Name) .DefaultLabel(LOCTEXT("ItemName", "Name")) .DefaultTooltip(LOCTEXT("ItemNameToolTip", "Name of this Subject/Source/Device.")) .FillWidth(0.60f) + SHeaderRow::Column(UE::LiveLink::DefaultColumn::Machine) .DefaultLabel(LOCTEXT("MachineName", "Machine")) .DefaultTooltip(LOCTEXT("MachineNameToolTip", "Name of the machine that hosts this Subject/Source/Device.")) .HAlignCell(HAlign_Center) .FillWidth(0.30f) + SHeaderRow::Column(UE::LiveLink::DefaultColumn::Role) .DefaultLabel(LOCTEXT("StatusRoleName", "Status / Role")) .ManualWidth(90.f) .DefaultTooltip(LOCTEXT("RoleToolTip", "Role of this subject.")) + SHeaderRow::Column(UE::LiveLink::DefaultColumn::TranslatedRole) .DefaultLabel(LOCTEXT("TranslatedRoleName", "Translated")) .DefaultTooltip(LOCTEXT("TranslatedRoleToolTip", "Get the translated role of a subject if it's being translated before being rebroadcast. This should only be relevant in Live Link Hub.")) .ManualWidth(70.f) + SHeaderRow::Column(UE::LiveLink::DefaultColumn::Status) .ManualWidth(20.f) .HAlignCell(HAlign_Center) .DefaultLabel(FText()) )
```

<a id="sym-74732"></a>

## FLiveLinkSubjectsView::GetPauseSubjectLabel

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1891 · function

```
FText FLiveLinkSubjectsView::GetPauseSubjectLabel() const
```

AST · строки 1891–1901

```
1893 Объявляет — FText Label = LOCTEXT("PauseSubjectLabel", "Pause Subject");
1895 Если (IsSelectedSubjectPaused())
1897   Записывает в Label значение LOCTEXT("UnpauseSubjectLabel", "Unpause Subject")
1900 Возвращает Label
```

<a id="sym-74733"></a>

## FLiveLinkSubjectsView::GetPauseSubjectToolTip

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1903 · function

```
FText FLiveLinkSubjectsView::GetPauseSubjectToolTip() const
```

AST · строки 1903–1913

```
1905 Объявляет — FText ToolTip = LOCTEXT("PauseSubjectToolTip", "Pause a subject, the last received data will be used for evaluation.");
1907 Если (IsSelectedSubjectPaused())
1909   Записывает в ToolTip значение LOCTEXT("UnpauseSubjectToolTip", "Unpause Subject and resume operating on live data.")
1912 Возвращает ToolTip
```

<a id="sym-74734"></a>

## FLiveLinkSubjectsView::IsSelectedSubjectPaused

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1915 · function

```
bool FLiveLinkSubjectsView::IsSelectedSubjectPaused() const
```

AST · строки 1915–1929

```
1917 Объявляет — TArray<FLiveLinkSubjectUIEntryPtr> Selected;
1918 Вызывает SubjectsTreeView->GetSelectedItems(Selected)
1920 Перебор — for (const FLiveLinkSubjectUIEntryPtr& EntryPtr : Selected)
1922   Если (EntryPtr && !EntryPtr->IsPaused())
1924     Возвращает false
1928 Возвращает true
```

<a id="sym-74735"></a>

## FLiveLinkSubjectsView::OnGenerateAddMenuEntries

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1931 · function

```
TSharedRef<SWidget> FLiveLinkSubjectsView::OnGenerateAddMenuEntries()
```

AST · строки 1931–1947

```
1933 Объявляет — bool bShouldCloseWindowAfterMenuSelection = true;
1934 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
1936 Объявляет — ILiveLinkDeviceModule& DeviceModule = ILiveLinkDeviceModule::Get();
1938 Если (bShowDevices)
1940   Вызывает DeviceModule.CreateDeviceMenuEntries(MenuBuilder)
1943 Объявляет — TArray<TObjectPtr<ULiveLinkSourceFactory>> Factories = UE::LiveLink::GetAllSourceFactories();
1944 Вызывает UE::LiveLink::GenerateSourceMenuEntries(Factories, MenuBuilder)
1946 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-74736"></a>

## FLiveLinkSourcesView::OnGenerateSourceMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1950 · function

```
TSharedRef<SWidget> FLiveLinkSourcesView::OnGenerateSourceMenu()
```

AST · строки 1950–1958

```
1952 Объявляет — bool bShouldCloseWindowAfterMenuSelection = true;
1953 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, nullptr);
1955 Вызывает UE::LiveLink::GenerateSourceMenuEntries(Factories, MenuBuilder)
1957 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-74737"></a>

## FLiveLinkSubjectsView::InitializeFilters

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1960 · function

```
void FLiveLinkSubjectsView::InitializeFilters()
```

AST · строки 1960–2004

```
1962 Вызывает CustomFilters.Reset()
1966 Объявляет — TSharedPtr<FFilterCategory> BasicFiltersCategory = MakeShared<FFilterCategory>(LOCTEXT("BasicFiltersCategory", "Basic"), FText::GetEmpty());
1968 Объявляет — TSharedRef<FGenericFilter<FFilterType>> SourcesFilter = MakeShared<FGenericFilter<FFilterType>>( BasicFiltersCategory, TEXT("SourcesFilter"), LOCTEXT("SourcesFilterName", "Sources"), FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([](FFilterType InItem) { return InItem && InItem->IsSource(); }));
1977 Вызывает SourcesFilter->SetToolTipText(LOCTEXT("SourcesFilter", "Only show sources"))
1978 Вызывает CustomFilters.Add(SourcesFilter)
1980 Объявляет — TSharedRef<FGenericFilter<FFilterType>> SubjectsFilter = MakeShared<FGenericFilter<FFilterType>>( BasicFiltersCategory, TEXT("SubjectsFilter"), LOCTEXT("SubjectsFilterName", "Subjects"), FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([](FFilterType InItem) { return InItem && InItem->IsSubject(); }));
1989 Вызывает SubjectsFilter->SetToolTipText(LOCTEXT("SubjectsFilter", "Only show subjects"))
1990 Вызывает CustomFilters.Add(SubjectsFilter)
1992 Объявляет — TSharedRef<FGenericFilter<FFilterType>> DevicesFilter = MakeShared<FGenericFilter<FFilterType>>( BasicFiltersCategory, TEXT("DevicesFilter"), LOCTEXT("DevicesFilterName", "Devices"), FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([](FFilterType InItem) { return InItem && InItem->IsDevice(); }));
2001 Вызывает SubjectsFilter->SetToolTipText(LOCTEXT("DevicesFilter", "Only show devices"))
2002 Вызывает CustomFilters.Add(DevicesFilter)
```

<a id="sym-74738"></a>

## FLiveLinkSubjectsView::InitializeFilters::__anon764cac5c1202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1973 · function

```
FLiveLinkSubjectsView::InitializeFilters::__anon764cac5c1202(FFilterType InItem)
```

Лямбда AST · строки 1973–1975

```
1972 Захват лямбды — []
1974 Возвращает InItem && InItem->IsSource()
```

<a id="sym-74739"></a>

## FLiveLinkSubjectsView::InitializeFilters::__anon764cac5c1302

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1985 · function

```
FLiveLinkSubjectsView::InitializeFilters::__anon764cac5c1302(FFilterType InItem)
```

Лямбда AST · строки 1985–1987

```
1984 Захват лямбды — []
1986 Возвращает InItem && InItem->IsSubject()
```

<a id="sym-74740"></a>

## FLiveLinkSubjectsView::InitializeFilters::__anon764cac5c1402

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 1997 · function

```
FLiveLinkSubjectsView::InitializeFilters::__anon764cac5c1402(FFilterType InItem)
```

Лямбда AST · строки 1997–1999

```
1996 Захват лямбды — []
1998 Возвращает InItem && InItem->IsDevice()
```

<a id="sym-74741"></a>

## FLiveLinkSubjectsView::OnFilterChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkClientPanelViews.cpp, строка 2006 · function

```
void FLiveLinkSubjectsView::OnFilterChanged()
```

Передаёт управление FilterSearchBox->Update без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2006–2009

```
2008 Вызывает FilterSearchBox->Update()
```

<a id="sym-74742"></a>

## FLiveLinkComponentDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.cpp, строка 19 · function

```
void FLiveLinkComponentDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 19–126

```
21 Записывает в DetailLayout значение &DetailBuilder
23 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects = DetailBuilder.GetSelectedObjects();
26 Если (SelectedObjects.Num() != 1)
28   Перебор — for (TWeakObjectPtr<UObject>& SelectedObject : SelectedObjects)
30     Если (ULiveLinkComponentController* SelectedPtr = Cast<ULiveLinkComponentController>(SelectedObject.Get()))
32       Объявляет — TSharedRef<IPropertyHandle> ControllersProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkComponentController, ControllerMap));
33       Вызывает ControllersProperty->MarkHiddenByCustomization()
37   Завершает вызов без значения
40 Если (ULiveLinkComponentController* SelectedPtr = Cast<ULiveLinkComponentController>(SelectedObjects[0].Get()))
43   Вызывает DetailBuilder.EditCategory(TEXT("LiveLink"))
46   Объявляет — TSharedRef<IPropertyHandle> ControllersProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkComponentController, ControllerMap));
47   Вызывает ControllersProperty->MarkHiddenByCustomization()
50   Объявляет — TSharedPtr<IPropertyHandleMap> MapHandle = ControllersProperty->AsMap();
51   Если (MapHandle.IsValid())
53     Записывает в EditedObject значение SelectedPtr
56     Объявляет — TSharedRef<IPropertyHandle> SubjectRepresentationPropertyRef = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkComponentController, SubjectRepresentation));
57     Вызывает SubjectRepresentationPropertyRef->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FLiveLinkComponentDetailCustomization::OnSubjectRepresentationPropertyChanged))
58     Вызывает SubjectRepresentationPropertyRef->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FLiveLinkComponentDetailCustomization::OnSubjectRepresentationPropertyChanged))
61     Объявляет — FSimpleDelegate RefreshDelegate = FSimpleDelegate::CreateSP(this, &FLiveLinkComponentDetailCustomization::ForceRefreshDetails);
62     Вызывает MapHandle->SetOnNumElementsChanged(RefreshDelegate)
68     Объявляет — uint32 NumEntry = 0;
69     Вызывает ControllersProperty->GetNumChildren(NumEntry)
70     Цикл — for (uint32 EntryIndex = 0; EntryIndex < NumEntry; ++EntryIndex)
72       Объявляет — TSharedPtr<IPropertyHandle> EntryHandle = ControllersProperty->GetChildHandle(EntryIndex);
73       Если (!EntryHandle.IsValid())
75         Переходит к следующей итерации — continue;
78       Объявляет — TSharedPtr<IPropertyHandle> KeyHandle = EntryHandle->GetKeyHandle();
81       Объявляет — UObject* LiveLinkRoleClassObj = nullptr;
82       Вызывает KeyHandle->GetValue(LiveLinkRoleClassObj)
84       Объявляет — TSubclassOf<ULiveLinkRole> LiveLinkRoleClass = Cast<UClass>(LiveLinkRoleClassObj);
85       Если (LiveLinkRoleClass == nullptr)
87         Переходит к следующей итерации — continue;
90       Объявляет — FText ControllerName = FText::Format(LOCTEXT("No Controller", "{0}"), FText::FromName(NAME_None));
93       Объявляет — TArray<UObject*> ExternalObjects;
94       Объявляет — UObject* ControllerPtr = nullptr;
95       Вызывает EntryHandle->GetValue(ControllerPtr)
96       Если (ControllerPtr != nullptr)
98         Записывает в ControllerName значение ControllerPtr->GetClass()->GetDisplayNameText()
99         Вызывает ExternalObjects.Add(ControllerPtr)
103       Объявляет — IDetailPropertyRow* ThisRoleRow = DetailBuilder.EditCategory(TEXT("Role Controllers")).AddExternalObjects(ExternalObjects, EPropertyLocation::Type::Default, FAddPropertyParams().UniqueId("LiveLinkControllerRow"));
108       Если (ThisRoleRow)
110         Операция — ThisRoleRow->CustomWidget() .NameContent() [ BuildControllerNameWidget(ControllersProperty, LiveLinkRoleClass) ] .ValueContent() [ BuildControllerValueWidget(LiveLinkRoleClass, ControllerName) ]
123     Вызывает OnSubjectRepresentationPropertyChanged()
```

<a id="sym-74743"></a>

## FLiveLinkComponentDetailCustomization::OnSubjectRepresentationPropertyChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.cpp, строка 128 · function

```
void FLiveLinkComponentDetailCustomization::OnSubjectRepresentationPropertyChanged()
```

AST · строки 128–141

```
130 Если (ULiveLinkComponentController* EditedObjectPtr = EditedObject.Get())
133   Если (EditedObjectPtr->IsControllerMapOutdated())
135     Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnChangedSubjectRepresentation", "Subject Representation Changed"));
136     Вызывает EditedObjectPtr->Modify()
138     Вызывает EditedObjectPtr->OnSubjectRoleChanged()
```

<a id="sym-74744"></a>

## FLiveLinkComponentDetailCustomization::HandleControllerComboButton

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.cpp, строка 143 · function

```
TSharedRef<SWidget> FLiveLinkComponentDetailCustomization::HandleControllerComboButton(TSubclassOf<ULiveLinkRole> RoleClass) const
```

AST · строки 143–201

```
146 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
147 Вызывает MenuBuilder.BeginSection("SupportedControllers", LOCTEXT("SupportedControllers", "Controllers"))
149 Если (RoleClass)
151   Объявляет — TArray<TSubclassOf<ULiveLinkControllerBase>> NewControllerClasses = ULiveLinkControllerBase::GetControllersForRole(RoleClass);
152   Если (NewControllerClasses.Num() > 0)
155     Вызывает MenuBuilder.AddMenuEntry( FText::FromName(NAME_None), FText::FromName(NAME_None), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FLiveLinkComponentDetailCustomization::HandleControllerSelection, RoleClass, TWeakObjectPtr<UClass>()), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLiveLinkComponentDetailCustomization::IsControllerItemSelected, FName(), RoleClass) ), NAME_None, EUserInterfaceActionType::RadioButton )
168     Перебор — for (const TSubclassOf<ULiveLinkControllerBase>& ControllerClass : NewControllerClasses)
170       Если (UClass* ControllerClassPtr = ControllerClass.Get())
172         Вызывает MenuBuilder.AddMenuEntry( FText::Format(LOCTEXT("Controller Label", "{0}"), ControllerClassPtr->GetDisplayNameText()), FText::Format(LOCTEXT("Controller ToolTip", "{0}"), ControllerClassPtr->GetDisplayNameText()), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FLiveLinkComponentDetailCustomization::HandleControllerSelection, RoleClass, MakeWeakObjectPtr(ControllerClassPtr)), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FLiveLinkComponentDetailCustomization::IsControllerItemSelected, ControllerClassPtr->GetFName(), RoleClass) ), NAME_None, EUserInterfaceActionType::RadioButton )
188   Иначе
190     Вызывает MenuBuilder.AddWidget(SNullWidget::NullWidget, LOCTEXT("NoControllersFound", "No Controllers were found for this role"), false, false)
193 Иначе
195   Вызывает MenuBuilder.AddWidget(SNullWidget::NullWidget, LOCTEXT("InvalidRoleClass", "Role is invalid. Can't find controllers for it"), false, false)
198 Вызывает MenuBuilder.EndSection()
200 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-74745"></a>

## FLiveLinkComponentDetailCustomization::HandleControllerSelection

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.cpp, строка 203 · function

```
void FLiveLinkComponentDetailCustomization::HandleControllerSelection(TSubclassOf<ULiveLinkRole> RoleClass,TWeakObjectPtr<UClass> SelectedControllerClass) const
```

AST · строки 203–213

```
205 Если (ULiveLinkComponentController* EditedObjectPtr = EditedObject.Get())
207   Объявляет — const FScopedTransaction Transaction(LOCTEXT("OnChangedController", "Property Controller Selection"));
208   Вызывает EditedObjectPtr->Modify()
210   Объявляет — UClass* SelectedControllerClassPtr = SelectedControllerClass.Get();
211   Вызывает EditedObjectPtr->SetControllerClassForRole(RoleClass, SelectedControllerClassPtr)
```

<a id="sym-74746"></a>

## FLiveLinkComponentDetailCustomization::IsControllerItemSelected

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.cpp, строка 215 · function

```
bool FLiveLinkComponentDetailCustomization::IsControllerItemSelected(FName Item,TSubclassOf<ULiveLinkRole> RoleClass) const
```

AST · строки 215–236

```
217 Если (RoleClass == nullptr || RoleClass.Get() == nullptr)
219   Возвращает false
222 Если (ULiveLinkComponentController* EditedObjectPtr = EditedObject.Get())
224   Объявляет — TObjectPtr<ULiveLinkControllerBase>* CurrentClass = EditedObjectPtr->ControllerMap.Find(RoleClass);
225   Если (CurrentClass == nullptr || *CurrentClass == nullptr)
227     Возвращает Item.IsNone()
229   Иначе
231     Возвращает (*CurrentClass)->GetClass()->GetFName() == Item
235 Возвращает false
```

<a id="sym-74747"></a>

## FLiveLinkComponentDetailCustomization::HandleControllerWarningVisibility

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.cpp, строка 238 · function

```
EVisibility FLiveLinkComponentDetailCustomization::HandleControllerWarningVisibility(TSubclassOf<ULiveLinkRole> RoleClassEntry) const
```

AST · строки 238–263

```
240 Если (ULiveLinkComponentController* EditorObjectPtr = EditedObject.Get())
242   Объявляет — TObjectPtr<ULiveLinkControllerBase>* AssociatedControllerPtr = EditorObjectPtr->ControllerMap.Find(RoleClassEntry);
243   Если (AssociatedControllerPtr && *AssociatedControllerPtr)
245     Объявляет — const ULiveLinkControllerBase* AssociatedController = *AssociatedControllerPtr;
246     Если (UActorComponent* SelectedComponent = AssociatedController->GetAttachedComponent())
248       Если (!SelectedComponent->IsA(AssociatedController->GetDesiredComponentClass()))
251         Возвращает EVisibility::Visible
254     Иначе
257       Возвращает EVisibility::Visible
262 Возвращает EVisibility::Hidden
```

<a id="sym-74748"></a>

## FLiveLinkComponentDetailCustomization::BuildControllerNameWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.cpp, строка 265 · function

```
TSharedRef<SWidget> FLiveLinkComponentDetailCustomization::BuildControllerNameWidget(TSharedPtr<IPropertyHandle> ControllersProperty,TSubclassOf<ULiveLinkRole> RoleClass) const
```

AST · строки 265–268

```
267 Возвращает ControllersProperty->CreatePropertyNameWidget(RoleClass.Get()->GetDisplayNameText())
```

<a id="sym-74749"></a>

## FLiveLinkComponentDetailCustomization::BuildControllerValueWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.cpp, строка 270 · function

```
TSharedRef<SWidget> FLiveLinkComponentDetailCustomization::BuildControllerValueWidget(TSubclassOf<ULiveLinkRole> RoleClass,const FText & ControllerName) const
```

AST · строки 270–301

```
272 Объявляет — TSharedRef<SWidget> ValueWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SComboButton) .OnGetMenuContent(this, &FLiveLinkComponentDetailCustomization::HandleControllerComboButton, RoleClass) .ContentPadding(FMargin(4.0, 2.0)) .ButtonContent() [ SNew(STextBlock) .Text(ControllerName) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(FMargin(4.0f, 0.0f, 0.0f, 0.0f)) [ SNew(SImage) .Image(FLiveLinkEditorPrivate::GetStyleSet()->GetBrush("LiveLinkController.WarningIcon")) .ToolTipText(LOCTEXT("ControllerWarningToolTip", "The selected component to control does not match this controller's desired component class")) .Visibility(this, &FLiveLinkComponentDetailCustomization::HandleControllerWarningVisibility, RoleClass) ];
300 Возвращает ValueWidget
```

<a id="sym-74750"></a>

## FLiveLinkComponentDetailCustomization::ForceRefreshDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.cpp, строка 303 · function

```
void FLiveLinkComponentDetailCustomization::ForceRefreshDetails()
```

Передаёт управление DetailLayout->ForceRefreshDetails без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает DetailLayout->ForceRefreshDetails()
```

<a id="sym-74751"></a>

## FLiveLinkComponentDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.h, строка 25 · function

```
TSharedRef<IDetailCustomization> FLiveLinkComponentDetailCustomization::MakeInstance()
```

AST · строки 25–28

```
27 Возвращает MakeShared<FLiveLinkComponentDetailCustomization>()
```

<a id="sym-74752"></a>

## FLiveLinkComponentDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.h, строка 31 · prototype

```
void FLiveLinkComponentDetailCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0075.md#sym-74742)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-74753"></a>

## FLiveLinkComponentDetailCustomization::OnSubjectRepresentationPropertyChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.h, строка 35 · prototype

```
void FLiveLinkComponentDetailCustomization::OnSubjectRepresentationPropertyChanged()
```

[Разбор связанной реализации](symbols-0075.md#sym-74743)

<a id="sym-74754"></a>

## FLiveLinkComponentDetailCustomization::HandleControllerComboButton

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.h, строка 36 · prototype

```
TSharedRef<SWidget> FLiveLinkComponentDetailCustomization::HandleControllerComboButton(TSubclassOf<ULiveLinkRole> RoleClass) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74744)

<a id="sym-74755"></a>

## FLiveLinkComponentDetailCustomization::HandleControllerSelection

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.h, строка 37 · prototype

```
void FLiveLinkComponentDetailCustomization::HandleControllerSelection(TSubclassOf<ULiveLinkRole> RoleClass,TWeakObjectPtr<UClass> SelectedControllerClass) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74745)

<a id="sym-74756"></a>

## FLiveLinkComponentDetailCustomization::IsControllerItemSelected

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.h, строка 38 · prototype

```
bool FLiveLinkComponentDetailCustomization::IsControllerItemSelected(FName Item,TSubclassOf<ULiveLinkRole> RoleClass) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74746)

<a id="sym-74757"></a>

## FLiveLinkComponentDetailCustomization::HandleControllerWarningVisibility

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.h, строка 39 · prototype

```
EVisibility FLiveLinkComponentDetailCustomization::HandleControllerWarningVisibility(TSubclassOf<ULiveLinkRole> RoleClassEntry) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74747)

<a id="sym-74758"></a>

## FLiveLinkComponentDetailCustomization::BuildControllerNameWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.h, строка 40 · prototype

```
TSharedRef<SWidget> FLiveLinkComponentDetailCustomization::BuildControllerNameWidget(TSharedPtr<IPropertyHandle> ControllersProperty,TSubclassOf<ULiveLinkRole> RoleClass) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74748)

<a id="sym-74759"></a>

## FLiveLinkComponentDetailCustomization::BuildControllerValueWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.h, строка 41 · prototype

```
TSharedRef<SWidget> FLiveLinkComponentDetailCustomization::BuildControllerValueWidget(TSubclassOf<ULiveLinkRole> RoleClass,const FText & ControllerName) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74749)

<a id="sym-74760"></a>

## FLiveLinkComponentDetailCustomization::ForceRefreshDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkComponentDetailCustomization.h, строка 42 · prototype

```
void FLiveLinkComponentDetailCustomization::ForceRefreshDetails()
```

[Разбор связанной реализации](symbols-0075.md#sym-74750)

<a id="sym-74761"></a>

## FLiveLinkControllerBaseDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkControllerBaseDetailCustomization.cpp, строка 12 · function

```
void FLiveLinkControllerBaseDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 12–73

```
14 Объявляет — TArray<TWeakObjectPtr<UObject>> SelectedObjects;
15 Вызывает DetailBuilder.GetObjectsBeingCustomized(SelectedObjects)
17 Если (SelectedObjects.Num() < 1)
19   Завершает вызов без значения
24 Записывает в LiveLinkControllerWeak значение Cast<ULiveLinkControllerBase>(SelectedObjects[0].Get())
27 Объявляет — TArray<FName> CategoryNames;
28 Вызывает DetailBuilder.GetCategoryNames(CategoryNames)
29 Перебор — for (FName CategoryName : CategoryNames)
31   Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(CategoryName);
32   Вызывает Category.InitiallyCollapsed(true)
35 Вызывает DetailBuilder.SortCategories([](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap) { int32 SortOrder = Pair.Value->GetSortOrder(); const FName CategoryName = Pair.Key; if (CategoryName == "ComponentToControl") { SortOrder = 0; } else { const int32 ValueSortOrder = Pair.Value->GetSortOrder(); if (ValueSortOrder >= SortOrder && ValueSortOrder < SortOrder + 10) { SortOrder += 10; } else { continue; } } Pair.Value->SetSortOrder(SortOrder); } })
64 Объявляет — IDetailCategoryBuilder& ComponentToControlCategory = DetailBuilder.EditCategory(TEXT("ComponentToControl"));
65 Объявляет — TArray<TSharedRef<IPropertyHandle>> ComponentToControlProperties;
66 Вызывает ComponentToControlCategory.GetDefaultProperties(ComponentToControlProperties)
67 Если (ComponentToControlProperties.Num() > 0)
70   Объявляет — TSharedRef<IPropertyHandle> ComponentToControlProperty = ComponentToControlProperties[0];
71   Вызывает ComponentToControlProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FLiveLinkControllerBaseDetailCustomization::OnComponentChanged))
```

<a id="sym-74762"></a>

## FLiveLinkControllerBaseDetailCustomization::CustomizeDetails::__anon0add0b8a0102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkControllerBaseDetailCustomization.cpp, строка 36 · function

```
FLiveLinkControllerBaseDetailCustomization::CustomizeDetails::__anon0add0b8a0102(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 36–61

```
35 Захват лямбды — []
37 Перебор — for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap)
39   Объявляет — int32 SortOrder = Pair.Value->GetSortOrder();
40   Объявляет — const FName CategoryName = Pair.Key;
42   Если (CategoryName == "ComponentToControl")
44     Записывает в SortOrder значение 0
46   Иначе
48     Объявляет — const int32 ValueSortOrder = Pair.Value->GetSortOrder();
49     Если (ValueSortOrder >= SortOrder && ValueSortOrder < SortOrder + 10)
51       Обновляет SortOrder операцией += с 10
53     Иначе
55       Переходит к следующей итерации — continue;
59   Вызывает Pair.Value->SetSortOrder(SortOrder)
```

<a id="sym-74763"></a>

## FLiveLinkControllerBaseDetailCustomization::OnComponentChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkControllerBaseDetailCustomization.cpp, строка 75 · function

```
void FLiveLinkControllerBaseDetailCustomization::OnComponentChanged()
```

AST · строки 75–81

```
77 Если (ULiveLinkControllerBase* LiveLinkController = LiveLinkControllerWeak.Get())
79   Вызывает LiveLinkController->SetAttachedComponent(LiveLinkController->GetAttachedComponent())
```

<a id="sym-74764"></a>

## FLiveLinkControllerBaseDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkControllerBaseDetailCustomization.h, строка 20 · function

```
TSharedRef<IDetailCustomization> FLiveLinkControllerBaseDetailCustomization::MakeInstance()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FLiveLinkControllerBaseDetailCustomization>()
```

<a id="sym-74765"></a>

## FLiveLinkControllerBaseDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkControllerBaseDetailCustomization.h, строка 26 · prototype

```
void FLiveLinkControllerBaseDetailCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0075.md#sym-74761)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-74766"></a>

## FLiveLinkControllerBaseDetailCustomization::OnComponentChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkControllerBaseDetailCustomization.h, строка 30 · prototype

```
void FLiveLinkControllerBaseDetailCustomization::OnComponentChanged()
```

[Разбор связанной реализации](symbols-0075.md#sym-74763)

<a id="sym-74767"></a>

## LLM_DEFINE_TAG

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 56 · prototype

```
LLM_DEFINE_TAG(LiveLink_LiveLinkEditor)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-74768"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 57 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLinkEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-74769"></a>

## LiveLinkEditorModuleUtils::InPluginContent

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 68 · function

```
FString LiveLinkEditorModuleUtils::InPluginContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 68–72

```
70 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("LiveLink"))->GetContentDir();
71 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-74770"></a>

## FLiveLinkEditorModule::StartupModule

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 87 · function

```
void FLiveLinkEditorModule::StartupModule()
```

AST · строки 87–185

```
89 Вызывает LLM_SCOPE_BYTAG(LiveLink_LiveLinkEditor)
91 Объявляет — static FName LiveLinkStyle(TEXT("LiveLinkStyle"));
92 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(LiveLinkStyle)
94 Записывает в bHasRegisteredTabSpawners значение false
96 Если (FModuleManager::Get().IsModuleLoaded(LevelEditorModuleName))
98   Вызывает RegisterTabSpawner()
101 Записывает в ModulesChangedHandle значение FModuleManager::Get().OnModulesChanged().AddRaw(this, &FLiveLinkEditorModule::ModulesChangesCallback)
103 Вызывает FLiveLinkClientCommands::Register()
105 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
106 Вызывает AssetTools.RegisterAdvancedAssetCategory("VirtualProduction", LOCTEXT("VirtualProductionCategory", "Virtual Production"))
108 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
109 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
110 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
112 Вызывает StyleSet->SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
113 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
115 Вызывает StyleSet->Set("LiveLinkClient.Common.Icon", new IMAGE_PLUGIN_BRUSH(TEXT("LiveLink_40x"), Icon40x40))
116 Вызывает StyleSet->Set("LiveLinkClient.Common.Icon.Small", new IMAGE_PLUGIN_BRUSH_SVG("Starship/LiveLink", Icon16x16))
118 Вызывает StyleSet->Set("LiveLinkHub.Clients.Icon", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/Clients"), Icon16x16))
119 Вызывает StyleSet->Set("LiveLinkHub.Sources.Icon", new IMAGE_PLUGIN_BRUSH(TEXT("Starship/Sources"), Icon16x16))
120 Вызывает StyleSet->Set("LiveLinkHub.Layout.Icon", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/Layout"), Icon16x16))
121 Вызывает StyleSet->Set("LiveLinkHub.Playback.Icon", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/Playback"), Icon16x16))
122 Вызывает StyleSet->Set("LiveLinkHub.Subjects.Icon", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/Subjects"), Icon16x16))
124 Вызывает StyleSet->Set("LiveLinkHub.AutoConnect.Disabled", new IMAGE_PLUGIN_BRUSH_SVG("Starship/AutoConnectDisabled", Icon16x16))
125 Вызывает StyleSet->Set("LiveLinkHub.AutoConnect.Global", new IMAGE_PLUGIN_BRUSH_SVG("Starship/AutoConnectGlobal", Icon16x16))
126 Вызывает StyleSet->Set("LiveLinkHub.AutoConnect.Local", new IMAGE_PLUGIN_BRUSH_SVG("Starship/AutoConnectLocal", Icon16x16))
128 Вызывает StyleSet->Set("LiveLinkHub.Icon.Small", new IMAGE_PLUGIN_BRUSH(TEXT("Starship/LiveLinkHub_16x16"), Icon16x16))
129 Вызывает StyleSet->Set("LiveLinkHub.Icon", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/LiveLinkHub_Icon"), Icon40x40))
130 Вызывает StyleSet->Set("LiveLinkHub.EllipsisIcon", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/Ellipsis"), Icon16x16))
131 Вызывает StyleSet->Set("LiveLinkHub.TimecodeGenlock", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/TimecodeGenlock"), Icon16x16))
132 Вызывает StyleSet->Set("LiveLinkHub.SpokeMode", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/SpokeMode"), Icon16x16, FSlateColor(FLinearColor(1.000f, 0.168f, 0.350f))))
133 Вызывает StyleSet->Set("LiveLinkHub.HubMode", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/HubMode"), Icon16x16, FSlateColor(FLinearColor(0.271f, 0.554f, 0.067f))))
136 Вызывает StyleSet->Set("ClassIcon.LiveLinkPreset", new IMAGE_PLUGIN_BRUSH_SVG("Starship/LiveLink", Icon16x16))
137 Вызывает StyleSet->Set("ClassIcon.LiveLinkFrameInterpolationProcessor", new IMAGE_PLUGIN_BRUSH_SVG("Starship/LiveLink", Icon16x16))
138 Вызывает StyleSet->Set("ClassIcon.LiveLinkFramePreProcessor", new IMAGE_PLUGIN_BRUSH_SVG("Starship/LiveLink", Icon16x16))
139 Вызывает StyleSet->Set("ClassIcon.LiveLinkFrameTranslator", new IMAGE_PLUGIN_BRUSH_SVG("Starship/LiveLink", Icon16x16))
140 Вызывает StyleSet->Set("ClassIcon.LiveLinkPreset", new IMAGE_PLUGIN_BRUSH_SVG("Starship/LiveLink", Icon16x16))
141 Вызывает StyleSet->Set("ClassIcon.LiveLinkRole", new IMAGE_PLUGIN_BRUSH_SVG("Starship/LiveLink", Icon16x16))
142 Вызывает StyleSet->Set("ClassIcon.LiveLinkVirtualSubject", new IMAGE_PLUGIN_BRUSH_SVG("Starship/LiveLink", Icon16x16))
144 Вызывает StyleSet->Set("ClassThumbnail.LiveLinkPreset", new IMAGE_PLUGIN_BRUSH("LiveLink_40x", Icon40x40))
146 Вызывает StyleSet->Set("LiveLinkClient.Common.AddSource", new IMAGE_PLUGIN_BRUSH(TEXT("icon_AddSource_40x"), Icon40x40))
147 Вызывает StyleSet->Set("LiveLinkClient.Common.RemoveSource", new IMAGE_PLUGIN_BRUSH(TEXT("icon_RemoveSource_40x"), Icon40x40))
148 Вызывает StyleSet->Set("LiveLinkClient.Common.RemoveAllSources", new IMAGE_PLUGIN_BRUSH(TEXT("icon_RemoveSource_40x"), Icon40x40))
150 Вызывает StyleSet->Set("PlacementBrowser.Icons.VirtualProduction", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/VirtualProduction"), Icon16x16))
152 Вызывает StyleSet->Set("LiveLinkController.WarningIcon", new IMAGE_BRUSH_SVG("Starship/Common/alert-circle", Icon16x16, FStyleColors::Warning))
154 Объявляет — FButtonStyle Button = FButtonStyle() .SetNormal(FSlateBoxBrush(StyleSet->RootToContentDir("Common/ButtonHoverHint.png"), FMargin(4 / 16.0f), FLinearColor(1, 1, 1, 0.15f))) .SetHovered(FSlateBoxBrush(StyleSet->RootToContentDir("Common/ButtonHoverHint.png"), FMargin(4 / 16.0f), FLinearColor(1, 1, 1, 0.25f))) .SetPressed(FSlateBoxBrush(StyleSet->RootToContentDir("Common/ButtonHoverHint.png"), FMargin(4 / 16.0f), FLinearColor(1, 1, 1, 0.30f))) .SetNormalPadding(FMargin(0, 0, 0, 1)) .SetPressedPadding(FMargin(0, 1, 0, 0));
160 Объявляет — FComboButtonStyle ComboButton = FComboButtonStyle() .SetButtonStyle(Button.SetNormal(FSlateNoResource())) .SetDownArrowImage(FSlateImageBrush(StyleSet->RootToCoreContentDir(TEXT("Common/ComboArrow.png")), Icon8x8)) .SetMenuBorderBrush(FSlateBoxBrush(StyleSet->RootToCoreContentDir(TEXT("Old/Menu_Background.png")), FMargin(8.0f / 64.0f))) .SetMenuBorderPadding(FMargin(0.0f));
165 Вызывает StyleSet->Set("ComboButton", ComboButton)
167 Объявляет — FEditableTextBoxStyle EditableTextStyle = FEditableTextBoxStyle() .SetTextStyle(FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .SetFont(FCoreStyle::GetDefaultFontStyle("Regular", 9)) .SetBackgroundImageNormal(FSlateNoResource()) .SetBackgroundImageHovered(FSlateNoResource()) .SetBackgroundImageFocused(FSlateNoResource()) .SetBackgroundImageReadOnly(FSlateNoResource()) .SetBackgroundColor(FLinearColor::Transparent) .SetForegroundColor(FSlateColor::UseForeground());
177 Вызывает StyleSet->Set("EditableTextBox", EditableTextStyle)
179 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
181 Вызывает RegisterSettings()
182 Вызывает RegisterCustomizations()
183 Вызывает RegisterAutoGeneratedDefaultEvents()
184 Вызывает RegisterPlacementModeItems()
```

<a id="sym-74771"></a>

## FLiveLinkEditorModule::ModulesChangesCallback

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 187 · function

```
void FLiveLinkEditorModule::ModulesChangesCallback(FName ModuleName,EModuleChangeReason ReasonForChange)
```

AST · строки 187–193

```
189 Если (ReasonForChange == EModuleChangeReason::ModuleLoaded && ModuleName == LevelEditorModuleName)
191   Вызывает RegisterTabSpawner()
```

<a id="sym-74772"></a>

## FLiveLinkEditorModule::ShutdownModule

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 195 · function

```
void FLiveLinkEditorModule::ShutdownModule()
```

AST · строки 195–217

```
197 Вызывает LLM_SCOPE_BYTAG(LiveLink_LiveLinkEditor)
199 Если (!IsEngineExitRequested() && GEditor && UObjectInitialized())
201   Вызывает UnregisterPlacementModeItems()
204 Вызывает UnregisterCustomizations()
206 Вызывает UnregisterTabSpawner()
208 Вызывает FModuleManager::Get().OnModulesChanged().Remove(ModulesChangedHandle)
210 Если (LevelEditorTabManagerChangedHandle.IsValid() && FModuleManager::Get().IsModuleLoaded(LevelEditorModuleName))
212   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorModuleName);
213   Вызывает LevelEditorModule.OnTabManagerChanged().Remove(LevelEditorTabManagerChangedHandle)
216 Вызывает StyleSet.Reset()
```

<a id="sym-74773"></a>

## FLiveLinkEditorModule::SupportsDynamicReloading

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 219 · function

```
bool FLiveLinkEditorModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 219–222

```
221 Возвращает false
```

<a id="sym-74774"></a>

## FLiveLinkEditorModule::SpawnLiveLinkTab

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 224 · function

```
TSharedRef<SDockTab> FLiveLinkEditorModule::SpawnLiveLinkTab(const FSpawnTabArgs & SpawnTabArgs,TSharedPtr<FSlateStyleSet> InStyleSet)
```

AST · строки 224–235

```
226 Объявляет — FLiveLinkClient* Client = &IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(FLiveLinkClient::ModularFeatureName);
228 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab);
232 Вызывает MajorTab->SetContent(SNew(SLiveLinkClientPanel, Client))
234 Возвращает MajorTab
```

<a id="sym-74775"></a>

## FLiveLinkEditorModule::RegisterTabSpawner

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 239 · function

```
void FLiveLinkEditorModule::RegisterTabSpawner()
```

AST · строки 239–253

```
241 Если (bHasRegisteredTabSpawners)
243   Вызывает UnregisterTabSpawner()
246 Объявляет — FTabSpawnerEntry& SpawnerEntry = FGlobalTabmanager::Get()->RegisterNomadTabSpawner(LiveLinkClientTabName, FOnSpawnTab::CreateStatic(&FLiveLinkEditorModule::SpawnLiveLinkTab, StyleSet)) .SetDisplayName(LOCTEXT("LiveLinkTabTitle", "Live Link")) .SetTooltipText(LOCTEXT("LiveLinkTabTooltipText", "Open the Live Link streaming manager tab.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorVirtualProductionCategory()) .SetIcon(FSlateIcon(StyleSet->GetStyleSetName(), "LiveLinkClient.Common.Icon.Small"));
252 Записывает в bHasRegisteredTabSpawners значение true
```

<a id="sym-74776"></a>

## FLiveLinkEditorModule::UnregisterTabSpawner

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 255 · function

```
void FLiveLinkEditorModule::UnregisterTabSpawner()
```

AST · строки 255–259

```
257 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(LiveLinkClientTabName)
258 Записывает в bHasRegisteredTabSpawners значение false
```

<a id="sym-74777"></a>

## FLiveLinkEditorModule::RegisterSettings

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 261 · function

```
void FLiveLinkEditorModule::RegisterSettings()
```

AST · строки 261–283

```
263 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
265   Вызывает SettingsModule->RegisterSettings("Editor", "Plugins", "Live Link", LOCTEXT("EditorSettingsName", "Live Link"), LOCTEXT("EditorSettingsDescription", "Configure Live Link."), GetMutableDefault<ULiveLinkEditorSettings>() )
271   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Live Link", LOCTEXT("LiveLinkSettingsName", "Live Link"), LOCTEXT("LiveLinkDescription", "Configure the Live Link plugin."), GetMutableDefault<ULiveLinkSettings>() )
277   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "Live Link Component", LOCTEXT("LiveLinkComponentSettingsName", "Live Link Component"), LOCTEXT("LiveLinkComponentDescription", "Configure the Live Link Component."), GetMutableDefault<ULiveLinkComponentSettings>() )
```

<a id="sym-74778"></a>

## FLiveLinkEditorModule::UnregisterSettings

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 285 · function

```
void FLiveLinkEditorModule::UnregisterSettings()
```

AST · строки 285–295

```
288 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
289 Если (SettingsModule != nullptr)
291   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Live Link Component")
292   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "Live Link")
293   Вызывает SettingsModule->UnregisterSettings("Editor", "Plugins", "Live Link")
```

<a id="sym-74779"></a>

## FLiveLinkEditorModule::RegisterCustomizations

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 297 · function

```
void FLiveLinkEditorModule::RegisterCustomizations()
```

AST · строки 297–313

```
299 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
300 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ULiveLinkVirtualSubject::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLiveLinkVirtualSubjectDetailCustomization::MakeInstance))
301 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(FLiveLinkSubjectKey::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLiveLinkSubjectKeyDetailCustomization::MakeInstance))
302 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(FLiveLinkSubjectRepresentation::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLiveLinkSubjectRepresentationDetailCustomization::MakeInstance))
303 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(FLiveLinkSubjectName::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLiveLinkSubjectNameDetailCustomization::MakeInstance))
304 Вызывает PropertyEditorModule.RegisterCustomPropertyTypeLayout(FLiveLinkVirtualSubjectBoneAttachment::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FLiveLinkBoneAttachmentDetailCustomization::MakeInstance))
305 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ULiveLinkSourceSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLiveLinkSourceSettingsDetailCustomization::MakeInstance))
306 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ULiveLinkComponentController::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLiveLinkComponentDetailCustomization::MakeInstance))
307 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ULiveLinkBroadcastComponent::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLiveLinkBroadcastComponentDetailCustomization::MakeInstance))
308 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ULiveLinkControllerBase::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLiveLinkControllerBaseDetailCustomization::MakeInstance))
309 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ULiveLinkHubSubjectSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FLiveLinkHubSubjectSettingsDetailsCustomization::MakeInstance))
311 Записывает в LiveLinkGraphPanelPinFactory значение MakeShared<FLiveLinkGraphPanelPinFactory>()
312 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(LiveLinkGraphPanelPinFactory)
```

<a id="sym-74780"></a>

## FLiveLinkEditorModule::UnregisterCustomizations

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 315 · function

```
void FLiveLinkEditorModule::UnregisterCustomizations()
```

AST · строки 315–335

```
317 Если (UObjectInitialized() && !IsEngineExitRequested())
319   Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(LiveLinkGraphPanelPinFactory)
320   Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::Get().GetModulePtr<FPropertyEditorModule>("PropertyEditor");
321   Если (PropertyEditorModule)
323     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ULiveLinkHubSubjectSettings::StaticClass()->GetFName())
324     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ULiveLinkBroadcastComponent::StaticClass()->GetFName())
325     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ULiveLinkComponentController::StaticClass()->GetFName())
326     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ULiveLinkControllerBase::StaticClass()->GetFName())
327     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ULiveLinkSourceSettings::StaticClass()->GetFName())
328     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(FLiveLinkVirtualSubjectBoneAttachment::StaticStruct()->GetFName())
329     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(FLiveLinkSubjectName::StaticStruct()->GetFName())
330     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(FLiveLinkSubjectRepresentation::StaticStruct()->GetFName())
331     Вызывает PropertyEditorModule->UnregisterCustomPropertyTypeLayout(FLiveLinkSubjectKey::StaticStruct()->GetFName())
332     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ULiveLinkVirtualSubject::StaticClass()->GetFName())
```

<a id="sym-74781"></a>

## FLiveLinkEditorModule::RegisterAutoGeneratedDefaultEvents

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 338 · function

```
void FLiveLinkEditorModule::RegisterAutoGeneratedDefaultEvents()
```

AST · строки 338–342

```
340 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, ULiveLinkBlueprintVirtualSubject::StaticClass(), "OnInitialize")
341 Вызывает FKismetEditorUtilities::RegisterAutoGeneratedDefaultEvent(this, ULiveLinkBlueprintVirtualSubject::StaticClass(), "OnUpdate")
```

<a id="sym-74782"></a>

## FLiveLinkEditorModule::RegisterPlacementModeItems

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 345 · function

```
void FLiveLinkEditorModule::RegisterPlacementModeItems()
```

AST · строки 345–385

```
347 Объявляет — auto RegisterPlaceActors = [&]() -> void { if (!GEditor) { return; } const FPlacementCategoryInfo* Info = GetVirtualProductionCategoryRegisteredInfo(); if (!Info) { UE_LOGF(LogLiveLinkEditor, Warning, "Could not find or create VirtualProduction Place Actor Category"); return; } /*Register the Live Link Data Prevew Actor*/ PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *ALiveLinkDataPreview::StaticClass(), FAssetData(ALiveLinkDataPreview::StaticClass()), NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "LiveLinkDataPreview", "Live Link Data Preview") ))); };
374 Если (FApp::CanEverRender())
376   Если (GEngine && GEngine->IsInitialized())
378     Вызывает RegisterPlaceActors()
380   Иначе
382     Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda(RegisterPlaceActors)
```

<a id="sym-74783"></a>

## FLiveLinkEditorModule::RegisterPlacementModeItems::__anon33b2624c0102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 348 · function

```
void FLiveLinkEditorModule::RegisterPlacementModeItems::__anon33b2624c0102()
```

Лямбда AST · строки 348–372

```
347 Захват лямбды — [&]
349 Если (!GEditor)
351   Завершает вызов без значения
354 Объявляет — const FPlacementCategoryInfo* Info = GetVirtualProductionCategoryRegisteredInfo();
356 Если (!Info)
358   Вызывает UE_LOGF(LogLiveLinkEditor, Warning, "Could not find or create VirtualProduction Place Actor Category")
359   Завершает вызов без значения
363 Вызывает PlaceActors.Add(IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *ALiveLinkDataPreview::StaticClass(), FAssetData(ALiveLinkDataPreview::StaticClass()), NAME_None, NAME_None, TOptional<FLinearColor>(), TOptional<int32>(), NSLOCTEXT("PlacementMode", "LiveLinkDataPreview", "Live Link Data Preview") )))
```

<a id="sym-74784"></a>

## FLiveLinkEditorModule::UnregisterPlacementModeItems

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 388 · function

```
void FLiveLinkEditorModule::UnregisterPlacementModeItems()
```

AST · строки 388–401

```
390 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
392 Перебор — for (TOptional<FPlacementModeID>& PlaceActor : PlaceActors)
394   Если (PlaceActor.IsSet())
396     Вызывает PlacementModeModule.UnregisterPlaceableItem(*PlaceActor)
400 Вызывает PlaceActors.Empty()
```

<a id="sym-74785"></a>

## FLiveLinkEditorModule::GetVirtualProductionCategoryRegisteredInfo

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 404 · function

```
const FPlacementCategoryInfo * FLiveLinkEditorModule::GetVirtualProductionCategoryRegisteredInfo() const
```

AST · строки 404–426

```
406 Объявляет — IPlacementModeModule& PlacementModeModule = IPlacementModeModule::Get();
408 Если (const FPlacementCategoryInfo* RegisteredInfo = PlacementModeModule.GetRegisteredPlacementCategory(FLevelEditorOutlinerBuiltInCategories::VirtualProduction()))
410   Возвращает RegisteredInfo
412 Иначе
414   Объявляет — FPlacementCategoryInfo Info( LOCTEXT("VirtualProductionCategoryName", "Virtual Production"), FSlateIcon(StyleSet->GetStyleSetName(), "PlacementBrowser.Icons.VirtualProduction"), FLevelEditorOutlinerBuiltInCategories::VirtualProduction(), TEXT("PMVirtualProduction"), 25 // Determines where the category shows up in the list with respect to the others. );
421   Записывает в Info.ShortDisplayName значение LOCTEXT("VirtualProductionShortCategoryName", "VP")
422   Вызывает IPlacementModeModule::Get().RegisterPlacementCategory(Info)
424   Возвращает PlacementModeModule.GetRegisteredPlacementCategory(FLevelEditorOutlinerBuiltInCategories::VirtualProduction())
```

<a id="sym-74786"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 443 · prototype

```
IMPLEMENT_MODULE(FLiveLinkEditorModule,LiveLinkEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-74787"></a>

## FLiveLinkEditorPrivate::GetStyleSet

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorModule.cpp, строка 446 · function

```
TSharedPtr<class ISlateStyle> FLiveLinkEditorPrivate::GetStyleSet()
```

AST · строки 446–449

```
448 Возвращает FLiveLinkEditorModule::StyleSet
```

<a id="sym-74788"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLinkEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-74789"></a>

## FLiveLinkEditorPrivate::GetStyleSet

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkEditorPrivate.h, строка 14 · prototype

```
TSharedPtr<class ISlateStyle> FLiveLinkEditorPrivate::GetStyleSet()
```

[Разбор связанной реализации](symbols-0075.md#sym-74787)

<a id="sym-74790"></a>

## FLiveLinkGraphPanelPinFactory::CreatePin

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkGraphPanelPinFactory.h, строка 14 · function

```
TSharedPtr<class SGraphPin> FLiveLinkGraphPanelPinFactory::CreatePin(class UEdGraphPin * InPin) const
```

AST · строки 14–32

```
16 Если (InPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
18   Если (UScriptStruct* PinStructType = Cast<UScriptStruct>(InPin->PinType.PinSubCategoryObject.Get()))
20     Если (PinStructType == FLiveLinkSubjectRepresentation::StaticStruct())
22       Возвращает SNew(SLiveLinkSubjectRepresentationGraphPin, InPin)
24     Иначе
24       Если (PinStructType == FLiveLinkSubjectName::StaticStruct())
26         Возвращает SNew(SLiveLinkSubjectNameGraphPin, InPin)
31 Возвращает nullptr
```

<a id="sym-74791"></a>

## FLiveLinkHubSubjectSettingsDetailsCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkHubSubjectSettingsDetailsCustomization.cpp, строка 15 · function

```
void FLiveLinkHubSubjectSettingsDetailsCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 15–82

```
18 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
19 Вызывает InDetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
20 Если (ObjectsBeingCustomized.Num() != 1)
22   Завершает вызов без значения
25 Объявляет — const bool bIsInLiveLinkHubApp = GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bCreateLiveLinkHubInstance"), false, GEngineIni);
27 Если (bIsInLiveLinkHubApp)
29   Объявляет — TSharedRef<IPropertyHandle> OutboundProperty = InDetailBuilder.GetProperty(ULiveLinkHubSubjectSettings::GetOutboundNamePropertyName());
30   Если (IDetailPropertyRow* PropertyRow = InDetailBuilder.EditDefaultProperty(OutboundProperty))
32     Объявляет — FResetToDefaultOverride ResetOverride;
34     Объявляет — const FName SubjectNamePropertyName = ULiveLinkHubSubjectSettings::GetSubjectNamePropertyName();
36     Операция — PropertyRow->CustomWidget() .OverrideResetToDefault(FResetToDefaultOverride::Create( FIsResetToDefaultVisible::CreateLambda([SubjectNamePropertyName](TSharedPtr<IPropertyHandle> PropertyHandle) { TSharedPtr<IPropertyHandle> SubjectNameProperty = PropertyHandle->GetParentHandle()->GetChildHandle(SubjectNamePropertyName); if (SubjectNameProperty && SubjectNameProperty->IsValidHandle()) { FText OutboundName; FText SubjectName; PropertyHandle->GetValueAsDisplayText(OutboundName); SubjectNameProperty->GetValueAsDisplayText(SubjectName); return !OutboundName.EqualTo(SubjectName); } return false; }), FResetToDefaultHandler::CreateLambda([SubjectNamePropertyName](TSharedPtr<IPropertyHandle> PropertyHandle) { TSharedPtr<IPropertyHandle> SubjectNameProperty = PropertyHandle->GetParentHandle()->GetChildHandle(SubjectNamePropertyName); if (SubjectNameProperty && SubjectNameProperty->IsValidHandle()) { FString SubjectName; SubjectNameProperty->GetValueAsDisplayString(SubjectName); PropertyHandle->SetValue(*SubjectName); } }) )) .NameContent() [ OutboundProperty->CreatePropertyNameWidget() ] .ValueContent() [ OutboundProperty->CreatePropertyValueWidget() ]
74   Вызывает InDetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkHubSubjectSettings, FrameRate), ULiveLinkSubjectSettings::StaticClass())
75   Вызывает InDetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkHubSubjectSettings, bRebroadcastSubject), ULiveLinkSubjectSettings::StaticClass())
76   Вызывает InDetailBuilder.HideProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkHubSubjectSettings, Translators), ULiveLinkSubjectSettings::StaticClass())
78 Иначе
80   Вызывает InDetailBuilder.HideProperty(ULiveLinkHubSubjectSettings::GetOutboundNamePropertyName(), ULiveLinkHubSubjectSettings::StaticClass())
```

<a id="sym-74792"></a>

## FLiveLinkHubSubjectSettingsDetailsCustomization::CustomizeDetails::__anon5142e13e0102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkHubSubjectSettingsDetailsCustomization.cpp, строка 39 · function

```
FLiveLinkHubSubjectSettingsDetailsCustomization::CustomizeDetails::__anon5142e13e0102(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Лямбда AST · строки 39–51

```
38 Захват лямбды — [SubjectNamePropertyName]
40 Объявляет — TSharedPtr<IPropertyHandle> SubjectNameProperty = PropertyHandle->GetParentHandle()->GetChildHandle(SubjectNamePropertyName);
42 Если (SubjectNameProperty && SubjectNameProperty->IsValidHandle())
44   Объявляет — FText OutboundName;
45   Объявляет — FText SubjectName;
46   Вызывает PropertyHandle->GetValueAsDisplayText(OutboundName)
47   Вызывает SubjectNameProperty->GetValueAsDisplayText(SubjectName)
48   Возвращает !OutboundName.EqualTo(SubjectName)
50 Возвращает false
```

<a id="sym-74793"></a>

## FLiveLinkHubSubjectSettingsDetailsCustomization::CustomizeDetails::__anon5142e13e0202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkHubSubjectSettingsDetailsCustomization.cpp, строка 53 · function

```
FLiveLinkHubSubjectSettingsDetailsCustomization::CustomizeDetails::__anon5142e13e0202(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Лямбда AST · строки 53–62

```
52 Захват лямбды — [SubjectNamePropertyName]
54 Объявляет — TSharedPtr<IPropertyHandle> SubjectNameProperty = PropertyHandle->GetParentHandle()->GetChildHandle(SubjectNamePropertyName);
56 Если (SubjectNameProperty && SubjectNameProperty->IsValidHandle())
58   Объявляет — FString SubjectName;
59   Вызывает SubjectNameProperty->GetValueAsDisplayString(SubjectName)
60   Вызывает PropertyHandle->SetValue(*SubjectName)
```

<a id="sym-74794"></a>

## FLiveLinkHubSubjectSettingsDetailsCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkHubSubjectSettingsDetailsCustomization.h, строка 17 · function

```
TSharedRef<IDetailCustomization> FLiveLinkHubSubjectSettingsDetailsCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FLiveLinkHubSubjectSettingsDetailsCustomization>()
```

<a id="sym-74795"></a>

## FLiveLinkHubSubjectSettingsDetailsCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkHubSubjectSettingsDetailsCustomization.h, строка 23 · prototype

```
void FLiveLinkHubSubjectSettingsDetailsCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0075.md#sym-74791)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-74796"></a>

## FLiveLinkMetaDataDetailCustomization::CustomizeChildren

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkMetaDataDetailCustomization.cpp, строка 20 · function

```
void FLiveLinkMetaDataDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–100

```
22 Объявляет — uint32 NumChildren;
23 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
25 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
27   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = StructPropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
28   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
30   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FLiveLinkMetaData, SceneTime) && CastField<FStructProperty>(ChildHandle->GetProperty()))
33     Записывает в SceneTimeHandle значение ChildHandle
34     Вызывает check(CastFieldChecked<FStructProperty>(SceneTimeHandle->GetProperty())->Struct->GetName() == TEXT("QualifiedFrameTime"))
36     Объявляет — IDetailGroup& SceneTimeGroup = StructBuilder.AddGroup("SceneTime", LOCTEXT("SceneTimeLabel", "Scene Time"));
38     Операция — SceneTimeGroup.AddWidgetRow() .NameContent() [ SNew(SBox) .Content() [ SNew(STextBlock) .Text(LOCTEXT("FrameNumber", "Frame Number")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .ValueContent() .MinDesiredWidth(166.0f) [ SNew(STextBlock) .Text(this, &FLiveLinkMetaDataDetailCustomization::GetFrameNumber) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
57     Операция — SceneTimeGroup.AddWidgetRow() .NameContent() [ SNew(SBox) .Content() [ SNew(STextBlock) .Text(LOCTEXT("FrameRate", "Timecode Frame Rate")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .ValueContent() .MinDesiredWidth(166.0f) [ SNew(STextBlock) .Text(this, &FLiveLinkMetaDataDetailCustomization::GetTimecodeFrameRate) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
76     Операция — SceneTimeGroup.AddWidgetRow() .NameContent() [ SNew(SBox) .Content() [ SNew(STextBlock) .Text(LOCTEXT("Timecode", "Timecode")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .ValueContent() .MinDesiredWidth(166.0f) [ SNew(STextBlock) .Text(this, &FLiveLinkMetaDataDetailCustomization::GetTimecodeValue) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
95   Иначе
97     Вызывает StructBuilder.AddProperty(ChildHandle).ShowPropertyButtons(false)
```

<a id="sym-74797"></a>

## FLiveLinkMetaDataDetailCustomization::GetFrameNumber

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkMetaDataDetailCustomization.cpp, строка 102 · function

```
FText FLiveLinkMetaDataDetailCustomization::GetFrameNumber() const
```

AST · строки 102–118

```
104 Объявляет — void* Data;
105 Объявляет — FPropertyAccess::Result Result = SceneTimeHandle->GetValueData(Data);
106 Если (Result == FPropertyAccess::MultipleValues)
108   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
111 Если (Result == FPropertyAccess::Success)
113   Объявляет — FQualifiedFrameTime* QualifiedFrameTimePtr = reinterpret_cast<FQualifiedFrameTime*>(Data);
114   Возвращает FText::AsNumber(QualifiedFrameTimePtr->Time.FrameNumber.Value)
117 Возвращает LOCTEXT("Failed", "Failed")
```

<a id="sym-74798"></a>

## FLiveLinkMetaDataDetailCustomization::GetTimecodeFrameRate

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkMetaDataDetailCustomization.cpp, строка 120 · function

```
FText FLiveLinkMetaDataDetailCustomization::GetTimecodeFrameRate() const
```

AST · строки 120–143

```
122 Объявляет — void* Data;
123 Объявляет — FPropertyAccess::Result Result = SceneTimeHandle->GetValueData(Data);
124 Если (Result == FPropertyAccess::MultipleValues)
126   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
129 Если (Result == FPropertyAccess::Success)
131   Объявляет — FQualifiedFrameTime* QualifiedFrameTimePtr = reinterpret_cast<FQualifiedFrameTime*>(Data);
132   Если (const FCommonFrameRateInfo* Found = FCommonFrameRates::Find(QualifiedFrameTimePtr->Rate))
134     Возвращает Found->DisplayName
136   Иначе
138     Вызывает QualifiedFrameTimePtr->Rate.ToPrettyText()
142 Возвращает LOCTEXT("Failed", "Failed")
```

<a id="sym-74799"></a>

## FLiveLinkMetaDataDetailCustomization::GetTimecodeValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkMetaDataDetailCustomization.cpp, строка 145 · function

```
FText FLiveLinkMetaDataDetailCustomization::GetTimecodeValue() const
```

AST · строки 145–161

```
147 Объявляет — void* Data;
148 Объявляет — FPropertyAccess::Result Result = SceneTimeHandle->GetValueData(Data);
149 Если (Result == FPropertyAccess::MultipleValues)
151   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
154 Если (Result == FPropertyAccess::Success)
156   Объявляет — FQualifiedFrameTime* QualifiedFrameTimePtr = reinterpret_cast<FQualifiedFrameTime*>(Data);
157   Возвращает FText::FromString(FTimecode::FromFrameNumber(QualifiedFrameTimePtr->Time.FrameNumber, QualifiedFrameTimePtr->Rate, false).ToString())
160 Возвращает LOCTEXT("Failed", "Failed")
```

<a id="sym-74800"></a>

## FLiveLinkMetaDataDetailCustomization::CustomizeHeader

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkMetaDataDetailCustomization.h, строка 14 · function

```
void FLiveLinkMetaDataDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-74801"></a>

## FLiveLinkMetaDataDetailCustomization::CustomizeChildren

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkMetaDataDetailCustomization.h, строка 15 · prototype

```
void FLiveLinkMetaDataDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0075.md#sym-74796)

<a id="sym-74802"></a>

## FLiveLinkMetaDataDetailCustomization::GetFrameNumber

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkMetaDataDetailCustomization.h, строка 18 · prototype

```
FText FLiveLinkMetaDataDetailCustomization::GetFrameNumber() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74797)

<a id="sym-74803"></a>

## FLiveLinkMetaDataDetailCustomization::GetTimecodeValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkMetaDataDetailCustomization.h, строка 19 · prototype

```
FText FLiveLinkMetaDataDetailCustomization::GetTimecodeValue() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74799)

<a id="sym-74804"></a>

## FLiveLinkMetaDataDetailCustomization::GetTimecodeFrameRate

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkMetaDataDetailCustomization.h, строка 20 · prototype

```
FText FLiveLinkMetaDataDetailCustomization::GetTimecodeFrameRate() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74798)

<a id="sym-74805"></a>

## FLiveLinkPanelController::FLiveLinkPanelController

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 20 · function

```
FLiveLinkPanelController::FLiveLinkPanelController(TAttribute<bool> bInReadOnly)
```

AST · строки 20–66

```
22 Записывает в Client значение (FLiveLinkClient*)&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
24 Записывает в OnSourcesChangedHandle значение Client->OnLiveLinkSourcesChanged().AddRaw(this, &FLiveLinkPanelController::OnSourcesChangedHandler)
25 Записывает в OnSubjectsChangedHandle значение Client->OnLiveLinkSubjectsChanged().AddRaw(this, &FLiveLinkPanelController::OnSubjectsChangedHandler)
27 Вызывает FLiveLinkClientCommands::Register()
28 Записывает в CommandList значение MakeShared<FUICommandList>()
29 Вызывает BindCommands()
31 Объявляет — FLiveLinkSubjectsView::FSubjectsViewArgs Args;
32 Записывает в Args.bInReadOnly значение bInReadOnly
33 Записывает в Args.bInShowDevices значение GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bCreateLiveLinkHubInstance"), false, GEngineIni)
35 Записывает в SubjectsView значение MakeShared<FLiveLinkSubjectsView>(FLiveLinkSubjectsView::FOnSubjectSelectionChanged::CreateRaw(this, &FLiveLinkPanelController::OnSubjectSelectionChangedHandler), CommandList, Args)
37 Если (Args.bInShowDevices)
39   Объявляет — ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>();
41   Объявляет — TWeakPtr<FLiveLinkSubjectsView> WeakSubjectsView = SubjectsView;
43   Объявляет — auto OnDevicesChangedHandler = [WeakSubjectsView](FGuid InDeviceId, ULiveLinkDevice* InDevice) { if (TSharedPtr<FLiveLinkSubjectsView> View = WeakSubjectsView.Pin()) { View->RefreshSubjects(); } };
51   Записывает в DeviceAddedHandle значение Subsystem->OnDeviceAdded().AddLambda(OnDevicesChangedHandler)
52   Записывает в DeviceRemovedHandle значение Subsystem->OnDeviceRemoved().AddLambda(OnDevicesChangedHandler)
55 Объявляет — FOnFinishedChangingProperties SourcesDelegate;
56 Вызывает SourcesDelegate.AddRaw(this, &FLiveLinkPanelController::OnFinishedChangingSourceProperties)
58 Записывает в SourcesDetailsView значение UE::LiveLink::CreateSourcesDetailsView(SourcesDelegate, bInReadOnly)
59 Записывает в SubjectsDetailsView значение UE::LiveLink::CreateSubjectsDetailsView(Client, bInReadOnly)
60 Объявляет — FOnFinishedChangingProperties Delegate;
61 Вызывает Delegate.AddRaw(this, &FLiveLinkPanelController::OnFinishedChangingDeviceProperties)
63 Записывает в DevicesDetailsView значение UE::LiveLink::CreateDevicesDetailsView(MoveTemp(Delegate), bInReadOnly)
65 Вызывает RebuildSubjectList()
```

<a id="sym-74806"></a>

## FLiveLinkPanelController::FLiveLinkPanelController::__anon6fdc88d30102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 44 · function

```
FLiveLinkPanelController::FLiveLinkPanelController::__anon6fdc88d30102(FGuid InDeviceId, ULiveLinkDevice* InDevice)
```

Лямбда AST · строки 44–49

```
43 Захват лямбды — [WeakSubjectsView]
45 Если (TSharedPtr<FLiveLinkSubjectsView> View = WeakSubjectsView.Pin())
47   Вызывает View->RefreshSubjects()
```

<a id="sym-74807"></a>

## FLiveLinkPanelController::~FLiveLinkPanelController

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 69 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FLiveLinkPanelController::~FLiveLinkPanelController()
```

AST · строки 69–92

```
71 Если (GEngine)
73   Если (ULiveLinkDeviceSubsystem* Subsystem = GEngine->GetEngineSubsystem<ULiveLinkDeviceSubsystem>())
75     Вызывает Subsystem->OnDeviceAdded().Remove(DeviceAddedHandle)
76     Вызывает Subsystem->OnDeviceRemoved().Remove(DeviceRemovedHandle)
80 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
82   Объявляет — ILiveLinkClient* LiveLinkClient = (FLiveLinkClient*)&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
83   Если (LiveLinkClient)
85     Вызывает LiveLinkClient->OnLiveLinkSourcesChanged().Remove(OnSourcesChangedHandle)
86     Вызывает OnSourcesChangedHandle.Reset()
88     Вызывает LiveLinkClient->OnLiveLinkSubjectsChanged().Remove(OnSubjectsChangedHandle)
89     Вызывает OnSubjectsChangedHandle.Reset()
```

<a id="sym-74808"></a>

## FLiveLinkPanelController::OnSubjectSelectionChangedHandler

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 95 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FLiveLinkPanelController::OnSubjectSelectionChangedHandler(FLiveLinkSubjectUIEntryPtr SubjectEntry,ESelectInfo::Type SelectInfo)
```

AST · строки 95–133

```
97 Если (bSelectionChangedGuard)
99   Завершает вызов без значения
101 Объявляет — TGuardValue<bool> ReentrantGuard(bSelectionChangedGuard, true);
103 Вызывает SourcesDetailsView->SetObject(nullptr)
104 Вызывает DevicesDetailsView->SetObject(nullptr)
105 Вызывает SubjectsDetailsView->SetSubjectKey(FLiveLinkSubjectKey())
108 Объявляет — ULiveLinkDevice* SelectedDevice = nullptr;
110 Если (SubjectEntry.IsValid())
112   Если (SubjectEntry->IsSource())
114     Вызывает SourcesDetailsView->SetObject(SubjectEntry->GetSettings())
116   Иначе
116     Если (SubjectEntry->IsSubject())
118       Вызывает SubjectsDetailsView->SetSubjectKey(SubjectEntry->SubjectKey)
120     Иначе
120       Если (SubjectEntry->IsDevice())
122         Если (TStrongObjectPtr<ULiveLinkDevice> Device = SubjectEntry->WeakDevice.Pin())
124           Вызывает DevicesDetailsView->SetObject(Device->GetDeviceSettings())
125           Записывает в SelectedDevice значение Device.Get()
129   Вызывает SubjectSelectionChangedDelegate.Broadcast(SubjectEntry->SubjectKey)
132 Вызывает ILiveLinkDeviceModule::Get().OnSelectionChanged().Broadcast(SelectedDevice)
```

<a id="sym-74809"></a>

## FLiveLinkPanelController::OnFinishedChangingDeviceProperties

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 135 · function

```
void FLiveLinkPanelController::OnFinishedChangingDeviceProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 135–155

```
137 Если (DevicesDetailsView)
139   Объявляет — ULiveLinkDevice* Device = nullptr;
141   Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = DevicesDetailsView->GetSelectedObjects();
142   Если (ensure(SelectedObjects.Num() > 0))
144     Если (UObject* SelectedObject = SelectedObjects[0].Get(); ensure(SelectedObject))
146       Записывает в Device значение SelectedObject->GetTypedOuter<ULiveLinkDevice>()
150   Если (ensure(Device))
152     Вызывает Device->OnSettingChanged(InPropertyChangedEvent)
```

<a id="sym-74810"></a>

## FLiveLinkPanelController::OnFinishedChangingSourceProperties

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 157 · function

```
void FLiveLinkPanelController::OnFinishedChangingSourceProperties(const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 157–167

```
159 Объявляет — TArray<FLiveLinkSubjectUIEntryPtr> SelectedItems = SubjectsView->SubjectsTreeView->GetSelectedItems();
160 Перебор — for (const FLiveLinkSubjectUIEntryPtr& Item : SelectedItems)
162   Если (Item->IsSource())
164     Вызывает Client->OnPropertyChanged(Item->SubjectKey.Source, InPropertyChangedEvent)
```

<a id="sym-74811"></a>

## FLiveLinkPanelController::GetCombinedDetailWidgetIndex

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 169 · function

```
int32 FLiveLinkPanelController::GetCombinedDetailWidgetIndex() const
```

AST · строки 169–182

```
171 Если (SourcesDetailsView->GetSelectedObjects().Num() > 0)
173   Возвращает 0
176 Если (!SubjectsDetailsView->GetSubjectKey().SubjectName.IsNone())
178   Возвращает 1
181 Возвращает 2
```

<a id="sym-74812"></a>

## FLiveLinkPanelController::GetCombinedDetailsWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 184 · function

```
TSharedRef<SWidget> FLiveLinkPanelController::GetCombinedDetailsWidget()
```

AST · строки 184–203

```
186 Возвращает SNew(SWidgetSwitcher) .WidgetIndex(this, &FLiveLinkPanelController::GetCombinedDetailWidgetIndex) + SWidgetSwitcher::Slot() [ //[0] Detail view for Source SourcesDetailsView.ToSharedRef() ] + SWidgetSwitcher::Slot() [ // [1] Detail view for Subject, Frame data & Static data SubjectsDetailsView.ToSharedRef() ] + SWidgetSwitcher::Slot() [ // [2] Detail view for Devices DevicesDetailsView.ToSharedRef() ]
```

<a id="sym-74813"></a>

## FLiveLinkPanelController::BindCommands

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 205 · function

```
void FLiveLinkPanelController::BindCommands()
```

AST · строки 205–231

```
207 Вызывает CommandList->MapAction(FLiveLinkClientCommands::Get().RemoveSource, FExecuteAction::CreateRaw(this, &FLiveLinkPanelController::HandleRemoveSource), FCanExecuteAction::CreateRaw(this, &FLiveLinkPanelController::CanRemoveSource) )
212 Вызывает CommandList->MapAction(FLiveLinkClientCommands::Get().RemoveAllSources, FExecuteAction::CreateRaw(this, &FLiveLinkPanelController::HandleRemoveAllSources), FCanExecuteAction::CreateRaw(this, &FLiveLinkPanelController::HasSource) )
217 Вызывает CommandList->MapAction(FLiveLinkClientCommands::Get().RemoveSubject, FExecuteAction::CreateRaw(this, &FLiveLinkPanelController::HandleRemoveSubject), FCanExecuteAction::CreateRaw(this, &FLiveLinkPanelController::CanRemoveSubject) )
222 Вызывает CommandList->MapAction(FLiveLinkClientCommands::Get().RemoveDevice, FExecuteAction::CreateRaw(this, &FLiveLinkPanelController::HandleRemoveDevice), FCanExecuteAction::CreateRaw(this, &FLiveLinkPanelController::CanRemoveDevice) )
227 Вызывает CommandList->MapAction(FLiveLinkClientCommands::Get().PauseSubject, FExecuteAction::CreateRaw(this, &FLiveLinkPanelController::HandlePauseSubject), FCanExecuteAction::CreateRaw(this, &FLiveLinkPanelController::CanPauseSubject) )
```

<a id="sym-74814"></a>

## FLiveLinkPanelController::OnSourcesChangedHandler

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 233 · function

```
void FLiveLinkPanelController::OnSourcesChangedHandler()
```

AST · строки 233–240

```
236 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([this]() { RebuildSubjectList(); }, TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-74815"></a>

## FLiveLinkPanelController::OnSourcesChangedHandler::__anon6fdc88d30202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 237 · function

```
FLiveLinkPanelController::OnSourcesChangedHandler::__anon6fdc88d30202()
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [this]
238 Вызывает RebuildSubjectList()
```

<a id="sym-74816"></a>

## FLiveLinkPanelController::OnSubjectsChangedHandler

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 242 · function

```
void FLiveLinkPanelController::OnSubjectsChangedHandler()
```

AST · строки 242–249

```
245 Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([this]() { RebuildSubjectList(); }, TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-74817"></a>

## FLiveLinkPanelController::OnSubjectsChangedHandler::__anon6fdc88d30302

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 246 · function

```
FLiveLinkPanelController::OnSubjectsChangedHandler::__anon6fdc88d30302()
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [this]
247 Вызывает RebuildSubjectList()
```

<a id="sym-74818"></a>

## FLiveLinkPanelController::RebuildSubjectList

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 251 · function

```
void FLiveLinkPanelController::RebuildSubjectList()
```

AST · строки 251–257

```
253 Если (SubjectsView)
255   Вызывает SubjectsView->RefreshSubjects()
```

<a id="sym-74819"></a>

## FLiveLinkPanelController::HasSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 259 · function

```
bool FLiveLinkPanelController::HasSource() const
```

AST · строки 259–263

```
261 Объявляет — constexpr bool bIncludeVirtualSources = true;
262 Возвращает Client->GetDisplayableSources(bIncludeVirtualSources).Num() > 0
```

<a id="sym-74820"></a>

## FLiveLinkPanelController::CanRemoveSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 265 · function

```
bool FLiveLinkPanelController::CanRemoveSource() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 265–268

```
267 Возвращает true
```

<a id="sym-74821"></a>

## FLiveLinkPanelController::HandleRemoveSource

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 270 · function

```
void FLiveLinkPanelController::HandleRemoveSource()
```

AST · строки 270–281

```
272 Объявляет — TArray<FLiveLinkSubjectUIEntryPtr> Selected;
273 Вызывает SubjectsView->SubjectsTreeView->GetSelectedItems(Selected)
274 Перебор — for (const FLiveLinkSubjectUIEntryPtr& Entry : Selected)
276   Если (Entry->IsSource())
278     Вызывает Entry->RemoveFromClient()
```

<a id="sym-74822"></a>

## FLiveLinkPanelController::HandleRemoveAllSources

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 283 · function

```
void FLiveLinkPanelController::HandleRemoveAllSources()
```

Передаёт управление Client->RemoveAllSources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает Client->RemoveAllSources()
```

<a id="sym-74823"></a>

## FLiveLinkPanelController::CanRemoveSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 288 · function

```
bool FLiveLinkPanelController::CanRemoveSubject() const
```

Возвращает результат SubjectsView->CanRemoveSubject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает SubjectsView->CanRemoveSubject()
```

<a id="sym-74824"></a>

## FLiveLinkPanelController::CanRemoveDevice

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 293 · function

```
bool FLiveLinkPanelController::CanRemoveDevice() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 293–296

```
295 Возвращает true
```

<a id="sym-74825"></a>

## FLiveLinkPanelController::HandleRemoveSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 298 · function

```
void FLiveLinkPanelController::HandleRemoveSubject()
```

AST · строки 298–306

```
300 Объявляет — TArray<FLiveLinkSubjectUIEntryPtr> Selected;
301 Вызывает SubjectsView->SubjectsTreeView->GetSelectedItems(Selected)
302 Если (Selected.Num() > 0 && Selected[0])
304   Вызывает Selected[0]->RemoveFromClient()
```

<a id="sym-74826"></a>

## FLiveLinkPanelController::HandleRemoveDevice

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 308 · function

```
void FLiveLinkPanelController::HandleRemoveDevice()
```

AST · строки 308–320

```
310 Объявляет — TArray<FLiveLinkSubjectUIEntryPtr> Selected;
311 Вызывает SubjectsView->SubjectsTreeView->GetSelectedItems(Selected)
313 Перебор — for (const FLiveLinkSubjectUIEntryPtr& Entry : Selected)
315   Если (Entry)
317     Вызывает Entry->RemoveFromClient()
```

<a id="sym-74827"></a>

## FLiveLinkPanelController::CanPauseSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 322 · function

```
bool FLiveLinkPanelController::CanPauseSubject() const
```

Возвращает результат SubjectsView->CanPauseSubject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает SubjectsView->CanPauseSubject()
```

<a id="sym-74828"></a>

## FLiveLinkPanelController::HandlePauseSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPanelController.cpp, строка 327 · function

```
void FLiveLinkPanelController::HandlePauseSubject()
```

Передаёт управление SubjectsView->HandlePauseSubject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает SubjectsView->HandlePauseSubject()
```

<a id="sym-74829"></a>

## FLiveLinkCameraController::UpdateSimulation

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPreviewController.cpp, строка 28 · function

```
void FLiveLinkCameraController::UpdateSimulation(const FCameraControllerUserImpulseData & UserImpulseData,const float DeltaTime,const bool bAllowRecoilIfNoImpulse,const float MovementSpeedScale,FVector & InOutCameraPosition,FVector & InOutCameraEuler,float & InOutCameraFOV)
```

AST · строки 28–76

```
37 Если (ILiveLinkClient* Client = ClientRef.GetClient())
39   Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = Client->GetSubjectRole_AnyThread(EditorCamera);
40   Если (SubjectRole)
43     Объявляет — FLiveLinkSubjectFrameData CurrentFrameData;
44     Если (SubjectRole->IsChildOf(ULiveLinkAnimationRole::StaticClass()))
46       Если (Client->EvaluateFrame_AnyThread(EditorCamera, ULiveLinkAnimationRole::StaticClass(), CurrentFrameData))
48         Объявляет — FLiveLinkAnimationFrameData* FrameData = CurrentFrameData.FrameData.Cast<FLiveLinkAnimationFrameData>();
50         Если (FrameData->Transforms.Num() > 0)
52           Объявляет — FTransform Camera = FrameData->Transforms[0];
53           Записывает в InOutCameraPosition значение Camera.GetLocation()
54           Записывает в InOutCameraEuler значение Camera.GetRotation().Euler()
55           Завершает вызов без значения
59     Иначе
61       Если (Client->EvaluateFrame_AnyThread(EditorCamera, ULiveLinkTransformRole::StaticClass(), CurrentFrameData))
63         Объявляет — FLiveLinkTransformFrameData* FrameData = CurrentFrameData.FrameData.Cast<FLiveLinkTransformFrameData>();
65         Объявляет — FTransform Camera = FrameData->Transform;
66         Записывает в InOutCameraPosition значение Camera.GetLocation()
67         Записывает в InOutCameraEuler значение Camera.GetRotation().Euler()
68         Завершает вызов без значения
74 Записывает в InOutCameraPosition значение FVector(0.f)
75 Записывает в InOutCameraEuler значение FVector(0.f)
```

<a id="sym-74830"></a>

## ULiveLinkPreviewController::InitializeView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPreviewController.cpp, строка 80 · function

```
void ULiveLinkPreviewController::InitializeView(UPersonaPreviewSceneDescription * SceneDescription,IPersonaPreviewScene * PreviewScene) const
```

AST · строки 80–93

```
82 Вызывает PreviewScene->GetPreviewMeshComponent()->SetAnimInstanceClass(ULiveLinkInstance::StaticClass())
84 Если (ULiveLinkInstance* LiveLinkInstance = Cast<ULiveLinkInstance>(PreviewScene->GetPreviewMeshComponent()->GetAnimInstance()))
86   Вызывает LiveLinkInstance->SetSubject(LiveLinkSubjectName)
87   Вызывает LiveLinkInstance->SetRetargetAsset(RetargetAsset)
89 Если (bEnableCameraSync)
91   Вызывает PreviewScene->SetCameraOverride(MakeShared<FLiveLinkCameraController>())
```

<a id="sym-74831"></a>

## ULiveLinkPreviewController::UninitializeView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPreviewController.cpp, строка 95 · function

```
void ULiveLinkPreviewController::UninitializeView(UPersonaPreviewSceneDescription * SceneDescription,IPersonaPreviewScene * PreviewScene) const
```

AST · строки 95–99

```
97 Вызывает PreviewScene->GetPreviewMeshComponent()->SetAnimInstanceClass(UAnimPreviewInstance::StaticClass())
98 Вызывает PreviewScene->SetCameraOverride(nullptr)
```

<a id="sym-74832"></a>

## ULiveLinkPreviewController::Serialize

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPreviewController.cpp, строка 101 · function

```
void ULiveLinkPreviewController::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 101–120

```
103 Вызывает Super::Serialize(Ar)
105 Ветка препроцессора — #if WITH_EDITORONLY_DATA
106   Вызывает Ar.UsingCustomVersion(FLiveLinkCustomVersion::GUID)
108   Если (Ar.IsLoading())
110     Объявляет — const int32 LiveLinkVersion = Ar.CustomVer(FLiveLinkCustomVersion::GUID);
112     Если (LiveLinkVersion < FLiveLinkCustomVersion::NewLiveLinkRoleSystem)
114       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS LiveLinkSubjectName.Name = SubjectName_DEPRECATED;
116       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-74833"></a>

## ULiveLinkPreviewController::InitializeView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPreviewController.h, строка 35 · prototype

```
void ULiveLinkPreviewController::InitializeView(UPersonaPreviewSceneDescription * SceneDescription,IPersonaPreviewScene * PreviewScene) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74830)

<a id="sym-74834"></a>

## ULiveLinkPreviewController::UninitializeView

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPreviewController.h, строка 36 · prototype

```
void ULiveLinkPreviewController::UninitializeView(UPersonaPreviewSceneDescription * SceneDescription,IPersonaPreviewScene * PreviewScene) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74831)

<a id="sym-74835"></a>

## ULiveLinkPreviewController::Serialize

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkPreviewController.h, строка 39 · prototype

```
void ULiveLinkPreviewController::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0075.md#sym-74832)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-74836"></a>

## FLiveLinkSourceSettingsDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.cpp, строка 18 · function

```
void FLiveLinkSourceSettingsDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 18–167

```
20 Записывает в DetailBuilder значение &InDetailBuilder
23 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
24 Вызывает InDetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
25 Если (ObjectsBeingCustomized.Num() != 1)
27   Завершает вызов без значения
31 Объявляет — ULiveLinkSourceSettings* SourceSettings = Cast<ULiveLinkSourceSettings>(ObjectsBeingCustomized[0].Get());
32 Если (SourceSettings == nullptr)
34   Завершает вызов без значения
36 Записывает в WeakSourceSettings значение SourceSettings
39 Вызывает EditedSourceGuid.Invalidate()
40 Объявляет — const TArray<FGuid> Sources = LiveLinkClient.GetClient()->GetSources();
41 Перебор — for (const FGuid& SourceGuid : Sources)
43   Если (SourceSettings == LiveLinkClient.GetClient()->GetSourceSettings(SourceGuid))
45     Записывает в EditedSourceGuid значение SourceGuid
46     Выходит из ближайшего цикла или switch — break;
50 Объявляет — const bool bIsVirtualSource = LiveLinkClient.GetClient()->GetVirtualSources().Contains(EditedSourceGuid) || EditedSourceGuid == FGuid();
52 Объявляет — TSharedPtr<IPropertyHandle> BufferSettingsPropertyHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkSourceSettings, BufferSettings));
53 Вызывает InDetailBuilder.HideProperty(BufferSettingsPropertyHandle)
55 Объявляет — TSharedRef<IPropertyHandle> ModePropertyHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkSourceSettings, Mode));
57 Объявляет — void* ModeValuePtr = nullptr;
58 Объявляет — FPropertyAccess::Result ModeResult = ModePropertyHandle->GetValueData(ModeValuePtr);
59 Если (ModeResult == FPropertyAccess::MultipleValues || ModeResult == FPropertyAccess::Fail || ModeValuePtr == nullptr)
61   Завершает вызов без значения
64 Объявляет — bool bSupportsBuffering = true;
65 Объявляет — TSharedRef<IPropertyHandle> TransmitEvalutedDataHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkSourceSettings, bTransmitEvaluatedData));
67 Объявляет — const bool bIsInLiveLinkHubApp = GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bCreateLiveLinkHubInstance"), false, GEngineIni);
68 Если (bIsInLiveLinkHubApp)
70   Если (bIsVirtualSource)
73     Вызывает InDetailBuilder.HideProperty(TransmitEvalutedDataHandle)
75   Иначе
77     Записывает в bSupportsBuffering значение SourceSettings->bTransmitEvaluatedData
78     Вызывает TransmitEvalutedDataHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FLiveLinkSourceSettingsDetailCustomization::ForceRefresh))
81 Иначе
83   Вызывает InDetailBuilder.HideProperty(TransmitEvalutedDataHandle)
86 Если (!bSupportsBuffering)
88   Вызывает InDetailBuilder.HideProperty(InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkSourceSettings, Mode)))
89   Вызывает InDetailBuilder.HideProperty(InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkSourceSettings, BufferSettings)))
92   Завершает вызов без значения
95 Объявляет — const ELiveLinkSourceMode SourceMode = *reinterpret_cast<ELiveLinkSourceMode*>(ModeValuePtr);
97 Вызывает InDetailBuilder.AddPropertyToCategory(ModePropertyHandle)
98 Вызывает ModePropertyHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FLiveLinkSourceSettingsDetailCustomization::ForceRefresh))
100 Объявляет — bool bEnableParentSubjects = GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bEnableParentSubjects"), false, GEngineIni);
102 Если (!bEnableParentSubjects)
104   Вызывает InDetailBuilder.HideProperty(InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkSourceSettings, ParentSubject)))
107 Объявляет — IDetailCategoryBuilder& CategoryBuilder = InDetailBuilder.EditCategory("Buffer - Settings");
109 Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, MaxNumberOfFrameToBuffered)))
111 Если (SourceMode == ELiveLinkSourceMode::Timecode)
113   Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, ValidTimecodeFrame))) .DisplayName(LOCTEXT("ValidTimecodeFrameDisplayName", "Valid Buffer"))
115   Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, TimecodeFrameOffset))) .DisplayName(LOCTEXT("TimecodeFrameOffsetDisplayName", "Offset"))
118   Объявляет — TSharedPtr<IPropertyHandle> TimecodeHandle = BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, DetectedFrameRate));
119   Операция — CategoryBuilder.AddCustomRow(TimecodeHandle->GetPropertyDisplayName(), false) .NameContent() [ TimecodeHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(this, &FLiveLinkSourceSettingsDetailCustomization::GetFrameRateText) .ColorAndOpacity(this, &FLiveLinkSourceSettingsDetailCustomization::GetFrameRateColor) .ToolTipText(this, &FLiveLinkSourceSettingsDetailCustomization::GetFrameRateTooltip) ] ]
136   Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, bUseTimecodeSmoothLatest)))
138   Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, bKeepAtLeastOneFrame)) , EPropertyLocation::Advanced)
141   Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, TimecodeClockOffset)) , EPropertyLocation::Advanced)
144   Объявляет — IDetailCategoryBuilder& SubFrameCategoryBuilder = InDetailBuilder.EditCategory("Sub Frame");
145   Вызывает SubFrameCategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, bGenerateSubFrame)))
146   Вызывает SubFrameCategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, SourceTimecodeFrameRate)))
148 Иначе
148   Если (SourceMode == ELiveLinkSourceMode::EngineTime)
150     Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, ValidEngineTime))) .DisplayName(LOCTEXT("ValidEngineTimeDisplayName", "Valid Buffer"))
152     Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, EngineTimeOffset))) .DisplayName(LOCTEXT("EngineTimeOffsetDisplayName", "Offset"))
155     Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, bKeepAtLeastOneFrame)) , EPropertyLocation::Advanced)
157     Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, EngineTimeClockOffset)) , EPropertyLocation::Advanced)
159     Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, SmoothEngineTimeOffset)) , EPropertyLocation::Advanced)
162   Иначе
162     Если (SourceMode == ELiveLinkSourceMode::Latest)
164       Вызывает CategoryBuilder.AddProperty(BufferSettingsPropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSourceBufferManagementSettings, LatestOffset))) .DisplayName(LOCTEXT("LatestOffsetDisplayName", "Offset"))
```

<a id="sym-74837"></a>

## FLiveLinkSourceSettingsDetailCustomization::ForceRefresh

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.cpp, строка 169 · function

```
void FLiveLinkSourceSettingsDetailCustomization::ForceRefresh()
```

AST · строки 169–175

```
171 Если (DetailBuilder)
173   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-74838"></a>

## FLiveLinkSourceSettingsDetailCustomization::GetFrameRateText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.cpp, строка 177 · function

```
FText FLiveLinkSourceSettingsDetailCustomization::GetFrameRateText() const
```

AST · строки 177–186

```
179 Объявляет — ULiveLinkSourceSettings* CurrentSettings = WeakSourceSettings.Get();
180 Если (CurrentSettings)
182   Возвращает CurrentSettings->BufferSettings.DetectedFrameRate.ToPrettyText()
185 Возвращает FText::GetEmpty()
```

<a id="sym-74839"></a>

## FLiveLinkSourceSettingsDetailCustomization::GetFrameRateColor

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.cpp, строка 188 · function

```
FSlateColor FLiveLinkSourceSettingsDetailCustomization::GetFrameRateColor() const
```

AST · строки 188–196

```
190 Если (!DoSubjectsHaveSameTimecode())
192   Возвращает FLinearColor::Yellow
195 Возвращает FLinearColor::White
```

<a id="sym-74840"></a>

## FLiveLinkSourceSettingsDetailCustomization::GetFrameRateTooltip

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.cpp, строка 198 · function

```
FText FLiveLinkSourceSettingsDetailCustomization::GetFrameRateTooltip() const
```

AST · строки 198–206

```
200 Если (!DoSubjectsHaveSameTimecode())
202   Возвращает LOCTEXT("FrameRateTooltip", "Warning - Not all enabled subjects from this source have the same Timecode FrameRate.")
205 Возвращает FText::GetEmpty()
```

<a id="sym-74841"></a>

## FLiveLinkSourceSettingsDetailCustomization::DoSubjectsHaveSameTimecode

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.cpp, строка 208 · function

```
bool FLiveLinkSourceSettingsDetailCustomization::DoSubjectsHaveSameTimecode() const
```

AST · строки 208–242

```
210 Объявляет — ULiveLinkSourceSettings* CurrentSettings = WeakSourceSettings.Get();
211 Если (CurrentSettings && EditedSourceGuid.IsValid())
213   Объявляет — FFrameRate FoundFrameRate(1, -1);
214   Объявляет — const bool bIncludeDisabled = false;
215   Объявляет — const bool bIncludeVirtuals = false;
216   Объявляет — const TArray<FLiveLinkSubjectKey> Subjects = LiveLinkClient.GetClient()->GetSubjects(bIncludeDisabled, bIncludeVirtuals);
217   Перебор — for (const FLiveLinkSubjectKey& Key : Subjects)
219     Если (Key.Source == EditedSourceGuid)
221       Объявляет — const ULiveLinkSubjectSettings* SubjectSettings = Cast<ULiveLinkSubjectSettings>(LiveLinkClient.GetClient()->GetSubjectSettings(Key));
222       Если (SubjectSettings)
224         Если (FoundFrameRate.IsValid())
226           Если (FoundFrameRate != SubjectSettings->FrameRate)
228             Возвращает false
231         Иначе
234           Записывает в FoundFrameRate значение SubjectSettings->FrameRate
241 Возвращает true
```

<a id="sym-74842"></a>

## FLiveLinkSourceSettingsDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.h, строка 23 · function

```
TSharedRef<IDetailCustomization> FLiveLinkSourceSettingsDetailCustomization::MakeInstance()
```

AST · строки 23–26

```
25 Возвращает MakeShared<FLiveLinkSourceSettingsDetailCustomization>()
```

<a id="sym-74843"></a>

## FLiveLinkSourceSettingsDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.h, строка 29 · prototype

```
void FLiveLinkSourceSettingsDetailCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0075.md#sym-74836)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-74844"></a>

## FLiveLinkSourceSettingsDetailCustomization::ForceRefresh

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.h, строка 33 · prototype

```
void FLiveLinkSourceSettingsDetailCustomization::ForceRefresh()
```

[Разбор связанной реализации](symbols-0075.md#sym-74837)

<a id="sym-74845"></a>

## FLiveLinkSourceSettingsDetailCustomization::GetFrameRateText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.h, строка 36 · prototype

```
FText FLiveLinkSourceSettingsDetailCustomization::GetFrameRateText() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74838)

Комментарий исходника

```
Returns the current frame rate associated with this source
```

<a id="sym-74846"></a>

## FLiveLinkSourceSettingsDetailCustomization::GetFrameRateColor

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.h, строка 39 · prototype

```
FSlateColor FLiveLinkSourceSettingsDetailCustomization::GetFrameRateColor() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74839)

Комментарий исходника

```
If all subjects from this source don't have the same timecode, FrameRate will be displayed yellow
```

<a id="sym-74847"></a>

## FLiveLinkSourceSettingsDetailCustomization::GetFrameRateTooltip

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.h, строка 42 · prototype

```
FText FLiveLinkSourceSettingsDetailCustomization::GetFrameRateTooltip() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74840)

Комментарий исходника

```
Tooltip to advise the user that subjects from this source don't have same FrameRate
```

<a id="sym-74848"></a>

## FLiveLinkSourceSettingsDetailCustomization::DoSubjectsHaveSameTimecode

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSourceSettingsDetailCustomization.h, строка 45 · prototype

```
bool FLiveLinkSourceSettingsDetailCustomization::DoSubjectsHaveSameTimecode() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74841)

Комментарий исходника

```
Returns true if enabled subjects from this Source have the same FrameRate
```

<a id="sym-74849"></a>

## FLiveLinkSubjectKeyDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FLiveLinkSubjectKeyDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLiveLinkSubjectKeyDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FLiveLinkSubjectKeyDetailCustomization)
```

<a id="sym-74850"></a>

## FLiveLinkSubjectKeyDetailCustomization::CustomizeHeader

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.cpp, строка 19 · function

```
void FLiveLinkSubjectKeyDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 19–42

```
21 Записывает в StructPropertyHandle значение InPropertyHandle
22 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
24 Вызывает check(CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty())->Struct == FLiveLinkSubjectKey::StaticStruct())
26 Вызывает HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.f) .MaxDesiredWidth(400.f) [ SNew(SLiveLinkSubjectRepresentationPicker) .ShowRole(false) .ShowSource(true) .Font(CustomizationUtils.GetRegularFont()) .HasMultipleValues(this, &FLiveLinkSubjectKeyDetailCustomization::HasMultipleValues) .Value(this, &FLiveLinkSubjectKeyDetailCustomization::GetValue) .OnValueChanged(this, &FLiveLinkSubjectKeyDetailCustomization::SetValue) ].IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-74851"></a>

## FLiveLinkSubjectKeyDetailCustomization::CustomizeHeader::__anon62fe66e40102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.cpp, строка 41 · function

```
FLiveLinkSubjectKeyDetailCustomization::CustomizeHeader::__anon62fe66e40102
```

Лямбда AST · строки 41–41

```
41 Захват лямбды — [=]
41 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-74852"></a>

## FLiveLinkSubjectKeyDetailCustomization::CustomizeChildren

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.cpp, строка 44 · function

```
void FLiveLinkSubjectKeyDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 44–58

```
46 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
47 Объявляет — uint32 NumberOfChild;
48 Если (PropertyHandle->GetNumChildren(NumberOfChild) == FPropertyAccess::Success)
50   Цикл — for (uint32 Index = 0; Index < NumberOfChild; ++Index)
52     Объявляет — TSharedRef<IPropertyHandle> ChildPropertyHandle = PropertyHandle->GetChildHandle(Index).ToSharedRef();
53     Вызывает ChildBuilder.AddProperty(ChildPropertyHandle) .ShowPropertyButtons(true) .IsEnabled(MakeAttributeLambda([=] { return !PropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-74853"></a>

## FLiveLinkSubjectKeyDetailCustomization::CustomizeChildren::__anon62fe66e40202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.cpp, строка 55 · function

```
FLiveLinkSubjectKeyDetailCustomization::CustomizeChildren::__anon62fe66e40202
```

Лямбда AST · строки 55–55

```
55 Захват лямбды — [=]
55 Возвращает !PropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-74854"></a>

## FLiveLinkSubjectKeyDetailCustomization::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.cpp, строка 60 · function

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole FLiveLinkSubjectKeyDetailCustomization::GetValue() const
```

AST · строки 60–74

```
62 Объявляет — TArray<const void*> RawData;
63 Вызывает StructPropertyHandle->AccessRawData(RawData)
65 Перебор — for (const void* RawPtr : RawData)
67   Если (RawPtr)
69     Возвращает SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole (*reinterpret_cast<const FLiveLinkSubjectKey*>(RawPtr))
73 Возвращает SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole()
```

<a id="sym-74855"></a>

## FLiveLinkSubjectKeyDetailCustomization::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.cpp, строка 76 · function

```
void FLiveLinkSubjectKeyDetailCustomization::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue)
```

AST · строки 76–88

```
78 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty());
80 Объявляет — TArray<void*> RawData;
81 Вызывает StructPropertyHandle->AccessRawData(RawData)
82 Объявляет — FLiveLinkSubjectKey* PreviousValue = reinterpret_cast<FLiveLinkSubjectKey*>(RawData[0]);
83 Объявляет — FLiveLinkSubjectKey NewSubjectKey = NewValue.ToSubjectKey();
85 Объявляет — FString TextValue;
86 Вызывает StructProperty->Struct->ExportText(TextValue, &NewSubjectKey, PreviousValue, nullptr, EPropertyPortFlags::PPF_None, nullptr)
87 Вызывает ensure(StructPropertyHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-74856"></a>

## FLiveLinkSubjectKeyDetailCustomization::HasMultipleValues

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.cpp, строка 90 · function

```
bool FLiveLinkSubjectKeyDetailCustomization::HasMultipleValues() const
```

AST · строки 90–121

```
92 Объявляет — TArray<const void*> RawData;
93 Вызывает StructPropertyHandle->AccessRawData(RawData)
95 Объявляет — TOptional<FLiveLinkSubjectKey> CompareAgainst;
96 Перебор — for (const void* RawPtr : RawData)
98   Если (RawPtr == nullptr)
100     Если (CompareAgainst.IsSet())
102       Возвращает false
105   Иначе
107     Объявляет — FLiveLinkSubjectKey ThisValue = *reinterpret_cast<const FLiveLinkSubjectKey*>(RawPtr);
109     Если (!CompareAgainst.IsSet())
111       Записывает в CompareAgainst значение ThisValue
113     Иначе
113       Если (!(ThisValue == CompareAgainst.GetValue()))
115         Возвращает true
120 Возвращает false
```

<a id="sym-74857"></a>

## FLiveLinkSubjectKeyDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLiveLinkSubjectKeyDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0075.md#sym-74849)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-74858"></a>

## FLiveLinkSubjectKeyDetailCustomization::CustomizeHeader

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.h, строка 16 · prototype

```
void FLiveLinkSubjectKeyDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0075.md#sym-74850)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-74859"></a>

## FLiveLinkSubjectKeyDetailCustomization::CustomizeChildren

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.h, строка 17 · prototype

```
void FLiveLinkSubjectKeyDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0075.md#sym-74852)

<a id="sym-74860"></a>

## FLiveLinkSubjectKeyDetailCustomization::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.h, строка 20 · prototype

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole FLiveLinkSubjectKeyDetailCustomization::GetValue() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74854)

<a id="sym-74861"></a>

## FLiveLinkSubjectKeyDetailCustomization::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.h, строка 21 · prototype

```
void FLiveLinkSubjectKeyDetailCustomization::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue)
```

[Разбор связанной реализации](symbols-0075.md#sym-74855)

<a id="sym-74862"></a>

## FLiveLinkSubjectKeyDetailCustomization::HasMultipleValues

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectKeyDetailCustomization.h, строка 22 · prototype

```
bool FLiveLinkSubjectKeyDetailCustomization::HasMultipleValues() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74856)

<a id="sym-74863"></a>

## FLiveLinkSubjectNameDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.cpp, строка 12 · function

```
TSharedRef<IPropertyTypeCustomization> FLiveLinkSubjectNameDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLiveLinkSubjectNameDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает MakeShareable(new FLiveLinkSubjectNameDetailCustomization)
```

<a id="sym-74864"></a>

## FLiveLinkSubjectNameDetailCustomization::CustomizeHeader

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.cpp, строка 18 · function

```
void FLiveLinkSubjectNameDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 18–38

```
20 Записывает в StructPropertyHandle значение InPropertyHandle
21 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
23 Вызывает check(CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty())->Struct == FLiveLinkSubjectName::StaticStruct())
25 Вызывает HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SLiveLinkSubjectRepresentationPicker) .ShowRole(false) .Font(CustomizationUtils.GetRegularFont()) .HasMultipleValues(this, &FLiveLinkSubjectNameDetailCustomization::HasMultipleValues) .Value(this, &FLiveLinkSubjectNameDetailCustomization::GetValue) .OnValueChanged(this, &FLiveLinkSubjectNameDetailCustomization::SetValue) ].IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-74865"></a>

## FLiveLinkSubjectNameDetailCustomization::CustomizeHeader::__anon9c119bbc0102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.cpp, строка 37 · function

```
FLiveLinkSubjectNameDetailCustomization::CustomizeHeader::__anon9c119bbc0102
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — [=]
37 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-74866"></a>

## FLiveLinkSubjectNameDetailCustomization::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.cpp, строка 41 · function

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole FLiveLinkSubjectNameDetailCustomization::GetValue() const
```

AST · строки 41–57

```
43 Объявляет — TArray<const void*> RawData;
44 Вызывает StructPropertyHandle->AccessRawData(RawData)
46 Перебор — for (const void* RawPtr : RawData)
48   Если (RawPtr)
50     Объявляет — FLiveLinkSubjectRepresentation Representation;
51     Записывает в Representation.Subject значение *reinterpret_cast<const FLiveLinkSubjectName *>(RawPtr)
52     Возвращает SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole(Representation)
56 Возвращает SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole()
```

<a id="sym-74867"></a>

## FLiveLinkSubjectNameDetailCustomization::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.cpp, строка 59 · function

```
void FLiveLinkSubjectNameDetailCustomization::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue)
```

AST · строки 59–80

```
61 Если (!StructPropertyHandle->IsValidHandle() || StructPropertyHandle->GetNumOuterObjects() == 0)
63   Завершает вызов без значения
66 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty());
68 Объявляет — TArray<void*> RawData;
69 Вызывает StructPropertyHandle->AccessRawData(RawData)
71 Если (ensure(RawData.Num()))
73   Объявляет — FLiveLinkSubjectName* PreviousValue = reinterpret_cast<FLiveLinkSubjectName*>(RawData[0]);
74   Объявляет — FLiveLinkSubjectName NewSubjectNameValue = NewValue.Subject;
76   Объявляет — FString TextValue;
77   Вызывает StructProperty->Struct->ExportText(TextValue, &NewSubjectNameValue, PreviousValue, nullptr, EPropertyPortFlags::PPF_None, nullptr)
78   Вызывает ensure(StructPropertyHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-74868"></a>

## FLiveLinkSubjectNameDetailCustomization::HasMultipleValues

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.cpp, строка 82 · function

```
bool FLiveLinkSubjectNameDetailCustomization::HasMultipleValues() const
```

AST · строки 82–113

```
84 Объявляет — TArray<const void*> RawData;
85 Вызывает StructPropertyHandle->AccessRawData(RawData)
87 Объявляет — TOptional<FLiveLinkSubjectName> CompareAgainst;
88 Перебор — for (const void* RawPtr : RawData)
90   Если (RawPtr == nullptr)
92     Если (CompareAgainst.IsSet())
94       Возвращает false
97   Иначе
99     Объявляет — FLiveLinkSubjectName ThisValue = *reinterpret_cast<const FLiveLinkSubjectName*>(RawPtr);
101     Если (!CompareAgainst.IsSet())
103       Записывает в CompareAgainst значение ThisValue
105     Иначе
105       Если (!(ThisValue == CompareAgainst.GetValue()))
107         Возвращает true
112 Возвращает false
```

<a id="sym-74869"></a>

## FLiveLinkSubjectNameDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLiveLinkSubjectNameDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0075.md#sym-74863)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-74870"></a>

## FLiveLinkSubjectNameDetailCustomization::CustomizeHeader

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.h, строка 16 · prototype

```
void FLiveLinkSubjectNameDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0075.md#sym-74864)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-74871"></a>

## FLiveLinkSubjectNameDetailCustomization::CustomizeChildren

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.h, строка 17 · function

```
void FLiveLinkSubjectNameDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-74872"></a>

## FLiveLinkSubjectNameDetailCustomization::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.h, строка 20 · prototype

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole FLiveLinkSubjectNameDetailCustomization::GetValue() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74866)

<a id="sym-74873"></a>

## FLiveLinkSubjectNameDetailCustomization::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.h, строка 21 · prototype

```
void FLiveLinkSubjectNameDetailCustomization::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue)
```

[Разбор связанной реализации](symbols-0075.md#sym-74867)

<a id="sym-74874"></a>

## FLiveLinkSubjectNameDetailCustomization::HasMultipleValues

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectNameDetailCustomization.h, строка 22 · prototype

```
bool FLiveLinkSubjectNameDetailCustomization::HasMultipleValues() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74868)

<a id="sym-74875"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.cpp, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FLiveLinkSubjectRepresentationDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FLiveLinkSubjectRepresentationDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FLiveLinkSubjectRepresentationDetailCustomization)
```

<a id="sym-74876"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::CustomizeHeader

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.cpp, строка 19 · function

```
void FLiveLinkSubjectRepresentationDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 19–41

```
21 Записывает в StructPropertyHandle значение InPropertyHandle
22 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
24 Вызывает check(CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty())->Struct == FLiveLinkSubjectRepresentation::StaticStruct())
26 Вызывает HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.f) .MaxDesiredWidth(400.f) [ SNew(SLiveLinkSubjectRepresentationPicker) .ShowRole(true) .Font(CustomizationUtils.GetRegularFont()) .HasMultipleValues(this, &FLiveLinkSubjectRepresentationDetailCustomization::HasMultipleValues) .Value(this, &FLiveLinkSubjectRepresentationDetailCustomization::GetValue) .OnValueChanged(this, &FLiveLinkSubjectRepresentationDetailCustomization::SetValue) ].IsEnabled(MakeAttributeLambda([=] { return !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-74877"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::CustomizeHeader::__anonc968338e0102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.cpp, строка 40 · function

```
FLiveLinkSubjectRepresentationDetailCustomization::CustomizeHeader::__anonc968338e0102
```

Лямбда AST · строки 40–40

```
40 Захват лямбды — [=]
40 Возвращает !InPropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-74878"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::CustomizeChildren

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.cpp, строка 43 · function

```
void FLiveLinkSubjectRepresentationDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 43–57

```
45 Объявляет — TSharedPtr<IPropertyUtilities> PropertyUtils = CustomizationUtils.GetPropertyUtilities();
46 Объявляет — uint32 NumberOfChild;
47 Если (PropertyHandle->GetNumChildren(NumberOfChild) == FPropertyAccess::Success)
49   Цикл — for (uint32 Index = 0; Index < NumberOfChild; ++Index)
51     Объявляет — TSharedRef<IPropertyHandle> ChildPropertyHandle = PropertyHandle->GetChildHandle(Index).ToSharedRef();
52     Вызывает ChildBuilder.AddProperty(ChildPropertyHandle) .ShowPropertyButtons(true) .IsEnabled(MakeAttributeLambda([=] { return !PropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled(); }))
```

<a id="sym-74879"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::CustomizeChildren::__anonc968338e0202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.cpp, строка 54 · function

```
FLiveLinkSubjectRepresentationDetailCustomization::CustomizeChildren::__anonc968338e0202
```

Лямбда AST · строки 54–54

```
54 Захват лямбды — [=]
54 Возвращает !PropertyHandle->IsEditConst() && PropertyUtils->IsPropertyEditingEnabled()
```

<a id="sym-74880"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.cpp, строка 59 · function

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole FLiveLinkSubjectRepresentationDetailCustomization::GetValue() const
```

AST · строки 59–73

```
61 Объявляет — TArray<const void*> RawData;
62 Вызывает StructPropertyHandle->AccessRawData(RawData)
64 Перебор — for (const void* RawPtr : RawData)
66   Если (RawPtr)
68     Возвращает SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole(*reinterpret_cast<const FLiveLinkSubjectRepresentation *>(RawPtr))
72 Возвращает SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole()
```

<a id="sym-74881"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.cpp, строка 75 · function

```
void FLiveLinkSubjectRepresentationDetailCustomization::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue)
```

AST · строки 75–87

```
77 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(StructPropertyHandle->GetProperty());
79 Объявляет — TArray<void*> RawData;
80 Вызывает StructPropertyHandle->AccessRawData(RawData)
81 Объявляет — FLiveLinkSubjectRepresentation* PreviousValue = reinterpret_cast<FLiveLinkSubjectRepresentation*>(RawData[0]);
82 Объявляет — FLiveLinkSubjectRepresentation NewSubRep = NewValue.ToSubjectRepresentation();
84 Объявляет — FString TextValue;
85 Вызывает StructProperty->Struct->ExportText(TextValue, &NewSubRep, PreviousValue, nullptr, EPropertyPortFlags::PPF_None, nullptr)
86 Вызывает ensure(StructPropertyHandle->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::DefaultFlags) == FPropertyAccess::Result::Success)
```

<a id="sym-74882"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::HasMultipleValues

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.cpp, строка 89 · function

```
bool FLiveLinkSubjectRepresentationDetailCustomization::HasMultipleValues() const
```

AST · строки 89–120

```
91 Объявляет — TArray<const void*> RawData;
92 Вызывает StructPropertyHandle->AccessRawData(RawData)
94 Объявляет — TOptional<FLiveLinkSubjectRepresentation> CompareAgainst;
95 Перебор — for (const void* RawPtr : RawData)
97   Если (RawPtr == nullptr)
99     Если (CompareAgainst.IsSet())
101       Возвращает false
104   Иначе
106     Объявляет — FLiveLinkSubjectRepresentation ThisValue = *reinterpret_cast<const FLiveLinkSubjectRepresentation*>(RawPtr);
108     Если (!CompareAgainst.IsSet())
110       Записывает в CompareAgainst значение ThisValue
112     Иначе
112       Если (!(ThisValue == CompareAgainst.GetValue()))
114         Возвращает true
119 Возвращает false
```

<a id="sym-74883"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.h, строка 12 · prototype

```
TSharedRef<IPropertyTypeCustomization> FLiveLinkSubjectRepresentationDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0075.md#sym-74875)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it.
```

<a id="sym-74884"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::CustomizeHeader

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.h, строка 16 · prototype

```
void FLiveLinkSubjectRepresentationDetailCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0075.md#sym-74876)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-74885"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::CustomizeChildren

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.h, строка 17 · prototype

```
void FLiveLinkSubjectRepresentationDetailCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0075.md#sym-74878)

<a id="sym-74886"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.h, строка 20 · prototype

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole FLiveLinkSubjectRepresentationDetailCustomization::GetValue() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74880)

<a id="sym-74887"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.h, строка 21 · prototype

```
void FLiveLinkSubjectRepresentationDetailCustomization::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue)
```

[Разбор связанной реализации](symbols-0075.md#sym-74881)

<a id="sym-74888"></a>

## FLiveLinkSubjectRepresentationDetailCustomization::HasMultipleValues

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkSubjectRepresentationDetailCustomization.h, строка 22 · prototype

```
bool FLiveLinkSubjectRepresentationDetailCustomization::HasMultipleValues() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74882)

<a id="sym-74889"></a>

## FLiveLinkInterpolationTest::RunTest

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkTest.cpp, строка 14 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FLiveLinkInterpolationTest,"System.Engine.Animation.LiveLink.Interpolation",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FLiveLinkInterpolationTest::RunTest(const FString & Parameters)
```

AST · строки 14–144

```
16 Объявляет — const int32 IntA = 1;
17 Объявляет — const int32 IntB = 4;
18 Объявляет — const int32 IntR = 2;
19 Объявляет — const float FloatA = 2.f;
20 Объявляет — const float FloatB = 8.f;
21 Объявляет — const float FloatR = 4.f;
22 Объявляет — const FVector VectorA = FVector(11, 21, 31);
23 Объявляет — const FVector VectorB = FVector(14, 24, 34);
24 Объявляет — const FVector VectorR = FVector(12, 22, 32);
26 Объявляет — FLiveLinkInnerTestInternal InternalA;
27 Объявляет — FLiveLinkInnerTestInternal InternalB;
29 Записывает в InternalA.InnerSingleFloat значение FloatA * -1.f
30 Записывает в InternalB.InnerSingleFloat значение FloatB * -1.f
31 Записывает в InternalA.InnerSingleInt значение IntA * -1.f
32 Записывает в InternalB.InnerSingleInt значение IntB * -1.f
33 Записывает в InternalA.InnerVectorDim[0] значение VectorA * -1.f
34 Записывает в InternalB.InnerVectorDim[0] значение VectorB * -1.f
35 Записывает в InternalA.InnerVectorDim[1] значение VectorA * -1.f - 100.f
36 Записывает в InternalB.InnerVectorDim[1] значение VectorB * -1.f - 100.f
37 Записывает в InternalA.InnerFloatDim[0] значение FloatA * -1.f
38 Записывает в InternalB.InnerFloatDim[0] значение FloatB * -1.f
39 Записывает в InternalA.InnerFloatDim[1] значение FloatA * -1.f - 100.f
40 Записывает в InternalB.InnerFloatDim[1] значение FloatB * -1.f - 100.f
41 Записывает в InternalA.InnerIntDim[0] значение IntA * -1.f
42 Записывает в InternalB.InnerIntDim[0] значение IntB * -1.f
43 Записывает в InternalA.InnerIntDim[1] значение IntA * -1.f - 100
44 Записывает в InternalB.InnerIntDim[1] значение IntB * -1.f - 100
45 Вызывает InternalA.InnerIntArray.Add(IntA * -1.f)
46 Вызывает InternalB.InnerIntArray.Add(IntB * -1.f)
47 Вызывает InternalA.InnerIntArray.Add(IntA * -1.f - 100)
48 Вызывает InternalB.InnerIntArray.Add(IntB * -1.f - 100)
50 Объявляет — FLiveLinkFrameDataStruct FrameDataStructA(FLiveLinkTestFrameDataInternal::StaticStruct());
51 Объявляет — FLiveLinkFrameDataStruct FrameDataStructB(FLiveLinkTestFrameDataInternal::StaticStruct());
52 Объявляет — FLiveLinkTestFrameDataInternal& FrameA = *FrameDataStructA.Cast<FLiveLinkTestFrameDataInternal>();
53 Объявляет — FLiveLinkTestFrameDataInternal& FrameB = *FrameDataStructB.Cast<FLiveLinkTestFrameDataInternal>();
55 Вызывает FrameA.PropertyValues.Add(FloatA)
56 Вызывает FrameB.PropertyValues.Add(FloatB)
57 Вызывает FrameA.PropertyValues.Add(FloatA +100.f)
58 Вызывает FrameB.PropertyValues.Add(FloatB +100.f)
59 Вызывает FrameA.MetaData.StringMetaData.Add("StringKeyA", "StringValueA")
60 Вызывает FrameB.MetaData.StringMetaData.Add("StringKeyB", "StringValueB")
61 Записывает в FrameA.MetaData.SceneTime.Rate значение FFrameRate(24, 1)
62 Записывает в FrameB.MetaData.SceneTime.Rate значение FFrameRate(24, 1)
63 Записывает в FrameA.MetaData.SceneTime.Time.FrameNumber значение IntA
64 Записывает в FrameB.MetaData.SceneTime.Time.FrameNumber значение IntB
65 Записывает в FrameA.WorldTime значение FLiveLinkWorldTime(1000.0, 0.0)
66 Записывает в FrameB.WorldTime значение FLiveLinkWorldTime(4000.0, 0.0)
68 Записывает в FrameA.NotInterpolated значение IntA
69 Записывает в FrameB.NotInterpolated значение IntB
70 Записывает в FrameA.SingleVector значение VectorA
71 Записывает в FrameB.SingleVector значение VectorB
72 Записывает в FrameA.SingleStruct значение InternalA
73 Записывает в FrameB.SingleStruct значение InternalB
74 Записывает в FrameA.SingleFloat значение FloatA
75 Записывает в FrameB.SingleFloat значение FloatB
76 Записывает в FrameA.SingleInt значение IntA
77 Записывает в FrameB.SingleInt значение IntB
78 Вызывает FrameA.VectorArray.Add(VectorA)
79 Вызывает FrameB.VectorArray.Add(VectorB)
80 Вызывает FrameA.VectorArray.Add(VectorA + 100.f)
81 Вызывает FrameB.VectorArray.Add(VectorB + 100.f)
82 Вызывает FrameA.StructArray.Add(InternalA)
83 Вызывает FrameB.StructArray.Add(InternalB)
84 Вызывает FrameA.FloatArray.Add(FloatA)
85 Вызывает FrameB.FloatArray.Add(FloatB)
86 Вызывает FrameA.FloatArray.Add(FloatA + 100.f)
87 Вызывает FrameB.FloatArray.Add(FloatB + 100.f)
88 Вызывает FrameA.IntArray.Add(IntA)
89 Вызывает FrameB.IntArray.Add(IntB)
90 Вызывает FrameA.IntArray.Add(IntA + 100)
91 Вызывает FrameB.IntArray.Add(IntB + 100)
93 Объявляет — ULiveLinkBasicFrameInterpolationProcessor* Interpolator = NewObject<ULiveLinkBasicFrameInterpolationProcessor>();
94 Записывает в Interpolator->bInterpolatePropertyValues значение true
96 Объявляет — ULiveLinkFrameInterpolationProcessor::FWorkerSharedPtr Worker = Interpolator->FetchWorker();
97 Объявляет — TSharedPtr<ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker, ESPMode::ThreadSafe> BasicWorker = StaticCastSharedPtr<ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker>(Worker);
99 Объявляет — FLiveLinkFrameDataStruct FrameDataStructR(FLiveLinkTestFrameDataInternal::StaticStruct());
100 Объявляет — double BlendFactor = BasicWorker->GetBlendFactor(2000.0, FrameDataStructA, FrameDataStructB);
101 Объявляет — ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FGenericInterpolateOptions InterpolationOptions;
102 Вызывает BasicWorker->GenericInterpolate(BlendFactor, InterpolationOptions, FrameDataStructA, FrameDataStructB, FrameDataStructR)
103 Объявляет — const FLiveLinkTestFrameDataInternal& FrameR = *FrameDataStructR.Cast<FLiveLinkTestFrameDataInternal>();
105 Объявляет — auto TestStruct = [=, this](const FLiveLinkInnerTestInternal& FrameR, int32 OuterIndex) { TestEqual(TEXT("InnerSingleFloat"), FrameR.InnerSingleFloat, FloatR * -1.f - 100 * OuterIndex); TestEqual(TEXT("InnerSingleInt"), FrameR.InnerSingleInt, IntR * -1 - 100 * OuterIndex); for (int32 Index = 0; Index < 2; ++Index) { TestEqual(TEXT("InnerVectorDim"), FrameR.InnerVectorDim[Index], VectorR * -1.f - 100 * Index); TestEqual(TEXT("InnerFloatDim"), FrameR.InnerFloatDim[Index], FloatR * -1.f - 100 * Index); TestEqual(TEXT("InnerIntDim"), FrameR.InnerIntDim[Index], IntR * -1 - 100 * Index); TestEqual(TEXT("InnerIntArray"), FrameR.InnerIntArray[Index], IntR * -1 - 100 * Index); } };
119 Вызывает TestEqual(TEXT("PropertyValues.Num"), FrameR.PropertyValues.Num(), 2)
120 Цикл — for (int32 Index = 0; Index < 2; ++Index)
122   Вызывает TestEqual(TEXT("PropertyValues.At"), FrameR.PropertyValues[Index], FloatR + 100*Index)
127 Вызывает TestEqual(TEXT("WorldTime"), FrameR.WorldTime.GetOffsettedTime(), 2000.0)
129 Вызывает TestEqual(TEXT("NotInterpolated"), FrameR.NotInterpolated, FrameA.NotInterpolated)
130 Вызывает TestEqual(TEXT("SingleVector"), FrameR.SingleVector, VectorR)
131 Вызывает TestStruct(FrameR.SingleStruct, 0)
132 Вызывает TestEqual(TEXT("SingleFloat"), FrameR.SingleFloat, FloatR)
133 Вызывает TestEqual(TEXT("SingleInt"), FrameR.SingleInt, IntR)
135 Вызывает TestStruct(FrameR.StructArray[0], 0)
136 Цикл — for(int32 Index = 0; Index < 2; ++Index)
138   Вызывает TestEqual(TEXT("VectorArray"), FrameR.VectorArray[Index], VectorR + 100 * Index)
139   Вызывает TestEqual(TEXT("FloatArray"), FrameR.FloatArray[Index], FloatR + 100 * Index)
140   Вызывает TestEqual(TEXT("IntArray"), FrameR.IntArray[Index], IntR + 100 * Index)
143 Возвращает true
```

<a id="sym-74890"></a>

## FLiveLinkInterpolationTest::RunTest::__anonc178c53f0102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkTest.cpp, строка 106 · function

```
FLiveLinkInterpolationTest::RunTest::__anonc178c53f0102(const FLiveLinkInnerTestInternal& FrameR, int32 OuterIndex)
```

Лямбда AST · строки 106–117

```
105 Захват лямбды — [=, this]
107 Вызывает TestEqual(TEXT("InnerSingleFloat"), FrameR.InnerSingleFloat, FloatR * -1.f - 100 * OuterIndex)
108 Вызывает TestEqual(TEXT("InnerSingleInt"), FrameR.InnerSingleInt, IntR * -1 - 100 * OuterIndex)
110 Цикл — for (int32 Index = 0; Index < 2; ++Index)
112   Вызывает TestEqual(TEXT("InnerVectorDim"), FrameR.InnerVectorDim[Index], VectorR * -1.f - 100 * Index)
113   Вызывает TestEqual(TEXT("InnerFloatDim"), FrameR.InnerFloatDim[Index], FloatR * -1.f - 100 * Index)
114   Вызывает TestEqual(TEXT("InnerIntDim"), FrameR.InnerIntDim[Index], IntR * -1 - 100 * Index)
115   Вызывает TestEqual(TEXT("InnerIntArray"), FrameR.InnerIntArray[Index], IntR * -1 - 100 * Index)
```

<a id="sym-74891"></a>

## FLiveLinkVirtualSubjectDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 21 · function

```
void FLiveLinkVirtualSubjectDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 21–133

```
23 Записывает в MyDetailsBuilder значение &DetailBuilder
25 Перебор — for (const TWeakObjectPtr<UObject>& SelectedObject : MyDetailsBuilder->GetSelectedObjects())
27   Если (ULiveLinkVirtualSubject* Selection = Cast<ULiveLinkVirtualSubject>(SelectedObject.Get()))
29     Записывает в SubjectPtr значение Selection
30     Выходит из ближайшего цикла или switch — break;
34 Объявляет — ULiveLinkVirtualSubject* Subject = SubjectPtr.Get();
35 Если (Subject == nullptr)
37   Завершает вызов без значения
40 Записывает в Client значение Subject->GetClient()
42 Записывает в SubjectsPropertyHandle значение DetailBuilder.GetProperty(TEXT("Subjects"))
45 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(SubjectsPropertyHandle->GetProperty());
46 Вызывает check(ArrayProperty)
47 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(ArrayProperty->Inner);
48 Вызывает check(StructProperty)
49 Вызывает check(StructProperty->Struct == FLiveLinkSubjectName::StaticStruct())
52 Вызывает DetailBuilder.HideProperty(SubjectsPropertyHandle)
54 Вызывает UpdateSubjectList()
55 Вызывает UpdateSelectedSubjects()
57 Объявляет — TSharedRef<SComboButton> ComboButton = SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SubjectsPickerButtonLabel", "Subjects...")) ] .OnGetMenuContent(this, &FLiveLinkVirtualSubjectDetailCustomization::OnGetVirtualSubjectsMenu);
66 Объявляет — IDetailCategoryBuilder& SubjectPropertyGroup = DetailBuilder.EditCategory(*SubjectsPropertyHandle->GetMetaData(TEXT("Category")));
68 Операция — SubjectPropertyGroup.AddCustomRow(LOCTEXT("SelectedSubjectsLabel", "Selected Subjects")) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SelectedSubjectsLabel", "Selected Subjects")) ] .ValueContent() [ SAssignNew(SelectedSubjectsListView, SListView<FSubjectEntryPtr>) .ListItemsSource(&SelectedSubjectsListItems) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSelectedSubjectItem) ]
83 Операция — SubjectPropertyGroup.AddCustomRow(LOCTEXT("SubjectsTitleLabel", "Subjects")) .ValueContent() [ ComboButton ]
89 Объявляет — TSharedRef<IPropertyHandle> SyncSubjectProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ULiveLinkVirtualSubject, SyncSubject));
90 Объявляет — IDetailCategoryBuilder& SyncSubjectPropertyGroup = DetailBuilder.EditCategory(*SyncSubjectProperty->GetMetaData(TEXT("Category")));
92 Вызывает DetailBuilder.HideProperty(SyncSubjectProperty)
94 Объявляет — FIsResetToDefaultVisible IsResetToDefaultVisible = FIsResetToDefaultVisible::CreateLambda( [](TSharedPtr<IPropertyHandle> PropertyHandle) { FName Value; PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSubjectName, Name))->GetValue(Value); return Value != NAME_None; });
102 Объявляет — FResetToDefaultHandler ResetToDefaultHandler = FResetToDefaultHandler::CreateLambda( [](TSharedPtr<IPropertyHandle> PropertyHandle) { PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSubjectName, Name))->SetValue(NAME_None); });
108 Объявляет — const FResetToDefaultOverride Override = FResetToDefaultOverride::Create(IsResetToDefaultVisible, ResetToDefaultHandler);
110 Объявляет — const FText ToolTipText = LOCTEXT("SyncSubjectToolTipText", "Sync subject will be used to decide when to send this Virtual Subject's data. For smoothest result, choose the subject with the highest rate of update.");
112 Вызывает SyncSubjectPropertyGroup.AddCustomRow(LOCTEXT("SyncSubjectLabel", "Sync Subject")) .PropertyHandleList({ SyncSubjectProperty }) .NameContent() [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(LOCTEXT("SyncSubjectLabel", "Sync Subject")) .ToolTipText(ToolTipText) ] .ValueContent() [ SAssignNew(SyncSubjectWidget, SLiveLinkSubjectRepresentationPicker) .ShowRole(false) .Font(IDetailLayoutBuilder::GetDetailFont()) .HasMultipleValues(false) .OnGetSubjects(this, &FLiveLinkVirtualSubjectDetailCustomization::OnGetSubjects) .Value(this, &FLiveLinkVirtualSubjectDetailCustomization::GetSyncSubject) .OnValueChanged(this, &FLiveLinkVirtualSubjectDetailCustomization::SetSyncSubject) .ToolTipText(ToolTipText) ] .OverrideResetToDefault(Override)
```

<a id="sym-74892"></a>

## FLiveLinkVirtualSubjectDetailCustomization::CustomizeDetails::__anonf1530aa20102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 96 · function

```
FLiveLinkVirtualSubjectDetailCustomization::CustomizeDetails::__anonf1530aa20102(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Лямбда AST · строки 96–100

```
95 Захват лямбды — []
97 Объявляет — FName Value;
98 Вызывает PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSubjectName, Name))->GetValue(Value)
99 Возвращает Value != NAME_None
```

<a id="sym-74893"></a>

## FLiveLinkVirtualSubjectDetailCustomization::CustomizeDetails::__anonf1530aa20202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 104 · function

```
FLiveLinkVirtualSubjectDetailCustomization::CustomizeDetails::__anonf1530aa20202(TSharedPtr<IPropertyHandle> PropertyHandle)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — []
105 Вызывает PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FLiveLinkSubjectName, Name))->SetValue(NAME_None)
```

<a id="sym-74894"></a>

## GetArrayPropertyIndex

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 135 · function

```
int32 GetArrayPropertyIndex(TSharedPtr<IPropertyHandleArray> ArrayProperty,FName ItemToSearchFor,uint32 NumItems)
```

AST · строки 135–148

```
137 Цикл — for (uint32 Index = 0; Index < NumItems; ++Index)
139   Объявляет — TArray<void*> RawData;
140   Вызывает ArrayProperty->GetElement(Index)->AccessRawData(RawData)
141   Объявляет — FLiveLinkSubjectName* SubjectNamePtr = reinterpret_cast<FLiveLinkSubjectName*>(RawData[0]);
142   Если (SubjectNamePtr && SubjectNamePtr->Name == ItemToSearchFor)
144     Возвращает Index
147 Возвращает INDEX_NONE
```

<a id="sym-74895"></a>

## FLiveLinkVirtualSubjectDetailCustomization::IsEntrySelected

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 150 · function

```
bool FLiveLinkVirtualSubjectDetailCustomization::IsEntrySelected(FSubjectEntryPtr EntryPtr)
```

AST · строки 150–159

```
152 Объявляет — const TSharedPtr<IPropertyHandleArray> SubjectsArrayPropertyHandle = SubjectsPropertyHandle->AsArray();
153 Объявляет — uint32 NumItems;
154 Вызывает SubjectsArrayPropertyHandle->GetNumElements(NumItems)
156 Объявляет — int32 SubjectIndex = GetArrayPropertyIndex(SubjectsArrayPropertyHandle, *EntryPtr, NumItems);
158 Возвращает SubjectIndex != INDEX_NONE
```

<a id="sym-74896"></a>

## FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSelectedSubjectItem

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 161 · function

```
TSharedRef<ITableRow> FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSelectedSubjectItem(FSubjectEntryPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 161–179

```
163 Объявляет — FSlateFontInfo Font = IDetailLayoutBuilder::GetDetailFont();
164 Обновляет Font.Size операцией -= с 0.5
166 Возвращает SNew(STableRow<FSubjectEntryPtr>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4.0, 0.0) [ SNew(STextBlock) .Text(FText::FromName(*InItem)) .Font(Font) .ColorAndOpacity(this, &FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemColor, InItem) .ToolTipText(this, &FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemToolTip, InItem) ] ]
```

<a id="sym-74897"></a>

## FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSubjectItem

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 181 · function

```
TSharedRef<ITableRow> FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSubjectItem(FSubjectEntryPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 181–257

```
183 Объявляет — FLiveLinkVirtualSubjectDetailCustomization* CaptureThis = this;
185 Возвращает SNew(STableRow<FSubjectEntryPtr>, OwnerTable) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SCheckBox) .IsChecked_Lambda([CaptureThis, InItem]() { return CaptureThis->IsEntrySelected(InItem) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([CaptureThis, InItem](const ECheckBoxState NewState) { const TSharedPtr<IPropertyHandleArray> SubjectsArrayPropertyHandle = CaptureThis->SubjectsPropertyHandle->AsArray(); uint32 NumItems; SubjectsArrayPropertyHandle->GetNumElements(NumItems); if (NewState == ECheckBoxState::Checked) { FFormatNamedArguments Arguments; Arguments.Add(TEXT("SubjectName"), FText::FromName(*InItem)); FScopedTransaction Transaction(FText::Format(LOCTEXT("AddSourceToVirtualSubject", "Add {SubjectName} to virtual subject"), Arguments)); FString TextValue; FLiveLinkSubjectName NewSubjectName = *InItem; FLiveLinkSubjectName::StaticStruct()->ExportText(TextValue, &NewSubjectName, &NewSubjectName, nullptr, EPropertyPortFlags::PPF_None, nullptr); FPropertyAccess::Result Result = SubjectsArrayPropertyHandle->AddItem(); check(Result == FPropertyAccess::Success); Result = SubjectsArrayPropertyHandle->GetElement(NumItems)->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::NotTransactable); check(Result == FPropertyAccess::Success); // Sync subject handling if (TStrongObjectPtr<ULiveLinkVirtualSubject> VSubject = CaptureThis->SubjectPtr.Pin()) { // Automatically set a sync subject if none has been selected. if (VSubject->SyncSubject == FLiveLinkSubjectName()) { VSubject->SyncSubject = NewSubjectName; } } } else { int32 RemoveIndex = GetArrayPropertyIndex(SubjectsArrayPropertyHandle, *InItem, NumItems); if (RemoveIndex != INDEX_NONE) { SubjectsArrayPropertyHandle->DeleteItem(RemoveIndex); } if (TStrongObjectPtr<ULiveLinkVirtualSubject> VSubject = CaptureThis->SubjectPtr.Pin()) { // Clear out the sync subject if we disable it. if (VSubject->SyncSubject == *InItem) { VSubject->SyncSubject = FLiveLinkSubjectName(); } } } CaptureThis->UpdateSelectedSubjects(); }) ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(STextBlock) .Text(FText::FromName(*InItem)) .ColorAndOpacity(this, &FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemColor, InItem) .ToolTipText(this, &FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemToolTip, InItem) ] ]
```

<a id="sym-74898"></a>

## FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSubjectItem::__anonf1530aa20302

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 193 · function

```
FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSubjectItem::__anonf1530aa20302()
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [CaptureThis, InItem]
194 Возвращает CaptureThis->IsEntrySelected(InItem) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-74899"></a>

## FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSubjectItem::__anonf1530aa20402

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 197 · function

```
FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSubjectItem::__anonf1530aa20402(const ECheckBoxState NewState)
```

Лямбда AST · строки 197–246

```
196 Захват лямбды — [CaptureThis, InItem]
198 Объявляет — const TSharedPtr<IPropertyHandleArray> SubjectsArrayPropertyHandle = CaptureThis->SubjectsPropertyHandle->AsArray();
199 Объявляет — uint32 NumItems;
200 Вызывает SubjectsArrayPropertyHandle->GetNumElements(NumItems)
202 Если (NewState == ECheckBoxState::Checked)
204   Объявляет — FFormatNamedArguments Arguments;
205   Вызывает Arguments.Add(TEXT("SubjectName"), FText::FromName(*InItem))
206   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("AddSourceToVirtualSubject", "Add {SubjectName} to virtual subject"), Arguments));
208   Объявляет — FString TextValue;
209   Объявляет — FLiveLinkSubjectName NewSubjectName = *InItem;
210   Вызывает FLiveLinkSubjectName::StaticStruct()->ExportText(TextValue, &NewSubjectName, &NewSubjectName, nullptr, EPropertyPortFlags::PPF_None, nullptr)
212   Объявляет — FPropertyAccess::Result Result = SubjectsArrayPropertyHandle->AddItem();
213   Вызывает check(Result == FPropertyAccess::Success)
214   Записывает в Result значение SubjectsArrayPropertyHandle->GetElement(NumItems)->SetValueFromFormattedString(TextValue, EPropertyValueSetFlags::NotTransactable)
215   Вызывает check(Result == FPropertyAccess::Success)
218   Если (TStrongObjectPtr<ULiveLinkVirtualSubject> VSubject = CaptureThis->SubjectPtr.Pin())
221     Если (VSubject->SyncSubject == FLiveLinkSubjectName())
223       Записывает в VSubject->SyncSubject значение NewSubjectName
227 Иначе
229   Объявляет — int32 RemoveIndex = GetArrayPropertyIndex(SubjectsArrayPropertyHandle, *InItem, NumItems);
230   Если (RemoveIndex != INDEX_NONE)
232     Вызывает SubjectsArrayPropertyHandle->DeleteItem(RemoveIndex)
235   Если (TStrongObjectPtr<ULiveLinkVirtualSubject> VSubject = CaptureThis->SubjectPtr.Pin())
238     Если (VSubject->SyncSubject == *InItem)
240       Записывает в VSubject->SyncSubject значение FLiveLinkSubjectName()
245 Вызывает CaptureThis->UpdateSelectedSubjects()
```

<a id="sym-74900"></a>

## FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemColor

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 259 · function

```
FSlateColor FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemColor(FSubjectEntryPtr InItem) const
```

AST · строки 259–275

```
261 Объявляет — FSlateColor Result = FSlateColor::UseForeground();
263 Если (ULiveLinkVirtualSubject* Subject = SubjectPtr.Get())
265   Объявляет — const FName ThisItem = *InItem.Get();
267   Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys = Client->GetSubjects(/*bIncludeDisabledSubject*/ false, /*bIncludeVirtualSubject*/ false);
268   Если (!SubjectKeys.ContainsByPredicate([ThisItem](const FLiveLinkSubjectKey& Other) { return Other.SubjectName.Name == ThisItem; }))
270     Записывает в Result значение FLinearColor::Red
274 Возвращает Result
```

<a id="sym-74901"></a>

## FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemColor::__anonf1530aa20502

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 268 · function

```
FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemColor::__anonf1530aa20502(const FLiveLinkSubjectKey& Other)
```

Лямбда AST · строки 268–268

```
268 Захват лямбды — [ThisItem]
268 Возвращает Other.SubjectName.Name == ThisItem
```

<a id="sym-74902"></a>

## FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemToolTip

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 277 · function

```
FText FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemToolTip(FSubjectEntryPtr InItem) const
```

AST · строки 277–292

```
279 Объявляет — FText Result;
281 Если (ULiveLinkVirtualSubject* Subject = SubjectPtr.Get())
283   Объявляет — const FName ThisItem = *InItem.Get();
284   Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys = Client->GetSubjects(/*bIncludeDisabledSubject*/ false, /*bIncludeVirtualSubject*/ false);
285   Если (!SubjectKeys.ContainsByPredicate([ThisItem](const FLiveLinkSubjectKey& Other) { return Other.SubjectName.Name == ThisItem; }))
287     Записывает в Result значение LOCTEXT("LinkedSubjectToolTip", "This subject was not found in the list of available LiveLink subjects. VirtualSubject might not work properly.")
291 Возвращает Result
```

<a id="sym-74903"></a>

## FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemToolTip::__anonf1530aa20602

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 285 · function

```
FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemToolTip::__anonf1530aa20602(const FLiveLinkSubjectKey& Other)
```

Лямбда AST · строки 285–285

```
285 Захват лямбды — [ThisItem]
285 Возвращает Other.SubjectName.Name == ThisItem
```

<a id="sym-74904"></a>

## FLiveLinkVirtualSubjectDetailCustomization::UpdateSubjectList

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 294 · function

```
void FLiveLinkVirtualSubjectDetailCustomization::UpdateSubjectList()
```

AST · строки 294–322

```
296 Вызывает SubjectsListItems.Reset()
298 Если (Client)
300   Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys = Client->GetSubjects(/*bIncludeDisabledSubject*/ false, /*bIncludeVirtualSubject*/ false);
301   Перебор — for (const FLiveLinkSubjectKey& SubjectKey : SubjectKeys)
303     Объявляет — TSubclassOf<ULiveLinkRole> LiveLinkRole = Client->GetSubjectRole_AnyThread(SubjectKey);
304     Если (LiveLinkRole && (LiveLinkRole->IsChildOf(ULiveLinkAnimationRole::StaticClass()) || LiveLinkRole->IsChildOf(ULiveLinkBasicRole::StaticClass())))
306       Вызывает SubjectsListItems.AddUnique(MakeShared<FName>(SubjectKey.SubjectName.Name))
311 Если (ULiveLinkVirtualSubject* Subject = SubjectPtr.Get())
314   Перебор — for (const FLiveLinkSubjectName& SelectedSubject : Subject->GetSubjects())
316     Если (!SubjectsListItems.ContainsByPredicate([SelectedSubject](const FSubjectEntryPtr& Other) { return *Other == SelectedSubject.Name; }))
318       Вызывает SubjectsListItems.AddUnique(MakeShared<FName>(SelectedSubject.Name))
```

<a id="sym-74905"></a>

## FLiveLinkVirtualSubjectDetailCustomization::UpdateSubjectList::__anonf1530aa20702

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 316 · function

```
FLiveLinkVirtualSubjectDetailCustomization::UpdateSubjectList::__anonf1530aa20702(const FSubjectEntryPtr& Other)
```

Лямбда AST · строки 316–316

```
316 Захват лямбды — [SelectedSubject]
316 Возвращает *Other == SelectedSubject.Name
```

<a id="sym-74906"></a>

## FLiveLinkVirtualSubjectDetailCustomization::OnGetVirtualSubjectsMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 324 · function

```
TSharedRef<SWidget> FLiveLinkVirtualSubjectDetailCustomization::OnGetVirtualSubjectsMenu()
```

AST · строки 324–332

```
326 Вызывает UpdateSubjectList()
327 Вызывает UpdateSelectedSubjects()
329 Возвращает SNew(SListView<FSubjectEntryPtr>) .ListItemsSource(&SubjectsListItems) .OnGenerateRow(this, &FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSubjectItem)
```

<a id="sym-74907"></a>

## FLiveLinkVirtualSubjectDetailCustomization::UpdateSelectedSubjects

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 334 · function

```
void FLiveLinkVirtualSubjectDetailCustomization::UpdateSelectedSubjects()
```

AST · строки 334–357

```
336 Вызывает SelectedSubjectsListItems.Reset()
337 Перебор — for (FSubjectEntryPtr EntryPtr : SubjectsListItems)
339   Если (IsEntrySelected(EntryPtr))
341     Вызывает SelectedSubjectsListItems.Add(EntryPtr)
345 Если (TStrongObjectPtr<ULiveLinkVirtualSubject> VSubject = SubjectPtr.Pin())
347   Если (!VSubject->GetSubjects().Contains(VSubject->SyncSubject))
349     Записывает в VSubject->SyncSubject значение FLiveLinkSubjectName()
353 Если (SelectedSubjectsListView)
355   Вызывает SelectedSubjectsListView->RequestListRefresh()
```

<a id="sym-74908"></a>

## FLiveLinkVirtualSubjectDetailCustomization::OnGetSubjects

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 359 · function

```
void FLiveLinkVirtualSubjectDetailCustomization::OnGetSubjects(TArray<FLiveLinkSubjectKey> & OutSubjectsList) const
```

AST · строки 359–367

```
361 Если (TStrongObjectPtr<ULiveLinkVirtualSubject> VSubject = SubjectPtr.Pin())
363   Объявляет — const TArray<FLiveLinkSubjectName>& Subjects = VSubject->GetSubjects();
364   Вызывает OutSubjectsList.Reset(Subjects.Num())
365   Вызывает Algo::Transform(Subjects, OutSubjectsList, [](FLiveLinkSubjectName Name) { return FLiveLinkSubjectKey{ FGuid(), Name }; })
```

<a id="sym-74909"></a>

## FLiveLinkVirtualSubjectDetailCustomization::OnGetSubjects::__anonf1530aa20802

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 365 · function

```
FLiveLinkVirtualSubjectDetailCustomization::OnGetSubjects::__anonf1530aa20802(FLiveLinkSubjectName Name)
```

Лямбда AST · строки 365–365

```
365 Захват лямбды — []
365 Возвращает FLiveLinkSubjectKey{ FGuid(), Name }
```

<a id="sym-74910"></a>

## FLiveLinkVirtualSubjectDetailCustomization::GetSyncSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 369 · function

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole FLiveLinkVirtualSubjectDetailCustomization::GetSyncSubject() const
```

AST · строки 369–378

```
371 Объявляет — SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole Role;
372 Если (TStrongObjectPtr<ULiveLinkVirtualSubject> VSubject = SubjectPtr.Pin())
374   Записывает в Role.Subject значение VSubject->SyncSubject
377 Возвращает Role
```

<a id="sym-74911"></a>

## FLiveLinkVirtualSubjectDetailCustomization::SetSyncSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.cpp, строка 380 · function

```
void FLiveLinkVirtualSubjectDetailCustomization::SetSyncSubject(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole Role)
```

AST · строки 380–387

```
382 Если (TStrongObjectPtr<ULiveLinkVirtualSubject> VSubject = SubjectPtr.Pin())
384   Вызывает VSubject->Modify()
385   Записывает в VSubject->SyncSubject значение Role.Subject
```

<a id="sym-74912"></a>

## FLiveLinkVirtualSubjectDetailCustomization::MakeInstance

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 29 · function

```
TSharedRef<IDetailCustomization> FLiveLinkVirtualSubjectDetailCustomization::MakeInstance()
```

AST · строки 29–32

```
31 Возвращает MakeShared<FLiveLinkVirtualSubjectDetailCustomization>()
```

<a id="sym-74913"></a>

## FLiveLinkVirtualSubjectDetailCustomization::CustomizeDetails

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 35 · prototype

```
void FLiveLinkVirtualSubjectDetailCustomization::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0075.md#sym-74891)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-74914"></a>

## FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSelectedSubjectItem

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 40 · prototype

```
TSharedRef<ITableRow> FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSelectedSubjectItem(FSubjectEntryPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0075.md#sym-74896)

Комментарий исходника

```
Generates a row for a selected subject.
```

<a id="sym-74915"></a>

## FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSubjectItem

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 43 · prototype

```
TSharedRef<ITableRow> FLiveLinkVirtualSubjectDetailCustomization::OnGenerateWidgetForSubjectItem(FSubjectEntryPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0075.md#sym-74897)

Комментарий исходника

```
Creates subject tree entry widget
```

<a id="sym-74916"></a>

## FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemColor

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 46 · prototype

```
FSlateColor FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemColor(FSubjectEntryPtr InItem) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74900)

Комментарий исходника

```
If Item doesn't exist in Client subject's list, mark it as red
```

<a id="sym-74917"></a>

## FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemToolTip

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 48 · prototype

```
FText FLiveLinkVirtualSubjectDetailCustomization::HandleSubjectItemToolTip(FSubjectEntryPtr InItem) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74902)

<a id="sym-74918"></a>

## FLiveLinkVirtualSubjectDetailCustomization::OnGetVirtualSubjectsMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 51 · prototype

```
TSharedRef<SWidget> FLiveLinkVirtualSubjectDetailCustomization::OnGetVirtualSubjectsMenu()
```

[Разбор связанной реализации](symbols-0075.md#sym-74906)

Комментарий исходника

```
Generate the combo box menu to display subjects to pick.
```

<a id="sym-74919"></a>

## FLiveLinkVirtualSubjectDetailCustomization::IsEntrySelected

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 54 · prototype

```
bool FLiveLinkVirtualSubjectDetailCustomization::IsEntrySelected(FSubjectEntryPtr EntryPtr)
```

[Разбор связанной реализации](symbols-0075.md#sym-74895)

Комментарий исходника

```
Returns whether an entry is currently selected.
```

<a id="sym-74920"></a>

## FLiveLinkVirtualSubjectDetailCustomization::UpdateSubjectList

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 57 · prototype

```
void FLiveLinkVirtualSubjectDetailCustomization::UpdateSubjectList()
```

[Разбор связанной реализации](symbols-0075.md#sym-74904)

Комментарий исходника

```
Update the list of LiveLink subjects.
```

<a id="sym-74921"></a>

## FLiveLinkVirtualSubjectDetailCustomization::UpdateSelectedSubjects

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 60 · prototype

```
void FLiveLinkVirtualSubjectDetailCustomization::UpdateSelectedSubjects()
```

[Разбор связанной реализации](symbols-0075.md#sym-74907)

Комментарий исходника

```
Update the list of selected subjects displayed above the subject picker.
```

<a id="sym-74922"></a>

## FLiveLinkVirtualSubjectDetailCustomization::OnGetSubjects

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 63 · prototype

```
void FLiveLinkVirtualSubjectDetailCustomization::OnGetSubjects(TArray<FLiveLinkSubjectKey> & OutSubjectsList) const
```

[Разбор связанной реализации](symbols-0075.md#sym-74908)

Комментарий исходника

```
Returns the list of subjects that constitute the virtual subject.
```

<a id="sym-74923"></a>

## FLiveLinkVirtualSubjectDetailCustomization::GetSyncSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 66 · prototype

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole FLiveLinkVirtualSubjectDetailCustomization::GetSyncSubject() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74910)

Комментарий исходника

```
Returns the subject that synchronizes the virtual subject.
```

<a id="sym-74924"></a>

## FLiveLinkVirtualSubjectDetailCustomization::SetSyncSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/LiveLinkVirtualSubjectDetailCustomization.h, строка 69 · prototype

```
void FLiveLinkVirtualSubjectDetailCustomization::SetSyncSubject(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole Role)
```

[Разбор связанной реализации](symbols-0075.md#sym-74911)

Комментарий исходника

```
Sets the SyncSubject property on the virtual subject,
```

<a id="sym-74925"></a>

## SLiveLinkBoneTreeMenu::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 24 · function

```
void SLiveLinkBoneTreeMenu::Construct(const FArguments & InArgs,TOptional<FLiveLinkSkeletonStaticData> InSkeletonStaticData)
```

AST · строки 24–86

```
26 Записывает в OnSelectionChangedDelegate значение InArgs._OnBoneSelectionChanged
28 Если (InSkeletonStaticData)
30   Записывает в SkeletonStaticData значение MoveTemp(*InSkeletonStaticData)
33 Объявляет — FText TitleToUse = !InArgs._Title.IsEmpty() ? InArgs._Title : LOCTEXT("BonePickerTitle", "Select...");
35 Вызывает SAssignNew(TreeView, STreeView<TSharedPtr<FBoneNameInfo>>) .TreeItemsSource(&SkeletonTreeInfo) .OnGenerateRow(this, &SLiveLinkBoneTreeMenu::MakeTreeRowWidget) .OnGetChildren(this, &SLiveLinkBoneTreeMenu::GetChildrenForInfo) .OnSelectionChanged(this, &SLiveLinkBoneTreeMenu::OnSelectionChanged) .SelectionMode(ESelectionMode::Single)
42 Вызывает RebuildBoneList(InArgs._SelectedBone)
44 Операция — ChildSlot [ SNew(SBorder) .Padding(6.f) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Content() [ SNew(SBox) .WidthOverride(300.f) .HeightOverride(512.f) .Content() [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("BoldFont")) .Text(TitleToUse) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .SeparatorImage(FAppStyle::GetBrush("Menu.Separator")) .Orientation(Orient_Horizontal) ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(FilterTextWidget, SSearchBox) .SelectAllTextWhenFocused(true) .OnTextChanged(this, &SLiveLinkBoneTreeMenu::OnFilterTextChanged) .HintText(NSLOCTEXT("BonePicker", "Search", "Search...")) ] + SVerticalBox::Slot() [ TreeView->AsShared() ] ] ] ]
```

<a id="sym-74926"></a>

## SLiveLinkBoneTreeMenu::GetFilterTextWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 88 · function

```
TSharedPtr<SWidget> SLiveLinkBoneTreeMenu::GetFilterTextWidget()
```

AST · строки 88–91

```
90 Возвращает FilterTextWidget
```

<a id="sym-74927"></a>

## SLiveLinkBoneTreeMenu::MakeTreeRowWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 93 · function

```
TSharedRef<ITableRow> SLiveLinkBoneTreeMenu::MakeTreeRowWidget(TSharedPtr<FBoneNameInfo> InInfo,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 93–102

```
95 Возвращает SNew(STableRow<TSharedPtr<FBoneNameInfo>>, OwnerTable) .Content() [ SNew(STextBlock) .HighlightText(FilterText) .Text(FText::FromName(InInfo->BoneName)) ]
```

<a id="sym-74928"></a>

## SLiveLinkBoneTreeMenu::GetChildrenForInfo

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 104 · function

```
void SLiveLinkBoneTreeMenu::GetChildrenForInfo(TSharedPtr<FBoneNameInfo> InInfo,TArray<TSharedPtr<FBoneNameInfo>> & OutChildren)
```

Выполняет присваивание OutChildren из InInfo->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в OutChildren значение InInfo->Children
```

<a id="sym-74929"></a>

## SLiveLinkBoneTreeMenu::OnFilterTextChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 109 · function

```
void SLiveLinkBoneTreeMenu::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 109–114

```
111 Записывает в FilterText значение InFilterText
113 Вызывает RebuildBoneList(NAME_None)
```

<a id="sym-74930"></a>

## SLiveLinkBoneTreeMenu::OnSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 116 · function

```
void SLiveLinkBoneTreeMenu::OnSelectionChanged(TSharedPtr<SLiveLinkBoneTreeMenu::FBoneNameInfo> BoneInfo,ESelectInfo::Type SelectInfo)
```

AST · строки 116–123

```
119 Если (BoneInfo.IsValid() && SelectInfo == ESelectInfo::OnMouseClick)
121   Вызывает SelectBone(BoneInfo)
```

<a id="sym-74931"></a>

## SLiveLinkBoneTreeMenu::SelectBone

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 125 · function

```
void SLiveLinkBoneTreeMenu::SelectBone(TSharedPtr<SLiveLinkBoneTreeMenu::FBoneNameInfo> BoneInfo)
```

Передаёт управление OnSelectionChangedDelegate.ExecuteIfBound с аргументами BoneInfo->BoneName. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает OnSelectionChangedDelegate.ExecuteIfBound(BoneInfo->BoneName)
```

<a id="sym-74932"></a>

## SLiveLinkBoneTreeMenu::OnKeyDown

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 130 · function

```
FReply SLiveLinkBoneTreeMenu::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 130–143

```
132 Если (InKeyEvent.GetKey() == EKeys::Enter)
134   Объявляет — TArray<TSharedPtr<SLiveLinkBoneTreeMenu::FBoneNameInfo>> SelectedItems = TreeView->GetSelectedItems();
135   Если (SelectedItems.Num() > 0)
137     Вызывает SelectBone(SelectedItems[0])
138     Возвращает FReply::Handled()
142 Возвращает FReply::Unhandled()
```

<a id="sym-74933"></a>

## SLiveLinkBoneTreeMenu::RebuildBoneList

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 145 · function

```
void SLiveLinkBoneTreeMenu::RebuildBoneList(const FName & SelectedBone)
```

AST · строки 145–206

```
147 Вызывает SkeletonTreeInfo.Empty()
148 Вызывает SkeletonTreeInfoFlat.Empty()
150 Объявляет — const int32 MaxBone = SkeletonStaticData.BoneNames.Num();
152 Цикл — for (int32 BoneIdx = 0; BoneIdx < MaxBone; ++BoneIdx)
154   Объявляет — const FName BoneName = SkeletonStaticData.BoneNames[BoneIdx];
155   Объявляет — TSharedRef<FBoneNameInfo> BoneInfo = MakeShared<FBoneNameInfo>(BoneName);
158   Если (!FilterText.IsEmpty() && !BoneInfo->BoneName.ToString().Contains(FilterText.ToString()))
160     Переходит к следующей итерации — continue;
163   Объявляет — int32 ParentIdx = SkeletonStaticData.BoneParents[BoneIdx];
164   Объявляет — bool bAddToParent = false;
166   Если (ParentIdx != INDEX_NONE && FilterText.IsEmpty())
169     Объявляет — FName ParentName = SkeletonStaticData.BoneNames[ParentIdx];
171     Цикл — for (int32 FlatListIdx = 0; FlatListIdx < SkeletonTreeInfoFlat.Num(); ++FlatListIdx)
173       Объявляет — TSharedPtr<FBoneNameInfo> InfoEntry = SkeletonTreeInfoFlat[FlatListIdx];
174       Если (InfoEntry->BoneName == ParentName)
176         Записывает в bAddToParent значение true
177         Записывает в ParentIdx значение FlatListIdx
178         Выходит из ближайшего цикла или switch — break;
182     Если (bAddToParent)
184       Вызывает SkeletonTreeInfoFlat[ParentIdx]->Children.Add(BoneInfo)
186     Иначе
188       Вызывает SkeletonTreeInfo.Add(BoneInfo)
191   Иначе
193     Вызывает SkeletonTreeInfo.Add(BoneInfo)
196   Вызывает SkeletonTreeInfoFlat.Add(BoneInfo)
197   Вызывает TreeView->SetItemExpansion(BoneInfo, true)
198   Если (BoneName == SelectedBone)
200     Вызывает TreeView->SetItemSelection(BoneInfo, true)
201     Вызывает TreeView->RequestScrollIntoView(BoneInfo)
205 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-74934"></a>

## SLiveLinkBoneSelectionWidget::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 210 · function

```
void SLiveLinkBoneSelectionWidget::Construct(const FArguments & InArgs,const FLiveLinkSubjectKey & InSubjectKey)
```

AST · строки 210–228

```
212 Записывает в OnBoneSelectionChanged значение InArgs._OnBoneSelectionChanged
213 Записывает в OnGetSelectedBone значение InArgs._OnGetSelectedBone
214 Записывает в SubjectKey значение InSubjectKey
216 Операция — ChildSlot [ SAssignNew(BonePickerButton, SComboButton) .OnGetMenuContent(FOnGetContent::CreateSP(this, &SLiveLinkBoneSelectionWidget::CreateSkeletonWidgetMenu)) .ContentPadding(FMargin(4.0f, 2.0f, 4.0f, 2.0f)) .ButtonContent() [ SNew(STextBlock) .Text(this, &SLiveLinkBoneSelectionWidget::GetCurrentBoneName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-74935"></a>

## SLiveLinkBoneSelectionWidget::CreateSkeletonWidgetMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 230 · function

```
TSharedRef<SWidget> SLiveLinkBoneSelectionWidget::CreateSkeletonWidgetMenu()
```

AST · строки 230–271

```
232 Объявляет — FName CurrentBoneName;
233 Если (OnGetSelectedBone.IsBound())
235   Записывает в CurrentBoneName значение OnGetSelectedBone.Execute()
238 Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
239 Объявляет — bool bIncludeVirtualSubject = true;
240 Объявляет — bool bIncludeDisabledSubject = true;
242 Объявляет — FName TranslatorOutputBoneName;
243 Объявляет — TOptional<FLiveLinkSkeletonStaticData> SkeletonData;
246 Объявляет — TArray<FLiveLinkSubjectKey> Subjects = LiveLinkClient->GetSubjectsSupportingRole(ULiveLinkAnimationRole::StaticClass(), bIncludeDisabledSubject, bIncludeVirtualSubject);
248 Если (FLiveLinkSubjectKey* Key = Subjects.FindByPredicate([this](const FLiveLinkSubjectKey& Other) { return Other.SubjectName == SubjectKey.SubjectName; }))
250   Если (const FLiveLinkStaticDataStruct* StaticData = LiveLinkClient->GetSubjectStaticData_AnyThread(*Key))
252     Если (const FLiveLinkSkeletonStaticData* SkeletonStaticData = StaticData->Cast<FLiveLinkSkeletonStaticData>())
254       Записывает в SkeletonData значение *SkeletonStaticData
258   Если (!SkeletonData)
260     Записывает в SkeletonData значение MakeStaticDataFromTranslator(*Key)
264 Объявляет — TSharedRef<SLiveLinkBoneTreeMenu> MenuWidget = SNew(SLiveLinkBoneTreeMenu, MoveTemp(SkeletonData)) .OnBoneSelectionChanged(this, &SLiveLinkBoneSelectionWidget::OnSelectionChanged) .SelectedBone(CurrentBoneName);
268 Вызывает BonePickerButton->SetMenuContentWidgetToFocus(MenuWidget->GetFilterTextWidget())
270 Возвращает MenuWidget
```

<a id="sym-74936"></a>

## SLiveLinkBoneSelectionWidget::CreateSkeletonWidgetMenu::__anon3383b2e00102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 248 · function

```
SLiveLinkBoneSelectionWidget::CreateSkeletonWidgetMenu::__anon3383b2e00102(const FLiveLinkSubjectKey& Other)
```

Лямбда AST · строки 248–248

```
248 Захват лямбды — [this]
248 Возвращает Other.SubjectName == SubjectKey.SubjectName
```

<a id="sym-74937"></a>

## SLiveLinkBoneSelectionWidget::OnSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 273 · function

```
void SLiveLinkBoneSelectionWidget::OnSelectionChanged(FName BoneName)
```

AST · строки 273–282

```
276 Если (OnBoneSelectionChanged.IsBound())
278   Вызывает OnBoneSelectionChanged.Execute(BoneName)
281 Вызывает BonePickerButton->SetIsOpen(false)
```

<a id="sym-74938"></a>

## SLiveLinkBoneSelectionWidget::GetCurrentBoneName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 284 · function

```
FText SLiveLinkBoneSelectionWidget::GetCurrentBoneName() const
```

AST · строки 284–293

```
286 Если (OnGetSelectedBone.IsBound())
288   Объявляет — FName Name = OnGetSelectedBone.Execute();
289   Возвращает FText::FromName(Name)
292 Возвращает FText::GetEmpty()
```

<a id="sym-74939"></a>

## SLiveLinkBoneSelectionWidget::SetSubject

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 295 · function

```
void SLiveLinkBoneSelectionWidget::SetSubject(const FLiveLinkSubjectKey & InSubjectKey)
```

Выполняет присваивание SubjectKey из InSubjectKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–298

```
297 Записывает в SubjectKey значение InSubjectKey
```

<a id="sym-74940"></a>

## SLiveLinkBoneSelectionWidget::MakeStaticDataFromTranslator

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkBoneSelectionWidget.cpp, строка 301 · function

```
FLiveLinkSkeletonStaticData SLiveLinkBoneSelectionWidget::MakeStaticDataFromTranslator(const FLiveLinkSubjectKey & InSubjectKey) const
```

AST · строки 301–331

```
303 Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
304 Объявляет — UObject* Settings = LiveLinkClient->GetSubjectSettings(InSubjectKey);
305 Объявляет — TArray<ULiveLinkFrameTranslator*> Translators;
307 Если (ULiveLinkSubjectSettings* SubjectSettings = Cast<ULiveLinkSubjectSettings>(Settings))
309   Записывает в Translators значение SubjectSettings->Translators
311 Иначе
311   Если (ULiveLinkVirtualSubject* VirtualSubject = Cast<ULiveLinkVirtualSubject>(Settings))
313     Записывает в Translators значение VirtualSubject->GetTranslators()
316 Объявляет — FName OutputBoneName;
317 Перебор — for (ULiveLinkFrameTranslator* Translator : Translators)
319   Если (ULiveLinkTransformRoleToAnimation* TransformTranslator = Cast<ULiveLinkTransformRoleToAnimation>(Translator))
321     Записывает в OutputBoneName значение TransformTranslator->OutputBoneName
322     Выходит из ближайшего цикла или switch — break;
326 Объявляет — FLiveLinkSkeletonStaticData StaticData;
327 Записывает в StaticData.BoneParents значение { INDEX_NONE }
328 Записывает в StaticData.BoneNames значение { OutputBoneName }
330 Возвращает StaticData
```

<a id="sym-74941"></a>

## SLiveLinkDataView::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkDataView.cpp, строка 25 · function

```
void SLiveLinkDataView::Construct(const FArguments & Args,FLiveLinkClient * InClient)
```

AST · строки 25–173

```
27 Записывает в Client значение InClient
28 Записывает в LastUpdateSeconds значение 0.0
29 Записывает в UpdateDelay значение 1.0
30 Записывает в DetailType значение EDetailType::Property
32 Объявляет — FMenuBuilder DetailViewOptions(true, nullptr);
33 Вызывает DetailViewOptions.BeginSection("Properties", LOCTEXT("Properties", "Properties"))
35 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowSubjectDetail", "Show Subject Properties"), LOCTEXT("ShowSubjectDetail_ToolTip", "Displays the subject properties"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLiveLinkDataView::OnSelectDetailWidget, EDetailType::Property), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLiveLinkDataView::IsSelectedDetailWidget, EDetailType::Property) ), NAME_None, EUserInterfaceActionType::RadioButton )
47 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowStaticDataDetail", "Show Static Data"), LOCTEXT("ShowStaticData_ToolTip", "Displays the subject static data"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLiveLinkDataView::OnSelectDetailWidget, EDetailType::StaticData), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLiveLinkDataView::IsSelectedDetailWidget, EDetailType::StaticData) ), NAME_None, EUserInterfaceActionType::RadioButton )
59 Вызывает DetailViewOptions.AddMenuEntry( LOCTEXT("ShowFrameDataDetail", "Show Frame Data"), LOCTEXT("ShowFrameData_ToolTip", "Displays the subject frame data"), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SLiveLinkDataView::OnSelectDetailWidget, EDetailType::FrameData), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SLiveLinkDataView::IsSelectedDetailWidget, EDetailType::FrameData) ), NAME_None, EUserInterfaceActionType::RadioButton )
72 Вызывает DetailViewOptions.EndSection()
74 Вызывает DetailViewOptions.BeginSection("Settings", LOCTEXT("Settings", "Settings"))
76 Объявляет — TSharedRef<SWidget> RefreshDelay = SNew(SSpinBox<double>) .MinValue(0.0) .MaxValue(10.0) .MinSliderValue(0.0) .MaxSliderValue(10.0) .ToolTipText(LOCTEXT("RefreshDelay_ToolTip", "Refresh delay of Static & Frame data.")) .Value(this, &SLiveLinkDataView::GetRefreshDelay) .OnValueCommitted(this, &SLiveLinkDataView::SetRefreshDelayInternal) .IsEnabled(this, &SLiveLinkDataView::CanEditRefreshDelay);
86 Вызывает DetailViewOptions.AddWidget(RefreshDelay, LOCTEXT("RefreshDelay", "Refresh Delay"))
88 Вызывает DetailViewOptions.EndSection()
90 Объявляет — FDetailsViewArgs DetailsViewArgs;
91 Записывает в DetailsViewArgs.bUpdatesFromSelection значение false
92 Записывает в DetailsViewArgs.bLockable значение false
93 Записывает в DetailsViewArgs.bShowPropertyMatrixButton значение false
94 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
95 Записывает в DetailsViewArgs.ViewIdentifier значение NAME_None
96 Записывает в DetailsViewArgs.bShowCustomFilterOption значение false
97 Записывает в DetailsViewArgs.bShowOptions значение false
99 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
101 Записывает в SettingsDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
102 Вызывает SettingsDetailsView->OnFinishedChangingProperties().AddSP(this, &SLiveLinkDataView::OnPropertyChanged)
103 Вызывает SettingsDetailsView->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda([bReadOnly = Args._ReadOnly](){ return !bReadOnly.Get(); }))
105 Объявляет — FStructureDetailsViewArgs StructViewArgs;
106 Записывает в StructureDetailsView значение PropertyEditorModule.CreateStructureDetailView(DetailsViewArgs, StructViewArgs, TSharedPtr<FStructOnScope>())
107 Вызывает StructureDetailsView->GetDetailsView()->SetIsPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled::CreateLambda([]() { return false; }))
108 Вызывает StructureDetailsView->GetDetailsView()->RegisterInstancedCustomPropertyTypeLayout(FLiveLinkMetaData::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([](){ return MakeShared<FLiveLinkMetaDataDetailCustomization>(); }) )
112 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNullWidget::NullWidget ] + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SComboButton) .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .ButtonStyle(FAppStyle::Get(), "ToggleButton") .MenuContent() [ DetailViewOptions.MakeWidget() ] .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 2, 0) .VAlign(VAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Icons.Visibility").GetIcon()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ViewButton", "View Options")) ] ] ] ] + SVerticalBox::Slot() .Padding(FMargin(0.0, 2.0)) [ SNew(SWidgetSwitcher) .WidgetIndex(this, &SLiveLinkDataView::GetDetailWidgetIndex) + SWidgetSwitcher::Slot() [ SettingsDetailsView.ToSharedRef() ] + SWidgetSwitcher::Slot() [ StructureDetailsView->GetWidget().ToSharedRef() ] ] ]
```

<a id="sym-74942"></a>

## SLiveLinkDataView::Construct::__anon64b68f470102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkDataView.cpp, строка 103 · function

```
SLiveLinkDataView::Construct::__anon64b68f470102()
```

Лямбда AST · строки 103–103

```
103 Захват лямбды — [bReadOnly = Args._ReadOnly]
103 Возвращает !bReadOnly.Get()
```

<a id="sym-74943"></a>

## SLiveLinkDataView::Construct::__anon64b68f470202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkDataView.cpp, строка 107 · function

```
SLiveLinkDataView::Construct::__anon64b68f470202()
```

Лямбда AST · строки 107–107

```
107 Захват лямбды — []
107 Возвращает false
```

<a id="sym-74944"></a>

## SLiveLinkDataView::Construct::__anon64b68f470302

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkDataView.cpp, строка 109 · function

```
SLiveLinkDataView::Construct::__anon64b68f470302()
```

Лямбда AST · строки 109–109

```
109 Захват лямбды — []
109 Возвращает MakeShared<FLiveLinkMetaDataDetailCustomization>()
```

<a id="sym-74945"></a>

## SLiveLinkDataView::Tick

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkDataView.cpp, строка 175 · function

```
void SLiveLinkDataView::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 175–207

```
177 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
179 Если (DetailType != EDetailType::Property && InCurrentTime - LastUpdateSeconds > UpdateDelay)
181   Записывает в LastUpdateSeconds значение InCurrentTime
183   Если (Client->IsSubjectEnabled(SubjectKey, true))
185     Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = Client->GetSubjectRole_AnyThread(SubjectKey.SubjectName);
186     Если (SubjectRole)
188       Объявляет — FLiveLinkSubjectFrameData SubjectData;
189       Если (Client->EvaluateFrame_AnyThread(SubjectKey.SubjectName, SubjectRole, SubjectData))
191         Если (DetailType == EDetailType::StaticData)
193           Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(SubjectData.StaticData.GetStruct());
194           Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(StructOnScope->GetStructMemory(), SubjectData.StaticData.GetBaseData())
195           Вызывает StructureDetailsView->SetStructureData(StructOnScope)
197         Иначе
199           Объявляет — TSharedPtr<FStructOnScope> StructOnScope = MakeShared<FStructOnScope>(SubjectData.FrameData.GetStruct());
200           Вызывает CastChecked<UScriptStruct>(StructOnScope->GetStruct())->CopyScriptStruct(StructOnScope->GetStructMemory(), SubjectData.FrameData.GetBaseData())
201           Вызывает StructureDetailsView->SetStructureData(StructOnScope)
```

<a id="sym-74946"></a>

## SLiveLinkDataView::SetSubjectKey

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkDataView.cpp, строка 209 · function

```
void SLiveLinkDataView::SetSubjectKey(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 209–215

```
211 Записывает в SubjectKey значение InSubjectKey
213 Объявляет — UObject* SettingsObject = Client->GetSubjectSettings(SubjectKey);
214 Вызывает SettingsDetailsView->SetObject(SettingsObject)
```

<a id="sym-74947"></a>

## SLiveLinkDataView::GetDetailWidgetIndex

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkDataView.cpp, строка 217 · function

```
int32 SLiveLinkDataView::GetDetailWidgetIndex() const
```

AST · строки 217–220

```
219 Возвращает DetailType == EDetailType::Property ? 0 : 1
```

<a id="sym-74948"></a>

## SLiveLinkDataView::OnSelectDetailWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkDataView.cpp, строка 222 · function

```
void SLiveLinkDataView::OnSelectDetailWidget(EDetailType InDetailType)
```

Выполняет присваивание DetailType из InDetailType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в DetailType значение InDetailType
```

<a id="sym-74949"></a>

## SLiveLinkDataView::OnPropertyChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkDataView.cpp, строка 227 · function

```
void SLiveLinkDataView::OnPropertyChanged(const FPropertyChangedEvent & InEvent)
```

Передаёт управление Client->OnPropertyChanged с аргументами SubjectKey.Source, InEvent. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает Client->OnPropertyChanged(SubjectKey.Source, InEvent)
```

<a id="sym-74950"></a>

## SLiveLinkSubjectNameGraphPin::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectNameGraphPin.cpp, строка 8 · function

```
void SLiveLinkSubjectNameGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 8–11

```
10 Вызывает SGraphPin::Construct(SGraphPin::FArguments(), InGraphPinObj)
```

<a id="sym-74951"></a>

## SLiveLinkSubjectNameGraphPin::GetDefaultValueWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectNameGraphPin.cpp, строка 13 · function

```
TSharedRef<SWidget> SLiveLinkSubjectNameGraphPin::GetDefaultValueWidget()
```

AST · строки 13–22

```
16 Возвращает SNew(SLiveLinkSubjectRepresentationPicker) .ShowRole(false) .HasMultipleValues(false) .Value(this, &SLiveLinkSubjectNameGraphPin::GetValue) .OnValueChanged(this, &SLiveLinkSubjectNameGraphPin::SetValue) .Visibility(this, &SGraphPin::GetDefaultValueVisibility)
```

<a id="sym-74952"></a>

## SLiveLinkSubjectNameGraphPin::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectNameGraphPin.cpp, строка 24 · function

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole SLiveLinkSubjectNameGraphPin::GetValue() const
```

AST · строки 24–35

```
26 Объявляет — FLiveLinkSubjectRepresentation SubjectRepresentation;
28 Если (!GraphPinObj->GetDefaultAsString().IsEmpty())
30   Вызывает FLiveLinkSubjectName::StaticStruct()->ImportText(*GraphPinObj->GetDefaultAsString(), &SubjectRepresentation.Subject, nullptr, EPropertyPortFlags::PPF_None, GLog, FLiveLinkSubjectName::StaticStruct()->GetName())
31   Записывает в SubjectRepresentation.Role значение Cast<UClass>(GraphPinObj->DefaultObject)
34 Возвращает SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole(SubjectRepresentation)
```

<a id="sym-74953"></a>

## SLiveLinkSubjectNameGraphPin::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectNameGraphPin.cpp, строка 37 · function

```
void SLiveLinkSubjectNameGraphPin::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue)
```

AST · строки 37–48

```
39 Объявляет — FString ValueString;
40 Вызывает FLiveLinkSubjectName::StaticStruct()->ExportText(ValueString, &NewValue.Subject, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
41 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ValueString)
43 Если (UK2Node_EvaluateLiveLinkFrame* OnwingNode = Cast<UK2Node_EvaluateLiveLinkFrame>(GraphPinObj->GetOwningNode()))
45   Объявляет — UEdGraphPin* RolePin = OnwingNode->GetLiveLinkRolePin();
46   Вызывает RolePin->GetSchema()->TrySetDefaultObject(*RolePin, NewValue.Role.Get())
```

<a id="sym-74954"></a>

## SLiveLinkSubjectNameGraphPin::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectNameGraphPin.h, строка 11 · function

```
SLiveLinkSubjectNameGraphPin::SLATE_BEGIN_ARGS(SLiveLinkSubjectNameGraphPin)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-74955"></a>

## SLiveLinkSubjectNameGraphPin::SLATE_END_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectNameGraphPin.h, строка 12 · prototype

```
SLiveLinkSubjectNameGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-74956"></a>

## SLiveLinkSubjectNameGraphPin::GetDefaultValueWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectNameGraphPin.h, строка 17 · prototype

```
TSharedRef<SWidget> SLiveLinkSubjectNameGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0075.md#sym-74951)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-74957"></a>

## SLiveLinkSubjectNameGraphPin::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectNameGraphPin.h, строка 21 · prototype

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole SLiveLinkSubjectNameGraphPin::GetValue() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74952)

<a id="sym-74958"></a>

## SLiveLinkSubjectNameGraphPin::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectNameGraphPin.h, строка 22 · prototype

```
void SLiveLinkSubjectNameGraphPin::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue)
```

[Разбор связанной реализации](symbols-0075.md#sym-74953)

<a id="sym-74959"></a>

## SLiveLinkSubjectRepresentationGraphPin::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationGraphPin.cpp, строка 8 · function

```
void SLiveLinkSubjectRepresentationGraphPin::Construct(const FArguments & InArgs,UEdGraphPin * InGraphPinObj)
```

AST · строки 8–11

```
10 Вызывает SGraphPin::Construct( SGraphPin::FArguments(), InGraphPinObj )
```

<a id="sym-74960"></a>

## SLiveLinkSubjectRepresentationGraphPin::GetDefaultValueWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationGraphPin.cpp, строка 13 · function

```
TSharedRef<SWidget> SLiveLinkSubjectRepresentationGraphPin::GetDefaultValueWidget()
```

AST · строки 13–24

```
15 Объявляет — FString DefaultString = GraphPinObj->GetDefaultAsString();
16 Вызывает FLiveLinkSubjectRepresentation::StaticStruct()->ImportText(*DefaultString, &SubjectRepresentation, nullptr, EPropertyPortFlags::PPF_None, GLog, FLiveLinkSubjectRepresentation::StaticStruct()->GetName())
19 Возвращает SNew(SLiveLinkSubjectRepresentationPicker) .ShowRole(true) .HasMultipleValues(false) .Value(this, &SLiveLinkSubjectRepresentationGraphPin::GetValue) .OnValueChanged(this, &SLiveLinkSubjectRepresentationGraphPin::SetValue)
```

<a id="sym-74961"></a>

## SLiveLinkSubjectRepresentationGraphPin::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationGraphPin.cpp, строка 26 · function

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole SLiveLinkSubjectRepresentationGraphPin::GetValue() const
```

Возвращает результат SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole с аргументами SubjectRepresentation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole(SubjectRepresentation)
```

<a id="sym-74962"></a>

## SLiveLinkSubjectRepresentationGraphPin::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationGraphPin.cpp, строка 31 · function

```
void SLiveLinkSubjectRepresentationGraphPin::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue)
```

AST · строки 31–38

```
33 Записывает в SubjectRepresentation значение NewValue.ToSubjectRepresentation()
35 Объявляет — FString ValueString;
36 Вызывает FLiveLinkSubjectRepresentation::StaticStruct()->ExportText(ValueString, &SubjectRepresentation, nullptr, nullptr, EPropertyPortFlags::PPF_None, nullptr)
37 Вызывает GraphPinObj->GetSchema()->TrySetDefaultValue(*GraphPinObj, ValueString)
```

<a id="sym-74963"></a>

## SLiveLinkSubjectRepresentationGraphPin::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationGraphPin.h, строка 16 · function

```
SLiveLinkSubjectRepresentationGraphPin::SLATE_BEGIN_ARGS(SLiveLinkSubjectRepresentationGraphPin)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-74964"></a>

## SLiveLinkSubjectRepresentationGraphPin::SLATE_END_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationGraphPin.h, строка 17 · prototype

```
SLiveLinkSubjectRepresentationGraphPin::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-74965"></a>

## SLiveLinkSubjectRepresentationGraphPin::GetDefaultValueWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationGraphPin.h, строка 22 · prototype

```
TSharedRef<SWidget> SLiveLinkSubjectRepresentationGraphPin::GetDefaultValueWidget()
```

[Разбор связанной реализации](symbols-0075.md#sym-74960)

Комментарий исходника

```
~ Begin SGraphPin Interface
```

<a id="sym-74966"></a>

## SLiveLinkSubjectRepresentationGraphPin::GetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationGraphPin.h, строка 26 · prototype

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole SLiveLinkSubjectRepresentationGraphPin::GetValue() const
```

[Разбор связанной реализации](symbols-0075.md#sym-74961)

<a id="sym-74967"></a>

## SLiveLinkSubjectRepresentationGraphPin::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationGraphPin.h, строка 27 · prototype

```
void SLiveLinkSubjectRepresentationGraphPin::SetValue(SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole NewValue)
```

[Разбор связанной реализации](symbols-0075.md#sym-74962)

<a id="sym-74968"></a>

## FLiveLinkSubjectRepresentationPickerEntry::FLiveLinkSubjectRepresentationPickerEntry

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 35 · prototype

```
FLiveLinkSubjectRepresentationPickerEntry::FLiveLinkSubjectRepresentationPickerEntry()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-74969"></a>

## FLiveLinkSubjectRepresentationPickerEntry::FLiveLinkSubjectRepresentationPickerEntry

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 36 · function

```
FLiveLinkSubjectRepresentationPickerEntry::FLiveLinkSubjectRepresentationPickerEntry(const SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole & InSourceSubjectRole,const FText & InSourceType,bool bInEnabled)
```

AST · строки 36–40

```
37 Инициализирует — : SourceSubjectRole(InSourceSubjectRole) , SourceType(InSourceType) , bEnabled(bInEnabled)
40 Пустое тело функции.
```

<a id="sym-74970"></a>

## SLiveLinkSubjectEntryRow::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 50 · function

```
SLiveLinkSubjectEntryRow::SLATE_BEGIN_ARGS(SLiveLinkSubjectEntryRow)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-74971"></a>

## SLiveLinkSubjectEntryRow::SLATE_ARGUMENT

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 51 · function

```
SLiveLinkSubjectEntryRow::SLATE_ARGUMENT(FLiveLinkSubjectRepresentationPickerEntryPtr,Entry)
```

Границы Ctags · строки 51–63

```
56 Записывает в EntryPtr значение Args._Entry
58 Вызывает SMultiColumnTableRow<FLiveLinkSubjectRepresentationPickerEntryPtr>::Construct( FSuperRowType::FArguments() .Padding(0.f), OwnerTableView )
```

<a id="sym-74972"></a>

## SLiveLinkSubjectEntryRow::GenerateWidgetForColumn

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 66 · function

```
TSharedRef<SWidget> SLiveLinkSubjectEntryRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 66–94

```
68 Если (ColumnName == SubjectUI::EnabledColumnName)
70   Возвращает SNew(SCheckBox) .IsChecked(EntryPtr->bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked) .IsEnabled(false)
74 Иначе
74   Если (ColumnName == SubjectUI::SourceColumnName)
76     Возвращает SNew(STextBlock) .Text(EntryPtr->SourceType)
79   Иначе
79     Если (ColumnName == SubjectUI::NameColumnName)
81       Возвращает SNew(STextBlock) .Text(FText::FromName(EntryPtr->SourceSubjectRole.Subject))
84     Иначе
84       Если (ColumnName == SubjectUI::RoleColumnName)
86         Если (EntryPtr->SourceSubjectRole.Role)
88           Возвращает SNew(STextBlock) .Text(EntryPtr->SourceSubjectRole.Role->GetDefaultObject<ULiveLinkRole>()->GetDisplayName())
93 Возвращает SNullWidget::NullWidget
```

<a id="sym-74973"></a>

## SLiveLinkSubjectRepresentationPicker::Construct

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 100 · function

```
void SLiveLinkSubjectRepresentationPicker::Construct(const FArguments & InArgs)
```

AST · строки 100–199

```
102 Записывает в ValueAttribute значение InArgs._Value
103 Записывает в OnValueChangedDelegate значение InArgs._OnValueChanged
104 Записывает в HasMultipleValuesAttribute значение InArgs._HasMultipleValues
105 Записывает в bShowSource значение InArgs._ShowSource
106 Записывает в bShowRole значение InArgs._ShowRole
107 Записывает в GetSubjectsDelegate значение InArgs._OnGetSubjects
110 Вызывает SubjectRepData.Reset()
111 Вызывает SelectedLiveLinkPreset.Reset()
113 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
114 Записывает в CachedSourceType значение LiveLinkClient.GetSourceType(ValueAttribute.Get().Source)
116 Объявляет — TSharedPtr<SWidget> ComboButtonContent;
117 Если (bShowRole || bShowSource)
119   Объявляет — TSharedRef<SVerticalBox> ContentBox = SNew(SVerticalBox);
120   Если (bShowSource)
122     Операция — ContentBox->AddSlot() [ SNew(STextBlock) .Font(InArgs._Font) .Text(this, &SLiveLinkSubjectRepresentationPicker::GetSourceNameValueText) ]
130   Операция — ContentBox->AddSlot() [ SNew(STextBlock) .Font(InArgs._Font) .Text(this, &SLiveLinkSubjectRepresentationPicker::GetSubjectNameValueText) ]
137   Если (bShowRole)
139     Операция — ContentBox->AddSlot() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SLiveLinkSubjectRepresentationPicker::GetRoleIcon) ] + SHorizontalBox::Slot() .FillWidth(1) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(InArgs._Font) .Text(this, &SLiveLinkSubjectRepresentationPicker::GetRoleText) ] ]
161   Операция — SAssignNew(ComboButtonContent, SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1) [ ContentBox ]
168 Иначе
170   Записывает в ComboButtonContent значение SNew(SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(FMargin(0, 0, 5, 0)) [ SNew(SEditableTextBox) .Text(this, &SLiveLinkSubjectRepresentationPicker::GetSubjectNameValueText) .OnTextCommitted(this, &SLiveLinkSubjectRepresentationPicker::OnComboTextCommitted) .SelectAllTextWhenFocused(true) .SelectAllTextOnCommit(true) .ClearKeyboardFocusOnCommit(false) .Font(InArgs._Font) .Style(FLiveLinkEditorPrivate::GetStyleSet(), "EditableTextBox") ]
185 Операция — ChildSlot [ SAssignNew(PickerComboButton, SComboButton) .ComboButtonStyle(InArgs._ComboButtonStyle) .ButtonStyle(InArgs._ButtonStyle) .ForegroundColor(FSlateColor::UseForeground()) .ContentPadding(InArgs._ContentPadding) .VAlign(VAlign_Center) .OnGetMenuContent(this, &SLiveLinkSubjectRepresentationPicker::BuildMenu) .ButtonContent() [ ComboButtonContent.ToSharedRef() ] ]
```

<a id="sym-74974"></a>

## SLiveLinkSubjectRepresentationPicker::GetCurrentValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 201 · function

```
SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole SLiveLinkSubjectRepresentationPicker::GetCurrentValue() const
```

Возвращает результат ValueAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает ValueAttribute.Get()
```

<a id="sym-74975"></a>

## SLiveLinkSubjectRepresentationPicker::GetSourceNameValueText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 206 · function

```
FText SLiveLinkSubjectRepresentationPicker::GetSourceNameValueText() const
```

AST · строки 206–215

```
208 Объявляет — const bool bHasMultipleValues = HasMultipleValuesAttribute.Get();
209 Если (bHasMultipleValues)
211   Возвращает LOCTEXT("MultipleValuesText", "<multiple values>")
214 Возвращает CachedSourceType
```

<a id="sym-74976"></a>

## SLiveLinkSubjectRepresentationPicker::GetSubjectNameValueText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 217 · function

```
FText SLiveLinkSubjectRepresentationPicker::GetSubjectNameValueText() const
```

AST · строки 217–226

```
219 Объявляет — const bool bHasMultipleValues = HasMultipleValuesAttribute.Get();
220 Если (bHasMultipleValues)
222   Возвращает LOCTEXT("MultipleValuesText", "<multiple values>")
225 Возвращает FText::FromName(ValueAttribute.Get().Subject)
```

<a id="sym-74977"></a>

## SLiveLinkSubjectRepresentationPicker::GetRoleIcon

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 228 · function

```
const FSlateBrush * SLiveLinkSubjectRepresentationPicker::GetRoleIcon() const
```

AST · строки 228–237

```
230 Объявляет — const bool bHasMultipleValues = HasMultipleValuesAttribute.Get();
231 Объявляет — FLiveLinkSourceSubjectRole CurrentSrcSubRole = ValueAttribute.Get();
232 Если (!bHasMultipleValues && CurrentSrcSubRole.Role != nullptr)
234   Возвращает FSlateIconFinder::FindIconBrushForClass(CurrentSrcSubRole.Role)
236 Возвращает FSlateIconFinder::FindIconBrushForClass(ULiveLinkRole::StaticClass())
```

<a id="sym-74978"></a>

## SLiveLinkSubjectRepresentationPicker::GetRoleText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 239 · function

```
FText SLiveLinkSubjectRepresentationPicker::GetRoleText() const
```

AST · строки 239–253

```
241 Объявляет — const bool bHasMultipleValues = HasMultipleValuesAttribute.Get();
242 Если (bHasMultipleValues)
244   Возвращает LOCTEXT("MultipleValuesText", "<multiple values>")
247 Объявляет — FLiveLinkSourceSubjectRole CurrentSrcSubjRole = ValueAttribute.Get();
248 Если (CurrentSrcSubjRole.Role == nullptr)
250   Возвращает LOCTEXT("NoValueText", "<none>")
252 Возвращает CurrentSrcSubjRole.Role->GetDisplayNameText()
```

<a id="sym-74979"></a>

## SLiveLinkSubjectRepresentationPicker::BuildMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 255 · function

```
TSharedRef<SWidget> SLiveLinkSubjectRepresentationPicker::BuildMenu()
```

AST · строки 255–353

```
257 Вызывает SubjectRepData.Reset()
258 Вызывает SelectedLiveLinkPreset.Reset()
259 Вызывает BuildSubjectRepDataList()
261 Объявляет — TSharedRef<SHeaderRow> HeaderRow = SNew(SHeaderRow) + SHeaderRow::Column(SubjectUI::EnabledColumnName) .ManualWidth(20.f) .DefaultLabel(FText());
266 Если (bShowSource)
268   Вызывает HeaderRow->AddColumn(SHeaderRow::Column(SubjectUI::SourceColumnName) .DefaultLabel(LOCTEXT("SourceColumnHeaderName", "Source")) .FillWidth(30))
272 Вызывает HeaderRow->AddColumn(SHeaderRow::Column(SubjectUI::NameColumnName) .FillWidth(bShowSource ? 50 : 60.f) .DefaultLabel(LOCTEXT("SubjectColumnHeaderName", "Subject")))
275 Вызывает HeaderRow->AddColumn(SHeaderRow::Column(SubjectUI::RoleColumnName) .FillWidth(bShowSource ? 20 : 40.f) .DefaultLabel(LOCTEXT("RoleColumnHeaderName", "Role")))
279 Возвращает SNew(SBox) .Padding(0) .WidthOverride(300.f) .HeightOverride(300.f) [ SNew(SBorder) .ForegroundColor(FCoreStyle::Get().GetSlateColor("DefaultForeground")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) // Current Preset + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(8, 0) [ SAssignNew(SelectPresetComboButton, SComboButton) .ContentPadding(0) .ForegroundColor(this, &SLiveLinkSubjectRepresentationPicker::GetSelectPresetForegroundColor) .ButtonStyle(FAppStyle::Get(), "ToggleButton") // Use the tool bar item style for this button .OnGetMenuContent(this, &SLiveLinkSubjectRepresentationPicker::BuildPresetSubMenu) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SImage) .Image(FLiveLinkEditorPrivate::GetStyleSet()->GetBrush("LiveLinkClient.Common.Icon.Small")) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(2, 0, 0, 0) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SLiveLinkSubjectRepresentationPicker::GetPresetSelectedText) ] ] ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ContentPadding(0) .ButtonStyle(FAppStyle::Get(), "ToggleButton") // Use the tool bar item style for this button .OnClicked(this, &SLiveLinkSubjectRepresentationPicker::ClearCurrentPreset) .IsEnabled(this, &SLiveLinkSubjectRepresentationPicker::HasCurrentPreset) [ SNew(SImage) .Image(FAppStyle::GetBrush("PropertyWindow.DiffersFromDefault")) ] ] ] + SVerticalBox::Slot() [ SNew(SBorder) .Padding(FMargin(4.0f, 4.0f)) [ SAssignNew(SubjectListView, SListView<FLiveLinkSubjectRepresentationPickerEntryPtr>) .ListItemsSource(&SubjectRepData) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SLiveLinkSubjectRepresentationPicker::MakeSubjectRepListViewWidget) .OnSelectionChanged(this, &SLiveLinkSubjectRepresentationPicker::OnSubjectRepListSelectionChanged) .HeaderRow(HeaderRow) ] ] ] ]
```

<a id="sym-74980"></a>

## SLiveLinkSubjectRepresentationPicker::GetPresetSelectedText

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 355 · function

```
FText SLiveLinkSubjectRepresentationPicker::GetPresetSelectedText() const
```

AST · строки 355–363

```
357 Объявляет — ULiveLinkPreset* LiveLinkPresetPtr = SelectedLiveLinkPreset.Get();
358 Если (LiveLinkPresetPtr)
360   Возвращает FText::FromName(LiveLinkPresetPtr->GetFName())
362 Возвращает LOCTEXT("SelectAPresetLabel", "<No Preset Selected>")
```

<a id="sym-74981"></a>

## SLiveLinkSubjectRepresentationPicker::GetSelectPresetForegroundColor

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 365 · function

```
FSlateColor SLiveLinkSubjectRepresentationPicker::GetSelectPresetForegroundColor() const
```

AST · строки 365–371

```
367 Объявляет — static const FName InvertedForegroundName("InvertedForeground");
368 Объявляет — static const FName DefaultForegroundName("DefaultForeground");
369 Объявляет — TSharedPtr<SComboButton> SelectPresetComboButtonPin = SelectPresetComboButton.Pin();
370 Возвращает (SelectPresetComboButtonPin.IsValid() && SelectPresetComboButtonPin->IsHovered()) ? FAppStyle::GetSlateColor(InvertedForegroundName) : FAppStyle::GetSlateColor(DefaultForegroundName)
```

<a id="sym-74982"></a>

## SLiveLinkSubjectRepresentationPicker::ClearCurrentPreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 373 · function

```
FReply SLiveLinkSubjectRepresentationPicker::ClearCurrentPreset()
```

AST · строки 373–379

```
375 Вызывает SelectedLiveLinkPreset.Reset()
376 Вызывает BuildSubjectRepDataList()
378 Возвращает FReply::Handled()
```

<a id="sym-74983"></a>

## SLiveLinkSubjectRepresentationPicker::HasCurrentPreset

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 381 · function

```
bool SLiveLinkSubjectRepresentationPicker::HasCurrentPreset() const
```

Возвращает результат SelectedLiveLinkPreset.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает SelectedLiveLinkPreset.IsValid()
```

<a id="sym-74984"></a>

## SLiveLinkSubjectRepresentationPicker::MakeSubjectRepListViewWidget

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 386 · function

```
TSharedRef<ITableRow> SLiveLinkSubjectRepresentationPicker::MakeSubjectRepListViewWidget(FLiveLinkSubjectRepresentationPickerEntryPtr Entry,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 386–390

```
388 Возвращает SNew(SLiveLinkSubjectEntryRow, OwnerTable) .Entry(Entry)
```

<a id="sym-74985"></a>

## SLiveLinkSubjectRepresentationPicker::OnSubjectRepListSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 392 · function

```
void SLiveLinkSubjectRepresentationPicker::OnSubjectRepListSelectionChanged(FLiveLinkSubjectRepresentationPickerEntryPtr Entry,ESelectInfo::Type SelectionType)
```

AST · строки 392–404

```
394 Если (Entry.IsValid())
396   Вызывает SetValue(Entry->SourceSubjectRole)
397   Записывает в CachedSourceType значение Entry->SourceType
399 Иначе
401   Вызывает SetValue(FLiveLinkSourceSubjectRole())
402   Записывает в CachedSourceType значение FText::GetEmpty()
```

<a id="sym-74986"></a>

## SLiveLinkSubjectRepresentationPicker::BuildPresetSubMenu

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 406 · function

```
TSharedRef<SWidget> SLiveLinkSubjectRepresentationPicker::BuildPresetSubMenu()
```

AST · строки 406–431

```
408 Объявляет — ULiveLinkPreset* LiveLinkPresetPtr = SelectedLiveLinkPreset.Get();
409 Объявляет — FAssetData CurrentAssetData = LiveLinkPresetPtr ? FAssetData(LiveLinkPresetPtr) : FAssetData();
411 Объявляет — TArray<const UClass*> ClassFilters;
412 Вызывает ClassFilters.Add(ULiveLinkPreset::StaticClass())
414 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
415 Вызывает MenuBuilder.AddWidget( PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(), false, false, ClassFilters, TArray<UFactory*>(), FOnShouldFilterAsset::CreateLambda([CurrentAssetData](const FAssetData& InAssetData) { return InAssetData == CurrentAssetData; }), FOnAssetSelected::CreateRaw(this, &SLiveLinkSubjectRepresentationPicker::NewPresetSelected), FSimpleDelegate() ), FText::GetEmpty(), true, false )
430 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-74987"></a>

## SLiveLinkSubjectRepresentationPicker::BuildPresetSubMenu::__anon289f6f930102

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 422 · function

```
SLiveLinkSubjectRepresentationPicker::BuildPresetSubMenu::__anon289f6f930102(const FAssetData& InAssetData)
```

Лямбда AST · строки 422–422

```
422 Захват лямбды — [CurrentAssetData]
422 Возвращает InAssetData == CurrentAssetData
```

<a id="sym-74988"></a>

## SLiveLinkSubjectRepresentationPicker::NewPresetSelected

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 433 · function

```
void SLiveLinkSubjectRepresentationPicker::NewPresetSelected(const FAssetData & AssetData)
```

AST · строки 433–448

```
435 Вызывает GWarn->BeginSlowTask(LOCTEXT("MediaProfileLoadPackage", "Loading Media Profile"), true, false)
436 Объявляет — ULiveLinkPreset* LiveLinkPresetPtr = Cast<ULiveLinkPreset>(AssetData.GetAsset());
437 Записывает в SelectedLiveLinkPreset значение LiveLinkPresetPtr
439 Вызывает BuildSubjectRepDataList()
441 Объявляет — TSharedPtr<SComboButton> SelectPresetComboButtonPin = SelectPresetComboButton.Pin();
442 Если (SelectPresetComboButtonPin)
444   Вызывает SelectPresetComboButtonPin->SetIsOpen(false)
447 Вызывает GWarn->EndSlowTask()
```

<a id="sym-74989"></a>

## SLiveLinkSubjectRepresentationPicker::OnComboTextCommitted

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 450 · function

```
void SLiveLinkSubjectRepresentationPicker::OnComboTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 450–457

```
452 Объявляет — FLiveLinkSourceSubjectRole SourceSubjectRole;
453 Записывает в SourceSubjectRole.Subject.Name значение *NewText.ToString()
454 Вызывает SetValue(SourceSubjectRole)
456 Записывает в CachedSourceType значение FText::GetEmpty()
```

<a id="sym-74990"></a>

## SLiveLinkSubjectRepresentationPicker::SetValue

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 459 · function

```
void SLiveLinkSubjectRepresentationPicker::SetValue(const SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole & InValue)
```

AST · строки 459–475

```
461 Если (OnValueChangedDelegate.IsBound())
463   Вызывает OnValueChangedDelegate.ExecuteIfBound(InValue)
465 Иначе
465   Если (ValueAttribute.IsBound())
467     Записывает в ValueAttribute значение InValue
470 Объявляет — TSharedPtr<SComboButton> PickerComboButtonPin = PickerComboButton.Pin();
471 Если (PickerComboButtonPin.IsValid())
473   Вызывает PickerComboButtonPin->SetIsOpen(false)
```

<a id="sym-74991"></a>

## SLiveLinkSubjectRepresentationPicker::BuildSubjectRepDataList

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 477 · function

```
void SLiveLinkSubjectRepresentationPicker::BuildSubjectRepDataList()
```

AST с фрагментами · строки 477–622

```
479 Вызывает SubjectRepData.Reset()
481 Объявляет — ULiveLinkPreset* LiveLinkPresetPtr = SelectedLiveLinkPreset.Get();
482 Если (LiveLinkPresetPtr)
484   Перебор — for (const FLiveLinkSubjectPreset& SubjectPreset : LiveLinkPresetPtr->GetSubjectPresets())
486     Объявляет — SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole SrcSubRole;
487     Записывает в SrcSubRole.Source значение SubjectPreset.Key.Source
488     Записывает в SrcSubRole.Subject значение SubjectPreset.Key.SubjectName
489     Записывает в SrcSubRole.Role значение SubjectPreset.Role
490     Объявляет — const FLiveLinkSourcePreset* FoundSourcePreset = nullptr;
491     Если (bShowSource)
493       Объявляет — const FGuid& SourceGuid = SubjectPreset.Key.Source;
494       Записывает в FoundSourcePreset значение LiveLinkPresetPtr->GetSourcePresets().FindByPredicate([&SourceGuid](const FLiveLinkSourcePreset& SourcePreset) { return SourcePreset.Guid == SourceGuid; })
497     Если (SrcSubRole.Role != nullptr && !SrcSubRole.Subject.IsNone())
499       Если (FoundSourcePreset)
501         Вызывает SubjectRepData.Add(MakeShared<FLiveLinkSubjectRepresentationPickerEntry>(SrcSubRole, FoundSourcePreset->SourceType, SubjectPreset.bEnabled))
503       Иначе
505         Вызывает SubjectRepData.Add(MakeShared<FLiveLinkSubjectRepresentationPickerEntry>(SrcSubRole, FText::GetEmpty(), SubjectPreset.bEnabled))
510 Иначе
510   Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
512     Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
513     Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys;
515     Если (GetSubjectsDelegate.IsBound())
517       Вызывает GetSubjectsDelegate.Execute(SubjectKeys)
519     Иначе
521       Записывает в SubjectKeys значение LiveLinkClient.GetSubjects(true, true)
524     Если (bShowSource)
526       Объявляет — TMap<FGuid, FText> UniqueSources;
527       Перебор — for (const FLiveLinkSubjectKey& Key : SubjectKeys)
529         Если (!UniqueSources.Contains(Key.Source))
531           Вызывает UniqueSources.Add(Key.Source, LiveLinkClient.GetSourceType(Key.Source))
535       Перебор — for (const FLiveLinkSubjectKey& SubjectKey : SubjectKeys)
537         Если (!SubjectKey.SubjectName.IsNone())
539           Объявляет — bool bEnabled = LiveLinkClient.IsSubjectEnabled(SubjectKey, true);
540           Объявляет — SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole SrcSubRole;
541           Записывает в SrcSubRole.Source значение SubjectKey.Source
542           Записывает в SrcSubRole.Subject значение SubjectKey.SubjectName
543           Записывает в SrcSubRole.Role значение LiveLinkClient.GetSubjectRole_AnyThread(SubjectKey)
544           Вызывает SubjectRepData.Add(MakeShared<FLiveLinkSubjectRepresentationPickerEntry>(SrcSubRole, UniqueSources[SubjectKey.Source], bEnabled))
548       Операция — struct FEntryLess { FORCEINLINE bool operator()(const FLiveLinkSubjectRepresentationPickerEntryPtr& A, const FLiveLinkSubjectRepresentationPickerEntryPtr& B) const { return A->SourceSubjectRole.Source < B->SourceSubjectRole.Source && A->SourceSubjectRole.Subject.Name.Compare(B->SourceSubjectRole.Subject.Name) < 0; } }
555       Вызывает SubjectRepData.Sort(FEntryLess())
557     Иначе
559       Объявляет — TMap<FLiveLinkSubjectName, int32> UniqueSubjectName;
560       Перебор — for(const FLiveLinkSubjectKey& Key : SubjectKeys)
562         Если (!Key.SubjectName.IsNone())
564           Объявляет — int32* FoundValue = UniqueSubjectName.Find(Key.SubjectName);
565           Если (FoundValue)
567             Операция — ++(*FoundValue)
569           Иначе
571             Вызывает UniqueSubjectName.Add(Key.SubjectName, 1)
576       Перебор — for (const auto& Item : UniqueSubjectName)
578         Объявляет — bool bEnabled = LiveLinkClient.IsSubjectEnabled(Item.Key);
580         Объявляет — SLiveLinkSubjectRepresentationPicker::FLiveLinkSourceSubjectRole SrcSubRole;
581         Записывает в SrcSubRole.Subject значение Item.Key
582         Записывает в SrcSubRole.Role значение LiveLinkClient.GetSubjectRole_AnyThread(Item.Key)
584         Если (SrcSubRole.Role == nullptr && Item.Value != 1)
586           Объявляет — bool bIsFirstEntry = true;
587           Перебор — for (const FLiveLinkSubjectKey& Key : SubjectKeys)
589             Если (Key.SubjectName == Item.Key)
591               Объявляет — TSubclassOf<ULiveLinkRole> NewRole = LiveLinkClient.GetSubjectRole_AnyThread(Key);
592               Если (!bIsFirstEntry && SrcSubRole.Role != NewRole)
594                 Записывает в SrcSubRole.Role значение nullptr
595                 Выходит из ближайшего цикла или switch — break;
598               Записывает в bIsFirstEntry значение false
599               Записывает в SrcSubRole.Role значение NewRole
603         Вызывает SubjectRepData.Add(MakeShared<FLiveLinkSubjectRepresentationPickerEntry>(SrcSubRole, FText::GetEmpty(), bEnabled))
606       Операция — struct FEntryLess { FORCEINLINE bool operator()(const FLiveLinkSubjectRepresentationPickerEntryPtr& A, const FLiveLinkSubjectRepresentationPickerEntryPtr& B) const { return A->SourceSubjectRole.Subject.Name.Compare(B->SourceSubjectRole.Subject.Name) < 0; } }
613       Вызывает SubjectRepData.Sort(FEntryLess())
617 Объявляет — TSharedPtr<SListView<FLiveLinkSubjectRepresentationPickerEntryPtr>> SubjectListViewPin = SubjectListView.Pin();
618 Если (SubjectListViewPin.IsValid())
620   Вызывает SubjectListViewPin->RebuildList()
```

<a id="sym-74992"></a>

## SLiveLinkSubjectRepresentationPicker::BuildSubjectRepDataList::__anon289f6f930202

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 494 · function

```
SLiveLinkSubjectRepresentationPicker::BuildSubjectRepDataList::__anon289f6f930202(const FLiveLinkSourcePreset& SourcePreset)
```

Лямбда AST · строки 494–494

```
494 Захват лямбды — [&SourceGuid]
494 Возвращает SourcePreset.Guid == SourceGuid
```

<a id="sym-74993"></a>

## SLiveLinkSubjectRepresentationPicker::BuildSubjectRepDataList::FEntryLess::operator ()

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 550 · function

```
bool SLiveLinkSubjectRepresentationPicker::BuildSubjectRepDataList::FEntryLess::operator ()(const FLiveLinkSubjectRepresentationPickerEntryPtr & A,const FLiveLinkSubjectRepresentationPickerEntryPtr & B) const
```

AST · строки 550–553

```
552 Возвращает A->SourceSubjectRole.Source < B->SourceSubjectRole.Source && A->SourceSubjectRole.Subject.Name.Compare(B->SourceSubjectRole.Subject.Name) < 0
```

<a id="sym-74994"></a>

## SLiveLinkSubjectRepresentationPicker::BuildSubjectRepDataList::FEntryLess::operator ()

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/SLiveLinkSubjectRepresentationPicker.cpp, строка 608 · function

```
bool SLiveLinkSubjectRepresentationPicker::BuildSubjectRepDataList::FEntryLess::operator ()(const FLiveLinkSubjectRepresentationPickerEntryPtr & A,const FLiveLinkSubjectRepresentationPickerEntryPtr & B) const
```

AST · строки 608–611

```
610 Возвращает A->SourceSubjectRole.Subject.Name.Compare(B->SourceSubjectRole.Subject.Name) < 0
```

<a id="sym-74995"></a>

## FSequencerTrackFilter_LiveLinkFilterCommands::FSequencerTrackFilter_LiveLinkFilterCommands

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.cpp, строка 19 · function

```
FSequencerTrackFilter_LiveLinkFilterCommands::FSequencerTrackFilter_LiveLinkFilterCommands()
```

AST · строки 19–25

```
20 Инициализирует — : TCommands<FSequencerTrackFilter_LiveLinkFilterCommands>( TEXT("FSequencerTrackFilter_LiveLink"), LOCTEXT("FSequencerTrackFilter_LiveLink", "Live Link Filters"), NAME_None, FAppStyle::GetAppStyleSetName())
25 Пустое тело функции.
```

<a id="sym-74996"></a>

## FSequencerTrackFilter_LiveLinkFilterCommands::RegisterCommands

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.cpp, строка 29 · function

```
void FSequencerTrackFilter_LiveLinkFilterCommands::RegisterCommands()
```

AST · строки 29–32

```
31 Вызывает UI_COMMAND(ToggleFilter_LiveLink, "Toggle Live Link Filter", "Toggle the filter for Live Link tracks", EUserInterfaceActionType::ToggleButton, FInputChord())
```

<a id="sym-74997"></a>

## FSequencerTrackFilter_LiveLink::FSequencerTrackFilter_LiveLink

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.cpp, строка 41 · function

```
FSequencerTrackFilter_LiveLink::FSequencerTrackFilter_LiveLink(ISequencerTrackFilters & InFilterInterface,TSharedPtr<FFilterCategory> InCategory=nullptr)
```

AST · строки 41–46

```
42 Инициализирует — : FSequencerTrackFilter_ClassType<UMovieSceneLiveLinkTrack>(InFilterInterface, InCategory) , BindingCount(0)
45 Вызывает FSequencerTrackFilter_LiveLinkFilterCommands::Register()
```

<a id="sym-74998"></a>

## FSequencerTrackFilter_LiveLink::~FSequencerTrackFilter_LiveLink

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.cpp, строка 48 · function

```
FSequencerTrackFilter_LiveLink::~FSequencerTrackFilter_LiveLink()
```

AST · строки 48–55

```
50 Операция — BindingCount--
51 Если (BindingCount < 1)
53   Вызывает FSequencerTrackFilter_LiveLinkFilterCommands::Unregister()
```

<a id="sym-74999"></a>

## FSequencerTrackFilter_LiveLink::GetName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.cpp, строка 58 · function

```
FString FSequencerTrackFilter_LiveLink::GetName() const
```

Возвращает результат TEXT с аргументами "LiveLink". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает TEXT("LiveLink")
```

<a id="sym-75000"></a>

## FSequencerTrackFilter_LiveLink::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLinkEditor/Private/Sequencer/LiveLinkSequencerFilters.cpp, строка 62 · function

```
FText FSequencerTrackFilter_LiveLink::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SequencerTrackFilter_LiveLink", "Live Link". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает LOCTEXT("SequencerTrackFilter_LiveLink", "Live Link")
```

