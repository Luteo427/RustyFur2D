# Записи 1379001–1380000

[По модулям](README.md) · [Предыдущий том](symbols-1379.md) · [Следующий том](symbols-1381.md)

<a id="sym-1379001"></a>

## FObjectReplicator::CallProcessEventForReceivedRPC

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 370 · prototype

```
void FObjectReplicator::CallProcessEventForReceivedRPC(UObject * Object,UFunction * Function,uint8 * Params)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324620)

<a id="sym-1379002"></a>

## FScopedActorRoleSwap::FScopedActorRoleSwap

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 376 · prototype

```
FScopedActorRoleSwap::FScopedActorRoleSwap(AActor * InActor)
```

[Разбор связанной реализации](symbols-1325.md#sym-1324644)

<a id="sym-1379003"></a>

## FScopedActorRoleSwap::~FScopedActorRoleSwap

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 377 · prototype

```
FScopedActorRoleSwap::~FScopedActorRoleSwap()
```

[Разбор связанной реализации](symbols-1325.md#sym-1324645)

<a id="sym-1379004"></a>

## FScopedActorRoleSwap::FScopedActorRoleSwap

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 379 · prototype

```
FScopedActorRoleSwap::FScopedActorRoleSwap(const FScopedActorRoleSwap &)
```

Явное объявление · строки 379–379

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379005"></a>

## FScopedActorRoleSwap::operator =

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 380 · prototype

```
FScopedActorRoleSwap & FScopedActorRoleSwap::operator =(const FScopedActorRoleSwap &)
```

Явное объявление · строки 380–380

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1379006"></a>

## FScopedActorRoleSwap::FScopedActorRoleSwap

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 382 · function

```
FScopedActorRoleSwap::FScopedActorRoleSwap(FScopedActorRoleSwap && Other)
```

AST · строки 382–386

```
384 Записывает в Actor значение Other.Actor
385 Записывает в Other.Actor значение nullptr
```

<a id="sym-1379007"></a>

## FScopedActorRoleSwap::operator =

Source/Runtime/Engine/Public/Net/DataReplication.h, строка 387 · function

```
FScopedActorRoleSwap & FScopedActorRoleSwap::operator =(FScopedActorRoleSwap && Other)
```

Границы Ctags · строки 387–392

```
389 Записывает в Actor значение Other.Actor
390 Записывает в Other.Actor значение nullptr
391 Возвращает *this
```

<a id="sym-1379008"></a>

## UE::Net::FDefaultFaultHandler::InitFaultRecovery

Source/Runtime/Engine/Public/Net/DefaultFaultHandler.h, строка 31 · prototype

```
void UE::Net::FDefaultFaultHandler::InitFaultRecovery(FNetConnectionFaultRecoveryBase * InFaultRecovery)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339470)

<a id="sym-1379009"></a>

## UE::Net::FDefaultFaultHandler::HandleNetResult

Source/Runtime/Engine/Public/Net/DefaultFaultHandler.h, строка 33 · prototype

```
EHandleNetResult UE::Net::FDefaultFaultHandler::HandleNetResult(FNetResult && InResult)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339471)

<a id="sym-1379010"></a>

## UE::Net::ShouldUseIrisReplication

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 28 · prototype

```
bool UE::Net::ShouldUseIrisReplication(const UObject * Actor)
```

Комментарий исходника

```
If actor should be replicated using IRIS or old replication system
```

<a id="sym-1379011"></a>

## UE::Net::LexToString

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 47 · prototype

```
const TCHAR * UE::Net::LexToString(EStopReplicatingReason Reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1379012"></a>

## FStopReplicatingActorParams::FStopReplicatingActorParams

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 81 · prototype

```
FStopReplicatingActorParams::FStopReplicatingActorParams(EEndPlayReason::Type)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339519)

<a id="sym-1379013"></a>

## UEngineReplicationBridge::UEngineReplicationBridge

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 95 · prototype

```
UEngineReplicationBridge::UEngineReplicationBridge()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339520)

<a id="sym-1379014"></a>

## UEngineReplicationBridge::Create

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 98 · prototype

```
UEngineReplicationBridge * UEngineReplicationBridge::Create(UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339539)

<a id="sym-1379015"></a>

## UEngineReplicationBridge::SetNetDriver

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 101 · prototype

```
void UEngineReplicationBridge::SetNetDriver(UNetDriver * const InNetDriver)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339534)

Комментарий исходника

```
Sets the net driver for the bridge.
```

<a id="sym-1379016"></a>

## UEngineReplicationBridge::GetNetDriver

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 104 · function

```
UNetDriver * UEngineReplicationBridge::GetNetDriver() const
```

AST · строки 104–104

```
104 Возвращает NetDriver
```

<a id="sym-1379017"></a>

## UEngineReplicationBridge::StartReplicatingActor

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 107 · prototype

```
FNetRefHandle UEngineReplicationBridge::StartReplicatingActor(AActor * Instance)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339527)

Комментарий исходника

```
Begin replication of an actor and its registered ActorComponents and SubObjects.
```

<a id="sym-1379018"></a>

## UEngineReplicationBridge::StopReplicatingActor

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 110 · prototype

```
void UEngineReplicationBridge::StopReplicatingActor(AActor * Actor,const FStopReplicatingActorParams & Params)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339530)

Комментарий исходника

```
Stop replicating an actor. This will destroy the handle of the actor and those of it's compponents and subobjects.
```

<a id="sym-1379019"></a>

## UEngineReplicationBridge::ConvertToEndReplicationFlags

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 113 · prototype

```
EEndReplicationFlags UEngineReplicationBridge::ConvertToEndReplicationFlags(UE::Net::EStopReplicatingReason StopReplicatingReason) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339531)

Комментарий исходника

```
Convert StopReplication reason to EndReplicationFlags
```

<a id="sym-1379020"></a>

## UEngineReplicationBridge::StartReplicatingComponent

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 119 · prototype

```
FNetRefHandle UEngineReplicationBridge::StartReplicatingComponent(FNetRefHandle RootObjectHandle,UActorComponent * ActorComponent)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339528)

Комментарий исходника

```
Begin replication of an ActorComponent and its registered SubObjects, 
if the ActorComponent already is replicated any set NetObjectConditions will be updated.
```

<a id="sym-1379021"></a>

## UEngineReplicationBridge::StartReplicatingSubObject

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 122 · prototype

```
FNetRefHandle UEngineReplicationBridge::StartReplicatingSubObject(UObject * SubObject,const FSubObjectReplicationParams & Params)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339529)

Комментарий исходника

```
Begin replication of a subobject.
```

<a id="sym-1379022"></a>

## UEngineReplicationBridge::StopReplicatingComponent

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 125 · prototype

```
void UEngineReplicationBridge::StopReplicatingComponent(UActorComponent * ActorComponent,EEndReplicationFlags EndReplicationFlags=EEndReplicationFlags::None)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339532)

Комментарий исходника

```
Stop replicating an ActorComponent and its associated SubObjects.
```

<a id="sym-1379023"></a>

## UEngineReplicationBridge::GetObjectReferencePackageMap

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 128 · function

```
UIrisObjectReferencePackageMap * UEngineReplicationBridge::GetObjectReferencePackageMap() const
```

AST · строки 128–128

```
128 Возвращает ObjectReferencePackageMap
```

<a id="sym-1379024"></a>

## UEngineReplicationBridge::SendErrorWithNetRefHandle

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 131 · prototype

```
void UEngineReplicationBridge::SendErrorWithNetRefHandle(UE::Net::ENetRefHandleError ErrorType,FNetRefHandle RefHandle,uint32 ConnectionId,TConstArrayView<const FNetRefHandle> ExtraNetRefHandle={},const UE::Net::FNetErrorContext & ErrorContext=UE::Net::FNetErrorContext ())
```

[Разбор связанной реализации](symbols-1340.md#sym-1339550)

Комментарий исходника

```
Tell the remote connection that we detected a reading error with a specific replicated object
```

<a id="sym-1379025"></a>

## UEngineReplicationBridge::AddRootObjectToLevelGroup

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 135 · prototype

```
void UEngineReplicationBridge::AddRootObjectToLevelGroup(const UObject * RootObject,const ULevel * Level)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339553)

Комментарий исходника

```
Add the rootobject to the level's filter group so it will only be relevant if the connection has that level streamed in.
```

<a id="sym-1379026"></a>

## UEngineReplicationBridge::AddRootObjectToContainerGroup

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 138 · prototype

```
void UEngineReplicationBridge::AddRootObjectToContainerGroup(const UObject * RootObject,const UObject * Container)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339554)

Комментарий исходника

```
Add the root object to the container's filter group so it will only be relevant if the connection has that container streamed in.
```

<a id="sym-1379027"></a>

## UEngineReplicationBridge::ActorChangedLevel

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 141 · prototype

```
void UEngineReplicationBridge::ActorChangedLevel(const AActor * Actor,const ULevel * PreviousLevel)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339551)

Комментарий исходника

```
Updates the level group for an actor that changed levels
```

<a id="sym-1379028"></a>

## UEngineReplicationBridge::OnNetUpdateFrequencyChanged

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 144 · prototype

```
void UEngineReplicationBridge::OnNetUpdateFrequencyChanged(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339552)

Комментарий исходника

```
Called when NetUpdateFrequency has changed on the Actor.
```

<a id="sym-1379029"></a>

## UEngineReplicationBridge::WakeUpObjectInstantiatedFromRemote

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 146 · prototype

```
void UEngineReplicationBridge::WakeUpObjectInstantiatedFromRemote(AActor * Actor) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339542)

<a id="sym-1379030"></a>

## UEngineReplicationBridge::ConsumeNetMetrics

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 153 · prototype

```
void UEngineReplicationBridge::ConsumeNetMetrics(TArray<FAnalyticsEventAttribute> & OutAttrs)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339556)

Комментарий исходника

```
Add relevant network metrics gathered since the last call to ConsumeNetMetrics.
Any periodic stat will be reset here too.
@param OutAttrs A list of Name/Value pairings that will be sent to an AnalyticsProvider
```

<a id="sym-1379031"></a>

## UEngineReplicationBridge::GetActorFactoryId

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 156 · function

```
UE::Net::FNetObjectFactoryId UEngineReplicationBridge::GetActorFactoryId() const
```

AST · строки 156–156

```
156 Возвращает ActorFactoryId
```

<a id="sym-1379032"></a>

## UEngineReplicationBridge::GetSubObjectFactoryId

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 159 · function

```
UE::Net::FNetObjectFactoryId UEngineReplicationBridge::GetSubObjectFactoryId() const
```

AST · строки 159–159

```
159 Возвращает SubObjectFactoryId
```

<a id="sym-1379033"></a>

## UEngineReplicationBridge::AllowExecutePreReplication

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 162 · prototype

```
bool UEngineReplicationBridge::AllowExecutePreReplication() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339557)

Комментарий исходника

```
Return true if AActor::PreReplication() will be called on replicated objects (default: true).
```

<a id="sym-1379034"></a>

## UEngineReplicationBridge::OnPreSeamlessTravelGarbageCollect

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 166 · prototype

```
void UEngineReplicationBridge::OnPreSeamlessTravelGarbageCollect()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339526)

Комментарий исходника

```
UReplicationBridge
```

<a id="sym-1379035"></a>

## UEngineReplicationBridge::Initialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 169 · prototype

```
void UEngineReplicationBridge::Initialize(UReplicationSystem * ReplicationSystem)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339521)

Комментарий исходника

```
UObjectReplicationBridge
```

<a id="sym-1379036"></a>

## UEngineReplicationBridge::Deinitialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 170 · prototype

```
void UEngineReplicationBridge::Deinitialize()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339525)

<a id="sym-1379037"></a>

## UEngineReplicationBridge::GetInitialDependencies

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 171 · prototype

```
void UEngineReplicationBridge::GetInitialDependencies(FNetRefHandle Handle,FNetDependencyInfoArray & OutDependencies) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339533)

<a id="sym-1379038"></a>

## UEngineReplicationBridge::RemapPathForPIE

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 172 · prototype

```
bool UEngineReplicationBridge::RemapPathForPIE(uint32 ConnectionId,FString & Path,bool bReading) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339537)

<a id="sym-1379039"></a>

## UEngineReplicationBridge::ObjectContainerHasFinishedLoading

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 173 · prototype

```
bool UEngineReplicationBridge::ObjectContainerHasFinishedLoading(UObject * Object) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339538)

<a id="sym-1379040"></a>

## UEngineReplicationBridge::OnProtocolMismatchDetected

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 174 · prototype

```
void UEngineReplicationBridge::OnProtocolMismatchDetected(FNetRefHandle ObjectHandle,const TArray<uint8> & CDOStateBytes)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339548)

<a id="sym-1379041"></a>

## UEngineReplicationBridge::OnProtocolMismatchReported

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 175 · prototype

```
void UEngineReplicationBridge::OnProtocolMismatchReported(FNetRefHandle RefHandle,uint32 ConnectionId,const TArray<uint8> & ClientCDOStateBytes)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339549)

<a id="sym-1379042"></a>

## UEngineReplicationBridge::CanCreateDestructionInfo

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 176 · prototype

```
bool UEngineReplicationBridge::CanCreateDestructionInfo() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339540)

<a id="sym-1379043"></a>

## UEngineReplicationBridge::IsClassReplicatedByDefault

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 179 · prototype

```
bool UEngineReplicationBridge::IsClassReplicatedByDefault(const UClass * Class) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339541)

Комментарий исходника

```
Returns true if the class is derived from Actor and its CDO has set bReplicates.
```

<a id="sym-1379044"></a>

## UEngineReplicationBridge::PrintConnectionInfo

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 181 · prototype

```
FString UEngineReplicationBridge::PrintConnectionInfo(uint32 ConnectionId) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339555)

<a id="sym-1379045"></a>

## UEngineReplicationBridge::OnMaxTickRateChanged

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 194 · prototype

```
void UEngineReplicationBridge::OnMaxTickRateChanged(UNetDriver * InNetDriver,int32 NewMaxTickRate,int32 OldMaxTickRate)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339536)

<a id="sym-1379046"></a>

## UEngineReplicationBridge::AllowReplicationOfActorsWithAnyRole

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 197 · prototype

```
bool UEngineReplicationBridge::AllowReplicationOfActorsWithAnyRole() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339558)

Комментарий исходника

```
Return true if actors that have a local role other than ROLE_Authority can be replicated to clients (default: false).
```

<a id="sym-1379047"></a>

## UEngineReplicationBridge::CancelDeferredActor

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 200 · prototype

```
void UEngineReplicationBridge::CancelDeferredActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339559)

Комментарий исходника

```
Cancel a start or stop replicating request for an actor.
```

<a id="sym-1379048"></a>

## UEngineReplicationBridge::CancelDeferredComponent

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 203 · prototype

```
void UEngineReplicationBridge::CancelDeferredComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339560)

Комментарий исходника

```
Cancel a start or stop replicating request for a component.
```

<a id="sym-1379049"></a>

## UEngineReplicationBridge::StartReplicatingActorDefer

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 239 · prototype

```
void UEngineReplicationBridge::StartReplicatingActorDefer(AActor * Instance)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339543)

Комментарий исходника

```
Deferred versions of the following functions:
StartReplicatingActor()
StopReplicatingActor()
StartReplicatingComponent()
StopReplicatingComponent()

These functions will be deferred until FlushDeferred() is called.

For any given actor or component, start can only be called if the object isn't already registered
in the replication system or stop has been previously deferred; and stop can only be called if the
object is already registered in the replication system or start has been previously deferred.

When FlushDeferred() is called, two calls to start and stop for the same actor or component will
cancel out so neither action is performed.

If StopReplicatingActorDefer() gets called in FlushDeferred() then it will use the value of 
FStopReplicatingActorParams from the last call to StopReplicatingActorDefer().

If StartReplicatingComponentDefer() gets called in FlushDeferred() then it will use the value of
AActor* from the last call to StartReplicatingComponentDefer().

E.g. 
	Assume these functions are called in order:
	StopReplicatingActorDefer(MyActor, StopParams1)
	StartReplicatingActorDefer(MyActor)
	StopReplicatingActorDefer(MyActor, StopParams2)

When calling FlushDeferred() then StopReplicatingActor() will be called for MyActor since it 
has the greater call count, and it will use the argument StopParams2 because that was the argument
from the last call to StopReplicatingActorDefer().

The order of deferred calls is not currently guaranteed when processed in FlushDeferred().
```

<a id="sym-1379050"></a>

## UEngineReplicationBridge::StopReplicatingActorDefer

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 240 · prototype

```
void UEngineReplicationBridge::StopReplicatingActorDefer(AActor * Instance,const FStopReplicatingActorParams & Params)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339544)

<a id="sym-1379051"></a>

## UEngineReplicationBridge::StartReplicatingComponentDefer

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 241 · prototype

```
void UEngineReplicationBridge::StartReplicatingComponentDefer(const UObject * RootObject,UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339545)

<a id="sym-1379052"></a>

## UEngineReplicationBridge::StopReplicatingComponentDefer

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 242 · prototype

```
void UEngineReplicationBridge::StopReplicatingComponentDefer(UActorComponent * Component,EEndReplicationFlags EndReplicationFlags)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339546)

<a id="sym-1379053"></a>

## UEngineReplicationBridge::FlushDeferred

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/EngineReplicationBridge.h, строка 245 · prototype

```
void UEngineReplicationBridge::FlushDeferred()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339547)

Комментарий исходника

```
Process all deferred function calls.
```

<a id="sym-1379054"></a>

## UE::Net::FBaseActorNetCreationHeader::IsDynamic

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 36 · prototype

```
bool UE::Net::FBaseActorNetCreationHeader::IsDynamic() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1379055"></a>

## UE::Net::FBaseActorNetCreationHeader::IsPreregistered

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 38 · prototype

```
bool UE::Net::FBaseActorNetCreationHeader::IsPreregistered() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1379056"></a>

## UE::Net::FBaseActorNetCreationHeader::GetFactorySpawnFlags

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 40 · prototype

```
EActorNetSpawnInfoFlags UE::Net::FBaseActorNetCreationHeader::GetFactorySpawnFlags(const UNetActorFactory * ActorFactory) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339576)

<a id="sym-1379057"></a>

## UE::Net::FBaseActorNetCreationHeader::Serialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 42 · prototype

```
bool UE::Net::FBaseActorNetCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339577)

<a id="sym-1379058"></a>

## UE::Net::FBaseActorNetCreationHeader::Deserialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 43 · prototype

```
bool UE::Net::FBaseActorNetCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339578)

<a id="sym-1379059"></a>

## UE::Net::FStaticActorNetCreationHeader::IsDynamic

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 62 · function

```
bool UE::Net::FStaticActorNetCreationHeader::IsDynamic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 62–65

```
64 Возвращает false
```

<a id="sym-1379060"></a>

## UE::Net::FStaticActorNetCreationHeader::IsPreregistered

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 67 · function

```
bool UE::Net::FStaticActorNetCreationHeader::IsPreregistered() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-1379061"></a>

## UE::Net::FStaticActorNetCreationHeader::Serialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 72 · prototype

```
bool UE::Net::FStaticActorNetCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339579)

<a id="sym-1379062"></a>

## UE::Net::FStaticActorNetCreationHeader::Deserialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 73 · prototype

```
bool UE::Net::FStaticActorNetCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339580)

<a id="sym-1379063"></a>

## UE::Net::FStaticActorNetCreationHeader::ToString

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 75 · prototype

```
FString UE::Net::FStaticActorNetCreationHeader::ToString() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339581)

<a id="sym-1379064"></a>

## UE::Net::FDynamicActorNetCreationHeader::FActorNetSpawnInfo::FActorNetSpawnInfo

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 96 · function

```
UE::Net::FDynamicActorNetCreationHeader::FActorNetSpawnInfo::FActorNetSpawnInfo()
```

AST · строки 96–101

```
97 Инициализирует — : Location(EForceInit::ForceInitToZero) , Rotation(EForceInit::ForceInitToZero) , Scale(FVector::OneVector) , Velocity(EForceInit::ForceInitToZero)
101 Пустое тело функции.
```

<a id="sym-1379065"></a>

## UE::Net::FDynamicActorNetCreationHeader::IsDynamic

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 111 · function

```
bool UE::Net::FDynamicActorNetCreationHeader::IsDynamic() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–114

```
113 Возвращает true
```

<a id="sym-1379066"></a>

## UE::Net::FDynamicActorNetCreationHeader::IsPreregistered

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 116 · function

```
bool UE::Net::FDynamicActorNetCreationHeader::IsPreregistered() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–119

```
118 Возвращает false
```

<a id="sym-1379067"></a>

## UE::Net::FDynamicActorNetCreationHeader::ToString

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 121 · prototype

```
FString UE::Net::FDynamicActorNetCreationHeader::ToString() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339584)

<a id="sym-1379068"></a>

## UE::Net::FDynamicActorNetCreationHeader::Serialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 123 · prototype

```
bool UE::Net::FDynamicActorNetCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339582)

<a id="sym-1379069"></a>

## UE::Net::FDynamicActorNetCreationHeader::Deserialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 124 · prototype

```
bool UE::Net::FDynamicActorNetCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339583)

<a id="sym-1379070"></a>

## UE::Net::FPreRegisteredActorNetCreationHeader::IsDynamic

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 149 · function

```
bool UE::Net::FPreRegisteredActorNetCreationHeader::IsDynamic() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 149–152

```
151 Возвращает true
```

<a id="sym-1379071"></a>

## UE::Net::FPreRegisteredActorNetCreationHeader::IsPreregistered

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 154 · function

```
bool UE::Net::FPreRegisteredActorNetCreationHeader::IsPreregistered() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 154–157

```
156 Возвращает true
```

<a id="sym-1379072"></a>

## UE::Net::FPreRegisteredActorNetCreationHeader::Serialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 159 · prototype

```
bool UE::Net::FPreRegisteredActorNetCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339585)

<a id="sym-1379073"></a>

## UE::Net::FPreRegisteredActorNetCreationHeader::Deserialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 160 · prototype

```
bool UE::Net::FPreRegisteredActorNetCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339586)

<a id="sym-1379074"></a>

## UE::Net::FPreRegisteredActorNetCreationHeader::ToString

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 162 · prototype

```
FString UE::Net::FPreRegisteredActorNetCreationHeader::ToString() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339587)

<a id="sym-1379075"></a>

## UNetActorFactory::GetFactoryName

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 177 · prototype

```
FName UNetActorFactory::GetFactoryName()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339562)

<a id="sym-1379076"></a>

## UNetActorFactory::OnInit

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 181 · prototype

```
void UNetActorFactory::OnInit()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339563)

<a id="sym-1379077"></a>

## UNetActorFactory::InstantiateReplicatedObjectFromHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 183 · prototype

```
FInstantiateResult UNetActorFactory::InstantiateReplicatedObjectFromHeader(const FInstantiateContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339569)

<a id="sym-1379078"></a>

## UNetActorFactory::PostInstantiation

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 185 · prototype

```
void UNetActorFactory::PostInstantiation(const FPostInstantiationContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339570)

<a id="sym-1379079"></a>

## UNetActorFactory::PostInit

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 187 · prototype

```
void UNetActorFactory::PostInit(const FPostInitContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339571)

<a id="sym-1379080"></a>

## UNetActorFactory::SubObjectCreatedFromReplication

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 189 · prototype

```
void UNetActorFactory::SubObjectCreatedFromReplication(UE::Net::FNetRefHandle RootObject,UE::Net::FNetRefHandle SubObjectCreated)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339572)

<a id="sym-1379081"></a>

## UNetActorFactory::SubObjectDetachedFromReplication

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 191 · prototype

```
void UNetActorFactory::SubObjectDetachedFromReplication(const FDetachContext & Context,const FSubObjectDetachContext & SubObjectContext)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339573)

<a id="sym-1379082"></a>

## UNetActorFactory::DetachedFromReplication

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 192 · prototype

```
void UNetActorFactory::DetachedFromReplication(const FDetachContext & Context,const TOptional<FSubObjectDetachContext> & SubObjectContext)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339574)

<a id="sym-1379083"></a>

## UNetActorFactory::GetWorldInfo

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 194 · prototype

```
TOptional<FWorldInfoData> UNetActorFactory::GetWorldInfo(const FWorldInfoContext & Context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1379084"></a>

## UNetActorFactory::FillRootObjectReplicationParams

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 198 · prototype

```
void UNetActorFactory::FillRootObjectReplicationParams(const UE::Net::FRootObjectReplicationParamsContext & Context,UE::Net::FRootObjectReplicationParams & OutParams)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339564)

<a id="sym-1379085"></a>

## UNetActorFactory::CreateAndFillHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 200 · prototype

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetActorFactory::CreateAndFillHeader(UE::Net::FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339565)

<a id="sym-1379086"></a>

## UNetActorFactory::CreateAndDeserializeHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 201 · prototype

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetActorFactory::CreateAndDeserializeHeader(const UE::Net::FCreationHeaderContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339568)

<a id="sym-1379087"></a>

## UNetActorFactory::SerializeHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 203 · prototype

```
bool UNetActorFactory::SerializeHeader(const UE::Net::FCreationHeaderContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339567)

<a id="sym-1379088"></a>

## UNetActorFactory::FillHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetActorFactory.h, строка 208 · prototype

```
bool UNetActorFactory::FillHeader(UE::Net::FBaseActorNetCreationHeader * BaseHeader,UE::Net::FNetRefHandle Handle,AActor * Actor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339566)

Комментарий исходника

```
Fill the required header information
```

<a id="sym-1379089"></a>

## UE::Net::InitEngineNetObjectFactories

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetEngineFactories.h, строка 7 · prototype

```
void UE::Net::InitEngineNetObjectFactories()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339588)

<a id="sym-1379090"></a>

## UE::Net::ShutdownEngineNetObjectFactories

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetEngineFactories.h, строка 8 · prototype

```
void UE::Net::ShutdownEngineNetObjectFactories()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339589)

<a id="sym-1379091"></a>

## UE::Net::FNetRootObjectAdapter::FNetRootObjectAdapter

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 65 · prototype

```
UE::Net::FNetRootObjectAdapter::FNetRootObjectAdapter()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1379092"></a>

## UE::Net::FNetRootObjectAdapter::FNetRootObjectAdapter

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 66 · prototype

```
UE::Net::FNetRootObjectAdapter::FNetRootObjectAdapter(const FRootObjectSettings & Settings)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339590)

<a id="sym-1379093"></a>

## UE::Net::FNetRootObjectAdapter::InitAdapter

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 69 · prototype

```
void UE::Net::FNetRootObjectAdapter::InitAdapter(UObject * ReplicatedObject)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339591)

Комментарий исходника

```
Initialize the adapter with the object it will be responsible to replicate
```

<a id="sym-1379094"></a>

## UE::Net::FNetRootObjectAdapter::DeinitAdapter

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 72 · prototype

```
void UE::Net::FNetRootObjectAdapter::DeinitAdapter()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339592)

Комментарий исходника

```
Deinitialize the adapter and clear references
```

<a id="sym-1379095"></a>

## UE::Net::FNetRootObjectAdapter::Configure

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 78 · prototype

```
void UE::Net::FNetRootObjectAdapter::Configure(const FRootObjectSettings & Settings)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339593)

Комментарий исходника

```
Configure how the object will be replicated. @See FRootObjectSettings for available options. 
The default behavior is the object will be Always Relevant.
```

<a id="sym-1379096"></a>

## UE::Net::FNetRootObjectAdapter::SetAttachedLevel

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 97 · prototype

```
void UE::Net::FNetRootObjectAdapter::SetAttachedLevel(ULevel * Level,ELevelValidation LevelValidation=ELevelValidation::All)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339594)

Комментарий исходника

```
Every object needs to be assigned to a ULevel to know which UWorld->ReplicationSystem it will be added to. 
The level will also be used to set level filtering logic to replicate the object only to clients that loaded the level locally.
This must be called early if your object will be replicated conditionally via RelevantWith
Note: if you don't have a specific level you can use the World->PersistentLevel.

@param Level: The level under which the object resides
@param LevelValidation: Use this to skip unecessary validations
```

<a id="sym-1379097"></a>

## UE::Net::FNetRootObjectAdapter::StartReplication

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 103 · prototype

```
void UE::Net::FNetRootObjectAdapter::StartReplication(ULevel * Level=nullptr)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339599)

Комментарий исходника

```
Start replicating the object. This will cause the UNetRootObjectFactory to look for an INetRootObjectFactoryExtension for the class to retrieve the replication details.
@param Level: Level the object is a part of. Can be set to null if SetAttachedLevel was previously set of if you want to use the ReplicatedObject's Level found via his outer chain.
```

<a id="sym-1379098"></a>

## UE::Net::FNetRootObjectAdapter::StopReplication

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 106 · prototype

```
void UE::Net::FNetRootObjectAdapter::StopReplication()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339601)

Комментарий исходника

```
Stop replicating the object.
```

<a id="sym-1379099"></a>

## UE::Net::FNetRootObjectAdapter::RelevantWith

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 113 · prototype

```
void UE::Net::FNetRootObjectAdapter::RelevantWith(const UObject * OtherReplicatedObject)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339603)

Комментарий исходника

```
Start replicating the object but make it relevant only via another replicated object.
You can have relevancy links to multiple different objects. As long as of those is relevant to a client then this object will be too.
@OtherReplicatedObject:  A replicated object we want to be tie our relevancy status to. If it's a subobject, we will use it's root object instead.
```

<a id="sym-1379100"></a>

## UE::Net::FNetRootObjectAdapter::RemoveRelevantWith

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 119 · prototype

```
void UE::Net::FNetRootObjectAdapter::RemoveRelevantWith(const UObject * OtherReplicatedObject)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339605)

Комментарий исходника

```
Remove the relevancy dependency between our object and another replicated object.
@OtherReplicatedObject: The replicated object this object was set to be relevant with
```

<a id="sym-1379101"></a>

## UE::Net::FNetRootObjectAdapter::GetNetFactoryName

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 122 · prototype

```
FName UE::Net::FNetRootObjectAdapter::GetNetFactoryName() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339595)

Комментарий исходника

```
The netobject factory to use with this rootobject. By default it will use the UNetRootObjectFactory.
```

<a id="sym-1379102"></a>

## UE::Net::FNetRootObjectAdapter::SetNetFactoryName

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 125 · prototype

```
void UE::Net::FNetRootObjectAdapter::SetNetFactoryName(FName InFactoryName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339596)

Комментарий исходника

```
Set to use a netobject factory different from the default. Must be set before replication starts.
```

<a id="sym-1379103"></a>

## UE::Net::FNetRootObjectAdapter::FillRootObjectReplicationParams

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 131 · prototype

```
void UE::Net::FNetRootObjectAdapter::FillRootObjectReplicationParams(const UE::Net::FRootObjectReplicationParamsContext & Context,UE::Net::FRootObjectReplicationParams & OutParams) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339607)

Комментарий исходника

```
Utility function that fills in the FRootObjectReplicationParams. It can be called from an INetRootObjectFactoryExtension interface for example when starting replication or a replay recording. 
@see INetRootObjectFactoryExtension
```

<a id="sym-1379104"></a>

## UE::Net::FNetRootObjectAdapter::IsInitialized

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 135 · function

```
bool UE::Net::FNetRootObjectAdapter::IsInitialized() const
```

AST · строки 135–138

```
137 Возвращает bIsInitialized
```

<a id="sym-1379105"></a>

## UE::Net::FNetRootObjectAdapter::IsReplicating

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 141 · function

```
bool UE::Net::FNetRootObjectAdapter::IsReplicating() const
```

AST · строки 141–144

```
143 Возвращает bIsReplicating
```

<a id="sym-1379106"></a>

## UE::Net::FNetRootObjectAdapter::HasAttachedLevel

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 147 · function

```
bool UE::Net::FNetRootObjectAdapter::HasAttachedLevel() const
```

Возвращает результат WeakLevel.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает WeakLevel.IsValid()
```

<a id="sym-1379107"></a>

## UE::Net::FNetRootObjectAdapter::IsAlwaysRelevant

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 152 · function

```
bool UE::Net::FNetRootObjectAdapter::IsAlwaysRelevant() const
```

AST · строки 152–155

```
154 Возвращает bIsAlwaysRelevant
```

<a id="sym-1379108"></a>

## UE::Net::FNetRootObjectAdapter::IsNotRouted

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 157 · function

```
bool UE::Net::FNetRootObjectAdapter::IsNotRouted() const
```

AST · строки 157–160

```
159 Возвращает bIsNotRouted
```

<a id="sym-1379109"></a>

## UE::Net::FNetRootObjectAdapter::ValidateRootObject

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 164 · prototype

```
bool UE::Net::FNetRootObjectAdapter::ValidateRootObject()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339597)

<a id="sym-1379110"></a>

## UE::Net::FNetRootObjectAdapter::FindLevelForObject

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectAdapter.h, строка 166 · prototype

```
ULevel * UE::Net::FNetRootObjectAdapter::FindLevelForObject(UObject * InObject) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339598)

<a id="sym-1379111"></a>

## UE::Net::FNetRootObjectCreationHeader::ToString

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 35 · prototype

```
FString UE::Net::FNetRootObjectCreationHeader::ToString() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339619)

<a id="sym-1379112"></a>

## UE::Net::FNetRootObjectCreationHeader::Serialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 38 · prototype

```
bool UE::Net::FNetRootObjectCreationHeader::Serialize(const UE::Net::FCreationHeaderContext & Context) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339620)

Комментарий исходника

```
Serialize/Deserialize the information held in the header
```

<a id="sym-1379113"></a>

## UE::Net::FNetRootObjectCreationHeader::Deserialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 39 · prototype

```
bool UE::Net::FNetRootObjectCreationHeader::Deserialize(const UE::Net::FCreationHeaderContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339621)

<a id="sym-1379114"></a>

## INetRootObjectFactoryExtension::FillRootObjectReplicationParams

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 61 · prototype

```
void INetRootObjectFactoryExtension::FillRootObjectReplicationParams(const UE::Net::FRootObjectReplicationParamsContext & Context,UE::Net::FRootObjectReplicationParams & OutParams) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1379115"></a>

## UNetRootObjectFactory::GetFactoryName

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 75 · prototype

```
FName UNetRootObjectFactory::GetFactoryName()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339609)

<a id="sym-1379116"></a>

## UNetRootObjectFactory::GetDefaultNetUpdateFrequency

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 76 · prototype

```
float UNetRootObjectFactory::GetDefaultNetUpdateFrequency()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339608)

<a id="sym-1379117"></a>

## UNetRootObjectFactory::OnInit

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 81 · prototype

```
void UNetRootObjectFactory::OnInit()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339610)

Комментарий исходника

```
UNetObjectFactory interface
```

<a id="sym-1379118"></a>

## UNetRootObjectFactory::InstantiateReplicatedObjectFromHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 83 · prototype

```
FInstantiateResult UNetRootObjectFactory::InstantiateReplicatedObjectFromHeader(const FInstantiateContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339611)

<a id="sym-1379119"></a>

## UNetRootObjectFactory::DetachedFromReplication

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 85 · prototype

```
void UNetRootObjectFactory::DetachedFromReplication(const FDetachContext & Context,const TOptional<FSubObjectDetachContext> & SubObjectContext)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339612)

<a id="sym-1379120"></a>

## UNetRootObjectFactory::GetWorldInfo

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 87 · prototype

```
TOptional<FWorldInfoData> UNetRootObjectFactory::GetWorldInfo(const FWorldInfoContext & Context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1379121"></a>

## UNetRootObjectFactory::CreateAndFillHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 89 · prototype

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetRootObjectFactory::CreateAndFillHeader(UE::Net::FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339615)

<a id="sym-1379122"></a>

## UNetRootObjectFactory::CreateAndDeserializeHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 91 · prototype

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetRootObjectFactory::CreateAndDeserializeHeader(const UE::Net::FCreationHeaderContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339617)

<a id="sym-1379123"></a>

## UNetRootObjectFactory::SerializeHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 93 · prototype

```
bool UNetRootObjectFactory::SerializeHeader(const UE::Net::FCreationHeaderContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339618)

<a id="sym-1379124"></a>

## UNetRootObjectFactory::FillRootObjectReplicationParams

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 95 · prototype

```
void UNetRootObjectFactory::FillRootObjectReplicationParams(const UE::Net::FRootObjectReplicationParamsContext & Context,UE::Net::FRootObjectReplicationParams & OutParams)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339614)

<a id="sym-1379125"></a>

## UNetRootObjectFactory::FillHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetRootObjectFactory.h, строка 102 · prototype

```
bool UNetRootObjectFactory::FillHeader(UE::Net::FNetRootObjectCreationHeader * RootObjectHeader,UE::Net::FNetRefHandle Handle,const UObject * RootObjectPtr)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339616)

Комментарий исходника

```
Fill the basic header info for a given object
```

<a id="sym-1379126"></a>

## UE::Net::FNetBaseSubObjectCreationHeader::IsDynamic

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 22 · prototype

```
bool UE::Net::FNetBaseSubObjectCreationHeader::IsDynamic() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1379127"></a>

## UE::Net::FNetBaseSubObjectCreationHeader::Serialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 24 · function

```
bool UE::Net::FNetBaseSubObjectCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 24–24

```
24 Возвращает false
```

<a id="sym-1379128"></a>

## UE::Net::FNetBaseSubObjectCreationHeader::Deserialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 25 · function

```
bool UE::Net::FNetBaseSubObjectCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-1379129"></a>

## UE::Net::FNetStaticSubObjectCreationHeader::IsDynamic

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 36 · function

```
bool UE::Net::FNetStaticSubObjectCreationHeader::IsDynamic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-1379130"></a>

## UE::Net::FNetStaticSubObjectCreationHeader::Serialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 41 · prototype

```
bool UE::Net::FNetStaticSubObjectCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339633)

<a id="sym-1379131"></a>

## UE::Net::FNetStaticSubObjectCreationHeader::Deserialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 42 · prototype

```
bool UE::Net::FNetStaticSubObjectCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339634)

<a id="sym-1379132"></a>

## UE::Net::FNetStaticSubObjectCreationHeader::ToString

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 44 · prototype

```
FString UE::Net::FNetStaticSubObjectCreationHeader::ToString() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339632)

<a id="sym-1379133"></a>

## UE::Net::FNetDynamicSubObjectCreationHeader::IsDynamic

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 56 · function

```
bool UE::Net::FNetDynamicSubObjectCreationHeader::IsDynamic() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–59

```
58 Возвращает true
```

<a id="sym-1379134"></a>

## UE::Net::FNetDynamicSubObjectCreationHeader::Serialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 61 · prototype

```
bool UE::Net::FNetDynamicSubObjectCreationHeader::Serialize(const FCreationHeaderContext & Context) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339636)

<a id="sym-1379135"></a>

## UE::Net::FNetDynamicSubObjectCreationHeader::Deserialize

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 62 · prototype

```
bool UE::Net::FNetDynamicSubObjectCreationHeader::Deserialize(const FCreationHeaderContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339637)

<a id="sym-1379136"></a>

## UE::Net::FNetDynamicSubObjectCreationHeader::ToString

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 64 · prototype

```
FString UE::Net::FNetDynamicSubObjectCreationHeader::ToString() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339635)

<a id="sym-1379137"></a>

## UNetSubObjectFactory::GetFactoryName

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 86 · prototype

```
FName UNetSubObjectFactory::GetFactoryName()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339622)

<a id="sym-1379138"></a>

## UNetSubObjectFactory::InstantiateReplicatedObjectFromHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 88 · prototype

```
FInstantiateResult UNetSubObjectFactory::InstantiateReplicatedObjectFromHeader(const FInstantiateContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339626)

<a id="sym-1379139"></a>

## UNetSubObjectFactory::SubObjectCreatedFromReplication

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 90 · prototype

```
void UNetSubObjectFactory::SubObjectCreatedFromReplication(UE::Net::FNetRefHandle RootObject,UE::Net::FNetRefHandle SubObjectCreated)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339628)

<a id="sym-1379140"></a>

## UNetSubObjectFactory::DetachedFromReplication

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 92 · prototype

```
void UNetSubObjectFactory::DetachedFromReplication(const FDetachContext & Context,const TOptional<FSubObjectDetachContext> & SubObjectContext)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339629)

<a id="sym-1379141"></a>

## UNetSubObjectFactory::GetWorldInfo

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 94 · prototype

```
TOptional<FWorldInfoData> UNetSubObjectFactory::GetWorldInfo(const FWorldInfoContext & Context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1379142"></a>

## UNetSubObjectFactory::FillRootObjectReplicationParams

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 99 · prototype

```
void UNetSubObjectFactory::FillRootObjectReplicationParams(const UE::Net::FRootObjectReplicationParamsContext & Context,UE::Net::FRootObjectReplicationParams & OutParams)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339631)

Комментарий исходника

```
FillRootObjectReplicationParams should not be called for subobjects
```

<a id="sym-1379143"></a>

## UNetSubObjectFactory::CreateAndFillHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 101 · prototype

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetSubObjectFactory::CreateAndFillHeader(UE::Net::FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339623)

<a id="sym-1379144"></a>

## UNetSubObjectFactory::CreateAndDeserializeHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 102 · prototype

```
TUniquePtr<UE::Net::FNetObjectCreationHeader> UNetSubObjectFactory::CreateAndDeserializeHeader(const UE::Net::FCreationHeaderContext & Context)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339625)

<a id="sym-1379145"></a>

## UNetSubObjectFactory::SerializeHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 104 · prototype

```
bool UNetSubObjectFactory::SerializeHeader(const UE::Net::FCreationHeaderContext & Context,const UE::Net::FNetObjectCreationHeader * Header)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339627)

<a id="sym-1379146"></a>

## UNetSubObjectFactory::FillDynamicHeader

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/NetSubObjectFactory.h, строка 107 · prototype

```
bool UNetSubObjectFactory::FillDynamicHeader(UE::Net::FNetDynamicSubObjectCreationHeader * DynamicHeader,const UObject * SubObject,UE::Net::FNetRefHandle Handle)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339624)

Комментарий исходника

```
Write the needed header information for a dynamic subobject
```

<a id="sym-1379147"></a>

## UE::Net::FReplicationSystemUtil::ForEachBridge

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 47 · prototype

```
void UE::Net::FReplicationSystemUtil::ForEachBridge(const UWorld * World,TFunctionRef<void (UEngineReplicationBridge *)> Function,EType Type=EType::Any)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339639)

Комментарий исходника

```
Call a function for all ReplicationBridges of a specific world and type.
```

<a id="sym-1379148"></a>

## UE::Net::FReplicationSystemUtil::ForEachSystem

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 50 · prototype

```
void UE::Net::FReplicationSystemUtil::ForEachSystem(const UWorld * World,TFunctionRef<void (UReplicationSystem *)> Function,EType Type=EType::Any)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339640)

Комментарий исходника

```
Call a function for all ReplicationSystems of a specific world and type.
```

<a id="sym-1379149"></a>

## UE::Net::FReplicationSystemUtil::ForEachSystemAndBridge

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 53 · prototype

```
void UE::Net::FReplicationSystemUtil::ForEachSystemAndBridge(const UWorld * World,TFunctionRef<void (UReplicationSystem *,UEngineReplicationBridge *)> Function,EType Type=EType::Any)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339641)

Комментарий исходника

```
Call a function for all ReplicationSystems + ReplicationBridges of a specific world and type.
```

<a id="sym-1379150"></a>

## UE::Net::FReplicationSystemUtil::ForEachServerBridge

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 56 · function

```
void UE::Net::FReplicationSystemUtil::ForEachServerBridge(const UWorld * World,TFunctionRef<void (UEngineReplicationBridge *)> Function)
```

Передаёт управление ForEachBridge с аргументами World, Function, EType::Server. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает ForEachBridge(World, Function, EType::Server)
```

<a id="sym-1379151"></a>

## UE::Net::FReplicationSystemUtil::ForEachServerSystem

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 62 · function

```
void UE::Net::FReplicationSystemUtil::ForEachServerSystem(const UWorld * World,TFunctionRef<void (UReplicationSystem *)> Function)
```

Передаёт управление ForEachSystem с аргументами World, Function, EType::Server. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает ForEachSystem(World, Function, EType::Server)
```

<a id="sym-1379152"></a>

## UE::Net::FReplicationSystemUtil::ForEachServerSystemAndBridge

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 68 · function

```
void UE::Net::FReplicationSystemUtil::ForEachServerSystemAndBridge(const UWorld * World,TFunctionRef<void (UReplicationSystem *,UEngineReplicationBridge * Bridge)> Function)
```

Передаёт управление ForEachSystemAndBridge с аргументами World, Function, EType::Server. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает ForEachSystemAndBridge(World, Function, EType::Server)
```

<a id="sym-1379153"></a>

## UE::Net::FReplicationSystemUtil::ForEachReplicationSystem

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 74 · prototype

```
void UE::Net::FReplicationSystemUtil::ForEachReplicationSystem(const UEngine * Engine,const UWorld * World,TFunctionRef<void (UReplicationSystem *)> Function)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339642)

Комментарий исходника

```
Call a function on all ReplicationSystems of a specific world.
```

<a id="sym-1379154"></a>

## UE::Net::FReplicationSystemUtil::ForEachReplicationSystem

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 77 · prototype

```
void UE::Net::FReplicationSystemUtil::ForEachReplicationSystem(TFunctionRef<void (UReplicationSystem *)> Function)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339643)

Комментарий исходника

```
Call a function on all existing ReplicationSystems. This could include systems from other clients (e.g. PIE worlds)
```

<a id="sym-1379155"></a>

## UE::Net::FReplicationSystemUtil::GetReplicationSystem

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 80 · prototype

```
UReplicationSystem * UE::Net::FReplicationSystemUtil::GetReplicationSystem(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339644)

Комментарий исходника

```
Returns the UReplicationSystem for the main NetDriver assigned to the Actor. Note that an Actor may be replicated by multiple ReplicationSystems. May return null.
```

<a id="sym-1379156"></a>

## UE::Net::FReplicationSystemUtil::GetReplicationSystem

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 83 · prototype

```
UReplicationSystem * UE::Net::FReplicationSystemUtil::GetReplicationSystem(const UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339645)

Комментарий исходника

```
Returns the UReplicationSystem for a specific NetDriver. May return null.
```

<a id="sym-1379157"></a>

## UE::Net::FReplicationSystemUtil::GetReplicationSystem

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 86 · prototype

```
UReplicationSystem * UE::Net::FReplicationSystemUtil::GetReplicationSystem(const UWorld * World)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339646)

Комментарий исходника

```
Returns the UReplicationSystem for the main NetDriver of this World. May return null.
```

<a id="sym-1379158"></a>

## UE::Net::FReplicationSystemUtil::GetActorReplicationBridge

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 89 · prototype

```
UEngineReplicationBridge * UE::Net::FReplicationSystemUtil::GetActorReplicationBridge(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339647)

Комментарий исходника

```
Returns the UEngineReplicationBridge of the UReplicationSystem belonging to the main NetDriver assigned to the Actor. May return null.
```

<a id="sym-1379159"></a>

## UE::Net::FReplicationSystemUtil::GetActorReplicationBridge

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 92 · prototype

```
UEngineReplicationBridge * UE::Net::FReplicationSystemUtil::GetActorReplicationBridge(const UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339648)

Комментарий исходника

```
Returns the UReplicationSystem of the UNetDriver the UNetConnection belongs to.
```

<a id="sym-1379160"></a>

## UE::Net::FReplicationSystemUtil::GetEngineReplicationBridge

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 95 · prototype

```
UEngineReplicationBridge * UE::Net::FReplicationSystemUtil::GetEngineReplicationBridge(const UWorld * World)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339649)

Комментарий исходника

```
Returns the UEngineReplicationBridge of the UReplicationSystem belonging to the main NetDriver of this World. May return null.
```

<a id="sym-1379161"></a>

## UE::Net::FReplicationSystemUtil::GetNetHandle

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 98 · prototype

```
FNetHandle UE::Net::FReplicationSystemUtil::GetNetHandle(const UObject * ReplicatedObject)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339650)

Комментарий исходника

```
Returns the NetHandle for any replicated object. The returned handle may be invalid.
```

<a id="sym-1379162"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActor

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 101 · prototype

```
void UE::Net::FReplicationSystemUtil::StartReplicatingActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339651)

Комментарий исходника

```
Start replicating actor and all of its registered components and subobjects. If any ReplicationSystem wants to replicate the actor a NetHandle will be created.
```

<a id="sym-1379163"></a>

## UE::Net::FReplicationSystemUtil::StopReplicatingActor

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 104 · prototype

```
void UE::Net::FReplicationSystemUtil::StopReplicatingActor(AActor * Actor,const FStopReplicatingActorParams & StopReplicatingActorParams)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339653)

Комментарий исходника

```
Stop replicating an actor. Will destroy handle for actor and registered subobjects.
```

<a id="sym-1379164"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActorComponent

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 107 · prototype

```
void UE::Net::FReplicationSystemUtil::StartReplicatingActorComponent(const AActor * Actor,UActorComponent * ActorComponent)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339655)

Комментарий исходника

```
Create NetHandle for actor component and add it as a subobject to the actor.
```

<a id="sym-1379165"></a>

## UE::Net::FReplicationSystemUtil::StopReplicatingActorComponent

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 110 · prototype

```
void UE::Net::FReplicationSystemUtil::StopReplicatingActorComponent(UActorComponent * SubObject)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339661)

Комментарий исходника

```
Stop replicating an ActorComponent and its associated SubObjects.
```

<a id="sym-1379166"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActorSubObject

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 113 · prototype

```
void UE::Net::FReplicationSystemUtil::StartReplicatingActorSubObject(const AActor * Actor,UObject * SubObject,ELifetimeCondition NetCondition)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339657)

Комментарий исходника

```
Create NetHandle for SubObject and add it as a subobject to the actor.
```

<a id="sym-1379167"></a>

## UE::Net::FReplicationSystemUtil::StopReplicatingActorSubObject

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 116 · prototype

```
void UE::Net::FReplicationSystemUtil::StopReplicatingActorSubObject(const AActor * Actor,UObject * SubObject)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339663)

Комментарий исходника

```
Stop replicating a SubObject and its associated SubObjects.
```

<a id="sym-1379168"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActorComponentSubObject

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 119 · prototype

```
void UE::Net::FReplicationSystemUtil::StartReplicatingActorComponentSubObject(UActorComponent * ActorComponent,UObject * SubObject,ELifetimeCondition Condition)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339659)

Комментарий исходника

```
Create NetHandle for SubObject and add it as a subobject to the actor component, but only replicated if the ActorComponent replicates.
```

<a id="sym-1379169"></a>

## UE::Net::FReplicationSystemUtil::StopReplicatingActorComponentSubObject

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 122 · prototype

```
void UE::Net::FReplicationSystemUtil::StopReplicatingActorComponentSubObject(UActorComponent * ActorComponent,UObject * SubObject)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339667)

Комментарий исходника

```
Stop replicating an SubObject and its associated SubObjects of an ActorComponent.
```

<a id="sym-1379170"></a>

## UE::Net::FReplicationSystemUtil::SetNetConditionForActorSubObject

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 129 · prototype

```
void UE::Net::FReplicationSystemUtil::SetNetConditionForActorSubObject(const AActor * Actor,UObject * SubObject,ELifetimeCondition NetCondition)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339665)

Комментарий исходника

```
Set subobject NetCondition for a subobject, the conditions is used to determine if the SubObject should be replicated or not.
@note: As the filtering is done at the serialization level it is typically more efficient to use a separate object for connection 
specific data as filtering can be done at a higher level.
```

<a id="sym-1379171"></a>

## UE::Net::FReplicationSystemUtil::SetNetConditionForActorComponent

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 136 · prototype

```
void UE::Net::FReplicationSystemUtil::SetNetConditionForActorComponent(const UActorComponent * SubObject,ELifetimeCondition Condition)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339673)

Комментарий исходника

```
Set subobject NetCondition for a subobject, the conditions is used to determine if the SubObject should be replicated or not.
@note: As the filtering is done at the serialization level it is typically more efficient to use a separate object for connection 
specific data as filtering can be done at a higher level.
```

<a id="sym-1379172"></a>

## UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 139 · prototype

```
void UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships(const UObject * SubObject,const UWorld * World)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339678)

Комментарий исходника

```
Update group memberships used by COND_NetGroup sub object filtering for the specified SubObject
```

<a id="sym-1379173"></a>

## UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 142 · prototype

```
void UE::Net::FReplicationSystemUtil::UpdateSubObjectGroupMemberships(const APlayerController * PC)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339681)

Комментарий исходника

```
Update replication status for all NetGroups used by COND_NetGroup sub object filtering for the provided PlayerController
```

<a id="sym-1379174"></a>

## UE::Net::FReplicationSystemUtil::RemoveSubObjectGroupMembership

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 145 · prototype

```
void UE::Net::FReplicationSystemUtil::RemoveSubObjectGroupMembership(const APlayerController * PC,const FName NetGroup)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339680)

Комментарий исходника

```
Update replication status for the PlayerController to not include the specified NetGroup
```

<a id="sym-1379175"></a>

## UE::Net::FReplicationSystemUtil::AddDependentActor

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 152 · prototype

```
void UE::Net::FReplicationSystemUtil::AddDependentActor(const AActor * Parent,AActor * Child,EDependentObjectSchedulingHint SchedulingHint)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339668)

Комментарий исходника

```
Adds a dependent actor. A dependent actor can replicate separately or if a parent replicates.
Dependent actors cannot be filtered out by dynamic filtering unless the parent is also filtered out.
@note There is no guarantee that the data will end up in the same packet so it is a very loose form of dependency.
```

<a id="sym-1379176"></a>

## UE::Net::FReplicationSystemUtil::AddDependentActor

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 154 · prototype

```
void UE::Net::FReplicationSystemUtil::AddDependentActor(const AActor * Parent,AActor * Child)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339670)

<a id="sym-1379177"></a>

## UE::Net::FReplicationSystemUtil::RemoveDependentActor

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 157 · prototype

```
void UE::Net::FReplicationSystemUtil::RemoveDependentActor(const AActor * Parent,AActor * Child)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339671)

Комментарий исходника

```
Remove dependent actor from parent. The dependent actor will function as a standard standalone replicated actor.
```

<a id="sym-1379178"></a>

## UE::Net::FReplicationSystemUtil::StartReplicatingActorsInWorldForNetDriver

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 160 · prototype

```
void UE::Net::FReplicationSystemUtil::StartReplicatingActorsInWorldForNetDriver(UWorld * World,UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339675)

Комментарий исходника

```
Start replication for all networked actors that belong to a specific driver in the world.
```

<a id="sym-1379179"></a>

## UE::Net::FReplicationSystemUtil::NotifyActorDormancyChange

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 163 · prototype

```
void UE::Net::FReplicationSystemUtil::NotifyActorDormancyChange(UReplicationSystem * ReplicationSystem,AActor * Actor,ENetDormancy OldDormancyState)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339676)

Комментарий исходника

```
Notify the ReplicationSystem of a dormancy change.
```

<a id="sym-1379180"></a>

## UE::Net::FReplicationSystemUtil::FlushNetDormancy

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 166 · prototype

```
void UE::Net::FReplicationSystemUtil::FlushNetDormancy(UReplicationSystem * ReplicationSystem,AActor * Actor,bool bWasDormInitial)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339677)

Комментарий исходника

```
Trigger replication of dirty state for actor wanting to be dormant.
```

<a id="sym-1379181"></a>

## UE::Net::FReplicationSystemUtil::SetReplicationCondition

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 169 · prototype

```
void UE::Net::FReplicationSystemUtil::SetReplicationCondition(FNetHandle NetHandle,EReplicationCondition Condition,bool bEnableCondition)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339682)

Комментарий исходника

```
Enable or disable a replication condition. This will affect the replication of properties with conditions.
```

<a id="sym-1379182"></a>

## UE::Net::FReplicationSystemUtil::SetStaticPriority

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 175 · prototype

```
void UE::Net::FReplicationSystemUtil::SetStaticPriority(const AActor * Actor,float Priority)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339684)

Комментарий исходника

```
Sets a fixed priority for a replicated object 
@see ReplicationSystem.h for details
```

<a id="sym-1379183"></a>

## UE::Net::FReplicationSystemUtil::SetCullDistanceOverride

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 178 · prototype

```
void UE::Net::FReplicationSystemUtil::SetCullDistanceOverride(const AActor * Actor,float CullDistSqr)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339686)

Комментарий исходника

```
Set the cull distance for an actor. This will cause affected code to ignore the NetCullDistanceSquared property.
```

<a id="sym-1379184"></a>

## UE::Net::FReplicationSystemUtil::ClearCullDistanceOverride

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 181 · prototype

```
void UE::Net::FReplicationSystemUtil::ClearCullDistanceOverride(const AActor * Actor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339688)

Комментарий исходника

```
Clears any previously set cull distance override for an actor. This will cause affected code to respect the NetCullDistanceSquared property.
```

<a id="sym-1379185"></a>

## UE::Net::FReplicationSystemUtil::SetPollFrequency

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 184 · prototype

```
void UE::Net::FReplicationSystemUtil::SetPollFrequency(const UObject * Object,float PollFrequency)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339690)

Комментарий исходника

```
Set the poll frequency for an object and its subobjects.
```

<a id="sym-1379186"></a>

## UE::Net::FDeferredReplicationSystemCalls::StartReplicatingActorDefer

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 203 · prototype

```
void UE::Net::FDeferredReplicationSystemCalls::StartReplicatingActorDefer(AActor * Actor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339692)

Комментарий исходника

```
Deferred version of the following functions:
FReplicationSystemUtil::StartReplicatingActor(AActor*)
FReplicationSystemUtil::StopReplicatingActor(AActor*, FStopReplicatingActorParams*)
	FReplicationSystemUtil::StartReplicatingActorComponent(const AActor*, UActorComponent*)
FReplicationSystemUtil::StopReplicatingActorComponent(UActorComponent*)

The functions below are wrappers for equivalent functions in UEngineReplicationBridge.

All deferred functions will be processed when FlushDeferred() is called.
```

<a id="sym-1379187"></a>

## UE::Net::FDeferredReplicationSystemCalls::StopReplicatingActorDefer

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 204 · prototype

```
void UE::Net::FDeferredReplicationSystemCalls::StopReplicatingActorDefer(AActor * Actor,const FStopReplicatingActorParams & StopReplicatingActorParams)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339693)

<a id="sym-1379188"></a>

## UE::Net::FDeferredReplicationSystemCalls::StartReplicatingActorComponentDefer

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 205 · prototype

```
void UE::Net::FDeferredReplicationSystemCalls::StartReplicatingActorComponentDefer(const AActor * Actor,UActorComponent * ActorComponent)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339694)

<a id="sym-1379189"></a>

## UE::Net::FDeferredReplicationSystemCalls::StopReplicatingActorComponentDefer

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 206 · prototype

```
void UE::Net::FDeferredReplicationSystemCalls::StopReplicatingActorComponentDefer(UActorComponent * ActorComponent,EEndReplicationFlags EndReplicationFlags)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339695)

<a id="sym-1379190"></a>

## UE::Net::FDeferredReplicationSystemCalls::FlushDeferred

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/ReplicationSystemUtil.h, строка 207 · prototype

```
void UE::Net::FDeferredReplicationSystemCalls::FlushDeferred(UEngineReplicationBridge * Bridge)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339696)

<a id="sym-1379191"></a>

## UE::Net::TStructNetTokenDataStoreHelper::SerializeHelper

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/StructNetTokenDataStoreHelper.h, строка 24 · function

```
void UE::Net::TStructNetTokenDataStoreHelper::SerializeHelper(T & InOutData,FArchive & Ar,UPackageMap * Map)
```

AST · строки 24–39

```
26 Объявляет — UPackageMapClient* MapClient = Cast<UPackageMapClient>(Map);
27 Вызывает check(::IsValid(MapClient))
29 Объявляет — UNetConnection* NetConnection = MapClient->GetConnection();
30 Вызывает check(::IsValid(NetConnection))
31 Вызывает check(::IsValid(NetConnection->GetDriver()))
33 Объявляет — UScriptStruct* Struct = StaticStruct<T>();
34 Объявляет — const TSharedPtr<FRepLayout> RepLayout = NetConnection->GetDriver()->GetStructRepLayout(Struct);
35 Вызывает check(RepLayout.IsValid())
37 Объявляет — bool bHasUnmapped = false;
38 Вызывает RepLayout->SerializePropertiesForStruct(Struct, static_cast<FBitArchive&>(Ar), Map, &InOutData, bHasUnmapped)
```

<a id="sym-1379192"></a>

## UE::Net::TStructNetTokenDataStoreHelper::NetSerializeAndExportToken

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/StructNetTokenDataStoreHelper.h, строка 41 · function

```
bool UE::Net::TStructNetTokenDataStoreHelper::NetSerializeAndExportToken(FArchive & Ar,UPackageMap * Map,T & InOutStateData)
```

AST с фрагментами · строки 41–101

```
43 Если (!DataStoreType::NetSerializeScriptDelegate.IsBound())
45   Вызывает DataStoreType::NetSerializeScriptDelegate.BindStatic(&SerializeHelper)
48 Если (!TStructNetTokenDataStore<T>::NetSerializerRegistryDelegates.HasPostFreezeBeenCalled())
50   Вызывает UE_LOGF(LogNetToken, Warning, "NetSerializer registries have not been initialized for %ls", *DataStoreType::GetTokenStoreName().ToString())
53 Если (Ar.IsSaving())
55   Объявляет — FNetTokenExportContext* ExportContext = FNetTokenExportContext::GetNetTokenExportContext(Ar);
56   Объявляет — FNetTokenStore* NetTokenStore = ExportContext ? ExportContext->GetNetTokenStore() : nullptr;
57   Объявляет — DataStoreType* StateTokenStore = NetTokenStore ? NetTokenStore->GetDataStore<DataStoreType>() : nullptr;
58   Если (!StateTokenStore)
60     Возвращает false
63   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess NetTokenStoreAccess(NetTokenStore))
63   Операция — ;
65   Объявляет — UPackageMapClient* PackageMapClient = Cast<UPackageMapClient>(Map);
66   Если (PackageMapClient && PackageMapClient->GetConnection() && PackageMapClient->GetConnection()->IsReplay())
68     Возвращает NetSerializeStateDataAsReplayData(StateTokenStore, InOutStateData, Ar, *PackageMapClient)
71   Объявляет — FNetToken StateToken = StateTokenStore->GetOrCreateToken(InOutStateData);
72   Вызывает StateTokenStore->WriteNetToken(Ar, StateToken)
73   Вызывает ExportContext->AddNetTokenPendingExport(StateToken)
75 Иначе
77   Объявляет — const FNetTokenResolveContext* NetTokenResolveContext = Map ? Map->GetNetTokenResolveContext() : nullptr;
78   Объявляет — FNetTokenStore* NetTokenStore = NetTokenResolveContext ? NetTokenResolveContext->NetTokenStore : nullptr;
79   Объявляет — DataStoreType* StateTokenStore = NetTokenStore ? NetTokenStore->GetDataStore<DataStoreType>() : nullptr;
80   Если (!StateTokenStore)
82     Возвращает false
85   Фрагмент с неоднозначным синтаксисом — UE_IRIS_PARALLEL_EXPR(FScopedNetTokenStoreAccess NetTokenStoreAccess(NetTokenStore))
85   Операция — ;
87   Объявляет — UPackageMapClient* PackageMapClient = Cast<UPackageMapClient>(Map);
88   Если (PackageMapClient && PackageMapClient->GetConnection() && PackageMapClient->GetConnection()->IsReplay())
90     Возвращает NetSerializeStateDataAsReplayData(StateTokenStore, InOutStateData, Ar, *PackageMapClient)
93   Объявляет — FNetToken StateToken = StateTokenStore->ReadNetToken(Ar);
94   Если (Ar.IsError())
96     Возвращает false
98   Записывает в InOutStateData значение StateTokenStore->ResolveRemoteToken(StateToken, *NetTokenResolveContext->RemoteNetTokenStoreState)
100 Возвращает true
```

<a id="sym-1379193"></a>

## UE::Net::TStructNetTokenDataStoreHelper::NetSerializeStateDataAsReplayData

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/StructNetTokenDataStoreHelper.h, строка 104 · function

```
bool UE::Net::TStructNetTokenDataStoreHelper::NetSerializeStateDataAsReplayData(DataStoreType * StateTokenStore,T & InOutStateData,FArchive & Ar,UPackageMapClient & PackageMapClient)
```

AST · строки 104–151

```
106 Объявляет — TSharedPtr<FNetFieldExportGroup> NetFieldExportGroup = PackageMapClient.GetNetFieldExportGroup(DataStoreType::GetTokenStoreName().ToString());
107 Если (Ar.IsSaving())
109   Если (!NetFieldExportGroup.IsValid())
111     Вызывает SetupReplayExportGroup(StateTokenStore, PackageMapClient)
113   Объявляет — FNetToken StateToken = StateTokenStore->GetOrCreateToken(InOutStateData);
114   Вызывает StateTokenStore->WriteNetToken(Ar, StateToken)
116   Если (!NetFieldExportGroup->NetFieldExports.IsValidIndex(StateToken.GetIndex()))
118     Вызывает NetFieldExportGroup->NetFieldExports.SetNum(StateToken.GetIndex() + 1, EAllowShrinking::No)
119     Записывает в NetFieldExportGroup->bDirtyForReplay значение true
121   Объявляет — FNetFieldExport& NetFieldExport = NetFieldExportGroup->NetFieldExports[StateToken.GetIndex()];
123   Вызывает AddStateToReplayExportGroup(StateTokenStore, InOutStateData, NetFieldExportGroup, PackageMapClient)
124   Вызывает PackageMapClient.TrackNetFieldExport(NetFieldExportGroup.Get(), StateToken.GetIndex())
126   Возвращает true
128 Иначе
128   Если (Ar.IsLoading())
130     Объявляет — FNetToken StateToken = StateTokenStore->ReadNetToken(Ar);
131     Если (Ar.IsError())
133       Возвращает false
135     Если (!NetFieldExportGroup.IsValid())
137       Возвращает false
140     Если (StateToken.IsValid())
142       Если (GetStateFromReplayExportGroup(StateTokenStore, InOutStateData, StateToken, NetFieldExportGroup, PackageMapClient))
144         Возвращает true
146       Записывает в InOutStateData значение DataStoreType::GetInvalidState()
147       Возвращает false
150 Возвращает false
```

<a id="sym-1379194"></a>

## UE::Net::TStructNetTokenDataStoreHelper::GetStateFromReplayExportGroup

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/StructNetTokenDataStoreHelper.h, строка 153 · function

```
bool UE::Net::TStructNetTokenDataStoreHelper::GetStateFromReplayExportGroup(DataStoreType * StateTokenStore,T & OutData,FNetToken & StateToken,TSharedPtr<FNetFieldExportGroup> NetFieldExportGroup,UPackageMapClient & Map)
```

AST · строки 153–171

```
155 Если (!NetFieldExportGroup.IsValid())
157   Возвращает false
159 Объявляет — const uint32 TagTokenIndex = StateToken.GetIndex();
160 Если (static_cast<int32>(TagTokenIndex) >= NetFieldExportGroup->NetFieldExports.Num())
162   Возвращает false
164 Объявляет — FNetFieldExport& NetFieldExport = NetFieldExportGroup->NetFieldExports[StateToken.GetIndex()];
165 Объявляет — FNetBitReader TempAr;
166 Объявляет — TArray<uint8>& Data = NetFieldExportGroup->NetFieldExports[TagTokenIndex].Blob;
167 Вызывает TempAr.SetData(Data.GetData(),Data.NumBytes()*8)
168 Вызывает StateTokenStore->ReadTokenData(TempAr, StateToken, &Map)
169 Записывает в OutData значение StateTokenStore->ResolveToken(StateToken)
170 Возвращает true
```

<a id="sym-1379195"></a>

## UE::Net::TStructNetTokenDataStoreHelper::AddStateToReplayExportGroup

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/StructNetTokenDataStoreHelper.h, строка 173 · function

```
bool UE::Net::TStructNetTokenDataStoreHelper::AddStateToReplayExportGroup(DataStoreType * StateTokenStore,T & InData,TSharedPtr<FNetFieldExportGroup> NetFieldExportGroup,UPackageMapClient & Map)
```

AST · строки 173–197

```
175 Если (!NetFieldExportGroup.IsValid())
177   Возвращает false
179 Объявляет — FNetToken StateToken = StateTokenStore->GetOrCreateToken(InData);
180 Если (static_cast<int32>(StateToken.GetIndex()) >= NetFieldExportGroup->NetFieldExports.Num())
182   Вызывает NetFieldExportGroup->NetFieldExports.SetNum(StateToken.GetIndex() + 1, EAllowShrinking::No)
184 Объявляет — FNetFieldExport& NetFieldExport = NetFieldExportGroup->NetFieldExports[StateToken.GetIndex()];
185 Если (NetFieldExport.bExported)
187   Возвращает false
190 Объявляет — FNetBitWriter TempAr;
191 Вызывает StateTokenStore->WriteTokenData(TempAr, StateTokenStore->GetOrCreatePersistentState(InData), &Map)
193 Записывает в NetFieldExport значение FNetFieldExport(StateToken.GetIndex(),0,NAME_None,*TempAr.GetBuffer())
194 Записывает в NetFieldExportGroup->bDirtyForReplay значение true
195 Вызывает UE_LOGF(LogNetToken, Verbose, "Replay> Exported for %ls as NetFieldIndex %u", *DataStoreType::GetTokenStoreName().ToString(), StateToken.GetIndex())
196 Возвращает true
```

<a id="sym-1379196"></a>

## UE::Net::TStructNetTokenDataStoreHelper::SetupReplayExportGroup

Source/Runtime/Engine/Public/Net/Iris/ReplicationSystem/StructNetTokenDataStoreHelper.h, строка 199 · function

```
bool UE::Net::TStructNetTokenDataStoreHelper::SetupReplayExportGroup(DataStoreType * StateTokenStore,UPackageMapClient & PackageMapClient)
```

AST · строки 199–216

```
201 Объявляет — const FString StoreName = DataStoreType::GetTokenStoreName().ToString();
202 Объявляет — TSharedPtr<FNetFieldExportGroup> NetFieldExportGroup = PackageMapClient.GetNetFieldExportGroup(StoreName);
203 Если (NetFieldExportGroup.IsValid())
205   Возвращает true
207 Записывает в NetFieldExportGroup значение MakeShared<FNetFieldExportGroup>()
208 Записывает в NetFieldExportGroup->PathName значение StoreName
209 Вызывает NetFieldExportGroup->NetFieldExports.SetNum(StateTokenStore->StoredStates.Num())
210 Перебор — for (auto& Pair : StateTokenStore->StoredStates)
212   Вызывает AddStateToReplayExportGroup(StateTokenStore, Pair.Value, NetFieldExportGroup, PackageMapClient)
214 Вызывает PackageMapClient.AddNetFieldExportGroup(StoreName, NetFieldExportGroup)
215 Возвращает true
```

<a id="sym-1379197"></a>

## FDelinquencyNameTimePair::FDelinquencyNameTimePair

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 18 · function

```
FDelinquencyNameTimePair::FDelinquencyNameTimePair(FName InName,float InTimeSeconds)
```

AST · строки 18–22

```
19 Инициализирует — : Name(InName) , TimeSeconds(InTimeSeconds)
21 Пустое тело функции.
```

<a id="sym-1379198"></a>

## LexToString

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 30 · function

```
FString LexToString(const FDelinquencyNameTimePair & Value)
```

AST · строки 30–33

```
32 Возвращает FString::Printf(TEXT("%s:%f"), *Value.Name.ToString(), Value.TimeSeconds)
```

<a id="sym-1379199"></a>

## FDelinquencyKeyFuncs::GetSetKey

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 37 · function

```
KeyInitType FDelinquencyKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 37–40

```
39 Возвращает Element
```

<a id="sym-1379200"></a>

## FDelinquencyKeyFuncs::Matches

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 42 · function

```
bool FDelinquencyKeyFuncs::Matches(KeyInitType LHS,KeyInitType RHS)
```

Результат определяет оператор == для левого операнда LHS.Name и правого операнда RHS.Name.

AST · строки 42–45

```
44 Возвращает LHS.Name == RHS.Name
```

<a id="sym-1379201"></a>

## FDelinquencyKeyFuncs::GetKeyHash

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 47 · function

```
uint32 FDelinquencyKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key.Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GetTypeHash(Key.Name)
```

<a id="sym-1379202"></a>

## FDelinquencyAnalytics::FDelinquencyAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 63 · prototype

```
FDelinquencyAnalytics::FDelinquencyAnalytics(const uint32 InNumberOfTopOffendersToTrack)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339697)

<a id="sym-1379203"></a>

## FDelinquencyAnalytics::FDelinquencyAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 65 · prototype

```
FDelinquencyAnalytics::FDelinquencyAnalytics(FDelinquencyAnalytics && Other)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339698)

<a id="sym-1379204"></a>

## FDelinquencyAnalytics::FDelinquencyAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 67 · prototype

```
FDelinquencyAnalytics::FDelinquencyAnalytics(const FDelinquencyAnalytics &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379205"></a>

## FDelinquencyAnalytics::operator =

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 68 · prototype

```
const FDelinquencyAnalytics & FDelinquencyAnalytics::operator =(const FDelinquencyAnalytics &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1379206"></a>

## FDelinquencyAnalytics::operator =

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 69 · prototype

```
FDelinquencyAnalytics & FDelinquencyAnalytics::operator =(FDelinquencyAnalytics &&)
```

Явное объявление · строки 69–69

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1379207"></a>

## FDelinquencyAnalytics::Emplace

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 71 · function

```
void FDelinquencyAnalytics::Emplace(FName Name,float TimeSeconds)
```

AST · строки 71–74

```
73 Вызывает Add(FDelinquencyNameTimePair(Name, TimeSeconds))
```

<a id="sym-1379208"></a>

## FDelinquencyAnalytics::Add

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 88 · prototype

```
void FDelinquencyAnalytics::Add(FDelinquencyNameTimePair && ToTrack)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339699)

Комментарий исходника

```
Adds the event to the delinquency tracking, by accumulating its time into total time,
and updating any existing events to choose the one with the highest time.

When NumberOfTopOffendersToTrack == 0, we will just track the set of all events as well as the total time.

When NumberOfTopOffendersToTrack > 0, we will track the set, total time, and also maintain sorted list
(highest to lowest) of events that occurred.

By setting NumberOfTopOffendersToTrack to 0, users can manage their own lists of "TopOffenders", or
otherwise avoid the per add overhead of this tracking.
```

<a id="sym-1379209"></a>

## FDelinquencyAnalytics::GetTopOffenders

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 90 · function

```
const TArray<FDelinquencyNameTimePair> & FDelinquencyAnalytics::GetTopOffenders() const
```

Границы Ctags · строки 90–93

```
92 Возвращает TopOffenders
```

<a id="sym-1379210"></a>

## FDelinquencyAnalytics::GetAllDelinquents

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 95 · function

```
const TSet<FDelinquencyNameTimePair,FDelinquencyKeyFuncs> & FDelinquencyAnalytics::GetAllDelinquents() const
```

Границы Ctags · строки 95–98

```
97 Возвращает AllDelinquents
```

<a id="sym-1379211"></a>

## FDelinquencyAnalytics::GetTotalTime

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 100 · function

```
const float FDelinquencyAnalytics::GetTotalTime() const
```

AST · строки 100–103

```
102 Возвращает TotalTime
```

<a id="sym-1379212"></a>

## FDelinquencyAnalytics::GetNumberOfTopOffendersToTrack

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 105 · function

```
const uint32 FDelinquencyAnalytics::GetNumberOfTopOffendersToTrack() const
```

AST · строки 105–108

```
107 Возвращает NumberOfTopOffendersToTrack
```

<a id="sym-1379213"></a>

## FDelinquencyAnalytics::Reset

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 110 · prototype

```
void FDelinquencyAnalytics::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339701)

<a id="sym-1379214"></a>

## FDelinquencyAnalytics::CountBytes

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 112 · prototype

```
void FDelinquencyAnalytics::CountBytes(class FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339702)

<a id="sym-1379215"></a>

## FNetAsyncLoadDelinquencyAnalytics::FNetAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 134 · function

```
FNetAsyncLoadDelinquencyAnalytics::FNetAsyncLoadDelinquencyAnalytics()
```

AST · строки 134–138

```
135 Инициализирует — : DelinquentAsyncLoads(0) , MaxConcurrentAsyncLoads(0)
137 Пустое тело функции.
```

<a id="sym-1379216"></a>

## FNetAsyncLoadDelinquencyAnalytics::FNetAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 140 · function

```
FNetAsyncLoadDelinquencyAnalytics::FNetAsyncLoadDelinquencyAnalytics(const uint32 NumberOfTopOffendersToTrack)
```

AST · строки 140–144

```
140 Инициализирует — : DelinquentAsyncLoads(NumberOfTopOffendersToTrack), MaxConcurrentAsyncLoads(0)
143 Пустое тело функции.
```

<a id="sym-1379217"></a>

## FNetAsyncLoadDelinquencyAnalytics::FNetAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 146 · function

```
FNetAsyncLoadDelinquencyAnalytics::FNetAsyncLoadDelinquencyAnalytics(FNetAsyncLoadDelinquencyAnalytics && Other)
```

AST · строки 146–150

```
146 Инициализирует — : DelinquentAsyncLoads(MoveTemp(Other.DelinquentAsyncLoads)), MaxConcurrentAsyncLoads(Other.MaxConcurrentAsyncLoads)
149 Пустое тело функции.
```

<a id="sym-1379218"></a>

## FNetAsyncLoadDelinquencyAnalytics::FNetAsyncLoadDelinquencyAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 152 · prototype

```
FNetAsyncLoadDelinquencyAnalytics::FNetAsyncLoadDelinquencyAnalytics(const FNetAsyncLoadDelinquencyAnalytics &)
```

Явное объявление · строки 152–152

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379219"></a>

## FNetAsyncLoadDelinquencyAnalytics::operator =

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 153 · prototype

```
const FNetAsyncLoadDelinquencyAnalytics & FNetAsyncLoadDelinquencyAnalytics::operator =(const FNetAsyncLoadDelinquencyAnalytics &)
```

Явное объявление · строки 153–153

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1379220"></a>

## FNetAsyncLoadDelinquencyAnalytics::operator =

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 154 · prototype

```
FNetAsyncLoadDelinquencyAnalytics & FNetAsyncLoadDelinquencyAnalytics::operator =(FNetAsyncLoadDelinquencyAnalytics &&)
```

Явное объявление · строки 154–154

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1379221"></a>

## FNetAsyncLoadDelinquencyAnalytics::CountBytes

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 156 · function

```
void FNetAsyncLoadDelinquencyAnalytics::CountBytes(FArchive & Ar) const
```

Передаёт управление DelinquentAsyncLoads.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает DelinquentAsyncLoads.CountBytes(Ar)
```

<a id="sym-1379222"></a>

## FNetAsyncLoadDelinquencyAnalytics::Reset

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 161 · function

```
void FNetAsyncLoadDelinquencyAnalytics::Reset()
```

AST · строки 161–165

```
163 Вызывает DelinquentAsyncLoads.Reset()
164 Записывает в MaxConcurrentAsyncLoads значение 0
```

<a id="sym-1379223"></a>

## FNetQueuedActorDelinquencyAnalytics::FNetQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 179 · function

```
FNetQueuedActorDelinquencyAnalytics::FNetQueuedActorDelinquencyAnalytics()
```

AST · строки 179–183

```
180 Инициализирует — : DelinquentQueuedActors(0) , MaxConcurrentQueuedActors(0)
182 Пустое тело функции.
```

<a id="sym-1379224"></a>

## FNetQueuedActorDelinquencyAnalytics::FNetQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 185 · function

```
FNetQueuedActorDelinquencyAnalytics::FNetQueuedActorDelinquencyAnalytics(const uint32 NumberOfTopOffendersToTrack)
```

AST · строки 185–189

```
185 Инициализирует — : DelinquentQueuedActors(NumberOfTopOffendersToTrack), MaxConcurrentQueuedActors(0)
188 Пустое тело функции.
```

<a id="sym-1379225"></a>

## FNetQueuedActorDelinquencyAnalytics::FNetQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 191 · function

```
FNetQueuedActorDelinquencyAnalytics::FNetQueuedActorDelinquencyAnalytics(FNetQueuedActorDelinquencyAnalytics && Other)
```

AST · строки 191–195

```
191 Инициализирует — : DelinquentQueuedActors(MoveTemp(Other.DelinquentQueuedActors)), MaxConcurrentQueuedActors(Other.MaxConcurrentQueuedActors)
194 Пустое тело функции.
```

<a id="sym-1379226"></a>

## FNetQueuedActorDelinquencyAnalytics::FNetQueuedActorDelinquencyAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 197 · prototype

```
FNetQueuedActorDelinquencyAnalytics::FNetQueuedActorDelinquencyAnalytics(const FNetQueuedActorDelinquencyAnalytics &)
```

Явное объявление · строки 197–197

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379227"></a>

## FNetQueuedActorDelinquencyAnalytics::operator =

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 198 · prototype

```
const FNetQueuedActorDelinquencyAnalytics & FNetQueuedActorDelinquencyAnalytics::operator =(const FNetQueuedActorDelinquencyAnalytics &)
```

Явное объявление · строки 198–198

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1379228"></a>

## FNetQueuedActorDelinquencyAnalytics::operator =

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 199 · prototype

```
FNetQueuedActorDelinquencyAnalytics & FNetQueuedActorDelinquencyAnalytics::operator =(FNetQueuedActorDelinquencyAnalytics &&)
```

Явное объявление · строки 199–199

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1379229"></a>

## FNetQueuedActorDelinquencyAnalytics::CountBytes

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 202 · function

```
void FNetQueuedActorDelinquencyAnalytics::CountBytes(FArchive & Ar) const
```

Передаёт управление DelinquentQueuedActors.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает DelinquentQueuedActors.CountBytes(Ar)
```

<a id="sym-1379230"></a>

## FNetQueuedActorDelinquencyAnalytics::Reset

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 207 · function

```
void FNetQueuedActorDelinquencyAnalytics::Reset()
```

AST · строки 207–211

```
209 Вызывает DelinquentQueuedActors.Reset()
210 Записывает в MaxConcurrentQueuedActors значение 0
```

<a id="sym-1379231"></a>

## FNetConnectionSaturationAnalytics::FNetConnectionSaturationAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 222 · function

```
FNetConnectionSaturationAnalytics::FNetConnectionSaturationAnalytics()
```

AST · строки 222–232

```
223 Инициализирует — : NumberOfTrackedFrames(0) , NumberOfSaturatedFrames(0) , LongestRunOfSaturatedFrames(0) , NumberOfReplications(0) , NumberOfSaturatedReplications(0) , LongestRunOfSaturatedReplications(0) , CurrentRunOfSaturatedFrames(0) , CurrentRunOfSaturatedReplications(0)
231 Пустое тело функции.
```

<a id="sym-1379232"></a>

## FNetConnectionSaturationAnalytics::GetNumberOfTrackedFrames

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 235 · function

```
const uint32 FNetConnectionSaturationAnalytics::GetNumberOfTrackedFrames() const
```

AST · строки 235–238

```
237 Возвращает NumberOfTrackedFrames
```

<a id="sym-1379233"></a>

## FNetConnectionSaturationAnalytics::GetNumberOfSaturatedFrames

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 241 · function

```
const uint32 FNetConnectionSaturationAnalytics::GetNumberOfSaturatedFrames() const
```

AST · строки 241–244

```
243 Возвращает NumberOfSaturatedFrames
```

<a id="sym-1379234"></a>

## FNetConnectionSaturationAnalytics::GetLongestRunOfSaturatedFrames

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 247 · function

```
const uint32 FNetConnectionSaturationAnalytics::GetLongestRunOfSaturatedFrames() const
```

AST · строки 247–250

```
249 Возвращает LongestRunOfSaturatedFrames
```

<a id="sym-1379235"></a>

## FNetConnectionSaturationAnalytics::GetNumberOfReplications

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 256 · function

```
const uint32 FNetConnectionSaturationAnalytics::GetNumberOfReplications() const
```

AST · строки 256–259

```
258 Возвращает NumberOfReplications
```

<a id="sym-1379236"></a>

## FNetConnectionSaturationAnalytics::GetNumberOfSaturatedReplications

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 262 · function

```
const uint32 FNetConnectionSaturationAnalytics::GetNumberOfSaturatedReplications() const
```

AST · строки 262–265

```
264 Возвращает NumberOfSaturatedReplications
```

<a id="sym-1379237"></a>

## FNetConnectionSaturationAnalytics::GetLongestRunOfSaturatedReplications

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 268 · function

```
const uint32 FNetConnectionSaturationAnalytics::GetLongestRunOfSaturatedReplications() const
```

AST · строки 268–271

```
270 Возвращает LongestRunOfSaturatedReplications
```

<a id="sym-1379238"></a>

## FNetConnectionSaturationAnalytics::Reset

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 274 · prototype

```
void FNetConnectionSaturationAnalytics::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339705)

Комментарий исходника

```
Resets the state of tracking.
```

<a id="sym-1379239"></a>

## FNetConnectionSaturationAnalytics::TrackFrame

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 280 · prototype

```
void FNetConnectionSaturationAnalytics::TrackFrame(const bool bIsSaturated)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339703)

<a id="sym-1379240"></a>

## FNetConnectionSaturationAnalytics::TrackReplication

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 282 · prototype

```
void FNetConnectionSaturationAnalytics::TrackReplication(const bool bIsSaturated)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339704)

<a id="sym-1379241"></a>

## FNetConnectionPacketAnalytics::FNetConnectionPacketAnalytics

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 301 · function

```
FNetConnectionPacketAnalytics::FNetConnectionPacketAnalytics()
```

AST · строки 301–314

```
302 Инициализирует — : bSawPacketLossBurstThisFrame(false) , NumberOfAcksThisFrame(0) , NumberOfNaksThisFrame(0) , NumberOfMissingPacketsThisFrame(0) , NumberOfPacketsThisFrame(0) , CurrentRunOfDroppedOutPackets(0) , LongestRunOfDroppedOutPackets(0) , LongestRunOfDroppedInPackets(0) , NumberOfFramesWithBurstsOfPacketLoss(0) , NumberOfFramesWithNoPackets(0) , NumberOfTrackedFrames(0)
313 Пустое тело функции.
```

<a id="sym-1379242"></a>

## FNetConnectionPacketAnalytics::GetLongestRunOfDroppedInPackets

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 317 · function

```
const uint32 FNetConnectionPacketAnalytics::GetLongestRunOfDroppedInPackets() const
```

AST · строки 317–320

```
319 Возвращает LongestRunOfDroppedInPackets
```

<a id="sym-1379243"></a>

## FNetConnectionPacketAnalytics::GetLongestRunOfDroppedOutPackets

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 323 · function

```
const uint32 FNetConnectionPacketAnalytics::GetLongestRunOfDroppedOutPackets() const
```

AST · строки 323–326

```
325 Возвращает LongestRunOfDroppedOutPackets
```

<a id="sym-1379244"></a>

## FNetConnectionPacketAnalytics::GetNumberOfFramesWithBurstsOfPacketLoss

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 329 · function

```
const uint32 FNetConnectionPacketAnalytics::GetNumberOfFramesWithBurstsOfPacketLoss() const
```

AST · строки 329–332

```
331 Возвращает NumberOfFramesWithBurstsOfPacketLoss
```

<a id="sym-1379245"></a>

## FNetConnectionPacketAnalytics::GetNumberOfFramesWithNoPackets

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 335 · function

```
const uint32 FNetConnectionPacketAnalytics::GetNumberOfFramesWithNoPackets() const
```

AST · строки 335–338

```
337 Возвращает NumberOfFramesWithNoPackets
```

<a id="sym-1379246"></a>

## FNetConnectionPacketAnalytics::GetNumberOfTrackedFrames

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 341 · function

```
const uint64 FNetConnectionPacketAnalytics::GetNumberOfTrackedFrames() const
```

AST · строки 341–344

```
343 Возвращает NumberOfTrackedFrames
```

<a id="sym-1379247"></a>

## FNetConnectionPacketAnalytics::GetBurstyPacketLossPerSecond

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 346 · function

```
const double FNetConnectionPacketAnalytics::GetBurstyPacketLossPerSecond(double DurationSec) const
```

AST · строки 346–349

```
348 Возвращает DurationSec > 0.0 ? GetNumberOfFramesWithBurstsOfPacketLoss() / DurationSec : 0.0
```

<a id="sym-1379248"></a>

## FNetConnectionPacketAnalytics::Reset

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 352 · prototype

```
void FNetConnectionPacketAnalytics::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339706)

Комментарий исходника

```
Resets the state of tracking.
```

<a id="sym-1379249"></a>

## FNetConnectionPacketAnalytics::TrackAck

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 358 · prototype

```
void FNetConnectionPacketAnalytics::TrackAck(int32 PacketId)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339707)

<a id="sym-1379250"></a>

## FNetConnectionPacketAnalytics::TrackNak

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 359 · prototype

```
void FNetConnectionPacketAnalytics::TrackNak(int32 PacketId)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339708)

<a id="sym-1379251"></a>

## FNetConnectionPacketAnalytics::TrackInPacket

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 360 · prototype

```
void FNetConnectionPacketAnalytics::TrackInPacket(uint32 InPacketId,uint32 NumberOfMissingPackets)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339709)

<a id="sym-1379252"></a>

## FNetConnectionPacketAnalytics::Tick

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 362 · prototype

```
void FNetConnectionPacketAnalytics::Tick()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339710)

<a id="sym-1379253"></a>

## TPacketLossData::GetLossPercentage

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 392 · function

```
float TPacketLossData::GetLossPercentage() const
```

AST · строки 392–392

```
392 Возвращает LossPercentage
```

<a id="sym-1379254"></a>

## TPacketLossData::GetAvgLossPercentage

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 395 · function

```
float TPacketLossData::GetAvgLossPercentage() const
```

AST · строки 395–395

```
395 Возвращает AvgLossPercentage
```

<a id="sym-1379255"></a>

## TPacketLossData::UpdateLoss

Source/Runtime/Engine/Public/Net/NetAnalyticsTypes.h, строка 398 · function

```
void TPacketLossData::UpdateLoss(int32 NbPacketsLost,int32 TotalPackets,int32 SampleCount)
```

AST · строки 398–417

```
401 Объявляет — const int32 PacketsDuringLastPeriod = TotalPackets - TotalPacketsAtPeriodStart;
402 Записывает в LossPercentage значение PacketsDuringLastPeriod > 0 ? ((float)NbPacketsLost / (float)PacketsDuringLastPeriod) : 0.0f
405 Объявляет — const int32 SampleIndex = SampleCount % NbPeriodsForAverage;
406 Записывает в LossSamples[SampleIndex] значение LossPercentage
408 Объявляет — float RollingAverage = 0.0f;
409 Перебор — for (float LossSample : LossSamples)
411   Обновляет RollingAverage операцией += с LossSample
413 Записывает в AvgLossPercentage значение RollingAverage / NbPeriodsForAverage
416 Записывает в TotalPacketsAtPeriodStart значение TotalPackets
```

<a id="sym-1379256"></a>

## UNetFaultConfig::InitConfigDefaultsInternal

Source/Runtime/Engine/Public/Net/NetConnectionFaultRecovery.h, строка 25 · prototype

```
void UNetFaultConfig::InitConfigDefaultsInternal()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339711)

<a id="sym-1379257"></a>

## UE::Net::FNetConnectionFaultRecovery::InitDefaults

Source/Runtime/Engine/Public/Net/NetConnectionFaultRecovery.h, строка 53 · prototype

```
void UE::Net::FNetConnectionFaultRecovery::InitDefaults(FString InConfigContext,UNetConnection * InConnection)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339712)

Комментарий исходника

```
Initializes NetConnection-specified default values

@param InConfigContext	The context to use for altering this objects configuration (NetDriver name)
@param InConnection		The connection which owns this fault handler
```

<a id="sym-1379258"></a>

## UE::Net::FNetConnectionFaultRecovery::TickRealtime

Source/Runtime/Engine/Public/Net/NetConnectionFaultRecovery.h, строка 61 · prototype

```
void UE::Net::FNetConnectionFaultRecovery::TickRealtime(double TimeSeconds)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339713)

Комментарий исходника

```
Ticks fault recovery
NOTE: Takes approximate current time, instead of DeltaTime

@param TimeSeconds	The approximate current time
```

<a id="sym-1379259"></a>

## UE::Net::FNetConnectionFaultRecovery::DoesRequireTick

Source/Runtime/Engine/Public/Net/NetConnectionFaultRecovery.h, строка 68 · prototype

```
bool UE::Net::FNetConnectionFaultRecovery::DoesRequireTick() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339714)

Комментарий исходника

```
Whether or not calls to Tick are presently required

@return	Whether Tick is required
```

<a id="sym-1379260"></a>

## UE::Net::FNetConnectionFaultRecovery::InitEscalationManager

Source/Runtime/Engine/Public/Net/NetConnectionFaultRecovery.h, строка 70 · prototype

```
void UE::Net::FNetConnectionFaultRecovery::InitEscalationManager()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339715)

<a id="sym-1379261"></a>

## UE::Net::FNetConnectionFaultRecovery::NotifySeverityUpdate

Source/Runtime/Engine/Public/Net/NetConnectionFaultRecovery.h, строка 72 · prototype

```
void UE::Net::FNetConnectionFaultRecovery::NotifySeverityUpdate(const FEscalationState & OldState,const FEscalationState & NewState,ESeverityUpdate UpdateType)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339717)

<a id="sym-1379262"></a>

## FNetConnectionIdHandler::FNetConnectionIdHandler

Source/Runtime/Engine/Public/Net/NetConnectionIdHandler.h, строка 11 · prototype

```
FNetConnectionIdHandler::FNetConnectionIdHandler()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339718)

<a id="sym-1379263"></a>

## FNetConnectionIdHandler::~FNetConnectionIdHandler

Source/Runtime/Engine/Public/Net/NetConnectionIdHandler.h, строка 12 · prototype

```
FNetConnectionIdHandler::~FNetConnectionIdHandler()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339719)

<a id="sym-1379264"></a>

## FNetConnectionIdHandler::Init

Source/Runtime/Engine/Public/Net/NetConnectionIdHandler.h, строка 14 · prototype

```
void FNetConnectionIdHandler::Init(uint32 IdCount)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339720)

<a id="sym-1379265"></a>

## FNetConnectionIdHandler::Allocate

Source/Runtime/Engine/Public/Net/NetConnectionIdHandler.h, строка 16 · prototype

```
uint32 FNetConnectionIdHandler::Allocate()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339721)

<a id="sym-1379266"></a>

## FNetConnectionIdHandler::Free

Source/Runtime/Engine/Public/Net/NetConnectionIdHandler.h, строка 17 · prototype

```
void FNetConnectionIdHandler::Free(uint32 Id)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339722)

<a id="sym-1379267"></a>

## FNetConnectionIdHandler::GetMaxConnectionIdCount

Source/Runtime/Engine/Public/Net/NetConnectionIdHandler.h, строка 19 · prototype

```
uint32 FNetConnectionIdHandler::GetMaxConnectionIdCount() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339723)

<a id="sym-1379268"></a>

## UE::Net::Private::FDormantObjectReplicator::FDormantObjectReplicator

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 31 · prototype

```
UE::Net::Private::FDormantObjectReplicator::FDormantObjectReplicator(FObjectKey InObjectKey)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339724)

Комментарий исходника

```
Default constructor that will always create a replicator
```

<a id="sym-1379269"></a>

## UE::Net::Private::FDormantObjectReplicator::FDormantObjectReplicator

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 34 · prototype

```
UE::Net::Private::FDormantObjectReplicator::FDormantObjectReplicator(FObjectKey InObjectKey,const TSharedRef<FObjectReplicator> & ExistingReplicator)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339725)

Комментарий исходника

```
Constructor that copies an existing replicator
```

<a id="sym-1379270"></a>

## UE::Net::Private::FDormantObjectReplicator::operator ==

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 36 · function

```
bool UE::Net::Private::FDormantObjectReplicator::operator ==(const FDormantObjectReplicator & rhs) const
```

Результат определяет оператор == для левого операнда ObjectKey и правого операнда rhs.ObjectKey.

AST · строки 36–36

```
36 Возвращает ObjectKey == rhs.ObjectKey
```

<a id="sym-1379271"></a>

## UE::Net::Private::FDormantObjectReplicator::operator ==

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 37 · function

```
bool UE::Net::Private::FDormantObjectReplicator::operator ==(FObjectKey rhs) const
```

Результат определяет оператор == для левого операнда ObjectKey и правого операнда rhs.

AST · строки 37–37

```
37 Возвращает ObjectKey == rhs
```

<a id="sym-1379272"></a>

## UE::Net::Private::FActorDormantReplicators::FActorDormantReplicators

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 53 · function

```
UE::Net::Private::FActorDormantReplicators::FActorDormantReplicators(FObjectKey InOwnerActorKey)
```

AST · строки 53–53

```
53 Инициализирует — : OwnerActorKey(InOwnerActorKey)
53 Пустое тело функции.
```

<a id="sym-1379273"></a>

## UE::Net::Private::FActorDormantReplicators::operator ==

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 55 · function

```
bool UE::Net::Private::FActorDormantReplicators::operator ==(const FActorDormantReplicators & rhs) const
```

Результат определяет оператор == для левого операнда OwnerActorKey и правого операнда rhs.OwnerActorKey.

AST · строки 55–55

```
55 Возвращает OwnerActorKey == rhs.OwnerActorKey
```

<a id="sym-1379274"></a>

## UE::Net::Private::FActorDormantReplicators::operator ==

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 56 · function

```
bool UE::Net::Private::FActorDormantReplicators::operator ==(FObjectKey rhs) const
```

Результат определяет оператор == для левого операнда OwnerActorKey и правого операнда rhs.

AST · строки 56–56

```
56 Возвращает OwnerActorKey == rhs
```

<a id="sym-1379275"></a>

## UE::Net::Private::FActorDormantReplicators::CountBytes

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 58 · function

```
void UE::Net::Private::FActorDormantReplicators::CountBytes(FArchive & Ar) const
```

Передаёт управление DormantReplicators.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 58–58

```
58 Вызывает DormantReplicators.CountBytes(Ar)
```

<a id="sym-1379276"></a>

## UE::Net::Private::FActorDormantReplicators::FDormantObjectReplicatorKeyFuncs::GetSetKey

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 63 · function

```
KeyInitType UE::Net::Private::FActorDormantReplicators::FDormantObjectReplicatorKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 63–63

```
63 Возвращает Element.ObjectKey
```

<a id="sym-1379277"></a>

## UE::Net::Private::FActorDormantReplicators::FDormantObjectReplicatorKeyFuncs::Matches

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 64 · function

```
bool UE::Net::Private::FActorDormantReplicators::FDormantObjectReplicatorKeyFuncs::Matches(KeyInitType lhs,KeyInitType rhs)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 64–64

```
64 Возвращает lhs == rhs
```

<a id="sym-1379278"></a>

## UE::Net::Private::FActorDormantReplicators::FDormantObjectReplicatorKeyFuncs::GetKeyHash

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 65 · function

```
uint32 UE::Net::Private::FActorDormantReplicators::FDormantObjectReplicatorKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–65

```
65 Возвращает GetTypeHash(Key)
```

<a id="sym-1379279"></a>

## UE::Net::Private::FDormantReplicatorHolder::DoesReplicatorExist

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 89 · prototype

```
bool UE::Net::Private::FDormantReplicatorHolder::DoesReplicatorExist(AActor * DormantActor,UObject * ReplicatedObject) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339726)

Комментарий исходника

```
Are we currently storing an object replicator owned by the dormant actor. 

@param DormantActor The dormant actor that owns the replicated object
@param ReplicatedObject The object that was replicated and for whom we could be storing it's FObjectReplicator.
@return True if we are storing a replicator.
```

<a id="sym-1379280"></a>

## UE::Net::Private::FDormantReplicatorHolder::FindReplicator

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 98 · prototype

```
TSharedPtr<FObjectReplicator> UE::Net::Private::FDormantReplicatorHolder::FindReplicator(AActor * DormantActor,UObject * ReplicatedObject)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339727)

Комментарий исходника

```
Return the objector replicator for the given replicated object .

@param DormantActor The dormant actor that owns the replicated object.
@param ReplicatedObject The object that was replicated
@return The object replicator of the replicated object if we were holding one. Otherwise an invalid pointer
```

<a id="sym-1379281"></a>

## UE::Net::Private::FDormantReplicatorHolder::FindAndRemoveReplicator

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 107 · prototype

```
TSharedPtr<FObjectReplicator> UE::Net::Private::FDormantReplicatorHolder::FindAndRemoveReplicator(AActor * DormantActor,UObject * ReplicatedObject)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339728)

Комментарий исходника

```
Return the object replicator for the given replicated object but also remove the reference to that object replicator.

@param DormantActor The dormant actor that owns the replicated object
@param ReplicatedObject The object that was replicated and for whom we want it's FObjectReplicator.
@return The object replicator of the replicated object if we were holding one. Otherwise an invalid pointer
```

<a id="sym-1379282"></a>

## UE::Net::Private::FDormantReplicatorHolder::CreateAndStoreReplicator

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 118 · prototype

```
const TSharedRef<FObjectReplicator> & UE::Net::Private::FDormantReplicatorHolder::CreateAndStoreReplicator(AActor * DormantActor,UObject * ReplicatedObject,bool & bOverwroteExistingReplicator)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339729)

Комментарий исходника

```
Create an object replicator for the given replicated object and store a reference to it.
Does not initialize the Replicator but simply allocates it.

@param DormantActor The dormant actor that owns the replicated object
@param ReplicatedObject The object that will be tied to the new ObjectReplicator.
@param bOverwroteExistingReplicator When it returns true it means we erased an existing replicator.
@return Return a reference to the object replicator we created and are now storing.
```

<a id="sym-1379283"></a>

## UE::Net::Private::FDormantReplicatorHolder::StoreReplicator

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 127 · prototype

```
void UE::Net::Private::FDormantReplicatorHolder::StoreReplicator(AActor * DormantActor,UObject * ReplicatedObject,const TSharedRef<FObjectReplicator> & ObjectReplicator)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339730)

Комментарий исходника

```
Store an existing replicator tied to the given replicated object

@param DormantActor The dormant actor that owns the replicated object
@param ReplicatedObject The object that is tied to the existing replicator
@param ObjectReplicator The existing replicator we that will be stored
```

<a id="sym-1379284"></a>

## UE::Net::Private::FDormantReplicatorHolder::RemoveStoredReplicator

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 136 · prototype

```
bool UE::Net::Private::FDormantReplicatorHolder::RemoveStoredReplicator(AActor * DormantActor,FObjectKey ReplicatedObjectKey)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339731)

Комментарий исходника

```
Remove our reference to the object replicator tied to the given replicated object

@param DormantActor The dormant actor that owns the replicated object
@param ReplicatedObjectKey The object key to a replicated object that may have stored it's object replicator here
@return Return true if we did find the replicated object and removed it
```

<a id="sym-1379285"></a>

## UE::Net::Private::FDormantReplicatorHolder::CleanupAllReplicatorsOfActor

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 143 · prototype

```
void UE::Net::Private::FDormantReplicatorHolder::CleanupAllReplicatorsOfActor(AActor * DormantActor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339732)

Комментарий исходника

```
Remove the references to all the object replicators tied to the given actor

@param DormantActor The dormant actor we want to clean any reference to
```

<a id="sym-1379286"></a>

## UE::Net::Private::FDormantReplicatorHolder::CleanupStaleObjects

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 152 · prototype

```
void UE::Net::Private::FDormantReplicatorHolder::CleanupStaleObjects(FNetworkObjectList & NetworkObjectList,UObject * ReferenceOwner)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339733)

Комментарий исходника

```
Iterate over all the stored object replicators and destroy any that are tied to a replicated object that is now considered invalid.
This version will decrement the subobject references stored in the networkobject list too.

@param FNetworkObjectList The netdriver's network object list
@param ReferenceOwner The connection owner that is storing those dormant objects
```

<a id="sym-1379287"></a>

## UE::Net::Private::FDormantReplicatorHolder::ForEachDormantReplicator

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 157 · prototype

```
void UE::Net::Private::FDormantReplicatorHolder::ForEachDormantReplicator(UE::Net::FExecuteForEachDormantReplicator Function)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339734)

Комментарий исходника

```
Execute the passed function on each dormant replicator we are holding
```

<a id="sym-1379288"></a>

## UE::Net::Private::FDormantReplicatorHolder::ForEachDormantReplicatorOfActor

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 162 · prototype

```
void UE::Net::Private::FDormantReplicatorHolder::ForEachDormantReplicatorOfActor(AActor * DormantActor,UE::Net::FExecuteForEachDormantReplicator Function)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339735)

Комментарий исходника

```
Execute the passed function on each dormant replicatof owned by the given dormant actor
```

<a id="sym-1379289"></a>

## UE::Net::Private::FDormantReplicatorHolder::EmptySet

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 167 · prototype

```
void UE::Net::Private::FDormantReplicatorHolder::EmptySet()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339736)

Комментарий исходника

```
Remove every reference that is still stored.
```

<a id="sym-1379290"></a>

## UE::Net::Private::FDormantReplicatorHolder::CountBytes

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 169 · prototype

```
void UE::Net::Private::FDormantReplicatorHolder::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339737)

<a id="sym-1379291"></a>

## UE::Net::Private::FDormantReplicatorHolder::FActorDormantReplicatorsKeyFuncs::GetSetKey

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 174 · function

```
KeyInitType UE::Net::Private::FDormantReplicatorHolder::FActorDormantReplicatorsKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 174–174

```
174 Возвращает Element.OwnerActorKey
```

<a id="sym-1379292"></a>

## UE::Net::Private::FDormantReplicatorHolder::FActorDormantReplicatorsKeyFuncs::Matches

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 175 · function

```
bool UE::Net::Private::FDormantReplicatorHolder::FActorDormantReplicatorsKeyFuncs::Matches(KeyInitType lhs,KeyInitType rhs)
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 175–175

```
175 Возвращает lhs == rhs
```

<a id="sym-1379293"></a>

## UE::Net::Private::FDormantReplicatorHolder::FActorDormantReplicatorsKeyFuncs::GetKeyHash

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 176 · function

```
uint32 UE::Net::Private::FDormantReplicatorHolder::FActorDormantReplicatorsKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–176

```
176 Возвращает GetTypeHash(Key)
```

<a id="sym-1379294"></a>

## UE::Net::Private::FDormantReplicatorHolder::FindFlushedObjectsForActor

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 190 · prototype

```
UE::Net::FDormantObjectMap * UE::Net::Private::FDormantReplicatorHolder::FindFlushedObjectsForActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339738)

Комментарий исходника

```
Retrieve stored set of replicated sub-objects of the given actor at the time of the last dormancy flush
This data is cleared when the actor is processed by ReplicateActor

@param Actor		The actor to retrieve the object map for
@return A map of network guids to weak object pointers, or nullptr
```

<a id="sym-1379295"></a>

## UE::Net::Private::FDormantReplicatorHolder::FindOrAddFlushedObjectsForActor

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 199 · prototype

```
UE::Net::FDormantObjectMap & UE::Net::Private::FDormantReplicatorHolder::FindOrAddFlushedObjectsForActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339739)

Комментарий исходника

```
Retrieve stored set of replicated sub-objects of the given actor at the time of the last dormancy flush
This data is cleared when the actor is processed by ReplicateActor

@param Actor		The actor to retrieve the object map for
@return A map of network guids to weak object pointers
```

<a id="sym-1379296"></a>

## UE::Net::Private::FDormantReplicatorHolder::ClearFlushedObjectsForActor

Source/Runtime/Engine/Public/Net/NetDormantHolder.h, строка 206 · prototype

```
void UE::Net::Private::FDormantReplicatorHolder::ClearFlushedObjectsForActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339740)

Комментарий исходника

```
Clear stored flushed replicated sub-objects for a given actor, generally after replication or when the actor is destroyed

@param Actor		The actor to clear the flushed object data for
```

<a id="sym-1379297"></a>

## UE::Net::FNetIDVariant::FNetIDVariant

Source/Runtime/Engine/Public/Net/NetIDVariant.h, строка 28 · prototype

```
UE::Net::FNetIDVariant::FNetIDVariant()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1379298"></a>

## UE::Net::FNetIDVariant::FNetIDVariant

Source/Runtime/Engine/Public/Net/NetIDVariant.h, строка 30 · prototype

```
UE::Net::FNetIDVariant::FNetIDVariant(FNetworkGUID NetGUID)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339769)

<a id="sym-1379299"></a>

## UE::Net::FNetIDVariant::FNetIDVariant

Source/Runtime/Engine/Public/Net/NetIDVariant.h, строка 31 · prototype

```
UE::Net::FNetIDVariant::FNetIDVariant(FNetRefHandle NetRefHandle)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339770)

<a id="sym-1379300"></a>

## UE::Net::FNetIDVariant::IsValid

Source/Runtime/Engine/Public/Net/NetIDVariant.h, строка 37 · prototype

```
bool UE::Net::FNetIDVariant::IsValid() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339772)

Комментарий исходника

```
Returns whether the stored ID or handle is valid
```

<a id="sym-1379301"></a>

## UE::Net::FNetIDVariant::GetVariant

Source/Runtime/Engine/Public/Net/NetIDVariant.h, строка 40 · function

```
FVariantType UE::Net::FNetIDVariant::GetVariant() const
```

AST · строки 40–43

```
42 Возвращает Variant
```

<a id="sym-1379302"></a>

## UE::Net::FNetIDVariant::operator ==

Source/Runtime/Engine/Public/Net/NetIDVariant.h, строка 46 · prototype

```
bool UE::Net::FNetIDVariant::operator ==(const FNetIDVariant & RHS) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339771)

Комментарий исходника

```
Equality comparison
```

<a id="sym-1379303"></a>

## UE::Net::FNetIDVariant::ToString

Source/Runtime/Engine/Public/Net/NetIDVariant.h, строка 49 · prototype

```
FString UE::Net::FNetIDVariant::ToString() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339774)

Комментарий исходника

```
Output to string
```

<a id="sym-1379304"></a>

## UE::Net::GetTypeHash

Source/Runtime/Engine/Public/Net/NetIDVariant.h, строка 55 · function

```
uint32 UE::Net::GetTypeHash(const FNetIDVariant & NetID)
```

AST · строки 55–71

```
58 Объявляет — uint8 TypeIndex = static_cast<uint8>(NetID.GetVariant().GetIndex());
60 Объявляет — uint32 IDHash = 0;
61 Если (NetID.GetVariant().IsType<FNetworkGUID>())
63   Записывает в IDHash значение GetTypeHash(NetID.GetVariant().Get<FNetworkGUID>())
65 Иначе
65   Если (NetID.GetVariant().IsType<FNetRefHandle>())
67     Записывает в IDHash значение GetTypeHash(NetID.GetVariant().Get<FNetRefHandle>())
70 Возвращает HashCombineFast(TypeIndex, IDHash)
```

<a id="sym-1379305"></a>

## FNetPacketNotify::FNetPacketNotify

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 64 · prototype

```
FNetPacketNotify::FNetPacketNotify()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339787)

Комментарий исходника

```
Constructor
```

<a id="sym-1379306"></a>

## FNetPacketNotify::Init

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 67 · prototype

```
void FNetPacketNotify::Init(SequenceNumberT InitialInSeq,SequenceNumberT InitialOutSeq)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339792)

Комментарий исходника

```
Init notification with expected initial sequence numbers
```

<a id="sym-1379307"></a>

## FNetPacketNotify::AckSeq

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 70 · function

```
void FNetPacketNotify::AckSeq(SequenceNumberT Seq)
```

Передаёт управление AckSeq с аргументами Seq, true. Сам вызов записан как отдельная инструкция.

AST · строки 70–70

```
70 Вызывает AckSeq(Seq, true)
```

<a id="sym-1379308"></a>

## FNetPacketNotify::NakSeq

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 73 · function

```
void FNetPacketNotify::NakSeq(SequenceNumberT Seq)
```

Передаёт управление AckSeq с аргументами Seq, false. Сам вызов записан как отдельная инструкция.

AST · строки 73–73

```
73 Вызывает AckSeq(Seq, false)
```

<a id="sym-1379309"></a>

## FNetPacketNotify::CommitAndIncrementOutSeq

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 76 · prototype

```
SequenceNumberT FNetPacketNotify::CommitAndIncrementOutSeq()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339802)

Комментарий исходника

```
Increment outgoing seq number and commit data
```

<a id="sym-1379310"></a>

## FNetPacketNotify::WriteHeader

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 82 · prototype

```
bool FNetPacketNotify::WriteHeader(FBitWriter & Writer,bool bRefresh=false)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339800)

Комментарий исходника

```
Write NotificationHeader, and update outgoing ack record 
if bRefresh is true we will attempt to refresh a previously written header if the resulting size will be the same as the already written header.
returns true if data was written, and false if no data was written which might be the case if we try to rewrite an existing header but the required size differs.
```

<a id="sym-1379311"></a>

## FNetPacketNotify::ReadHeader

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 85 · prototype

```
bool FNetPacketNotify::ReadHeader(FNotificationHeader & Data,FBitReader & Reader) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339801)

Комментарий исходника

```
Read header from stream
```

<a id="sym-1379312"></a>

## FNetPacketNotify::GetSequenceDelta

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 90 · function

```
SequenceNumberT::DifferenceT FNetPacketNotify::GetSequenceDelta(const FNotificationHeader & NotificationData)
```

AST · строки 90–100

```
92 Если (NotificationData.Seq > InSeq && NotificationData.AckedSeq >= OutAckSeq && OutSeq > NotificationData.AckedSeq)
94   Возвращает SequenceNumberT::Diff(NotificationData.Seq, InSeq)
96 Иначе
98   Возвращает 0
```

<a id="sym-1379313"></a>

## FNetPacketNotify::Update

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 110 · prototype

```
SequenceNumberT::DifferenceT FNetPacketNotify::Update(const FNotificationHeader & NotificationData,Functor && InFunc)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379331)

Комментарий исходника

```
Update state of PacketNotification based on received header and invoke packet notifications for received acks.

@param NotificationData			The header to update from
@param InFunc					A function in the format (void)(FNetPacketNotify::SequenceNumberT AckedSequence, bool bDelivered) to handle packet notifications.
@return							The > 0 delta of the incoming seq if within half the seq number space. 0 if the received seq is outside current window ,or the ack seq received is invalid.
```

<a id="sym-1379314"></a>

## FNetPacketNotify::GetInSeqHistory

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 113 · function

```
const SequenceHistoryT & FNetPacketNotify::GetInSeqHistory() const
```

Границы Ctags · строки 113–113

```
113 Возвращает InSeqHistory
```

<a id="sym-1379315"></a>

## FNetPacketNotify::GetInSeq

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 116 · function

```
SequenceNumberT FNetPacketNotify::GetInSeq() const
```

AST · строки 116–116

```
116 Возвращает InSeq
```

<a id="sym-1379316"></a>

## FNetPacketNotify::GetInAckSeq

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 119 · function

```
SequenceNumberT FNetPacketNotify::GetInAckSeq() const
```

AST · строки 119–119

```
119 Возвращает InAckSeq
```

<a id="sym-1379317"></a>

## FNetPacketNotify::GetOutSeq

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 122 · function

```
SequenceNumberT FNetPacketNotify::GetOutSeq() const
```

AST · строки 122–122

```
122 Возвращает OutSeq
```

<a id="sym-1379318"></a>

## FNetPacketNotify::GetOutAckSeq

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 125 · function

```
SequenceNumberT FNetPacketNotify::GetOutAckSeq() const
```

AST · строки 125–125

```
125 Возвращает OutAckSeq
```

<a id="sym-1379319"></a>

## FNetPacketNotify::CanSend

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 128 · function

```
bool FNetPacketNotify::CanSend() const
```

AST · строки 128–128

```
128 Объявляет — SequenceNumberT NextOutSeq = OutSeq;
128 Операция — ++NextOutSeq
128 Возвращает NextOutSeq >= OutAckSeq
```

<a id="sym-1379320"></a>

## FNetPacketNotify::IsSequenceWindowFull

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 134 · prototype

```
bool FNetPacketNotify::IsSequenceWindowFull(uint32 SafetyMargin=0U) const
```

[Разбор связанной реализации](symbols-1380.md#sym-1379330)

Комментарий исходника

```
Return whether we can send packets without exhausting the packet sequence history window, as it could cause packets to be NAKed even when they've been received by the remote peer. 
@param SafetyMargin A small number representing how many packets you would like to keep as a safety margin for heart beats or other important packets.
```

<a id="sym-1379321"></a>

## FNetPacketNotify::GetCurrentSequenceHistoryLength

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 137 · prototype

```
SequenceNumberT::DifferenceT FNetPacketNotify::GetCurrentSequenceHistoryLength() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339788)

Комментарий исходника

```
Get the current sequenceHistory length in bits, clamped to the maximum history length
```

<a id="sym-1379322"></a>

## FNetPacketNotify::IsWaitingForSequenceHistoryFlush

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 140 · function

```
bool FNetPacketNotify::IsWaitingForSequenceHistoryFlush() const
```

Результат определяет оператор > для левого операнда WaitingForFlushSeqAck и правого операнда OutAckSeq.

AST · строки 140–140

```
140 Возвращает WaitingForFlushSeqAck > OutAckSeq
```

<a id="sym-1379323"></a>

## FNetPacketNotify::UpdateInAckSeqAck

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 167 · prototype

```
SequenceNumberT FNetPacketNotify::UpdateInAckSeqAck(SequenceNumberT::DifferenceT AckCount,SequenceNumberT AckedSeq)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339791)

<a id="sym-1379324"></a>

## FNetPacketNotify::InternalUpdate

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 168 · prototype

```
SequenceNumberT::DifferenceT FNetPacketNotify::InternalUpdate(const FNotificationHeader & NotificationData,SequenceNumberT::DifferenceT InSeqDelta)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339795)

<a id="sym-1379325"></a>

## FNetPacketNotify::GetHasUnacknowledgedAcks

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 171 · prototype

```
bool FNetPacketNotify::GetHasUnacknowledgedAcks() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339790)

Комментарий исходника

```
Returns true if sequence history contains any packets marked as received for which we have not yet received an ack
```

<a id="sym-1379326"></a>

## FNetPacketNotify::WillSequenceFitInSequenceHistory

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 174 · prototype

```
bool FNetPacketNotify::WillSequenceFitInSequenceHistory(SequenceNumberT Seq) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339789)

Комментарий исходника

```
Returns true if we can acknowledge the Seq without overshooting the sequence history
```

<a id="sym-1379327"></a>

## FNetPacketNotify::SetWaitForSequenceHistoryFlush

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 177 · prototype

```
void FNetPacketNotify::SetWaitForSequenceHistoryFlush()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339793)

Комментарий исходника

```
Initiates a wait for a flush of the sequence history
```

<a id="sym-1379328"></a>

## FNetPacketNotify::ProcessReceivedAcks

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 180 · prototype

```
void FNetPacketNotify::ProcessReceivedAcks(const FNotificationHeader & NotificationData,Functor && InFunc)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379332)

<a id="sym-1379329"></a>

## FNetPacketNotify::AckSeq

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 181 · prototype

```
void FNetPacketNotify::AckSeq(SequenceNumberT AckedSeq,bool IsAck)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339794)

<a id="sym-1379330"></a>

## FNetPacketNotify::IsSequenceWindowFull

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 188 · function

```
bool FNetPacketNotify::IsSequenceWindowFull(uint32 SafetyMargin) const
```

AST · строки 188–192

```
190 Объявляет — const SequenceNumberT SequenceLength = OutSeq - OutAckSeq;
191 Возвращает SequenceLength > MaxSequenceHistoryLength || (SafetyMargin >= MaxSequenceHistoryLength) || (SequenceLength.Get() > (MaxSequenceHistoryLength - SafetyMargin))
```

<a id="sym-1379331"></a>

## FNetPacketNotify::Update

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 195 · function

```
FNetPacketNotify::SequenceNumberT::DifferenceT FNetPacketNotify::Update(const FNotificationHeader & NotificationData,Functor && InFunc)
```

AST · строки 195–211

```
197 Объявляет — const SequenceNumberT::DifferenceT InSeqDelta = GetSequenceDelta(NotificationData);
199 Если (InSeqDelta > 0)
201   Вызывает UE_LOG_PACKET_NOTIFY(TEXT("FNetPacketNotify::Update - Seq %u, InSeq %u"), NotificationData.Seq.Get(), InSeq.Get())
203   Вызывает ProcessReceivedAcks(NotificationData, InFunc)
205   Возвращает InternalUpdate(NotificationData, InSeqDelta)
207 Иначе
209   Возвращает 0
```

<a id="sym-1379332"></a>

## FNetPacketNotify::ProcessReceivedAcks

Source/Runtime/Engine/Public/Net/NetPacketNotify.h, строка 214 · function

```
void FNetPacketNotify::ProcessReceivedAcks(const FNotificationHeader & NotificationData,Functor && InFunc)
```

AST · строки 214–328

```
216 Если (NotificationData.AckedSeq > OutAckSeq)
219   Объявляет — SequenceNumberT::DifferenceT AckCount = SequenceNumberT::Diff(NotificationData.AckedSeq, OutAckSeq);
220   Вызывает UE_LOG_PACKET_NOTIFY(TEXT("Notification::ProcessReceivedAcks - AckedSeq: %u, OutAckSeq: %u AckCount: %u RemoteWaitingForFlush: %u"), NotificationData.AckedSeq.Get(), OutAckSeq.Get(), AckCount, NotificationData.bRemoteIsWaitingForHistoryReset ? 1U : 0U)
225   Объявляет — const SequenceNumberT NewInAckSeqAck = UpdateInAckSeqAck(AckCount, NotificationData.AckedSeq);
226   Если (NewInAckSeqAck > InAckSeqAck)
228     Вызывает UE_LOG_PACKET_NOTIFY(TEXT("FNetPacketNotify::ProcessReceivedAcks - Advance InAckSeqAck: %u"), NewInAckSeqAck.Get())
229     Записывает в InAckSeqAck значение NewInAckSeqAck
234   Объявляет — SequenceNumberT CurrentAck(OutAckSeq);
235   Операция — ++CurrentAck
239   Объявляет — const SequenceNumberT::DifferenceT HistoryBits = static_cast<SequenceNumberT::DifferenceT>(NotificationData.HistoryWordCount * SequenceHistoryT::BitsPerWord);
244   Объявляет — SequenceNumberT::DifferenceT MissingAckCount = 0U;
245   Если (AckCount > HistoryBits)
247     Записывает в MissingAckCount значение AckCount - HistoryBits
248     Вызывает UE_LOG_PACKET_NOTIFY(TEXT("FNetPacketNotify::ProcessReceivedAcks - Missed Acks: AckedSeq: %u, OutAckSeq: %u, FirstMissingSeq: %u Count: %u"), NotificationData.AckedSeq.Get(), OutAckSeq.Get(), CurrentAck.Get(), MissingAckCount)
251   Если (NotificationData.bRemoteIsWaitingForHistoryReset)
255     Если (NotificationData.AckedHistorySeq > OutAckSeq)
257       Объявляет — SequenceNumberT::DifferenceT AckCountInHistory = SequenceNumberT::Diff(NotificationData.AckedHistorySeq, OutAckSeq);
260       Цикл с условием — while (AckCountInHistory > HistoryBits)
262         Операция — --AckCountInHistory
263         Операция — --AckCount
264         Вызывает InFunc(CurrentAck, false)
265         Операция — ++CurrentAck
269       Цикл с условием — while (AckCountInHistory > 0)
271         Операция — --AckCountInHistory
272         Операция — --AckCount
274         Объявляет — const uint32 AckIndex = AckCountInHistory;
276         Вызывает UE_LOG_PACKET_NOTIFY(TEXT("Notification::ProcessReceivedAcks Seq: %u - IsAck: %u HistoryIndex: %u"), CurrentAck.Get(), NotificationData.History.IsDelivered(AckIndex) ? 1u : 0u, AckIndex)
277         Вызывает InFunc(CurrentAck, NotificationData.History.IsDelivered(AckIndex))
278         Операция — ++CurrentAck
283     Цикл с условием — while (AckCount > 0)
285       Операция — --AckCount
286       Вызывает InFunc(CurrentAck, false)
287       Операция — ++CurrentAck
290   Иначе
295     Цикл с условием — while (AckCount > HistoryBits)
297       Операция — --AckCount
298       Вызывает InFunc(CurrentAck, false)
299       Операция — ++CurrentAck
303     Цикл с условием — while (AckCount > 0)
305       Операция — --AckCount
306       Вызывает UE_LOG_PACKET_NOTIFY(TEXT("Notification::ProcessReceivedAcks Seq: %u - IsAck: %u HistoryIndex: %u"), CurrentAck.Get(), NotificationData.History.IsDelivered(AckCount) ? 1u : 0u, AckCount)
307       Вызывает InFunc(CurrentAck, NotificationData.History.IsDelivered(AckCount))
308       Операция — ++CurrentAck
313   Если (IsWaitingForSequenceHistoryFlush() && NotificationData.AckedSeq >= WaitingForFlushSeqAck)
315     Вызывает UE_LOG_PACKET_NOTIFY(TEXT("ClearIsWaitingForSequenceHistoryFlush %u"), NotificationData.AckedSeq.Get())
316     Вызывает InSeqHistory.Reset()
317     Записывает в WaitingForFlushSeqAck значение NotificationData.AckedSeq
320   Записывает в OutAckSeq значение NotificationData.AckedSeq
323   Если (OutAckSeq > WaitingForFlushSeqAck)
325     Записывает в WaitingForFlushSeqAck значение OutAckSeq
```

<a id="sym-1379333"></a>

## UE::Net::Private::PingTypeToIdx

Source/Runtime/Engine/Public/Net/NetPing.h, строка 27 · function

```
int32 UE::Net::Private::PingTypeToIdx(EPingType PingType)
```

AST · строки 27–40

```
31 Объявляет — uint32 Value = static_cast<uint32>(PingType);
32 Объявляет — uint32 Pos = 0;
33 Если (Value >= 1<<16)
33   Обновляет Value операцией >>= с 16
33   Обновляет Pos операцией += с 16
34 Если (Value >= 1<< 8)
34   Обновляет Value операцией >>= с 8
34   Обновляет Pos операцией += с 8
35 Если (Value >= 1<< 4)
35   Обновляет Value операцией >>= с 4
35   Обновляет Pos операцией += с 4
36 Если (Value >= 1<< 2)
36   Обновляет Value операцией >>= с 2
36   Обновляет Pos операцией += с 2
37 Если (Value >= 1<< 1)
37   Обновляет Pos операцией += с 1
39 Возвращает Pos
```

<a id="sym-1379334"></a>

## UE::Net::Private::PingTypeToIdxRuntime

Source/Runtime/Engine/Public/Net/NetPing.h, строка 48 · function

```
int32 UE::Net::Private::PingTypeToIdxRuntime(EPingType PingType)
```

AST · строки 48–51

```
50 Возвращает FMath::FloorLog2(static_cast<uint32>(PingType))
```

<a id="sym-1379335"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Net/NetPing.h, строка 72 · prototype

```
ENUM_CLASS_FLAGS(EPingType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1379336"></a>

## UE::Net::IsValidPingType

Source/Runtime/Engine/Public/Net/NetPing.h, строка 116 · function

```
bool UE::Net::IsValidPingType(EPingType PingType)
```

AST · строки 116–121

```
118 Объявляет — const uint32 PingTypeVal = static_cast<uint32>(PingType);
120 Возвращает FMath::IsPowerOfTwo(PingTypeVal) && PingTypeVal <= static_cast<uint32>(EPingType::Max)
```

<a id="sym-1379337"></a>

## UE::Net::FNetPing::FMovingAverageStorage::FMovingAverageStorage

Source/Runtime/Engine/Public/Net/NetPing.h, строка 181 · prototype

```
UE::Net::FNetPing::FMovingAverageStorage::FMovingAverageStorage()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339816)

<a id="sym-1379338"></a>

## UE::Net::FNetPing::FPlayerStateAvgStorage::Reset

Source/Runtime/Engine/Public/Net/NetPing.h, строка 212 · prototype

```
void UE::Net::FNetPing::FPlayerStateAvgStorage::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339817)

Комментарий исходника

```
Resets values to their base state
```

<a id="sym-1379339"></a>

## UE::Net::FNetPing::FPlayerStateAvgStorage::UpdatePing

Source/Runtime/Engine/Public/Net/NetPing.h, строка 218 · prototype

```
void UE::Net::FNetPing::FPlayerStateAvgStorage::UpdatePing(double TimeVal,float InPing)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339818)

Комментарий исходника

```
Receives ping updates for the client (both clientside and serverside), from the net driver
NOTE: This updates much more frequently clientside, thus the clientside ping will often be different to what the server displays
```

<a id="sym-1379340"></a>

## UE::Net::FNetPing::FPlayerStateAvgStorage::RecalculateAvgPing

Source/Runtime/Engine/Public/Net/NetPing.h, строка 222 · prototype

```
void UE::Net::FNetPing::FPlayerStateAvgStorage::RecalculateAvgPing()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339819)

Комментарий исходника

```
Recalculates the replicated Ping value once per second (both clientside and serverside), based upon collected ping data
```

<a id="sym-1379341"></a>

## UE::Net::FNetPing::FNetPing

Source/Runtime/Engine/Public/Net/NetPing.h, строка 227 · prototype

```
UE::Net::FNetPing::FNetPing()
```

Явное объявление · строки 227–227

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379342"></a>

## UE::Net::FNetPing::FNetPing

Source/Runtime/Engine/Public/Net/NetPing.h, строка 229 · prototype

```
UE::Net::FNetPing::FNetPing(UNetConnection * InOwner)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339820)

<a id="sym-1379343"></a>

## UE::Net::FNetPing::~FNetPing

Source/Runtime/Engine/Public/Net/NetPing.h, строка 232 · prototype

```
UE::Net::FNetPing::~FNetPing()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339821)

<a id="sym-1379344"></a>

## UE::Net::FNetPing::CreateNetPing

Source/Runtime/Engine/Public/Net/NetPing.h, строка 241 · prototype

```
TPimplPtr<FNetPing> UE::Net::FNetPing::CreateNetPing(UNetConnection * InOwner)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339822)

Комментарий исходника

```
Creates a new FNetPing instance, owned by the specified NetConnection.
NOTE: Presently only enabled for GameNetDriver, but can support other NetDriver's (except ICMP ping).

@param InOwner	The owner of the new FNetPing instance.
@return			Returns the new FNetPing instance, or nullptr if disabled. Uses TPimplPtr for compatibility with forward-declare.
```

<a id="sym-1379345"></a>

## UE::Net::FNetPing::UpdatePing

Source/Runtime/Engine/Public/Net/NetPing.h, строка 250 · prototype

```
void UE::Net::FNetPing::UpdatePing(EPingType PingType,double TimeVal,double PingValue)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339825)

Комментарий исходника

```
Updates the value of the specified ping type, with a new ping reading (in seconds).

@param PingType		The type of ping being updated.
@param TimeVal		The time that the ping reading was calculated.
@param PingValue		The value of the new ping reading, in seconds.
```

<a id="sym-1379346"></a>

## UE::Net::FNetPing::UpdatePingTimeout

Source/Runtime/Engine/Public/Net/NetPing.h, строка 257 · prototype

```
void UE::Net::FNetPing::UpdatePingTimeout(EPingType PingType)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339826)

Комментарий исходника

```
Records a ping timeout, for the specified ping type.

@param PingType		The type of ping which timed out.
```

<a id="sym-1379347"></a>

## UE::Net::FNetPing::GetPingValues

Source/Runtime/Engine/Public/Net/NetPing.h, строка 265 · prototype

```
FPingValues UE::Net::FNetPing::GetPingValues(EPingType PingType) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339831)

Комментарий исходника

```
Retrieves the ping results for the specified ping type, in seconds.

@param PingType		The type of ping to retrieve results for.
@return				Returns the ping results for the specified type, in seconds.
```

<a id="sym-1379348"></a>

## UE::Net::FNetPing::TickRealtime

Source/Runtime/Engine/Public/Net/NetPing.h, строка 272 · prototype

```
void UE::Net::FNetPing::TickRealtime(double CurTimeSeconds)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339833)

Комментарий исходника

```
Ticks the ping handler.

@param CurTimeSeconds	The current time in seconds.
```

<a id="sym-1379349"></a>

## UE::Net::FNetPing::HandleNetPingControlMessage

Source/Runtime/Engine/Public/Net/NetPing.h, строка 281 · prototype

```
void UE::Net::FNetPing::HandleNetPingControlMessage(UNetConnection * Connection,ENetPingControlMessage MessageType,FString MessageStr)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339840)

Комментарий исходника

```
Handles NMT_NetPing control channel messages, serverside/clientside.

@param Connection	The connection that received the message
@param MessageType	The type of message received
@param MessageStr	The message content.
```

<a id="sym-1379350"></a>

## UE::Net::FNetPing::GetPingTypes

Source/Runtime/Engine/Public/Net/NetPing.h, строка 286 · function

```
EPingType UE::Net::FNetPing::GetPingTypes() const
```

AST · строки 286–289

```
288 Возвращает PingTypes
```

<a id="sym-1379351"></a>

## UE::Net::FNetPing::UseAlternatePingAddress

Source/Runtime/Engine/Public/Net/NetPing.h, строка 297 · prototype

```
void UE::Net::FNetPing::UseAlternatePingAddress(EPingType PingType)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339843)

Комментарий исходника

```
Activates a previously received alternate ping address for the specified ping type,
replacing the current active ping address override.

@param PingType	The type of ping to activate the alternate address for.
```

<a id="sym-1379352"></a>

## UE::Net::FNetPing::HasAlternatePingAddress

Source/Runtime/Engine/Public/Net/NetPing.h, строка 305 · prototype

```
bool UE::Net::FNetPing::HasAlternatePingAddress(EPingType PingType) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339844)

Комментарий исходника

```
Returns whether an alternate ping address has been received for the specified ping type.

@param PingType	The type of ping to check for an alternate address.
@return			True if an alternate address is available.
```

<a id="sym-1379353"></a>

## UE::Net::FNetPing::GetOnAlternatePingAddressReceivedDelegate

Source/Runtime/Engine/Public/Net/NetPing.h, строка 309 · function

```
FOnAlternatePingAddressReceivedSignature::RegistrationType & UE::Net::FNetPing::GetOnAlternatePingAddressReceivedDelegate()
```

Границы Ctags · строки 309–309

```
309 Возвращает OnAlternatePingAddressReceivedDelegate
```

<a id="sym-1379354"></a>

## UE::Net::FNetPing::Init

Source/Runtime/Engine/Public/Net/NetPing.h, строка 315 · prototype

```
void UE::Net::FNetPing::Init()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339823)

Комментарий исходника

```
Initialize the ping handler
```

<a id="sym-1379355"></a>

## UE::Net::FNetPing::UpdatePingStats

Source/Runtime/Engine/Public/Net/NetPing.h, строка 324 · prototype

```
void UE::Net::FNetPing::UpdatePingStats(EPingType PingType,double CurrentValue)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339827)

Комментарий исходника

```
Update the 'stat ping' ping value for the specified ping type.

@param PingType		The type of ping having its stats value set.
@param CurrentValue	The value to assign to stats, for the specified ping value.
```

<a id="sym-1379356"></a>

## UE::Net::FNetPing::UpdateTimeoutStats

Source/Runtime/Engine/Public/Net/NetPing.h, строка 333 · prototype

```
void UE::Net::FNetPing::UpdateTimeoutStats(EPingType PingType,uint32 NumTimeouts,double TimeoutPercent)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339828)

Комментарий исходника

```
Update the 'stat ping' timeout values for the specified ping type.

@param PingType			The type of ping having its stats value set.
@param NumTimeouts		The number of times this ping type has timed out.
@param TimeoutPercent	The percentage of time this ping type has timed out.
```

<a id="sym-1379357"></a>

## UE::Net::FNetPing::GetPingStorageValues

Source/Runtime/Engine/Public/Net/NetPing.h, строка 343 · prototype

```
const FSampleMinMaxAvg & UE::Net::FNetPing::GetPingStorageValues(EPingType PingType) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339829)

Комментарий исходника

```
Returns the read-only stored values, for the specified ping type.
NOTE: Not safe to call without verifying PingType is enabled in PingTypes, first.

@param PingType	The ping type to retrieve stored values for.
@return			Read-only reference to the stored ping values.
```

<a id="sym-1379358"></a>

## UE::Net::FNetPing::GetPingStorageBase

Source/Runtime/Engine/Public/Net/NetPing.h, строка 352 · prototype

```
FAverageStorageBase & UE::Net::FNetPing::GetPingStorageBase(EPingType PingType)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339830)

Комментарий исходника

```
Returns the modifiable base average storage (containing only common/shared stats), for the specified ping type.
NOTE: Not safe to call without verifying PingType is enabled in PingTypes, first.

@param PingType	The ping type to retrieve the base storage for.
@return			Modifiable base storage for specified ping type.
```

<a id="sym-1379359"></a>

## UE::Net::FNetPing::ResetPingValues

Source/Runtime/Engine/Public/Net/NetPing.h, строка 359 · prototype

```
void UE::Net::FNetPing::ResetPingValues(EPingType PingType)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339832)

Комментарий исходника

```
Resets the ping values for the specified ping type.

@param PingType	The ping type to reset the values of
```

<a id="sym-1379360"></a>

## UE::Net::FNetPing::GetRemoteAddr

Source/Runtime/Engine/Public/Net/NetPing.h, строка 367 · prototype

```
const TCHAR * UE::Net::FNetPing::GetRemoteAddr()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339834)

Комментарий исходника

```
Returns the cached IP address of the remote connection (server, as this is clientside only), initializing the cached value if necessary.

@return	The address of the remote connection.
```

<a id="sym-1379361"></a>

## UE::Net::FNetPing::GetICMPAddr

Source/Runtime/Engine/Public/Net/NetPing.h, строка 372 · prototype

```
FString UE::Net::FNetPing::GetICMPAddr()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339835)

Комментарий исходника

```
Returns the address that ICMP pings should use
```

<a id="sym-1379362"></a>

## UE::Net::FNetPing::GetUDPQoSAddr

Source/Runtime/Engine/Public/Net/NetPing.h, строка 377 · prototype

```
FString UE::Net::FNetPing::GetUDPQoSAddr()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339836)

Комментарий исходника

```
Returns the address that UDP pings should use
```

<a id="sym-1379363"></a>

## UE::Net::FNetPing::UpdateRemoteAddr

Source/Runtime/Engine/Public/Net/NetPing.h, строка 384 · prototype

```
void UE::Net::FNetPing::UpdateRemoteAddr(double CurTimeSeconds)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339837)

Комментарий исходника

```
Updates the cached remote address, if necessary.

@param CurTimeSeconds	The current time in seconds, used for rate limiting.
```

<a id="sym-1379364"></a>

## UE::Net::FNetPing::PingTimerICMP

Source/Runtime/Engine/Public/Net/NetPing.h, строка 391 · prototype

```
void UE::Net::FNetPing::PingTimerICMP(double CurTimeSeconds)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339838)

Комментарий исходника

```
Performs regular ICMP pings.

@param CurTimeSeconds	The current time in seconds.
```

<a id="sym-1379365"></a>

## UE::Net::FNetPing::PingTimerUDP

Source/Runtime/Engine/Public/Net/NetPing.h, строка 398 · prototype

```
void UE::Net::FNetPing::PingTimerUDP(double CurTimeSeconds)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339839)

Комментарий исходника

```
Performs regular UDP pings.

@param CurTimeSeconds	The current time in seconds.
```

<a id="sym-1379366"></a>

## UE::Net::FNetPing::ServerSetPingAddress

Source/Runtime/Engine/Public/Net/NetPing.h, строка 409 · prototype

```
void UE::Net::FNetPing::ServerSetPingAddress(EPingType PingType,FString PingAddress,ENetPingTargetEndpoint TargetEndpoint=ENetPingTargetEndpoint::DefaultEndpoint)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339842)

Комментарий исходника

```
Clientside implementation of the 'ENetPingControlMessage::SetPingAddress' control channel message.
Allows the server to specify the ICMP/UDPQoS ping address/port.

@param PingType				The type of ping having its address assigned.
@param PingAddress			The address being assigned to the specified ping type.
@param TargetEndpoint		The target endpoint that the ping address is being set for
```

<a id="sym-1379367"></a>

## UNetPushModelHelpers::MarkPropertyDirty

Source/Runtime/Engine/Public/Net/NetPushModelHelpers.h, строка 17 · prototype

```
void UNetPushModelHelpers::MarkPropertyDirty(UObject * Object,FName PropertyName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339857)

Комментарий исходника

```
Mark replicated property as dirty with the Push Model networking system
```

<a id="sym-1379368"></a>

## UNetPushModelHelpers::MarkPropertyDirtyFromRepIndex

Source/Runtime/Engine/Public/Net/NetPushModelHelpers.h, строка 20 · prototype

```
void UNetPushModelHelpers::MarkPropertyDirtyFromRepIndex(UObject * Object,int32 RepIndex,FName PropertyName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339858)

<a id="sym-1379369"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::FScopeMarker

Source/Runtime/Engine/Public/Net/NetworkGranularMemoryLogging.h, строка 17 · prototype

```
UE::Net::Private::GranularMemoryTracking::FScopeMarker::FScopeMarker(FArchive & InAr,FString && InScopeName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339886)

<a id="sym-1379370"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::~FScopeMarker

Source/Runtime/Engine/Public/Net/NetworkGranularMemoryLogging.h, строка 18 · prototype

```
UE::Net::Private::GranularMemoryTracking::FScopeMarker::~FScopeMarker()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339887)

<a id="sym-1379371"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::BeginWork

Source/Runtime/Engine/Public/Net/NetworkGranularMemoryLogging.h, строка 20 · prototype

```
void UE::Net::Private::GranularMemoryTracking::FScopeMarker::BeginWork()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339888)

<a id="sym-1379372"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::EndWork

Source/Runtime/Engine/Public/Net/NetworkGranularMemoryLogging.h, строка 22 · prototype

```
void UE::Net::Private::GranularMemoryTracking::FScopeMarker::EndWork(const FString & WorkName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339889)

<a id="sym-1379373"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::LogCustomWork

Source/Runtime/Engine/Public/Net/NetworkGranularMemoryLogging.h, строка 24 · prototype

```
void UE::Net::Private::GranularMemoryTracking::FScopeMarker::LogCustomWork(const FString & WorkName,const uint64 Bytes) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339890)

<a id="sym-1379374"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::IsEnabled

Source/Runtime/Engine/Public/Net/NetworkGranularMemoryLogging.h, строка 26 · function

```
const bool UE::Net::Private::GranularMemoryTracking::FScopeMarker::IsEnabled() const
```

Результат определяет оператор != для левого операнда ScopeStack и правого операнда nullptr.

AST · строки 26–29

```
28 Возвращает ScopeStack != nullptr
```

<a id="sym-1379375"></a>

## UE::Net::Private::GranularMemoryTracking::FScopeMarker::GetScopeName

Source/Runtime/Engine/Public/Net/NetworkGranularMemoryLogging.h, строка 31 · function

```
const FString & UE::Net::Private::GranularMemoryTracking::FScopeMarker::GetScopeName()
```

Границы Ctags · строки 31–34

```
33 Возвращает ScopeName
```

<a id="sym-1379376"></a>

## UE::Net::FNetworkMetricSnapshot::Reset

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 33 · function

```
void UE::Net::FNetworkMetricSnapshot::Reset()
```

AST · строки 33–37

```
35 Вызывает MetricInts.Reset()
36 Вызывает MetricFloats.Reset()
```

<a id="sym-1379377"></a>

## UNetworkMetricsDatabase::CreateFloat

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 49 · prototype

```
UE_API void UNetworkMetricsDatabase::CreateFloat(const FName MetricName,float DefaultValue)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339892)

Комментарий исходника

```
Add a floating point metric.
```

<a id="sym-1379378"></a>

## UNetworkMetricsDatabase::CreateInt

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 51 · prototype

```
UE_API void UNetworkMetricsDatabase::CreateInt(const FName MetricName,int64 DefaultValue)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339893)

Комментарий исходника

```
Add an integer metric.
```

<a id="sym-1379379"></a>

## UNetworkMetricsDatabase::SetFloat

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 53 · prototype

```
UE_API bool UNetworkMetricsDatabase::SetFloat(const FName MetricName,float Value)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339894)

Комментарий исходника

```
Set the value of an existing floating point metric.
```

<a id="sym-1379380"></a>

## UNetworkMetricsDatabase::SetMinFloat

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 55 · prototype

```
UE_API bool UNetworkMetricsDatabase::SetMinFloat(const FName MetricName,float Value)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339895)

Комментарий исходника

```
Set the value of a floating point metric if it's smaller than the existing value.
```

<a id="sym-1379381"></a>

## UNetworkMetricsDatabase::SetMaxFloat

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 57 · prototype

```
UE_API bool UNetworkMetricsDatabase::SetMaxFloat(const FName MetricName,float Value)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339896)

Комментарий исходника

```
Set the value of a floating point metric if it's bigger than the existing value.
```

<a id="sym-1379382"></a>

## UNetworkMetricsDatabase::GetFloat

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 59 · prototype

```
UE_API float UNetworkMetricsDatabase::GetFloat(const FName MetricName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339897)

Комментарий исходника

```
Get the value of an existing floating point metric.
```

<a id="sym-1379383"></a>

## UNetworkMetricsDatabase::SetInt

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 61 · prototype

```
UE_API bool UNetworkMetricsDatabase::SetInt(const FName MetricName,int64 Value)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339898)

Комментарий исходника

```
Set the value of an existing integer metric.
```

<a id="sym-1379384"></a>

## UNetworkMetricsDatabase::SetMinInt

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 63 · prototype

```
UE_API bool UNetworkMetricsDatabase::SetMinInt(const FName MetricName,int64 Value)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339899)

Комментарий исходника

```
Set the value of an integer metric if it's smaller than the existing value.
```

<a id="sym-1379385"></a>

## UNetworkMetricsDatabase::SetMaxInt

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 65 · prototype

```
UE_API bool UNetworkMetricsDatabase::SetMaxInt(const FName MetricName,int64 Value)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339900)

Комментарий исходника

```
Set the value of an integer metric if it's bigger than the existing value.
```

<a id="sym-1379386"></a>

## UNetworkMetricsDatabase::IncrementInt

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 67 · prototype

```
UE_API bool UNetworkMetricsDatabase::IncrementInt(const FName MetricName,int64 Value)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339901)

Комментарий исходника

```
Increment the value of an existing integer metric.
```

<a id="sym-1379387"></a>

## UNetworkMetricsDatabase::GetInt

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 69 · prototype

```
UE_API int64 UNetworkMetricsDatabase::GetInt(const FName MetricName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339902)

Комментарий исходника

```
Get the value of an existing integer metric.
```

<a id="sym-1379388"></a>

## UNetworkMetricsDatabase::Contains

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 71 · prototype

```
UE_API bool UNetworkMetricsDatabase::Contains(const FName MetricName) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339903)

Комментарий исходника

```
Returns true if a metric has been created in the database.
```

<a id="sym-1379389"></a>

## UNetworkMetricsDatabase::ProcessListeners

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 74 · prototype

```
UE_API void UNetworkMetricsDatabase::ProcessListeners()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339905)

Комментарий исходника

```
Call all registered listeners.
```

<a id="sym-1379390"></a>

## UNetworkMetricsDatabase::Reset

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 76 · prototype

```
UE_API void UNetworkMetricsDatabase::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339906)

Комментарий исходника

```
Remove all registered metrics and listeners.
```

<a id="sym-1379391"></a>

## UNetworkMetricsDatabase::ResetListeners

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 78 · prototype

```
UE_API void UNetworkMetricsDatabase::ResetListeners()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339907)

Комментарий исходника

```
Remove all registered listeners.
```

<a id="sym-1379392"></a>

## UNetworkMetricsDatabase::Register

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 81 · prototype

```
UE_API void UNetworkMetricsDatabase::Register(const FName MetricName,TWeakObjectPtr<UNetworkMetricsBaseListener> Reporter)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339908)

Комментарий исходника

```
Register a listener to be called for a given metric.
```

<a id="sym-1379393"></a>

## UNetworkMetricsDatabase::RegisterMutator

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 84 · prototype

```
UE_API void UNetworkMetricsDatabase::RegisterMutator(TWeakObjectPtr<UNetworkMetricsBaseListener> Listener,const TInstancedStruct<FNetworkMetricsMutator> & Mutator)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339909)

Комментарий исходника

```
Register a mutator with a listener.
```

<a id="sym-1379394"></a>

## UNetworkMetricsDatabase::HasReportIntervalPassed

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 88 · prototype

```
bool UNetworkMetricsDatabase::HasReportIntervalPassed(double CurrentTimeSeconds,UNetworkMetricsBaseListener * Listener)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339910)

Комментарий исходника

```
Return true if the report interval time for a listener has elapsed, and update its last reported time if it has.
```

<a id="sym-1379395"></a>

## UNetworkMetricsDatabase::AddMetricToSnapshot

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 92 · prototype

```
void UNetworkMetricsDatabase::AddMetricToSnapshot(UE::Net::FNetworkMetricSnapshot & Snapshot,const FName MetricName,const EMetricType MetricType)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339904)

<a id="sym-1379396"></a>

## UNetworkMetricsBaseListener::UNetworkMetricsBaseListener

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 166 · prototype

```
UE_API UNetworkMetricsBaseListener::UNetworkMetricsBaseListener()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339911)

<a id="sym-1379397"></a>

## UNetworkMetricsBaseListener::~UNetworkMetricsBaseListener

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 167 · prototype

```
UNetworkMetricsBaseListener::~UNetworkMetricsBaseListener()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339912)

<a id="sym-1379398"></a>

## UNetworkMetricsBaseListener::SetInterval

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 170 · function

```
void UNetworkMetricsBaseListener::SetInterval(double Seconds)
```

AST · строки 170–176

```
172 Если (ensureMsgf(Seconds >= 0, TEXT("SetInterval() called with a negative time interval.")))
174   Записывает в IntervalSeconds значение Seconds
```

<a id="sym-1379399"></a>

## UNetworkMetricsBaseListener::GetInterval

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 179 · function

```
double UNetworkMetricsBaseListener::GetInterval() const
```

AST · строки 179–182

```
181 Возвращает IntervalSeconds
```

<a id="sym-1379400"></a>

## UNetworkMetricsBaseListener::GetMutators

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 184 · function

```
const TArray<TInstancedStruct<FNetworkMetricsMutator>> & UNetworkMetricsBaseListener::GetMutators() const
```

Границы Ctags · строки 184–187

```
186 Возвращает Mutators
```

<a id="sym-1379401"></a>

## UNetworkMetricsBaseListener::GetMutators

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 189 · function

```
TArray<TInstancedStruct<FNetworkMetricsMutator>> & UNetworkMetricsBaseListener::GetMutators()
```

Границы Ctags · строки 189–192

```
191 Возвращает Mutators
```

<a id="sym-1379402"></a>

## UNetworkMetricsBaseListener::Report

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 194 · function

```
void UNetworkMetricsBaseListener::Report(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

Границы Ctags · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-1379403"></a>

## UNetworkMetricsLog::~UNetworkMetricsLog

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 224 · prototype

```
UNetworkMetricsLog::~UNetworkMetricsLog()
```

Явное объявление · строки 224–224

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1379404"></a>

## UNetworkMetricsLog::Report

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 226 · prototype

```
UE_API void UNetworkMetricsLog::Report(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339913)

<a id="sym-1379405"></a>

## UNetworkMetricsCSV::UNetworkMetricsCSV

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 265 · prototype

```
UE_API UNetworkMetricsCSV::UNetworkMetricsCSV()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339914)

<a id="sym-1379406"></a>

## UNetworkMetricsCSV::~UNetworkMetricsCSV

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 266 · prototype

```
UNetworkMetricsCSV::~UNetworkMetricsCSV()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1379407"></a>

## UNetworkMetricsCSV::SetCategory

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 269 · prototype

```
UE_API void UNetworkMetricsCSV::SetCategory(const FString & CategoryName)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339915)

Комментарий исходника

```
Set the CSV category.
```

<a id="sym-1379408"></a>

## UNetworkMetricsCSV::Report

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 271 · prototype

```
UE_API void UNetworkMetricsCSV::Report(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339916)

<a id="sym-1379409"></a>

## UNetworkMetricsCSV_Replication::UNetworkMetricsCSV_Replication

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 284 · function

```
UNetworkMetricsCSV_Replication::UNetworkMetricsCSV_Replication()
```

Передаёт управление SetCategory с аргументами "Replication". Сам вызов записан как отдельная инструкция.

AST · строки 284–287

```
286 Вызывает SetCategory("Replication")
```

<a id="sym-1379410"></a>

## UNetworkMetricsCSV_Replication::~UNetworkMetricsCSV_Replication

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 289 · prototype

```
UNetworkMetricsCSV_Replication::~UNetworkMetricsCSV_Replication()
```

Явное объявление · строки 289–289

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1379411"></a>

## UNetworkMetricsPerfCounters::~UNetworkMetricsPerfCounters

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 306 · prototype

```
UNetworkMetricsPerfCounters::~UNetworkMetricsPerfCounters()
```

Явное объявление · строки 306–306

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1379412"></a>

## UNetworkMetricsPerfCounters::Report

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 308 · prototype

```
UE_API void UNetworkMetricsPerfCounters::Report(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339917)

<a id="sym-1379413"></a>

## UNetworkMetricsStats::UNetworkMetricsStats

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 329 · prototype

```
UE_API UNetworkMetricsStats::UNetworkMetricsStats()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339918)

<a id="sym-1379414"></a>

## UNetworkMetricsStats::~UNetworkMetricsStats

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 330 · prototype

```
UNetworkMetricsStats::~UNetworkMetricsStats()
```

Явное объявление · строки 330–330

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1379415"></a>

## UNetworkMetricsStats::SetStatName

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 333 · function

```
void UNetworkMetricsStats::SetStatName(const FName Name)
```

Выполняет присваивание StatName из Name. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 333–336

```
335 Записывает в StatName значение Name
```

<a id="sym-1379416"></a>

## UNetworkMetricsStats::Report

Source/Runtime/Engine/Public/Net/NetworkMetricsDatabase.h, строка 338 · prototype

```
UE_API void UNetworkMetricsStats::Report(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339919)

<a id="sym-1379417"></a>

## FNetworkMetricsMutator::~FNetworkMetricsMutator

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 34 · prototype

```
FNetworkMetricsMutator::~FNetworkMetricsMutator()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1379418"></a>

## FNetworkMetricsMutator::GetName

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 40 · prototype

```
FName FNetworkMetricsMutator::GetName() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339920)

Комментарий исходника

```
Returns the name of this mutator. Independent of metric names in the database.
Either NameOverride if set, otherwise returns GetNameInternal().
```

<a id="sym-1379419"></a>

## FNetworkMetricsMutator::ProcessFrame

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 43 · prototype

```
void FNetworkMetricsMutator::ProcessFrame(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

Явное объявление · строки 43–43

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1379420"></a>

## FNetworkMetricsMutator::Reset

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 46 · prototype

```
void FNetworkMetricsMutator::Reset()
```

Явное объявление · строки 46–46

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1379421"></a>

## FNetworkMetricsMutator::GetValue

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 49 · prototype

```
FValueVariant FNetworkMetricsMutator::GetValue() const
```

Явное объявление · строки 49–49

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1379422"></a>

## FNetworkMetricsMutator::GetAllMetricNames

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 52 · prototype

```
TArrayView<const FName> FNetworkMetricsMutator::GetAllMetricNames() const
```

Явное объявление · строки 52–52

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1379423"></a>

## FNetworkMetricsMutator::GetNameInternal

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 56 · prototype

```
FName FNetworkMetricsMutator::GetNameInternal() const
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1379424"></a>

## FNetworkMetricsMutatorAvg::ProcessFrame

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 83 · prototype

```
void FNetworkMetricsMutatorAvg::ProcessFrame(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339922)

<a id="sym-1379425"></a>

## FNetworkMetricsMutatorAvg::Reset

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 84 · prototype

```
void FNetworkMetricsMutatorAvg::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339923)

<a id="sym-1379426"></a>

## FNetworkMetricsMutatorAvg::GetValue

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 85 · prototype

```
FValueVariant FNetworkMetricsMutatorAvg::GetValue() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339924)

<a id="sym-1379427"></a>

## FNetworkMetricsMutatorAvg::GetAllMetricNames

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 87 · function

```
TArrayView<const FName> FNetworkMetricsMutatorAvg::GetAllMetricNames() const
```

Возвращает результат MakeConstArrayView с аргументами &MetricName, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает MakeConstArrayView(&MetricName, 1)
```

<a id="sym-1379428"></a>

## FNetworkMetricsMutatorAvg::GetNameInternal

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 93 · prototype

```
FName FNetworkMetricsMutatorAvg::GetNameInternal() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339921)

<a id="sym-1379429"></a>

## FNetworkMetricsMutatorAvg::AddIntSample

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 95 · prototype

```
void FNetworkMetricsMutatorAvg::AddIntSample(int64 Sample)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339925)

<a id="sym-1379430"></a>

## FNetworkMetricsMutatorAvg::AddFloatSample

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 96 · prototype

```
void FNetworkMetricsMutatorAvg::AddFloatSample(float Sample)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339926)

<a id="sym-1379431"></a>

## FNetworkMetricsMutatorMin::ProcessFrame

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 117 · prototype

```
void FNetworkMetricsMutatorMin::ProcessFrame(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339928)

<a id="sym-1379432"></a>

## FNetworkMetricsMutatorMin::Reset

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 118 · prototype

```
void FNetworkMetricsMutatorMin::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339929)

<a id="sym-1379433"></a>

## FNetworkMetricsMutatorMin::GetValue

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 119 · prototype

```
FValueVariant FNetworkMetricsMutatorMin::GetValue() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339930)

<a id="sym-1379434"></a>

## FNetworkMetricsMutatorMin::GetAllMetricNames

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 121 · function

```
TArrayView<const FName> FNetworkMetricsMutatorMin::GetAllMetricNames() const
```

Возвращает результат MakeConstArrayView с аргументами &MetricName, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает MakeConstArrayView(&MetricName, 1)
```

<a id="sym-1379435"></a>

## FNetworkMetricsMutatorMin::GetNameInternal

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 127 · prototype

```
FName FNetworkMetricsMutatorMin::GetNameInternal() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339927)

<a id="sym-1379436"></a>

## FNetworkMetricsMutatorMax::ProcessFrame

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 146 · prototype

```
void FNetworkMetricsMutatorMax::ProcessFrame(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339932)

<a id="sym-1379437"></a>

## FNetworkMetricsMutatorMax::Reset

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 147 · prototype

```
void FNetworkMetricsMutatorMax::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339933)

<a id="sym-1379438"></a>

## FNetworkMetricsMutatorMax::GetValue

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 148 · prototype

```
FValueVariant FNetworkMetricsMutatorMax::GetValue() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339934)

<a id="sym-1379439"></a>

## FNetworkMetricsMutatorMax::GetAllMetricNames

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 150 · function

```
TArrayView<const FName> FNetworkMetricsMutatorMax::GetAllMetricNames() const
```

Возвращает результат MakeConstArrayView с аргументами &MetricName, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает MakeConstArrayView(&MetricName, 1)
```

<a id="sym-1379440"></a>

## FNetworkMetricsMutatorMax::GetNameInternal

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 156 · prototype

```
FName FNetworkMetricsMutatorMax::GetNameInternal() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339931)

<a id="sym-1379441"></a>

## FNetworkMetricsMutatorPercent::ProcessFrame

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 177 · prototype

```
void FNetworkMetricsMutatorPercent::ProcessFrame(const UE::Net::FNetworkMetricSnapshot & Snapshot)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339938)

<a id="sym-1379442"></a>

## FNetworkMetricsMutatorPercent::Reset

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 178 · prototype

```
void FNetworkMetricsMutatorPercent::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339939)

<a id="sym-1379443"></a>

## FNetworkMetricsMutatorPercent::GetValue

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 181 · prototype

```
FValueVariant FNetworkMetricsMutatorPercent::GetValue() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339940)

Комментарий исходника

```
Returns the packet loss percentage as a float from 0-100.
```

<a id="sym-1379444"></a>

## FNetworkMetricsMutatorPercent::GetAllMetricNames

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 183 · prototype

```
TArrayView<const FName> FNetworkMetricsMutatorPercent::GetAllMetricNames() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339935)

<a id="sym-1379445"></a>

## FNetworkMetricsMutatorPercent::SetNumeratorMetricName

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 186 · function

```
void FNetworkMetricsMutatorPercent::SetNumeratorMetricName(FName MetricName)
```

Выполняет присваивание NumeratorName из MetricName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–189

```
188 Записывает в NumeratorName значение MetricName
```

<a id="sym-1379446"></a>

## FNetworkMetricsMutatorPercent::SetDenominatorMetricName

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 191 · function

```
void FNetworkMetricsMutatorPercent::SetDenominatorMetricName(FName MetricName)
```

Выполняет присваивание DenominatorName из MetricName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 191–194

```
193 Записывает в DenominatorName значение MetricName
```

<a id="sym-1379447"></a>

## FNetworkMetricsMutatorPercent::GetNameInternal

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 197 · prototype

```
FName FNetworkMetricsMutatorPercent::GetNameInternal() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339936)

<a id="sym-1379448"></a>

## FNetworkMetricsMutatorPercent::UpdateFromSnapshotValue

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 201 · prototype

```
void FNetworkMetricsMutatorPercent::UpdateFromSnapshotValue(FNetworkMetricsMutator::FValueVariant & InOutValue,T MetricValue)
```

Комментарий исходника

```
Private template so it can be defined in the .cpp file.
```

<a id="sym-1379449"></a>

## FNetworkMetricsMutatorOutPacketLoss::FNetworkMetricsMutatorOutPacketLoss

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 226 · prototype

```
FNetworkMetricsMutatorOutPacketLoss::FNetworkMetricsMutatorOutPacketLoss()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339941)

<a id="sym-1379450"></a>

## FNetworkMetricsMutatorOutPacketLoss::GetNameInternal

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 229 · function

```
FName FNetworkMetricsMutatorOutPacketLoss::GetNameInternal() const
```

Возвращает результат FName с аргументами "OutPacketLoss". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает FName("OutPacketLoss")
```

<a id="sym-1379451"></a>

## FNetworkMetricsMutatorInPacketLoss::FNetworkMetricsMutatorInPacketLoss

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 242 · prototype

```
FNetworkMetricsMutatorInPacketLoss::FNetworkMetricsMutatorInPacketLoss()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339942)

<a id="sym-1379452"></a>

## FNetworkMetricsMutatorInPacketLoss::GetNameInternal

Source/Runtime/Engine/Public/Net/NetworkMetricsMutators.h, строка 245 · function

```
FName FNetworkMetricsMutatorInPacketLoss::GetNameInternal() const
```

Возвращает результат FName с аргументами "InPacketLoss". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает FName("InPacketLoss")
```

<a id="sym-1379453"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 25 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(NetworkProfiler)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1379454"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 34 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnNetworkProfileStarted,const FString &)
```

Явное объявление · строки 34–34

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNetworkProfileStarted,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379455"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 35 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnNetworkProfileFinished,const FString &)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNetworkProfileFinished,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379456"></a>

## FNetworkProfilerHeader::FNetworkProfilerHeader

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 60 · prototype

```
FNetworkProfilerHeader::FNetworkProfilerHeader()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340561)

Комментарий исходника

```
Constructor.
```

<a id="sym-1379457"></a>

## FNetworkProfilerHeader::Reset

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 63 · prototype

```
void FNetworkProfilerHeader::Reset(const FURL & InURL)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340562)

Комментарий исходника

```
Resets the header info for a new session.
```

<a id="sym-1379458"></a>

## FNetworkProfilerHeader::GetURL

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 66 · function

```
FString FNetworkProfilerHeader::GetURL() const
```

AST · строки 66–66

```
66 Возвращает URL
```

<a id="sym-1379459"></a>

## FNetworkProfiler::FSendBunchInfo::FSendBunchInfo

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 139 · function

```
FNetworkProfiler::FSendBunchInfo::FSendBunchInfo()
```

AST · строки 139–143

```
140 Инициализирует — : ChannelIndex(0) , ChannelTypeNameIndex(0) , NumHeaderBits(0) , NumPayloadBits(0)
143 Пустое тело функции.
```

<a id="sym-1379460"></a>

## FNetworkProfiler::FSendBunchInfo::FSendBunchInfo

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 145 · function

```
FNetworkProfiler::FSendBunchInfo::FSendBunchInfo(uint16 InChannelIndex,uint32 InChannelTypeNameIndex,uint16 InNumHeaderBits,uint16 InNumPayloadBits)
```

AST · строки 145–149

```
146 Инициализирует — : ChannelIndex(InChannelIndex) , ChannelTypeNameIndex(InChannelTypeNameIndex) , NumHeaderBits(InNumHeaderBits) , NumPayloadBits(InNumPayloadBits)
149 Пустое тело функции.
```

<a id="sym-1379461"></a>

## FNetworkProfiler::FQueuedRPCInfo::FQueuedRPCInfo

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 166 · function

```
FNetworkProfiler::FQueuedRPCInfo::FQueuedRPCInfo()
```

AST · строки 166–173

```
167 Инициализирует — : Connection(nullptr) , TargetObject(nullptr) , ActorNameIndex(0) , FunctionNameIndex(0) , NumHeaderBits(0) , NumParameterBits(0) , NumFooterBits(0)
173 Пустое тело функции.
```

<a id="sym-1379462"></a>

## FNetworkProfiler::GetNameTableIndex

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 184 · prototype

```
int32 FNetworkProfiler::GetNameTableIndex(const FString & Name)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340565)

Комментарий исходника

```
Returns index of passed in name into name array. If not found, adds it.

@param	Name	Name to find index for
@return	Index of passed in name
```

<a id="sym-1379463"></a>

## FNetworkProfiler::GetAddressTableIndex

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 192 · prototype

```
int32 FNetworkProfiler::GetAddressTableIndex(const FString & Address)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340566)

Комментарий исходника

```
Returns index of passed in address into address array. If not found, adds it.

@param	Address	Address to find index for
@return	Index of passed in name
```

<a id="sym-1379464"></a>

## FNetworkProfiler::TrackCompareProperties_Unsafe

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 194 · prototype

```
void FNetworkProfiler::TrackCompareProperties_Unsafe(const FString & ObjectName,uint32 Cycles,TBitArray<> & PropertiesCompared,TBitArray<> & PropertiesThatChanged,TArray<uint8> & PropertyNameExportData)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340582)

<a id="sym-1379465"></a>

## FNetworkProfiler::AutoStopTracking

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 202 · prototype

```
void FNetworkProfiler::AutoStopTracking()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340601)

<a id="sym-1379466"></a>

## FNetworkProfiler::SerializeReplicateProperty

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 211 · prototype

```
void FNetworkProfiler::SerializeReplicateProperty(uint32 NameTableIndex,uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340584)

Комментарий исходника

```
Sets the current connection to Connection and serializes the property.
The CriticalSection lock must be held while calling.

@param	NameTableIndex	Name of the property being replicated
@param	NumBits			Number of bits used to replicate this property
```

<a id="sym-1379467"></a>

## FNetworkProfiler::SerializeWritePropertyHeader

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 220 · prototype

```
void FNetworkProfiler::SerializeWritePropertyHeader(uint32 NameTableIndex,uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340586)

Комментарий исходника

```
Sets the current connection to Connection and serializes the property header.
The CriticalSection lock must be held while calling.

@param	NameTableIndex	Name of the property being replicated
@param	NumBits			Number of bits used in the header
```

<a id="sym-1379468"></a>

## FNetworkProfiler::SerializeWritePropertyHandle

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 228 · prototype

```
void FNetworkProfiler::SerializeWritePropertyHandle(uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340597)

Комментарий исходника

```
Sets the current connection to Connection and serializes the property handle.
The CriticalSection lock must be held while calling.

@param NumBits Number of bits in the property handle
```

<a id="sym-1379469"></a>

## FNetworkProfiler::SerializeBeginContentBlock

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 236 · prototype

```
void FNetworkProfiler::SerializeBeginContentBlock(uint32 NameTableIndex,uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340593)

Комментарий исходника

```
Sets the current connection to Connection and serializes the start of actor content block headers

@param NameTableIndex the name of the object being replicated (might be a subobject of the actor)
@param NumBits the number of bits in the content block header
```

<a id="sym-1379470"></a>

## FNetworkProfiler::SerializeEndContentBlock

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 244 · prototype

```
void FNetworkProfiler::SerializeEndContentBlock(uint32 NameTableIndex,uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340595)

Комментарий исходника

```
Sets the current connection to Connection and serializes the end of actor content block headers

@param NameTableIndex the name of the object being replicated (might be a subobject of the actor)
@param NumBits the number of bits in the content block header
```

<a id="sym-1379471"></a>

## FNetworkProfiler::FNetworkProfiler

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 254 · prototype

```
FNetworkProfiler::FNetworkProfiler()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340564)

Комментарий исходника

```
Constructor, initializing members.
```

<a id="sym-1379472"></a>

## FNetworkProfiler::EnableTracking

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 261 · prototype

```
void FNetworkProfiler::EnableTracking(bool bShouldEnableTracking)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340567)

Комментарий исходника

```
Enables/ disables tracking. Emits a session changes if disabled.

@param	bShouldEnableTracking	Whether tracking should be enabled or not
```

<a id="sym-1379473"></a>

## FNetworkProfiler::SetNextFileName

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 264 · prototype

```
void FNetworkProfiler::SetNextFileName(const FString & FileName)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340599)

Комментарий исходника

```
Force the next profiling file to use the given filename. If none are set an autogenerated name will be used instead
```

<a id="sym-1379474"></a>

## FNetworkProfiler::TrackFrameBegin

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 269 · prototype

```
void FNetworkProfiler::TrackFrameBegin()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340568)

Комментарий исходника

```
Marks the beginning of a frame.
```

<a id="sym-1379475"></a>

## FNetworkProfiler::SetCurrentConnection

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 274 · prototype

```
void FNetworkProfiler::SetCurrentConnection(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340569)

Комментарий исходника

```
Tracks when connection address changes
```

<a id="sym-1379476"></a>

## FNetworkProfiler::TrackSendRPC

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 286 · prototype

```
void FNetworkProfiler::TrackSendRPC(const AActor * Actor,const UFunction * Function,uint32 NumHeaderBits,uint32 NumParameterBits,uint32 NumFooterBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340570)

Комментарий исходника

```
Tracks and RPC being sent.

@param	Actor				Actor RPC is being called on
@param	Function			Function being called
@param	NumHeaderBits		Number of bits serialized into the header for this RPC
@param	NumParameterBits	Number of bits serialized into parameters of this RPC
@param	NumFooterBits		Number of bits serialized into the footer of this RPC (EndContentBlock)
```

<a id="sym-1379477"></a>

## FNetworkProfiler::TrackQueuedRPC

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 299 · prototype

```
void FNetworkProfiler::TrackQueuedRPC(UNetConnection * Connection,UObject * TargetObject,const AActor * Actor,const UFunction * Function,uint32 NumHeaderBits,uint32 NumParameterBits,uint32 NumFooterBits)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340571)

Комментарий исходника

```
Tracks queued RPCs (unreliable multicast) being sent.

@param	Connection			The connection on which this RPC is queued
@param	TargetObject		The target object of the RPC
@param	Actor				Actor RPC is being called on
@param	Function			Function being called
@param	NumHeaderBits		Number of bits serialized into the header for this RPC
@param	NumParameterBits	Number of bits serialized into parameters of this RPC
@param	NumFooterBits		Number of bits serialized into the footer of this RPC (EndContentBlock)
```

<a id="sym-1379478"></a>

## FNetworkProfiler::FlushQueuedRPCs

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 307 · prototype

```
void FNetworkProfiler::FlushQueuedRPCs(UNetConnection * Connection,UObject * TargetObject)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340572)

Комментарий исходника

```
Writes all queued RPCs for the connection to the profiler stream

@param Connection The connection for which RPCs are being flushed
@param TargetObject The target object of the RPC
```

<a id="sym-1379479"></a>

## FNetworkProfiler::TrackSocketSend

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 316 · prototype

```
void FNetworkProfiler::TrackSocketSend(const FString & SocketDesc,const void * Data,uint16 BytesSent)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340573)

Комментарий исходника

```
Low level FSocket::Send information.

@param	SocketDesc				Description of socket data is being sent to
@param	Data					Data sent
@param	BytesSent				Bytes actually being sent
```

<a id="sym-1379480"></a>

## FNetworkProfiler::TrackSocketSendTo

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 330 · prototype

```
void FNetworkProfiler::TrackSocketSendTo(const FString & SocketDesc,const void * Data,uint16 BytesSent,uint16 NumPacketIdBits,uint16 NumBunchBits,uint16 NumAckBits,uint16 NumPaddingBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340574)

Комментарий исходника

```
Low level FSocket::SendTo information.

@param	SocketDesc				Description of socket data is being sent to
@param	Data					Data sent
@param	BytesSent				Bytes actually being sent
@param	NumPacketIdBits			Number of bits sent for the packet id
@param	NumBunchBits			Number of bits sent in bunches
@param	NumAckBits				Number of bits sent in acks
@param	NumPaddingBits			Number of bits appended to the end to byte-align the data
@param	Connection				Destination address
```

<a id="sym-1379481"></a>

## FNetworkProfiler::TrackSocketSendToCore

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 348 · prototype

```
void FNetworkProfiler::TrackSocketSendToCore(const FString & SocketDesc,const void * Data,uint16 BytesSent,uint16 NumPacketIdBits,uint16 NumBunchBits,uint16 NumAckBits,uint16 NumPaddingBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340575)

Комментарий исходника

```
Low level FSocket::SendTo information.

@param	SocketDesc				Description of socket data is being sent to
@param	Data					Data sent
@param	BytesSent				Bytes actually being sent
@param	Connection				Destination address
```

<a id="sym-1379482"></a>

## FNetworkProfiler::TrackSendBunch

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 365 · prototype

```
void FNetworkProfiler::TrackSendBunch(FOutBunch * OutBunch,uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340576)

Комментарий исходника

```
Mid level UChannel::SendBunch information.

@param	OutBunch	FOutBunch being sent
@param	NumBits		Num bits to serialize for this bunch (not including merging)
```

<a id="sym-1379483"></a>

## FNetworkProfiler::PushSendBunch

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 376 · prototype

```
void FNetworkProfiler::PushSendBunch(UNetConnection * Connection,FOutBunch * OutBunch,uint16 NumHeaderBits,uint16 NumPayloadBits)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340577)

Комментарий исходника

```
Add a sent bunch to the stack. These bunches are not written to the stream immediately,
because they may be merged with another bunch in the future.

@param Connection The connection on which this bunch was sent
@param OutBunch The bunch being sent
@param NumHeaderBits Number of bits in the bunch header
@param NumPayloadBits Number of bits in the bunch, excluding the header
```

<a id="sym-1379484"></a>

## FNetworkProfiler::PopSendBunch

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 383 · prototype

```
void FNetworkProfiler::PopSendBunch(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340578)

Комментарий исходника

```
Pops the latest bunch for a connection, since it is going to be merged with the next bunch.

@param Connection the connection which is merging a bunch
```

<a id="sym-1379485"></a>

## FNetworkProfiler::FlushOutgoingBunches

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 390 · prototype

```
void FNetworkProfiler::FlushOutgoingBunches(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340579)

Комментарий исходника

```
Writes all the outgoing bunches for a connection in the stack to the profiler data stream.

@param Connection the connection which is about to send any pending bunches over the network
```

<a id="sym-1379486"></a>

## FNetworkProfiler::TrackReplicateActor

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 397 · prototype

```
void FNetworkProfiler::TrackReplicateActor(const AActor * Actor,FReplicationFlags RepFlags,uint32 Cycles,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340580)

Комментарий исходника

```
Track actor being replicated.

@param	Actor		Actor being replicated
```

<a id="sym-1379487"></a>

## FNetworkProfiler::TrackReplicatePropertiesMetadata

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 408 · prototype

```
void FNetworkProfiler::TrackReplicatePropertiesMetadata(const UObject * Object,TBitArray<> & InactiveProperties,bool bSentAllProperties,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340583)

Комментарий исходника

```
Track a set of metadata for a ReplicateProperties call.

@param	Object				Object being replicated
@param	InactiveProperties	Bitfield describing the properties that are inactive.
@param	bWasAnythingSent	Whether or not any properties were actually replicated.
@param	bSentAlProperties	Whether or not we're going to try sending all the properties from the beginning of time.
@param	Connection			The connection that we're replicating properties to.
```

<a id="sym-1379488"></a>

## FNetworkProfiler::TrackCompareProperties

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 421 · function

```
void FNetworkProfiler::TrackCompareProperties(const UObject * Object,uint32 Cycles,TBitArray<> & PropertiesCompared,TBitArray<> & PropertiesThatChanged,const TArray<T> & PropertyNameContainers,ProjectionType PropertyNameProjection)
```

AST · строки 421–446

```
423 Если (IsComparisonTrackingEnabled())
425   Объявляет — UE::TScopeLock ScopeLock(CriticalSection);
427   Объявляет — FString ObjectName = GetNameSafe(Object);
428   Объявляет — TArray<uint8> PropertyNameExportData;
430   Если (!ExportedObjects.Contains(ObjectName))
432     Объявляет — uint32 NumProperties = PropertyNameContainers.Num();
433     Вызывает PropertyNameExportData.Reserve(2 + (NumProperties * 2))
434     Объявляет — FMemoryWriter PropertyNameAr(PropertyNameExportData);
436     Вызывает PropertyNameAr.SerializeIntPacked(NumProperties)
437     Перебор — for (const T& PropertyNameContainer : PropertyNameContainers)
439       Объявляет — uint32 PropertyNameIndex = GetNameTableIndex(PropertyNameProjection(PropertyNameContainer));
440       Вызывает PropertyNameAr.SerializeIntPacked(PropertyNameIndex)
444   Вызывает TrackCompareProperties_Unsafe(ObjectName, Cycles, PropertiesCompared, PropertiesThatChanged, PropertyNameExportData)
```

<a id="sym-1379489"></a>

## FNetworkProfiler::TrackReplicateProperty

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 454 · prototype

```
void FNetworkProfiler::TrackReplicateProperty(const FProperty * Property,uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340585)

Комментарий исходника

```
Track property being replicated.

@param	Property	Property being replicated
@param	NumBits		Number of bits used to replicate this property
```

<a id="sym-1379490"></a>

## FNetworkProfiler::TrackWritePropertyHeader

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 462 · prototype

```
void FNetworkProfiler::TrackWritePropertyHeader(const FProperty * Property,uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340587)

Комментарий исходника

```
Track property header being written.

@param	Property	Property being replicated
@param	NumBits		Number of bits used in the header
```

<a id="sym-1379491"></a>

## FNetworkProfiler::TrackEvent

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 470 · prototype

```
void FNetworkProfiler::TrackEvent(const FString & EventName,const FString & EventDescription,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340588)

Комментарий исходника

```
Track event occuring, like e.g. client join/ leave

@param	EventName			Name of the event
@param	EventDescription	Additional description/ information for event
```

<a id="sym-1379492"></a>

## FNetworkProfiler::TrackSessionChange

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 480 · prototype

```
void FNetworkProfiler::TrackSessionChange(bool bShouldContinueTracking,const FURL & InURL)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340589)

Комментарий исходника

```
Called when the server first starts listening and on round changes or other
similar game events. We write to a dummy file that is renamed when the current
session ends.

@param	bShouldContinueTracking		Whether to continue tracking
@param	InURL						URL used for new session
```

<a id="sym-1379493"></a>

## FNetworkProfiler::TrackSendAck

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 487 · prototype

```
void FNetworkProfiler::TrackSendAck(uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340590)

Комментарий исходника

```
Track sent acks.

@param NumBits Number of bits in the ack
```

<a id="sym-1379494"></a>

## FNetworkProfiler::TrackExportBunch

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 494 · prototype

```
void FNetworkProfiler::TrackExportBunch(uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340592)

Комментарий исходника

```
Track NetGUID export bunches.

@param NumBits Number of bits in the GUIDs
```

<a id="sym-1379495"></a>

## FNetworkProfiler::TrackMustBeMappedGuids

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 502 · prototype

```
void FNetworkProfiler::TrackMustBeMappedGuids(uint16 NumGuids,uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340591)

Комментарий исходника

```
Track "must be mapped" GUIDs

@param NumGuids Number of GUIDs added to the bunch
@param NumBits Number of bits added to the bunch for the GUIDs
```

<a id="sym-1379496"></a>

## FNetworkProfiler::TrackBeginContentBlock

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 510 · prototype

```
void FNetworkProfiler::TrackBeginContentBlock(UObject * Object,uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340594)

Комментарий исходника

```
Track actor content block headers

@param Object the object being replicated (might be a subobject of the actor)
@param NumBits the number of bits in the content block header
```

<a id="sym-1379497"></a>

## FNetworkProfiler::TrackEndContentBlock

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 518 · prototype

```
void FNetworkProfiler::TrackEndContentBlock(UObject * Object,uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340596)

Комментарий исходника

```
Track actor content block headers

@param Object the object being replicated (might be a subobject of the actor)
@param NumBits the number of bits in the content block footer
```

<a id="sym-1379498"></a>

## FNetworkProfiler::TrackWritePropertyHandle

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 525 · prototype

```
void FNetworkProfiler::TrackWritePropertyHandle(uint16 NumBits,UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340598)

Комментарий исходника

```
Track property handles

@param NumBits Number of bits in the property handle
```

<a id="sym-1379499"></a>

## FNetworkProfiler::Exec

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 536 · prototype

```
bool FNetworkProfiler::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340600)

Комментарий исходника

```
Processes any network profiler specific exec commands

@param InWorld	The world in this context
@param Cmd		The command to parse
@param Ar		The output device to write data to

@return			True if processed, false otherwise
```

<a id="sym-1379500"></a>

## FNetworkProfiler::IsTrackingEnabled

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 538 · function

```
bool FNetworkProfiler::IsTrackingEnabled() const
```

AST · строки 538–538

```
538 Возвращает bIsTrackingEnabled || bShouldTrackingBeEnabled
```

<a id="sym-1379501"></a>

## FNetworkProfiler::IsComparisonTrackingEnabled

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 539 · function

```
bool FNetworkProfiler::IsComparisonTrackingEnabled() const
```

AST · строки 539–539

```
539 Возвращает (bIsTrackingEnabled || bShouldTrackingBeEnabled) && bIsComparisonTrackingEnabled
```

<a id="sym-1379502"></a>

## FNetworkProfiler::OnNetworkProfileStarted

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 542 · function

```
FOnNetworkProfileStarted & FNetworkProfiler::OnNetworkProfileStarted()
```

Границы Ctags · строки 542–542

```
542 Возвращает OnNetworkProfileStartedDelegate
```

<a id="sym-1379503"></a>

## FNetworkProfiler::OnNetworkProfileFinished

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 545 · function

```
FOnNetworkProfileFinished & FNetworkProfiler::OnNetworkProfileFinished()
```

Границы Ctags · строки 545–545

```
545 Возвращает OnNetworkProfileFinishedDelegate
```

<a id="sym-1379504"></a>

## FNetworkProfilerScopedIgnoreReplicateProperties::FNetworkProfilerScopedIgnoreReplicateProperties

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 559 · function

```
FNetworkProfilerScopedIgnoreReplicateProperties::FNetworkProfilerScopedIgnoreReplicateProperties()
```

AST · строки 559–562

```
561 Операция — ++GNetworkProfiler.IgnorePropertyCount
```

<a id="sym-1379505"></a>

## FNetworkProfilerScopedIgnoreReplicateProperties::~FNetworkProfilerScopedIgnoreReplicateProperties

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 564 · function

```
FNetworkProfilerScopedIgnoreReplicateProperties::~FNetworkProfilerScopedIgnoreReplicateProperties()
```

AST · строки 564–567

```
566 Операция — --GNetworkProfiler.IgnorePropertyCount
```

<a id="sym-1379506"></a>

## FNetworkProfilerScopedIgnoreReplicateProperties::FNetworkProfilerScopedIgnoreReplicateProperties

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 571 · prototype

```
FNetworkProfilerScopedIgnoreReplicateProperties::FNetworkProfilerScopedIgnoreReplicateProperties(const FNetworkProfilerScopedIgnoreReplicateProperties &)
```

Явное объявление · строки 571–571

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379507"></a>

## FNetworkProfilerScopedIgnoreReplicateProperties::FNetworkProfilerScopedIgnoreReplicateProperties

Source/Runtime/Engine/Public/Net/NetworkProfiler.h, строка 572 · prototype

```
FNetworkProfilerScopedIgnoreReplicateProperties::FNetworkProfilerScopedIgnoreReplicateProperties(FNetworkProfilerScopedIgnoreReplicateProperties &&)
```

Явное объявление · строки 572–572

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379508"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Public/Net/OnlineBlueprintCallProxyBase.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FEmptyOnlineDelegate)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FEmptyOnlineDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1379509"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 16 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnlineAutoLoginComplete,int32,bool,const FString &)
```

Явное объявление · строки 16–16

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineAutoLoginComplete,int32,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1379510"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 18 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnlineSessionStartComplete,FName,bool)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineSessionStartComplete,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1379511"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnlineSessionEndComplete,FName,bool)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineSessionEndComplete,FName,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1379512"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 22 · prototype

```
DECLARE_DELEGATE_OneParam(FOnlineExternalUIChanged,bool)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineExternalUIChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379513"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FOnlineShowWebUrlClosed,const FString &)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnlineShowWebUrlClosed,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379514"></a>

## DECLARE_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 26 · prototype

```
DECLARE_DELEGATE_ThreeParams(FOnPIELoginComplete,int32,bool,const FString &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPIELoginComplete,int32,bool,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1379515"></a>

## UOnlineEngineInterface::Get

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 48 · prototype

```
UOnlineEngineInterface * UOnlineEngineInterface::Get()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340912)

Комментарий исходника

```
@return the singleton accessor of the engine / OnlineSubsystem interface
```

<a id="sym-1379516"></a>

## UOnlineEngineInterface::IsLoaded

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 55 · function

```
bool UOnlineEngineInterface::IsLoaded(FName OnlineIdentifier=NAME_None)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-1379517"></a>

## UOnlineEngineInterface::GetOnlineIdentifier

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 57 · function

```
FName UOnlineEngineInterface::GetOnlineIdentifier(FWorldContext & WorldContext)
```

AST · строки 57–57

```
57 Возвращает NAME_None
```

<a id="sym-1379518"></a>

## UOnlineEngineInterface::DoesInstanceExist

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 59 · function

```
bool UOnlineEngineInterface::DoesInstanceExist(FName OnlineIdentifier)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–59

```
59 Возвращает false
```

<a id="sym-1379519"></a>

## UOnlineEngineInterface::ShutdownOnlineSubsystem

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 61 · function

```
void UOnlineEngineInterface::ShutdownOnlineSubsystem(FName OnlineIdentifier)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1379520"></a>

## UOnlineEngineInterface::DestroyOnlineSubsystem

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 63 · function

```
void UOnlineEngineInterface::DestroyOnlineSubsystem(FName OnlineIdentifier)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-1379521"></a>

## UOnlineEngineInterface::GetDefaultOnlineSubsystemName

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 65 · function

```
FName UOnlineEngineInterface::GetDefaultOnlineSubsystemName() const
```

AST · строки 65–65

```
65 Возвращает NAME_None
```

<a id="sym-1379522"></a>

## UOnlineEngineInterface::IsCompatibleUniqueNetId

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 67 · function

```
bool UOnlineEngineInterface::IsCompatibleUniqueNetId(const FUniqueNetIdWrapper & InUniqueNetId) const
```

AST · строки 67–67

```
67 Возвращает (InUniqueNetId.IsV1() && InUniqueNetId.GetType() == GetDefaultOnlineSubsystemName())
```

<a id="sym-1379523"></a>

## UOnlineEngineInterface::GetReplicationHashForSubsystem

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 80 · function

```
uint8 UOnlineEngineInterface::GetReplicationHashForSubsystem(FName InSubsystemName) const
```

AST · строки 80–80

```
80 Возвращает 0
```

<a id="sym-1379524"></a>

## UOnlineEngineInterface::GetSubsystemFromReplicationHash

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 89 · function

```
FName UOnlineEngineInterface::GetSubsystemFromReplicationHash(uint8 InHash) const
```

AST · строки 89–89

```
89 Возвращает NAME_None
```

<a id="sym-1379525"></a>

## UOnlineEngineInterface::CreateUniquePlayerIdWrapper

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 96 · function

```
FUniqueNetIdWrapper UOnlineEngineInterface::CreateUniquePlayerIdWrapper(const FString & Str,FName Type=NAME_None)
```

Возвращает результат FUniqueNetIdWrapper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает FUniqueNetIdWrapper()
```

<a id="sym-1379526"></a>

## UOnlineEngineInterface::GetUniquePlayerIdWrapper

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 98 · function

```
FUniqueNetIdWrapper UOnlineEngineInterface::GetUniquePlayerIdWrapper(UWorld * World,int32 LocalUserNum,FName Type=NAME_None)
```

Возвращает результат FUniqueNetIdWrapper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает FUniqueNetIdWrapper()
```

<a id="sym-1379527"></a>

## UOnlineEngineInterface::GetPlayerNickname

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 101 · function

```
FString UOnlineEngineInterface::GetPlayerNickname(UWorld * World,const FUniqueNetIdWrapper & UniqueId)
```

Возвращает результат TEXT с аргументами "INVALID". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает TEXT("INVALID")
```

<a id="sym-1379528"></a>

## UOnlineEngineInterface::GetPlayerPlatformNickname

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 103 · function

```
bool UOnlineEngineInterface::GetPlayerPlatformNickname(UWorld * World,int32 LocalUserNum,FString & OutNickname)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-1379529"></a>

## UOnlineEngineInterface::AutoLogin

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 106 · function

```
bool UOnlineEngineInterface::AutoLogin(UWorld * World,int32 LocalUserNum,const FOnlineAutoLoginComplete & InCompletionDelegate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-1379530"></a>

## UOnlineEngineInterface::IsLoggedIn

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 108 · function

```
bool UOnlineEngineInterface::IsLoggedIn(UWorld * World,int32 LocalUserNum)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–108

```
108 Возвращает false
```

<a id="sym-1379531"></a>

## UOnlineEngineInterface::StartSession

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 115 · function

```
void UOnlineEngineInterface::StartSession(UWorld * World,FName SessionName,FOnlineSessionStartComplete & InCompletionDelegate)
```

Передаёт управление InCompletionDelegate.ExecuteIfBound с аргументами SessionName, false. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает InCompletionDelegate.ExecuteIfBound(SessionName, false)
```

<a id="sym-1379532"></a>

## UOnlineEngineInterface::EndSession

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 117 · function

```
void UOnlineEngineInterface::EndSession(UWorld * World,FName SessionName,FOnlineSessionEndComplete & InCompletionDelegate)
```

Передаёт управление InCompletionDelegate.ExecuteIfBound с аргументами SessionName, false. Сам вызов записан как отдельная инструкция.

AST · строки 117–117

```
117 Вызывает InCompletionDelegate.ExecuteIfBound(SessionName, false)
```

<a id="sym-1379533"></a>

## UOnlineEngineInterface::DoesSessionExist

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 119 · function

```
bool UOnlineEngineInterface::DoesSessionExist(UWorld * World,FName SessionName)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 119–119

```
119 Возвращает false
```

<a id="sym-1379534"></a>

## UOnlineEngineInterface::GetSessionJoinability

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 121 · function

```
bool UOnlineEngineInterface::GetSessionJoinability(UWorld * World,FName SessionName,FJoinabilitySettings & OutSettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 121–121

```
121 Возвращает false
```

<a id="sym-1379535"></a>

## UOnlineEngineInterface::UpdateSessionJoinability

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 122 · function

```
void UOnlineEngineInterface::UpdateSessionJoinability(UWorld * World,FName SessionName,bool bPublicSearchable,bool bAllowInvites,bool bJoinViaPresence,bool bJoinViaPresenceFriendsOnly)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1379536"></a>

## UOnlineEngineInterface::RegisterPlayer

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 125 · function

```
void UOnlineEngineInterface::RegisterPlayer(UWorld * World,FName SessionName,const FUniqueNetIdWrapper & UniqueId,bool bWasInvited)
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1379537"></a>

## UOnlineEngineInterface::UnregisterPlayer

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 127 · function

```
void UOnlineEngineInterface::UnregisterPlayer(UWorld * World,FName SessionName,const FUniqueNetIdWrapper & UniqueId)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1379538"></a>

## UOnlineEngineInterface::UnregisterPlayers

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 129 · function

```
void UOnlineEngineInterface::UnregisterPlayers(UWorld * World,FName SessionName,const TArray<FUniqueNetIdWrapper> & Players)
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1379539"></a>

## UOnlineEngineInterface::GetResolvedConnectString

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 131 · function

```
bool UOnlineEngineInterface::GetResolvedConnectString(UWorld * World,FName SessionName,FString & URL)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–131

```
131 Возвращает false
```

<a id="sym-1379540"></a>

## UOnlineEngineInterface::GetLocalPacket

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 138 · function

```
TSharedPtr<FVoicePacket> UOnlineEngineInterface::GetLocalPacket(UWorld * World,uint8 LocalUserNum)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 138–138

```
138 Возвращает nullptr
```

<a id="sym-1379541"></a>

## UOnlineEngineInterface::SerializeRemotePacket

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 140 · function

```
TSharedPtr<FVoicePacket> UOnlineEngineInterface::SerializeRemotePacket(UWorld * World,const UNetConnection * const RemoteConnection,FArchive & Ar)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 140–140

```
140 Возвращает nullptr
```

<a id="sym-1379542"></a>

## UOnlineEngineInterface::StartNetworkedVoice

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 143 · function

```
void UOnlineEngineInterface::StartNetworkedVoice(UWorld * World,uint8 LocalUserNum)
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-1379543"></a>

## UOnlineEngineInterface::StopNetworkedVoice

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 145 · function

```
void UOnlineEngineInterface::StopNetworkedVoice(UWorld * World,uint8 LocalUserNum)
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-1379544"></a>

## UOnlineEngineInterface::ClearVoicePackets

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 147 · function

```
void UOnlineEngineInterface::ClearVoicePackets(UWorld * World)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-1379545"></a>

## UOnlineEngineInterface::MuteRemoteTalker

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 150 · function

```
bool UOnlineEngineInterface::MuteRemoteTalker(UWorld * World,uint8 LocalUserNum,const FUniqueNetIdWrapper & PlayerId,bool bIsSystemWide)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–150

```
150 Возвращает false
```

<a id="sym-1379546"></a>

## UOnlineEngineInterface::UnmuteRemoteTalker

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 152 · function

```
bool UOnlineEngineInterface::UnmuteRemoteTalker(UWorld * World,uint8 LocalUserNum,const FUniqueNetIdWrapper & PlayerId,bool bIsSystemWide)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–152

```
152 Возвращает false
```

<a id="sym-1379547"></a>

## UOnlineEngineInterface::GetNumLocalTalkers

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 154 · function

```
int32 UOnlineEngineInterface::GetNumLocalTalkers(UWorld * World)
```

AST · строки 154–154

```
154 Возвращает 0
```

<a id="sym-1379548"></a>

## UOnlineEngineInterface::FShowWebUrlParams::FShowWebUrlParams

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 188 · function

```
UOnlineEngineInterface::FShowWebUrlParams::FShowWebUrlParams(bool InbEmbedded,int32 InOffsetX,int32 InOffsetY,int32 InSizeX,int32 InSizeY)
```

AST · строки 188–199

```
189 Инициализирует — : bEmbedded(InbEmbedded) , bShowCloseButton(false) , bShowBackground(false) , bHideCursor(false) , bResetCookies(false) , OffsetX(InOffsetX) , OffsetY(InOffsetY) , SizeX(InSizeX) , SizeY(InSizeY)
198 Пустое тело функции.
```

<a id="sym-1379549"></a>

## UOnlineEngineInterface::FShowWebUrlParams::FShowWebUrlParams

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 204 · function

```
UOnlineEngineInterface::FShowWebUrlParams::FShowWebUrlParams()
```

AST · строки 204–215

```
205 Инициализирует — : bEmbedded(false) , bShowCloseButton(false) , bShowBackground(false) , bHideCursor(false) , bResetCookies(false) , OffsetX(0) , OffsetY(0) , SizeX(0) , SizeY(0)
214 Пустое тело функции.
```

<a id="sym-1379550"></a>

## UOnlineEngineInterface::ShowLeaderboardUI

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 219 · function

```
void UOnlineEngineInterface::ShowLeaderboardUI(UWorld * World,const FString & CategoryName)
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1379551"></a>

## UOnlineEngineInterface::ShowAchievementsUI

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 221 · function

```
void UOnlineEngineInterface::ShowAchievementsUI(UWorld * World,int32 LocalUserNum)
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-1379552"></a>

## UOnlineEngineInterface::BindToExternalUIOpening

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 223 · function

```
void UOnlineEngineInterface::BindToExternalUIOpening(const FOnlineExternalUIChanged & Delegate)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-1379553"></a>

## UOnlineEngineInterface::ShowWebURL

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 226 · function

```
void UOnlineEngineInterface::ShowWebURL(const FString & CurrentURL,const FShowWebUrlParams & ShowParams,const FOnlineShowWebUrlClosed & CompletionDelegate)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-1379554"></a>

## UOnlineEngineInterface::CloseWebURL

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 228 · function

```
bool UOnlineEngineInterface::CloseWebURL()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 228–228

```
228 Возвращает false
```

<a id="sym-1379555"></a>

## UOnlineEngineInterface::DumpSessionState

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 235 · function

```
void UOnlineEngineInterface::DumpSessionState(UWorld * World)
```

AST · строки 235–235

```
235 Пустое тело функции.
```

<a id="sym-1379556"></a>

## UOnlineEngineInterface::DumpPartyState

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 237 · function

```
void UOnlineEngineInterface::DumpPartyState(UWorld * World)
```

AST · строки 237–237

```
237 Пустое тело функции.
```

<a id="sym-1379557"></a>

## UOnlineEngineInterface::DumpVoiceState

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 239 · function

```
void UOnlineEngineInterface::DumpVoiceState(UWorld * World)
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-1379558"></a>

## UOnlineEngineInterface::DumpChatState

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 241 · function

```
void UOnlineEngineInterface::DumpChatState(UWorld * World)
```

AST · строки 241–241

```
241 Пустое тело функции.
```

<a id="sym-1379559"></a>

## UOnlineEngineInterface::SupportsOnlinePIE

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 248 · function

```
bool UOnlineEngineInterface::SupportsOnlinePIE()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 248–248

```
248 Возвращает false
```

<a id="sym-1379560"></a>

## UOnlineEngineInterface::SetShouldTryOnlinePIE

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 250 · function

```
void UOnlineEngineInterface::SetShouldTryOnlinePIE(bool bShouldTry)
```

AST · строки 250–250

```
250 Пустое тело функции.
```

<a id="sym-1379561"></a>

## UOnlineEngineInterface::GetNumPIELogins

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 252 · function

```
int32 UOnlineEngineInterface::GetNumPIELogins()
```

AST · строки 252–252

```
252 Возвращает 0
```

<a id="sym-1379562"></a>

## UOnlineEngineInterface::GetPIELoginCommandLineArgs

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 254 · function

```
FString UOnlineEngineInterface::GetPIELoginCommandLineArgs(int32 Index)
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает TEXT("")
```

<a id="sym-1379563"></a>

## UOnlineEngineInterface::SetForceDedicated

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 256 · function

```
void UOnlineEngineInterface::SetForceDedicated(FName OnlineIdentifier,bool bForce)
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1379564"></a>

## UOnlineEngineInterface::LoginPIEInstance

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 258 · function

```
void UOnlineEngineInterface::LoginPIEInstance(FName OnlineIdentifier,int32 LocalUserNum,int32 PIELoginNum,FOnPIELoginComplete & CompletionDelegate)
```

AST · строки 258–258

```
258 Вызывает CompletionDelegate.ExecuteIfBound(LocalUserNum, false, TEXT("Not implemented"))
```

<a id="sym-1379565"></a>

## UOnlineEngineInterface::PIEEndCleanup

Source/Runtime/Engine/Public/Net/OnlineEngineInterface.h, строка 260 · function

```
void UOnlineEngineInterface::PIEEndCleanup(FName OnlineIdentifier)
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-1379566"></a>

## PerfCountersSet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 13 · prototype

```
void PerfCountersSet(const FString & Name,float Val,uint32 Flags=0)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379575)

Комментарий исходника

```
@brief Helper function for setting a performance counter. Compiled out if PerfCounterModule isn't used.
```

<a id="sym-1379567"></a>

## PerfCountersSet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 17 · prototype

```
void PerfCountersSet(const FString & Name,double Val,uint32 Flags=0)
```

[Разбор связанной реализации](symbols-1344.md#sym-1343764)

Комментарий исходника

```
@brief Helper function for setting a performance counter. Compiled out if PerfCounterModule isn't used.
```

<a id="sym-1379568"></a>

## PerfCountersSet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 21 · prototype

```
void PerfCountersSet(const FString & Name,int32 Val,uint32 Flags=0)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379576)

Комментарий исходника

```
@brief Helper function for setting a performance counter. Compiled out if PerfCounterModule isn't used.
```

<a id="sym-1379569"></a>

## PerfCountersSet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 25 · prototype

```
void PerfCountersSet(const FString & Name,const FString & Val,uint32 Flags=0)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379577)

Комментарий исходника

```
@brief Helper function for setting a performance counter. Compiled out if PerfCounterModule isn't used.
```

<a id="sym-1379570"></a>

## PerfCountersIncrement

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 36 · prototype

```
int32 PerfCountersIncrement(const FString & Name,int32 Add=1,int32 DefaultValue=0,uint32 Flags=IPerfCounters::Flags::Transient)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379578)

Комментарий исходника

```
@brief Helper function for incrementing a performance counter. Compiled out if PerfCounterModule isn't used.

 @param Name the name of the counter
 @param Add value of the increment (will be added to the counter, can be negative)
 @param DefaultValue if the counter did not exist or was cleared, this is what it will be initialized to before performing the addition
 @param Flags flags for the counter

 @return current value (i.e. after the increment)
```

<a id="sym-1379571"></a>

## PerfCountersGet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 40 · prototype

```
float PerfCountersGet(const FString & Name,float DefaultVal)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379579)

Комментарий исходника

```
@brief Helper function for getting a performance counter. Compiled out to DefaultValue if PerfCounterModule isn't used.
```

<a id="sym-1379572"></a>

## PerfCountersGet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 44 · prototype

```
double PerfCountersGet(const FString & Name,double DefaultVal)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379580)

Комментарий исходника

```
@brief Helper function for getting a performance counter. Compiled out to DefaultValue if PerfCounterModule isn't used.
```

<a id="sym-1379573"></a>

## PerfCountersGet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 48 · prototype

```
int32 PerfCountersGet(const FString & Name,int32 DefaultVal)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379581)

Комментарий исходника

```
@brief Helper function for getting a performance counter. Compiled out to DefaultValue if PerfCounterModule isn't used.
```

<a id="sym-1379574"></a>

## PerfCountersGet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 52 · prototype

```
uint32 PerfCountersGet(const FString & Name,uint32 DefaultVal)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379582)

Комментарий исходника

```
@brief Helper function for getting a performance counter. Compiled out to DefaultValue if PerfCounterModule isn't used.
```

<a id="sym-1379575"></a>

## PerfCountersSet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 58 · function

```
void PerfCountersSet(const FString & Name,float Val,uint32 Flags=0)
```

Границы Ctags · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1379576"></a>

## PerfCountersSet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 59 · function

```
void PerfCountersSet(const FString & Name,int32 Val,uint32 Flags=0)
```

Границы Ctags · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1379577"></a>

## PerfCountersSet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 60 · function

```
void PerfCountersSet(const FString & Name,const FString & Val,uint32 Flags=0)
```

Границы Ctags · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1379578"></a>

## PerfCountersIncrement

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 61 · function

```
int32 PerfCountersIncrement(const FString & Name,int32 Add=1,int32 DefaultValue=0,uint32 Flags=0)
```

AST · строки 61–61

```
61 Возвращает DefaultValue + Add
```

<a id="sym-1379579"></a>

## PerfCountersGet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 62 · function

```
float PerfCountersGet(const FString & Name,float DefaultVal)
```

AST · строки 62–62

```
62 Возвращает DefaultVal
```

<a id="sym-1379580"></a>

## PerfCountersGet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 63 · function

```
double PerfCountersGet(const FString & Name,double DefaultVal)
```

AST · строки 63–63

```
63 Возвращает DefaultVal
```

<a id="sym-1379581"></a>

## PerfCountersGet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 64 · function

```
int32 PerfCountersGet(const FString & Name,int32 DefaultVal)
```

AST · строки 64–64

```
64 Возвращает DefaultVal
```

<a id="sym-1379582"></a>

## PerfCountersGet

Source/Runtime/Engine/Public/Net/PerfCountersHelpers.h, строка 65 · function

```
uint32 PerfCountersGet(const FString & Name,uint32 DefaultVal)
```

AST · строки 65–65

```
65 Возвращает DefaultVal
```

<a id="sym-1379583"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 42 · prototype

```
ENUM_CLASS_FLAGS(EDiffPropertiesFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1379584"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 51 · prototype

```
ENUM_CLASS_FLAGS(EReceivePropertiesFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1379585"></a>

## UE_RepLayout_Private::TRepDataBufferBase::TRepDataBufferBase

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 80 · function

```
UE_RepLayout_Private::TRepDataBufferBase::TRepDataBufferBase(ConstOrNotVoid * RESTRICT InDataBuffer)
```

Границы Ctags · строки 80–82

```
82 Пустое тело функции.
```

<a id="sym-1379586"></a>

## UE_RepLayout_Private::operator +

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 84 · function

```
TRepDataBufferBase UE_RepLayout_Private::operator +(TRepDataBufferBase InBuffer,int32 Offset)
```

AST · строки 84–87

```
86 Возвращает InBuffer.Data + Offset
```

<a id="sym-1379587"></a>

## UE_RepLayout_Private::TRepDataBufferBase::operator bool

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 89 · function

```
UE_RepLayout_Private::TRepDataBufferBase::operator bool() const
```

Результат определяет оператор != для левого операнда Data и правого операнда nullptr.

Границы Ctags · строки 89–92

```
91 Возвращает Data != nullptr
```

<a id="sym-1379588"></a>

## UE_RepLayout_Private::TRepDataBufferBase::operator ConstOrNotType*

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 94 · function

```
UE_RepLayout_Private::TRepDataBufferBase::operator ConstOrNotType*() const
```

Границы Ctags · строки 94–97

```
96 Возвращает Data
```

<a id="sym-1379589"></a>

## UE_RepLayout_Private::operator +

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 103 · function

```
TRepDataBufferBase<ERepDataBufferType::ObjectBuffer,ConstOrNotType> UE_RepLayout_Private::operator +(TRepDataBufferBase<ERepDataBufferType::ObjectBuffer,ConstOrNotType> InBuffer,const TLayoutCmdType & Cmd)
```

AST · строки 103–106

```
105 Возвращает InBuffer + Cmd.Offset
```

<a id="sym-1379590"></a>

## UE_RepLayout_Private::operator +

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 109 · function

```
TRepDataBufferBase<ERepDataBufferType::ShadowBuffer,ConstOrNotType> UE_RepLayout_Private::operator +(const TRepDataBufferBase<ERepDataBufferType::ShadowBuffer,ConstOrNotType> InBuffer,const TLayoutCmdType & Cmd)
```

AST · строки 109–112

```
111 Возвращает InBuffer + Cmd.ShadowOffset
```

<a id="sym-1379591"></a>

## UE::Net::BuildConditionMapFromRepFlags

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 135 · function

```
TStaticBitArray<COND_Max> UE::Net::BuildConditionMapFromRepFlags(const FReplicationFlags & RepFlags)
```

AST · строки 135–169

```
137 Объявляет — TStaticBitArray<COND_Max> ConditionMap;
140 Объявляет — const bool bIsInitial = RepFlags.bNetInitial ? true : false;
141 Объявляет — const bool bIsOwner = RepFlags.bNetOwner ? true : false;
142 Объявляет — const bool bIsSimulated = RepFlags.bNetSimulated ? true : false;
143 Объявляет — const bool bIsPhysics = RepFlags.bRepPhysics ? true : false;
144 Объявляет — const bool bIsReplay = RepFlags.bReplay ? true : false;
146 Записывает в ConditionMap[COND_None] значение true
147 Записывает в ConditionMap[COND_InitialOnly] значение bIsInitial
149 Записывает в ConditionMap[COND_OwnerOnly] значение bIsOwner
150 Записывает в ConditionMap[COND_SkipOwner] значение !bIsOwner
152 Записывает в ConditionMap[COND_SimulatedOnly] значение bIsSimulated
153 Записывает в ConditionMap[COND_SimulatedOnlyNoReplay] значение bIsSimulated && !bIsReplay
154 Записывает в ConditionMap[COND_AutonomousOnly] значение !bIsSimulated
156 Записывает в ConditionMap[COND_SimulatedOrPhysics] значение bIsSimulated || bIsPhysics
157 Записывает в ConditionMap[COND_SimulatedOrPhysicsNoReplay] значение (bIsSimulated || bIsPhysics) && !bIsReplay
159 Записывает в ConditionMap[COND_InitialOrOwner] значение bIsInitial || bIsOwner
160 Записывает в ConditionMap[COND_ReplayOrOwner] значение bIsReplay || bIsOwner
161 Записывает в ConditionMap[COND_ReplayOnly] значение bIsReplay
162 Записывает в ConditionMap[COND_SkipReplay] значение !bIsReplay
164 Записывает в ConditionMap[COND_Custom] значение true
165 Записывает в ConditionMap[COND_Dynamic] значение true
166 Записывает в ConditionMap[COND_Never] значение false
168 Возвращает ConditionMap
```

<a id="sym-1379592"></a>

## FRepSharedPropertyKey::FRepSharedPropertyKey

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 181 · function

```
FRepSharedPropertyKey::FRepSharedPropertyKey()
```

AST · строки 181–187

```
182 Инициализирует — : CmdIndex(0) , ArrayIndex(0) , ArrayDepth(0) , DataPtr(nullptr)
186 Пустое тело функции.
```

<a id="sym-1379593"></a>

## FRepSharedPropertyKey::FRepSharedPropertyKey

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 189 · function

```
FRepSharedPropertyKey::FRepSharedPropertyKey(uint32 InCmdIndex,uint32 InArrayIndex,uint32 InArrayDepth,void * InDataPtr)
```

AST · строки 189–195

```
190 Инициализирует — : CmdIndex(InCmdIndex) , ArrayIndex(InArrayIndex) , ArrayDepth(InArrayDepth) , DataPtr(InDataPtr)
194 Пустое тело функции.
```

<a id="sym-1379594"></a>

## FRepSharedPropertyKey::ToDebugString

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 197 · function

```
FString FRepSharedPropertyKey::ToDebugString() const
```

AST с фрагментами · строки 197–200

```
199 Возвращает FString::Printf(TEXT("{Cmd: %u, Index: %u, Depth: %u, Ptr: 0x%08" UPTRINT_x_FMT "}"), CmdIndex, ArrayIndex, ArrayDepth, (UPTRINT)DataPtr)
```

<a id="sym-1379595"></a>

## operator ==

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 202 · function

```
bool operator ==(const FRepSharedPropertyKey & A,const FRepSharedPropertyKey & B)
```

AST · строки 202–205

```
204 Возвращает (A.CmdIndex == B.CmdIndex) && (A.ArrayIndex == B.ArrayIndex) && (A.ArrayDepth == B.ArrayDepth) && (A.DataPtr == B.DataPtr)
```

<a id="sym-1379596"></a>

## GetTypeHash

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 207 · function

```
uint32 GetTypeHash(const FRepSharedPropertyKey & Key)
```

AST · строки 207–210

```
209 Возвращает uint32(CityHash64((char*)&Key, sizeof(FRepSharedPropertyKey)))
```

<a id="sym-1379597"></a>

## FRepSerializedPropertyInfo::FRepSerializedPropertyInfo

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 216 · function

```
FRepSerializedPropertyInfo::FRepSerializedPropertyInfo()
```

AST · строки 216–221

```
216 Инициализирует — : BitOffset(0), BitLength(0), PropBitOffset(0), PropBitLength(0)
221 Пустое тело функции.
```

<a id="sym-1379598"></a>

## FRepSerializationSharedInfo::FRepSerializationSharedInfo

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 242 · function

```
FRepSerializationSharedInfo::FRepSerializationSharedInfo()
```

AST · строки 242–244

```
242 Инициализирует — : bIsValid(false)
244 Пустое тело функции.
```

<a id="sym-1379599"></a>

## FRepSerializationSharedInfo::~FRepSerializationSharedInfo

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 246 · function

```
FRepSerializationSharedInfo::~FRepSerializationSharedInfo()
```

AST · строки 246–252

```
249 Записывает в SharedPropertyInfo значение {}
250 Записывает в SerializedProperties значение nullptr
251 Записывает в bIsValid значение false
```

<a id="sym-1379600"></a>

## FRepSerializationSharedInfo::SetValid

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 254 · function

```
void FRepSerializationSharedInfo::SetValid()
```

Выполняет присваивание bIsValid из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–257

```
256 Записывает в bIsValid значение true
```

<a id="sym-1379601"></a>

## FRepSerializationSharedInfo::Init

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 259 · function

```
void FRepSerializationSharedInfo::Init()
```

AST · строки 259–265

```
261 Если (!SerializedProperties.IsValid())
263   Вызывает SerializedProperties.Reset(new FNetBitWriter(0))
```

<a id="sym-1379602"></a>

## FRepSerializationSharedInfo::IsValid

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 267 · function

```
bool FRepSerializationSharedInfo::IsValid() const
```

AST · строки 267–270

```
269 Возвращает bIsValid
```

<a id="sym-1379603"></a>

## FRepSerializationSharedInfo::Reset

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 272 · function

```
void FRepSerializationSharedInfo::Reset()
```

AST · строки 272–282

```
274 Если (bIsValid)
276   Вызывает SharedPropertyInfo.Reset()
277   Вызывает SerializedProperties->Reset()
278   Вызывает NetTokensPendingExport.Reset()
280   Записывает в bIsValid значение false
```

<a id="sym-1379604"></a>

## FRepSerializationSharedInfo::WriteSharedProperty

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 295 · prototype

```
const FRepSerializedPropertyInfo * FRepSerializationSharedInfo::WriteSharedProperty(const FRepLayoutCmd & Cmd,const FRepSharedPropertyKey & PropertyKey,const int32 CmdIndex,const uint16 Handle,const FConstRepObjectDataBuffer Data,const bool bWriteHandle,const bool bDoChecksum)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348827)

Комментарий исходника

```
Creates a new SharedPropertyInfo and adds it to the SharedPropertyInfo list.

@param Cmd				The command that represents the property we want to share.
@param PropertyKey		A unique key used to identify the property.
@param CmdIndex			Index of the property command. Only used if bDoChecksum is true.
@param Handle			Relative Handle of the property command. Only used if bWriteHandle is true.
@param Data				Pointer to the raw property memory that will be serialized.
@param bWriteHandle		Whether or not we should write Command handles into the serialized data.
@param bDoChecksum		Whether or not we should do checksums. Only used if ENABLE_PROPERTY_CHECKSUMS is enabled.
```

<a id="sym-1379605"></a>

## FRepSerializationSharedInfo::CountBytes

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 313 · prototype

```
void FRepSerializationSharedInfo::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348826)

<a id="sym-1379606"></a>

## FRepChangedHistory::FRepChangedHistory

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 335 · function

```
FRepChangedHistory::FRepChangedHistory()
```

AST · строки 335–337

```
335 Инициализирует — : Resend(false)
337 Пустое тело функции.
```

<a id="sym-1379607"></a>

## FRepChangedHistory::CountBytes

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 339 · function

```
void FRepChangedHistory::CountBytes(FArchive & Ar) const
```

Передаёт управление Changed.CountBytes с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает Changed.CountBytes(Ar)
```

<a id="sym-1379608"></a>

## FRepChangedHistory::WasSent

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 344 · function

```
bool FRepChangedHistory::WasSent() const
```

Результат определяет оператор != для левого операнда OutPacketIdRange.First и правого операнда INDEX_NONE.

AST · строки 344–347

```
346 Возвращает OutPacketIdRange.First != INDEX_NONE
```

<a id="sym-1379609"></a>

## FRepChangedHistory::Reset

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 349 · function

```
void FRepChangedHistory::Reset()
```

AST · строки 349–354

```
351 Записывает в OutPacketIdRange значение FPacketIdRange()
352 Вызывает Changed.Empty()
353 Записывает в Resend значение false
```

<a id="sym-1379610"></a>

## FRepStateStaticBuffer::FRepStateStaticBuffer

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 382 · function

```
FRepStateStaticBuffer::FRepStateStaticBuffer(const TSharedRef<const FRepLayout> & InRepLayout)
```

AST · строки 382–385

```
382 Инициализирует — : RepLayout(InRepLayout)
384 Пустое тело функции.
```

<a id="sym-1379611"></a>

## FRepStateStaticBuffer::FRepStateStaticBuffer

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 389 · function

```
FRepStateStaticBuffer::FRepStateStaticBuffer(FRepStateStaticBuffer && InStaticBuffer)
```

AST · строки 389–393

```
389 Инициализирует — : Buffer(MoveTemp(InStaticBuffer.Buffer)), RepLayout(MoveTemp(InStaticBuffer.RepLayout))
392 Пустое тело функции.
```

<a id="sym-1379612"></a>

## FRepStateStaticBuffer::~FRepStateStaticBuffer

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 395 · prototype

```
FRepStateStaticBuffer::~FRepStateStaticBuffer()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348937)

<a id="sym-1379613"></a>

## FRepStateStaticBuffer::GetData

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 397 · function

```
uint8 * FRepStateStaticBuffer::GetData()
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает Buffer.GetData()
```

<a id="sym-1379614"></a>

## FRepStateStaticBuffer::GetData

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 402 · function

```
const uint8 * FRepStateStaticBuffer::GetData() const
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 402–405

```
404 Возвращает Buffer.GetData()
```

<a id="sym-1379615"></a>

## FRepStateStaticBuffer::Num

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 407 · function

```
int32 FRepStateStaticBuffer::Num() const
```

Возвращает результат Buffer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 407–410

```
409 Возвращает Buffer.Num()
```

<a id="sym-1379616"></a>

## FRepStateStaticBuffer::CountBytes

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 412 · prototype

```
void FRepStateStaticBuffer::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348783)

<a id="sym-1379617"></a>

## FRepStateStaticBuffer::Empty

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 414 · function

```
void FRepStateStaticBuffer::Empty()
```

Передаёт управление Buffer.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 414–417

```
416 Вызывает Buffer.Empty()
```

<a id="sym-1379618"></a>

## FRepChangelistState::FRepChangelistState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 439 · prototype

```
FRepChangelistState::FRepChangelistState(const TSharedRef<const FRepLayout> & InRepLayout,const uint8 * Source,const UObject * InRepresenting,struct FCustomDeltaChangelistState * InDeltaChangelistState)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348788)

<a id="sym-1379619"></a>

## FRepChangelistState::~FRepChangelistState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 447 · prototype

```
FRepChangelistState::~FRepChangelistState()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348789)

<a id="sym-1379620"></a>

## FRepChangelistState::CountBytes

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 476 · prototype

```
void FRepChangelistState::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348792)

<a id="sym-1379621"></a>

## FRepChangelistState::GetPushModelObjectHandle

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 480 · function

```
const UEPushModelPrivate::FPushModelPerNetDriverHandle & FRepChangelistState::GetPushModelObjectHandle() const
```

Границы Ctags · строки 480–483

```
482 Возвращает PushModelObjectHandle
```

<a id="sym-1379622"></a>

## FRepChangelistState::HasAnyDirtyProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 485 · prototype

```
bool FRepChangelistState::HasAnyDirtyProperties() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348790)

<a id="sym-1379623"></a>

## FRepChangelistState::HasValidPushModelHandle

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 487 · prototype

```
bool FRepChangelistState::HasValidPushModelHandle() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348791)

<a id="sym-1379624"></a>

## FReplicationChangelistMgr::FReplicationChangelistMgr

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 507 · prototype

```
FReplicationChangelistMgr::FReplicationChangelistMgr(const TSharedRef<const FRepLayout> & InRepLayout,const uint8 * Source,const UObject * InRepresenting,struct FCustomDeltaChangelistState * CustomDeltaChangelistState)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348793)

<a id="sym-1379625"></a>

## FReplicationChangelistMgr::~FReplicationChangelistMgr

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 515 · prototype

```
FReplicationChangelistMgr::~FReplicationChangelistMgr()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348794)

<a id="sym-1379626"></a>

## FReplicationChangelistMgr::GetRepChangelistState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 517 · function

```
FRepChangelistState * FReplicationChangelistMgr::GetRepChangelistState()
```

Применяет унарный оператор & к RepChangelistState и возвращает результат.

AST · строки 517–520

```
519 Возвращает &RepChangelistState
```

<a id="sym-1379627"></a>

## FReplicationChangelistMgr::GetRepChangelistState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 522 · function

```
const FRepChangelistState * FReplicationChangelistMgr::GetRepChangelistState() const
```

Применяет унарный оператор & к RepChangelistState и возвращает результат.

AST · строки 522–525

```
524 Возвращает &RepChangelistState
```

<a id="sym-1379628"></a>

## FReplicationChangelistMgr::CountBytes

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 527 · prototype

```
void FReplicationChangelistMgr::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348795)

<a id="sym-1379629"></a>

## FReceivingRepState::FReceivingRepState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 544 · prototype

```
FReceivingRepState::FReceivingRepState(FRepStateStaticBuffer && InStaticBuffer)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348796)

<a id="sym-1379630"></a>

## FReceivingRepState::CountBytes

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 548 · prototype

```
void FReceivingRepState::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348934)

<a id="sym-1379631"></a>

## FSendingRepState::FSendingRepState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 573 · function

```
FSendingRepState::FSendingRepState()
```

AST · строки 573–581

```
573 Инициализирует — : bOpenAckedCalled(false), HistoryStart(0), HistoryEnd(0), NumNaks(0), LastChangelistIndex(0), LastCompareIndex(0), InactiveChangelist({0})
581 Пустое тело функции.
```

<a id="sym-1379632"></a>

## FSendingRepState::CountBytes

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 585 · prototype

```
void FSendingRepState::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348935)

<a id="sym-1379633"></a>

## FSendingRepState::BuildConditionMapFromRepFlags

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 588 · function

```
TStaticBitArray<COND_Max> FSendingRepState::BuildConditionMapFromRepFlags(const FReplicationFlags InFlags)
```

Возвращает результат UE::Net::BuildConditionMapFromRepFlags с аргументами InFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–588

```
588 Возвращает UE::Net::BuildConditionMapFromRepFlags(InFlags)
```

<a id="sym-1379634"></a>

## FSendingRepState::HasAnyPendingRetirements

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 590 · prototype

```
bool FSendingRepState::HasAnyPendingRetirements() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348910)

<a id="sym-1379635"></a>

## FRepState::FRepState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 677 · function

```
FRepState::FRepState()
```

AST · строки 677–677

```
677 Пустое тело функции.
```

<a id="sym-1379636"></a>

## FRepState::CountBytes

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 687 · prototype

```
void FRepState::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348936)

<a id="sym-1379637"></a>

## FRepState::GetReceivingRepState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 689 · function

```
FReceivingRepState * FRepState::GetReceivingRepState()
```

Возвращает результат ReceivingRepState.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–692

```
691 Возвращает ReceivingRepState.Get()
```

<a id="sym-1379638"></a>

## FRepState::GetReceivingRepState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 694 · function

```
const FReceivingRepState * FRepState::GetReceivingRepState() const
```

Возвращает результат ReceivingRepState.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–697

```
696 Возвращает ReceivingRepState.Get()
```

<a id="sym-1379639"></a>

## FRepState::GetSendingRepState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 699 · function

```
FSendingRepState * FRepState::GetSendingRepState()
```

Возвращает результат SendingRepState.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 699–702

```
701 Возвращает SendingRepState.Get()
```

<a id="sym-1379640"></a>

## FRepState::GetSendingRepState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 704 · function

```
const FSendingRepState * FRepState::GetSendingRepState() const
```

Возвращает результат SendingRepState.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–707

```
706 Возвращает SendingRepState.Get()
```

<a id="sym-1379641"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 719 · prototype

```
ENUM_CLASS_FLAGS(ECreateRepStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1379642"></a>

## LexToString

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 753 · prototype

```
const TCHAR * LexToString(ERepLayoutCmdType CmdType)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348939)

<a id="sym-1379643"></a>

## FRepParentCmd::FRepParentCmd

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 784 · function

```
FRepParentCmd::FRepParentCmd(FProperty * InProperty,int32 InArrayIndex)
```

AST · строки 784–795

```
784 Инициализирует — : Property(InProperty), CachedPropertyName(InProperty ? InProperty->GetFName() : NAME_None), ArrayIndex(InArrayIndex), ShadowOffset(0), CmdStart(0), CmdEnd(0), Condition(COND_None), RepNotifyCondition(REPNOTIFY_OnChanged), RepNotifyNumParams(INDEX_NONE), Flags(ERepParentFlags::None)
795 Пустое тело функции.
```

<a id="sym-1379644"></a>

## FHandleToCmdIndex::FHandleToCmdIndex

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 892 · function

```
FHandleToCmdIndex::FHandleToCmdIndex()
```

AST · строки 892–895

```
892 Инициализирует — : CmdIndex(INDEX_NONE)
894 Пустое тело функции.
```

<a id="sym-1379645"></a>

## FHandleToCmdIndex::FHandleToCmdIndex

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 897 · function

```
FHandleToCmdIndex::FHandleToCmdIndex(const int32 InHandleToCmdIndex)
```

AST · строки 897–900

```
897 Инициализирует — : CmdIndex(InHandleToCmdIndex)
899 Пустое тело функции.
```

<a id="sym-1379646"></a>

## FHandleToCmdIndex::FHandleToCmdIndex

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 902 · function

```
FHandleToCmdIndex::FHandleToCmdIndex(FHandleToCmdIndex && Other)
```

AST · строки 902–906

```
902 Инициализирует — : CmdIndex(Other.CmdIndex), HandleToCmdIndex(MoveTemp(Other.HandleToCmdIndex))
905 Пустое тело функции.
```

<a id="sym-1379647"></a>

## FHandleToCmdIndex::operator =

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 908 · function

```
FHandleToCmdIndex & FHandleToCmdIndex::operator =(FHandleToCmdIndex && Other)
```

Границы Ctags · строки 908–917

```
910 Если (this != &Other)
912   Записывает в CmdIndex значение Other.CmdIndex
913   Записывает в HandleToCmdIndex значение MoveTemp(Other.HandleToCmdIndex)
916 Возвращает *this
```

<a id="sym-1379648"></a>

## FChangelistIterator::FChangelistIterator

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 932 · function

```
FChangelistIterator::FChangelistIterator(const TArray<uint16> & InChanged,const int32 InChangedIndex)
```

AST · строки 932–935

```
932 Инициализирует — : Changed(InChanged), ChangedIndex(InChangedIndex)
935 Пустое тело функции.
```

<a id="sym-1379649"></a>

## FRepHandleIterator::FRepHandleIterator

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 949 · function

```
FRepHandleIterator::FRepHandleIterator(UStruct const * const InOwner,FChangelistIterator & InChangelistIterator,const TArray<FRepLayoutCmd> & InCmds,const TArray<FHandleToCmdIndex> & InHandleToCmdIndex,const int32 InElementSize,const int32 InMaxArrayIndex,const int32 InMinCmdIndex,const int32 InMaxCmdIndex)
```

AST · строки 949–971

```
958 Инициализирует — : ChangelistIterator(InChangelistIterator), Cmds(InCmds), HandleToCmdIndex(InHandleToCmdIndex), NumHandlesPerElement(HandleToCmdIndex.Num()), ArrayElementSize(InElementSize), MaxArrayIndex(InMaxArrayIndex), MinCmdIndex(InMinCmdIndex), MaxCmdIndex(InMaxCmdIndex), Owner(InOwner), LastSuccessfulCmdIndex(INDEX_NONE)
970 Вызывает ensureMsgf(MaxCmdIndex >= MinCmdIndex, TEXT("Invalid Min / Max Command Indices. Owner=%s, MinCmdIndex=%d, MaxCmdIndex=%d"), *GetPathNameSafe(Owner), MinCmdIndex, MaxCmdIndex)
```

<a id="sym-1379650"></a>

## FRepHandleIterator::NextHandle

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 978 · prototype

```
bool FRepHandleIterator::NextHandle()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348817)

Комментарий исходника

```
Moves the iterator to the next available handle.

@return True if the move was successful, false otherwise (e.g., end of the iteration range was reached).
```

<a id="sym-1379651"></a>

## FRepHandleIterator::JumpOverArray

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 985 · prototype

```
bool FRepHandleIterator::JumpOverArray()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348818)

Комментарий исходника

```
Skips all the handles associated with a dynamic array at the iterators current position.

@return True if the move was successful, false otherwise (this will return True even if the next handle is the end).
```

<a id="sym-1379652"></a>

## FRepHandleIterator::PeekNextHandle

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 992 · prototype

```
int32 FRepHandleIterator::PeekNextHandle() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348819)

Комментарий исходника

```
Gets the handle at the iterators current position without advancing it.

@return The next Property Command handle.
```

<a id="sym-1379653"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1052 · prototype

```
ENUM_CLASS_FLAGS(ECreateReplicationChangelistMgrFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1379654"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1059 · prototype

```
ENUM_CLASS_FLAGS(ECreateRepLayoutFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1379655"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1073 · prototype

```
ENUM_CLASS_FLAGS(ERepLayoutFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1379656"></a>

## LexToString

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1075 · prototype

```
const TCHAR * LexToString(ERepLayoutFlags Flag)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348938)

<a id="sym-1379657"></a>

## FRepLayout::FRepLayout

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1182 · prototype

```
FRepLayout::FRepLayout()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348797)

<a id="sym-1379658"></a>

## FRepLayout::~FRepLayout

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1186 · prototype

```
FRepLayout::~FRepLayout()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348798)

<a id="sym-1379659"></a>

## FRepLayout::CreateFromClass

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1189 · prototype

```
TSharedPtr<FRepLayout> FRepLayout::CreateFromClass(UClass * InObjectClass,const UNetConnection * ServerConnection=nullptr,const ECreateRepLayoutFlags Flags=ECreateRepLayoutFlags::None)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348887)

Комментарий исходника

```
Creates a new FRepLayout for the given class.
```

<a id="sym-1379660"></a>

## FRepLayout::CreateFromStruct

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1192 · prototype

```
TSharedPtr<FRepLayout> FRepLayout::CreateFromStruct(UStruct * InStruct,const UNetConnection * ServerConnection=nullptr,const ECreateRepLayoutFlags Flags=ECreateRepLayoutFlags::None)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348894)

Комментарий исходника

```
Creates a new FRepLayout for the given struct.
```

<a id="sym-1379661"></a>

## FRepLayout::CreateFromFunction

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1195 · prototype

```
TSharedPtr<FRepLayout> FRepLayout::CreateFromFunction(UFunction * InFunction,const UNetConnection * ServerConnection=nullptr,const ECreateRepLayoutFlags Flags=ECreateRepLayoutFlags::None)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348892)

Комментарий исходника

```
Creates a new FRepLayout for the given function.
```

<a id="sym-1379662"></a>

## FRepLayout::CreateShadowBuffer

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1211 · prototype

```
FRepStateStaticBuffer FRepLayout::CreateShadowBuffer(const FConstRepObjectDataBuffer Source) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348913)

Комментарий исходника

```
Creates and initialize a new Shadow Buffer.

Shadow Data / Shadow States are used to cache property data so that the Object's state can be
compared between frames to see if any properties have changed. They are also used on clients
to keep track of RepNotify state.

This includes:
	- Allocating memory for all Properties in the class.
	- Constructing instances of each Property.
	- Copying the values of the Properties from given object.

@param Source	Memory buffer storing object property data.
```

<a id="sym-1379663"></a>

## FRepLayout::CreateReplicationChangelistMgr

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1219 · prototype

```
TSharedPtr<FReplicationChangelistMgr> FRepLayout::CreateReplicationChangelistMgr(const UObject * InObject,const ECreateReplicationChangelistMgrFlags CreateFlags) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348914)

Комментарий исходника

```
Creates and initializes a new FReplicationChangelistMgr.

@param InObject		The Object that is being managed.
@param CreateFlags	Flags modifying how the manager is created.
```

<a id="sym-1379664"></a>

## FRepLayout::CreateRepState

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1237 · prototype

```
TUniquePtr<FRepState> FRepLayout::CreateRepState(const FConstRepObjectDataBuffer Source,TSharedPtr<FRepChangedPropertyTracker> & InRepChangedPropertyTracker,ECreateRepStateFlags Flags) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348915)

Комментарий исходника

```
Creates and initializes a new FRepState.

This includes:
	- Initializing the ShadowData.
	- Associating and validating the appropriate ChangedPropertyTracker.
	- Building initial ConditionMap.

@param RepState						The RepState to initialize.
@param Class							The class of the object represented by the input memory.
@param Src							Memory buffer storing object property data.
@param InRepChangedPropertyTracker	The PropertyTracker we want to associate with the RepState.

@return A new RepState.
		Note, maybe a a FRepStateBase or FRepStateSending based on parameters.
```

<a id="sym-1379665"></a>

## FRepLayout::InitChangedTracker

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1243 · prototype

```
void FRepLayout::InitChangedTracker(FRepChangedPropertyTracker * ChangedTracker) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348912)

<a id="sym-1379666"></a>

## FRepLayout::ReplicateProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1260 · prototype

```
bool FRepLayout::ReplicateProperties(FSendingRepState * RESTRICT RepState,FRepChangelistState * RESTRICT RepChangelistState,const FConstRepObjectDataBuffer Data,UClass * ObjectClass,UActorChannel * OwningChannel,FNetBitWriter & Writer,const FReplicationFlags & RepFlags) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348814)

Комментарий исходника

```
Writes out any changed properties for an Object into the given data buffer,
and does book keeping for the RepState of the object.

Note, this does not compare properties or send them on the wire, it's only used
to serialize properties.

@param RepState				RepState for the object.
							This is expected to be valid.
@param RepChangelistState	RepChangelistState for the object.
@param Data					Pointer to memory where property data is stored.
@param ObjectClass			Class of the object.
@param Writer				Writer used to store / write out the replicated properties.
@param RepFlags				Flags used for replication.
```

<a id="sym-1379667"></a>

## FRepLayout::ReceiveProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1283 · prototype

```
bool FRepLayout::ReceiveProperties(UActorChannel * OwningChannel,UClass * InObjectClass,FReceivingRepState * RESTRICT RepState,UObject * Object,FNetBitReader & InBunch,bool & bOutHasUnmapped,bool & bOutGuidsChanged,const EReceivePropertiesFlags InFlags) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348843)

Комментарий исходника

```
Reads all property values from the received buffer, and applies them to the
property memory.

@param OwningChannel			The channel of the Actor that owns the object whose properties we're reading.
@param InObjectClass			Class of the object.
@param RepState				RepState for the object.
							This is expected to be valid.
@param Data					Pointer to memory where read property data should be stored.
@param InBunch				The data that should be read.
@param bOutHasUnmapped		Whether or not unmapped GUIDs were read.
@param bOutGuidsChanged		Whether or not any GUIDs were changed.
@param Flags					Controls how ReceiveProperties behaves.
```

<a id="sym-1379668"></a>

## FRepLayout::GatherGuidReferences

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1303 · prototype

```
void FRepLayout::GatherGuidReferences(FReceivingRepState * RESTRICT RepState,struct FNetDeltaSerializeInfo & Params,TSet<FNetworkGUID> & OutReferencedGuids,int32 & OutTrackedGuidMemoryBytes) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348849)

Комментарий исходника

```
Finds any properties in the Shadow Buffer of the given Rep State that are currently valid
(mapped or unmapped) references to other network objects, and retrieves the associated
Net GUIDS.

@param RepState					The RepState whose shadow buffer we'll inspect.
								This is expected to be valid.
@param OutReferencedGuids		Set of Net GUIDs being referenced by the RepState.
@param OutTrackedGuidMemoryBytes	Total memory usage of properties containing GUID references.
```

<a id="sym-1379669"></a>

## FRepLayout::MoveMappedObjectToUnmapped

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1320 · prototype

```
bool FRepLayout::MoveMappedObjectToUnmapped(FReceivingRepState * RESTRICT RepState,struct FNetDeltaSerializeInfo & Params,const FNetworkGUID & GUID) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348851)

Комментарий исходника

```
Called to indicate that the object referenced by the FNetworkGUID is no longer mapped.
This can happen if the Object was destroyed, if its level was streamed out, or for any
other reason that may cause the Server (or client) to no longer be able to properly
reference the object. Note, it's possible the object may become valid again later.

@param RepState	The RepState that holds a reference to the object.
				This is expected to be valid.
@param GUID		The Network GUID of the object to unmap.
@param Params	Delta Serialization Params used for Custom Delta Properties.
```

<a id="sym-1379670"></a>

## FRepLayout::UpdateUnmappedObjects

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1337 · prototype

```
void FRepLayout::UpdateUnmappedObjects(FReceivingRepState * RESTRICT RepState,UPackageMap * PackageMap,UObject * Object,struct FNetDeltaSerializeInfo & Params,bool & bCalledPreNetReceive,bool & bOutSomeObjectsWereMapped,bool & bOutHasMoreUnmapped) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348853)

Комментарий исходника

```
Attempts to update any unmapped network guids referenced by the RepState.
If any guids become mapped, we will update corresponding properties on the given
object to point to the referenced object.

@param RepState					The RepState associated with the Object.
								This is expected to be valid.
@param PackageMap				The package map that controls FNetworkGUID associations.
@param Object					The live game object whose properties should be updated if we map any objects.
@param bOutSomeObjectsWereMapped	Whether or not we successfully mapped any references.
@param bOutHasMoreUnamapped		Whether or not there are more unmapped references in the RepState.
```

<a id="sym-1379671"></a>

## FRepLayout::CallRepNotifies

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1353 · prototype

```
void FRepLayout::CallRepNotifies(FReceivingRepState * RepState,UObject * Object) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348856)

Комментарий исходника

```
Fire any RepNotifies that have been queued for an object while receiving properties.

@param RepState	The ReceivingRepState associated with the Object.
				This is expected to be valid.
@param Object	The Object that received properties.
```

<a id="sym-1379672"></a>

## FRepLayout::ValidateWithChecksum

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1356 · prototype

```
void FRepLayout::ValidateWithChecksum(TConstRepDataBuffer<DataType> Data,FBitArchive & Ar) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348860)

<a id="sym-1379673"></a>

## FRepLayout::GenerateChecksum

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1358 · prototype

```
uint32 FRepLayout::GenerateChecksum(const FRepState * RepState) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348861)

<a id="sym-1379674"></a>

## FRepLayout::DiffProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1372 · prototype

```
bool FRepLayout::DiffProperties(TArray<FProperty * > * RepNotifies,TRepDataBuffer<DstType> Destination,TConstRepDataBuffer<SrcType> Source,const EDiffPropertiesFlags Flags) const
```

Комментарий исходника

```
Compare all properties between source and destination buffer, and optionally update the destination
buffer to match the state of the source buffer if they don't match.

@param RepNotifies	RepNotifies that should be fired if we're changing properties.
@param Destination	Destination buffer that will be changed if we're changing properties.
@param Source		Source buffer containing desired property values.
@param Flags			Controls how DiffProperties behaves.

@return True if there were any properties with different values.
```

<a id="sym-1379675"></a>

## FRepLayout::DiffStableProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1396 · prototype

```
bool FRepLayout::DiffStableProperties(TArray<FProperty * > * RepNotifies,TArray<UObject * > * ObjReferences,TRepDataBuffer<DstType> Destination,TConstRepDataBuffer<SrcType> Source) const
```

Комментарий исходника

```
@see DiffProperties

The main difference between this method and DiffProperties is that this method will skip
any properties that are:

- Transient
- Point to Actors or ActorComponents
- Point to Objects that are non-stably named for networking.

@param RepNotifies	RepNotifies that should be fired if we're changing properties.
@param Destination	Destination buffer that will be changed if we're changing properties.
@param Source		Source buffer containing desired property values.
@param Flags			Controls how DiffProperties behaves.

@return True if there were any properties with different values.
```

<a id="sym-1379676"></a>

## FRepLayout::SendPropertiesForRPC

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1403 · prototype

```
void FRepLayout::SendPropertiesForRPC(UFunction * Function,UActorChannel * Channel,FNetBitWriter & Writer,const FConstRepObjectDataBuffer Data) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348906)

Комментарий исходника

```
@see SendProperties.
```

<a id="sym-1379677"></a>

## FRepLayout::ReceivePropertiesForRPC

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1410 · prototype

```
void FRepLayout::ReceivePropertiesForRPC(UObject * Object,UFunction * Function,UActorChannel * Channel,FNetBitReader & Reader,FRepObjectDataBuffer Data,TSet<FNetworkGUID> & UnmappedGuids) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348907)

Комментарий исходника

```
@see ReceiveProperties.
```

<a id="sym-1379678"></a>

## FRepLayout::BuildSharedSerializationForRPC

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1419 · prototype

```
void FRepLayout::BuildSharedSerializationForRPC(const FConstRepObjectDataBuffer Data,UE::Net::FNetTokenStore * NetTokenStore=nullptr)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348904)

Комментарий исходника

```
Builds shared serialization state for a multicast rpc
```

<a id="sym-1379679"></a>

## FRepLayout::ClearSharedSerializationForRPC

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1422 · prototype

```
void FRepLayout::ClearSharedSerializationForRPC()
```

[Разбор связанной реализации](symbols-1349.md#sym-1348905)

Комментарий исходника

```
Clears shared serialization state for a multicast rpc
```

<a id="sym-1379680"></a>

## FRepLayout::SerializePropertiesForStruct

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1425 · prototype

```
void FRepLayout::SerializePropertiesForStruct(UStruct * Struct,FBitArchive & Ar,UPackageMap * Map,FRepObjectDataBuffer Data,bool & bHasUnmapped,const UObject * OwningObject=nullptr) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348908)

Комментарий исходника

```
Struct support
```

<a id="sym-1379681"></a>

## FRepLayout::SerializeObjectReplicatedProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1434 · prototype

```
void FRepLayout::SerializeObjectReplicatedProperties(UObject * Object,FBitArchive & Ar) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348816)

Комментарий исходника

```
Serializes all replicated properties of a UObject in or out of an archive (depending on what type of archive it is).
```

<a id="sym-1379682"></a>

## FRepLayout::GetOwner

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1436 · function

```
UObject * FRepLayout::GetOwner() const
```

AST · строки 1436–1436

```
1436 Возвращает Owner
```

<a id="sym-1379683"></a>

## FRepLayout::SendProperties_BackwardsCompatible

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1439 · prototype

```
void FRepLayout::SendProperties_BackwardsCompatible(FSendingRepState * RESTRICT RepState,FRepChangedPropertyTracker * ChangedTracker,const FConstRepObjectDataBuffer Data,UNetConnection * Connection,FNetBitWriter & Writer,TArray<uint16> & Changed) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348837)

Комментарий исходника

```
Currently only used for Replays / with the UDemoNetDriver.
```

<a id="sym-1379684"></a>

## FRepLayout::ReceiveProperties_BackwardsCompatible

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1448 · prototype

```
bool FRepLayout::ReceiveProperties_BackwardsCompatible(UNetConnection * Connection,FReceivingRepState * RESTRICT RepState,FRepObjectDataBuffer Data,FNetBitReader & InBunch,bool & bOutHasUnmapped,const bool bEnableRepNotifies,bool & bOutGuidsChanged,UObject * OwningObject=nullptr) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348844)

Комментарий исходника

```
Currently only used for Replays / with the UDemoNetDriver.
```

<a id="sym-1379685"></a>

## FRepLayout::AddReferencedObjects

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1459 · prototype

```
void FRepLayout::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348920)

Комментарий исходника

```
~ Begin FGCObject Interface
```

<a id="sym-1379686"></a>

## FRepLayout::GetReferencerName

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1460 · prototype

```
FString FRepLayout::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348921)

<a id="sym-1379687"></a>

## FRepLayout::GetShadowStateValue

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1469 · function

```
T * FRepLayout::GetShadowStateValue(FRepShadowDataBuffer Data,const FName PropertyName)
```

AST · строки 1469–1480

```
1471 Перебор — for (const FRepParentCmd& Parent : Parents)
1473   Если (Parent.CachedPropertyName == PropertyName)
1475     Возвращает (T*)((Data + Parent).Data)
1479 Возвращает nullptr
```

<a id="sym-1379688"></a>

## FRepLayout::GetShadowStateValue

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1483 · function

```
const T * FRepLayout::GetShadowStateValue(FConstRepShadowDataBuffer Data,const FName PropertyName) const
```

AST · строки 1483–1494

```
1485 Перебор — for (const FRepParentCmd& Parent : Parents)
1487   Если (Parent.CachedPropertyName == PropertyName)
1489     Возвращает (const T*)((Data + Parent).Data)
1493 Возвращает nullptr
```

<a id="sym-1379689"></a>

## FRepLayout::GetFlags

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1496 · function

```
const ERepLayoutFlags FRepLayout::GetFlags() const
```

AST · строки 1496–1499

```
1498 Возвращает Flags
```

<a id="sym-1379690"></a>

## FRepLayout::IsEmpty

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1501 · function

```
const bool FRepLayout::IsEmpty() const
```

AST · строки 1501–1504

```
1503 Возвращает EnumHasAnyFlags(Flags, ERepLayoutFlags::NoReplicatedProperties) || (0 == Parents.Num())
```

<a id="sym-1379691"></a>

## FRepLayout::GetNumParents

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1506 · function

```
const int32 FRepLayout::GetNumParents() const
```

Возвращает результат Parents.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1506–1509

```
1508 Возвращает Parents.Num()
```

<a id="sym-1379692"></a>

## FRepLayout::GetParentProperty

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1511 · function

```
const FProperty * FRepLayout::GetParentProperty(int32 Index) const
```

AST · строки 1511–1514

```
1513 Возвращает Parents.IsValidIndex(Index) ? Parents[Index].Property : nullptr
```

<a id="sym-1379693"></a>

## FRepLayout::GetParentArrayIndex

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1516 · function

```
const int32 FRepLayout::GetParentArrayIndex(int32 Index) const
```

AST · строки 1516–1519

```
1518 Возвращает Parents.IsValidIndex(Index) ? Parents[Index].ArrayIndex : 0
```

<a id="sym-1379694"></a>

## FRepLayout::GetParentCondition

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1521 · function

```
const int32 FRepLayout::GetParentCondition(int32 Index) const
```

AST · строки 1521–1524

```
1523 Возвращает Parents.IsValidIndex(Index) ? Parents[Index].Condition : COND_None
```

<a id="sym-1379695"></a>

## FRepLayout::IsCustomDeltaProperty

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1526 · function

```
const bool FRepLayout::IsCustomDeltaProperty(int32 Index) const
```

AST · строки 1526–1529

```
1528 Возвращает Parents.IsValidIndex(Index) ? EnumHasAnyFlags(Parents[Index].Flags, ERepParentFlags::IsCustomDelta) : false
```

<a id="sym-1379696"></a>

## FRepLayout::IsPushModelProperty

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1532 · function

```
const bool FRepLayout::IsPushModelProperty(int32 Index) const
```

AST · строки 1532–1535

```
1534 Возвращает PushModelProperties.IsValidIndex(Index) ? PushModelProperties[Index] : false
```

<a id="sym-1379697"></a>

## FRepLayout::GetCustomDeltaIndexFromPropertyRepIndex

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1538 · prototype

```
const uint16 FRepLayout::GetCustomDeltaIndexFromPropertyRepIndex(const uint16 PropertyRepIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348932)

<a id="sym-1379698"></a>

## FRepLayout::CountBytes

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1540 · prototype

```
void FRepLayout::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348928)

<a id="sym-1379699"></a>

## FRepLayout::InitFromClass

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1544 · prototype

```
void FRepLayout::InitFromClass(UClass * InObjectClass,const UNetConnection * ServerConnection,const ECreateRepLayoutFlags Flags)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348888)

<a id="sym-1379700"></a>

## FRepLayout::InitFromStruct

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1546 · prototype

```
void FRepLayout::InitFromStruct(UStruct * InStruct,const UNetConnection * ServerConnection,const ECreateRepLayoutFlags Flags)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348895)

<a id="sym-1379701"></a>

## FRepLayout::InitFromFunction

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1548 · prototype

```
void FRepLayout::InitFromFunction(UFunction * InFunction,const UNetConnection * ServerConnection,const ECreateRepLayoutFlags Flags)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348893)

<a id="sym-1379702"></a>

## FRepLayout::CompareProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1560 · prototype

```
ERepLayoutResult FRepLayout::CompareProperties(FSendingRepState * RESTRICT RepState,FRepChangelistState * RESTRICT RepChangelistState,const FConstRepObjectDataBuffer Data,const FReplicationFlags & RepFlags,const bool bForceCompare) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348810)

Комментарий исходника

```
Compare Property Values currently stored in the Changelist State to the Property Values
in the passed in data, generating a new changelist if necessary.

@param RepState				RepState for the object.
@param RepChangelistState	The FRepChangelistState that contains the last cached values and changelists.
@param Data					The newest Property Data available.
@param RepFlags				Flags that will be used if the object is replicated.
@param bForceCompare			Compare the property even if the dirty flag is not set.
```

<a id="sym-1379703"></a>

## FRepLayout::SendProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1583 · prototype

```
void FRepLayout::SendProperties(FSendingRepState * RESTRICT RepState,FRepChangedPropertyTracker * ChangedTracker,const FConstRepObjectDataBuffer Data,UClass * ObjectClass,FNetBitWriter & Writer,TArray<uint16> & Changed,const FRepSerializationSharedInfo & SharedInfo,const ESerializePropertyType SerializePropertyType) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348831)

Комментарий исходника

```
Writes all changed property values from the input owner data to the given buffer.
This is used primarily by ReplicateProperties.

Note, the changelist is expected to have any conditional properties whose conditions
aren't met filtered out already. See FRepState::ConditionMap and FRepLayout::FilterChangeList

@param RepState			RepState for the object.
						This is expected to be valid.
@param ChangedTracker	Used to indicate
@param Data				Pointer to the object's memory.
@param ObjectClass		Class of the object.
@param Writer			Writer used to store / write out the replicated properties.
@param Changed			Aggregate list of property handles that need to be written.
@param SharedInfo		Shared Serialization state for properties.
```

<a id="sym-1379704"></a>

## FRepLayout::PruneChangeList

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1600 · prototype

```
void FRepLayout::PruneChangeList(const FConstRepObjectDataBuffer Data,const TArray<uint16> & Changed,TArray<uint16> & PrunedChanged) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348862)

Комментарий исходника

```
Clamps a changelist so that it conforms to the current size of either an array, or arrays within structs/arrays.

@param Data				Object memory.
@param Changed			The changelist to prune.
@param PrunedChanged		The resulting pruned changelist.
```

<a id="sym-1379705"></a>

## FRepLayout::MergeChangeList

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1605 · prototype

```
void FRepLayout::MergeChangeList(const FConstRepObjectDataBuffer Data,const TArray<uint16> & Dirty1,const TArray<uint16> & Dirty2,TArray<uint16> & MergedDirty) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348863)

<a id="sym-1379706"></a>

## FRepLayout::RebuildConditionalProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1611 · prototype

```
void FRepLayout::RebuildConditionalProperties(FSendingRepState * RepState,const FReplicationFlags RepFlags) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348911)

<a id="sym-1379707"></a>

## FRepLayout::UpdateChangelistHistory

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1615 · prototype

```
void FRepLayout::UpdateChangelistHistory(FSendingRepState * RepState,UClass * ObjectClass,const FConstRepObjectDataBuffer Data,UNetConnection * Connection,TArray<uint16> * OutMerged) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348815)

<a id="sym-1379708"></a>

## FRepLayout::SendProperties_BackwardsCompatible_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1622 · prototype

```
void FRepLayout::SendProperties_BackwardsCompatible_r(FSendingRepState * RESTRICT RepState,UPackageMapClient * PackageMapClient,FNetFieldExportGroup * NetFieldExportGroup,FRepChangedPropertyTracker * ChangedTracker,FNetBitWriter & Writer,const bool bDoChecksum,FRepHandleIterator & HandleIterator,const FConstRepObjectDataBuffer Source) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348835)

<a id="sym-1379709"></a>

## FRepLayout::SendAllProperties_BackwardsCompatible_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1632 · prototype

```
void FRepLayout::SendAllProperties_BackwardsCompatible_r(FSendingRepState * RESTRICT RepState,FNetBitWriter & Writer,const bool bDoChecksum,UPackageMapClient * PackageMapClient,FNetFieldExportGroup * NetFieldExportGroup,const int32 CmdStart,const int32 CmdEnd,const FConstRepObjectDataBuffer SourceData) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348836)

<a id="sym-1379710"></a>

## FRepLayout::SendProperties_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1642 · prototype

```
void FRepLayout::SendProperties_r(FSendingRepState * RESTRICT RepState,FNetBitWriter & Writer,const bool bDoChecksum,FRepHandleIterator & HandleIterator,const FConstRepObjectDataBuffer SourceData,const int32 ArrayDepth,const FRepSerializationSharedInfo * const RESTRICT SharedInfo,const ESerializePropertyType SerializePropertyType) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348829)

<a id="sym-1379711"></a>

## FRepLayout::BuildSharedSerialization

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1652 · prototype

```
void FRepLayout::BuildSharedSerialization(const FConstRepObjectDataBuffer Data,TArray<uint16> & Changed,const bool bWriteHandle,FRepSerializationSharedInfo & SharedInfo,UE::Net::FNetTokenStore * NetTokenStore=nullptr) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348900)

<a id="sym-1379712"></a>

## FRepLayout::BuildSharedSerialization_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1659 · prototype

```
void FRepLayout::BuildSharedSerialization_r(FRepHandleIterator & RepHandleIterator,const FConstRepObjectDataBuffer SourceData,const bool bWriteHandle,const bool bDoChecksum,const int32 ArrayDepth,FRepSerializationSharedInfo & SharedInfo) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348901)

<a id="sym-1379713"></a>

## FRepLayout::BuildSharedSerializationForRPC_DynamicArray_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1667 · prototype

```
void FRepLayout::BuildSharedSerializationForRPC_DynamicArray_r(const int32 CmdIndex,const FConstRepObjectDataBuffer Data,int32 ArrayDepth,FRepSerializationSharedInfo & SharedInfo)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348902)

<a id="sym-1379714"></a>

## FRepLayout::BuildSharedSerializationForRPC_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1673 · prototype

```
void FRepLayout::BuildSharedSerializationForRPC_r(const int32 CmdStart,const int32 CmdEnd,const FConstRepObjectDataBuffer Data,int32 ArrayIndex,int32 ArrayDepth,FRepSerializationSharedInfo & SharedInfo)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348903)

<a id="sym-1379715"></a>

## FRepLayout::CreateNetfieldExportGroup

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1681 · prototype

```
TSharedPtr<FNetFieldExportGroup> FRepLayout::CreateNetfieldExportGroup() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348833)

<a id="sym-1379716"></a>

## FRepLayout::FindCompatibleProperty

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1683 · prototype

```
int32 FRepLayout::FindCompatibleProperty(const int32 CmdStart,const int32 CmdEnd,const uint32 Checksum) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348845)

<a id="sym-1379717"></a>

## FRepLayout::ReceiveProperties_BackwardsCompatible_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1688 · prototype

```
bool FRepLayout::ReceiveProperties_BackwardsCompatible_r(FReceivingRepState * RESTRICT RepState,FNetFieldExportGroup * NetFieldExportGroup,FNetBitReader & Reader,const int32 CmdStart,const int32 CmdEnd,FRepShadowDataBuffer ShadowData,FRepObjectDataBuffer OldData,FRepObjectDataBuffer Data,FGuidReferencesMap * GuidReferencesMap,bool & bOutHasUnmapped,bool & bOutGuidsChanged,UObject * OwningObject) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348846)

<a id="sym-1379718"></a>

## FRepLayout::GatherGuidReferences_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1702 · prototype

```
void FRepLayout::GatherGuidReferences_r(const FGuidReferencesMap * GuidReferencesMap,TSet<FNetworkGUID> & OutReferencedGuids,int32 & OutTrackedGuidMemoryBytes) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348848)

<a id="sym-1379719"></a>

## FRepLayout::MoveMappedObjectToUnmapped_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1707 · prototype

```
bool FRepLayout::MoveMappedObjectToUnmapped_r(FGuidReferencesMap * GuidReferencesMap,const FNetworkGUID & GUID,const UObject * const OwningObject) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348850)

<a id="sym-1379720"></a>

## FRepLayout::UpdateUnmappedObjects_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1712 · prototype

```
void FRepLayout::UpdateUnmappedObjects_r(FReceivingRepState * RESTRICT RepState,FGuidReferencesMap * GuidReferencesMap,UObject * OriginalObject,UNetConnection * Connection,FRepShadowDataBuffer ShadowData,FRepObjectDataBuffer Data,const int32 MaxAbsOffset,bool & bCalledPreNetReceive,bool & bOutSomeObjectsWereMapped,bool & bOutHasMoreUnmapped) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348852)

<a id="sym-1379721"></a>

## FRepLayout::SanityCheckChangeList_DynamicArray_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1724 · prototype

```
void FRepLayout::SanityCheckChangeList_DynamicArray_r(const int32 CmdIndex,const FConstRepObjectDataBuffer Data,TArray<uint16> & Changed,int32 & ChangedIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348864)

<a id="sym-1379722"></a>

## FRepLayout::SanityCheckChangeList_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1730 · prototype

```
uint16 FRepLayout::SanityCheckChangeList_r(const int32 CmdStart,const int32 CmdEnd,const FConstRepObjectDataBuffer Data,TArray<uint16> & Changed,int32 & ChangedIndex,uint16 Handle) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348865)

<a id="sym-1379723"></a>

## FRepLayout::SanityCheckChangeList

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1738 · prototype

```
void FRepLayout::SanityCheckChangeList(const FConstRepObjectDataBuffer Data,TArray<uint16> & Changed) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348866)

<a id="sym-1379724"></a>

## FRepLayout::SerializeProperties_DynamicArray_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1740 · prototype

```
void FRepLayout::SerializeProperties_DynamicArray_r(FBitArchive & Ar,UPackageMap * Map,const int32 CmdIndex,FRepObjectDataBuffer Data,bool & bHasUnmapped,const int32 ArrayDepth,const FRepSerializationSharedInfo & SharedInfo,FNetTraceCollector * Collector,const UObject * OwningObject) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348896)

<a id="sym-1379725"></a>

## FRepLayout::SerializeProperties_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1751 · prototype

```
void FRepLayout::SerializeProperties_r(FBitArchive & Ar,UPackageMap * Map,const int32 CmdStart,const int32 CmdEnd,FRepObjectDataBuffer Data,bool & bHasUnmapped,const int32 ArrayIndex,const int32 ArrayDepth,const FRepSerializationSharedInfo & SharedInfo,FNetTraceCollector * Collector,const UObject * OwningObject) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348897)

<a id="sym-1379726"></a>

## FRepLayout::MergeChangeList_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1764 · prototype

```
void FRepLayout::MergeChangeList_r(FRepHandleIterator & RepHandleIterator1,FRepHandleIterator & RepHandleIterator2,const FConstRepObjectDataBuffer SourceData,TArray<uint16> & OutChanged) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348822)

<a id="sym-1379727"></a>

## FRepLayout::PruneChangeList_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1770 · prototype

```
void FRepLayout::PruneChangeList_r(FRepHandleIterator & RepHandleIterator,const FConstRepObjectDataBuffer SourceData,TArray<uint16> & OutChanged) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348823)

<a id="sym-1379728"></a>

## FRepLayout::FilterChangeList

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1783 · prototype

```
void FRepLayout::FilterChangeList(const TArray<uint16> & Changelist,const TBitArray<> & InactiveParentHandles,TArray<uint16> & OutInactiveProperties,TArray<uint16> & OutActiveProperties) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348824)

Комментарий исходника

```
Splits a given Changelist into an Inactive Change List and an Active Change List.

@param Changelist				The Changelist to filter.
@param InactiveParentHandles		The set of ParentCmd Indices that are not active.
@param OutInactiveProperties		The properties found to be inactive.
@param OutActiveProperties		The properties found to be active.
```

<a id="sym-1379729"></a>

## FRepLayout::FilterChangeListToActive

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1790 · prototype

```
void FRepLayout::FilterChangeListToActive(const TArray<uint16> & Changelist,const TBitArray<> & InactiveParentHandles,TArray<uint16> & OutActiveProperties) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348825)

Комментарий исходника

```
Same as FilterChangeList, but only populates an Active Change List.
```

<a id="sym-1379730"></a>

## FRepLayout::BuildChangeList_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1795 · prototype

```
void FRepLayout::BuildChangeList_r(const TArray<FHandleToCmdIndex> & HandleToCmdIndex,const int32 CmdStart,const int32 CmdEnd,const FConstRepObjectDataBuffer Data,const int32 HandleOffset,const bool bForceArraySends,TArray<uint16> & Changed) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348899)

<a id="sym-1379731"></a>

## FRepLayout::BuildHandleToCmdIndexTable_r

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1804 · prototype

```
void FRepLayout::BuildHandleToCmdIndexTable_r(const int32 CmdStart,const int32 CmdEnd,TArray<FHandleToCmdIndex> & HandleToCmdIndex)
```

[Разбор связанной реализации](symbols-1349.md#sym-1348909)

<a id="sym-1379732"></a>

## FRepLayout::UpdateChangelistMgr

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1809 · prototype

```
ERepLayoutResult FRepLayout::UpdateChangelistMgr(FSendingRepState * RESTRICT RepState,FReplicationChangelistMgr & InChangelistMgr,const UObject * InObject,const uint32 ReplicationFrame,const FReplicationFlags & RepFlags,const bool bForceCompare) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348799)

<a id="sym-1379733"></a>

## FRepLayout::InitRepStateStaticBuffer

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1817 · prototype

```
void FRepLayout::InitRepStateStaticBuffer(FRepStateStaticBuffer & ShadowData,const FConstRepObjectDataBuffer Source) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348916)

<a id="sym-1379734"></a>

## FRepLayout::ConstructProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1818 · prototype

```
void FRepLayout::ConstructProperties(FRepStateStaticBuffer & ShadowData) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348917)

<a id="sym-1379735"></a>

## FRepLayout::CopyProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1819 · prototype

```
void FRepLayout::CopyProperties(FRepStateStaticBuffer & ShadowData,const FConstRepObjectDataBuffer Source) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348918)

<a id="sym-1379736"></a>

## FRepLayout::DestructProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1820 · prototype

```
void FRepLayout::DestructProperties(FRepStateStaticBuffer & RepStateStaticBuffer) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348919)

<a id="sym-1379737"></a>

## FRepLayout::SendCustomDeltaProperty

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1827 · prototype

```
bool FRepLayout::SendCustomDeltaProperty(FNetDeltaSerializeInfo & Params,const uint16 CustomDeltaIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348854)

Комментарий исходника

```
@param CustomDeltaIndex	The index of the Custom Delta Property.
						This is not the same as FProperty::RepIndex!
						@see FLifetimeCustomDeltaState.
```

<a id="sym-1379738"></a>

## FRepLayout::ReceiveCustomDeltaProperty

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1841 · prototype

```
bool FRepLayout::ReceiveCustomDeltaProperty(FReceivingRepState * RESTRICT ReceivingRepState,FNetDeltaSerializeInfo & Params,FStructProperty * Property) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348855)

Комментарий исходника

```
Attempts to receive the custom delta property.



@param Params			Params that we'll use to receive.
						The PackageMap member must be non null.
						The Object member must be non null.
						The Reader member must be non null.
@param Property			The Property that we're trying to received.
						This is expected to be a valid Replicated property that is a CustomDelta type.
```

<a id="sym-1379739"></a>

## FRepLayout::DeltaSerializeFastArrayProperty

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1846 · prototype

```
ERepLayoutResult FRepLayout::DeltaSerializeFastArrayProperty(struct FFastArrayDeltaSerializeParams & Params,FReplicationChangelistMgr * ChangelistMgr) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348924)

<a id="sym-1379740"></a>

## FRepLayout::GatherGuidReferencesForFastArray

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1848 · prototype

```
void FRepLayout::GatherGuidReferencesForFastArray(struct FFastArrayDeltaSerializeParams & Params) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348925)

<a id="sym-1379741"></a>

## FRepLayout::MoveMappedObjectToUnmappedForFastArray

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1850 · prototype

```
bool FRepLayout::MoveMappedObjectToUnmappedForFastArray(struct FFastArrayDeltaSerializeParams & Params) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348926)

<a id="sym-1379742"></a>

## FRepLayout::UpdateUnmappedGuidsForFastArray

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1852 · prototype

```
void FRepLayout::UpdateUnmappedGuidsForFastArray(struct FFastArrayDeltaSerializeParams & Params) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348927)

<a id="sym-1379743"></a>

## FRepLayout::PreSendCustomDeltaProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1854 · prototype

```
void FRepLayout::PreSendCustomDeltaProperties(UObject * Object,UNetConnection * Connection,FReplicationChangelistMgr & ChangelistMgr,uint32 ReplicationFrame,TArray<TSharedPtr<INetDeltaBaseState>> & CustomDeltaStates) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348922)

<a id="sym-1379744"></a>

## FRepLayout::PostSendCustomDeltaProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1861 · prototype

```
void FRepLayout::PostSendCustomDeltaProperties(UObject * Object,UNetConnection * Connection,FReplicationChangelistMgr & ChangelistMgr,TArray<TSharedPtr<INetDeltaBaseState>> & CustomDeltaStates) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348923)

<a id="sym-1379745"></a>

## FRepLayout::GetNumLifetimeCustomDeltaProperties

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1867 · prototype

```
const uint16 FRepLayout::GetNumLifetimeCustomDeltaProperties() const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348929)

<a id="sym-1379746"></a>

## FRepLayout::GetLifetimeCustomDeltaPropertyRepIndex

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1869 · prototype

```
const uint16 FRepLayout::GetLifetimeCustomDeltaPropertyRepIndex(const uint16 RepIndCustomDeltaPropertyIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348930)

<a id="sym-1379747"></a>

## FRepLayout::GetLifetimeCustomDeltaProperty

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1871 · prototype

```
FProperty * FRepLayout::GetLifetimeCustomDeltaProperty(const uint16 CustomDeltaPropertyIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348931)

<a id="sym-1379748"></a>

## FRepLayout::GetLifetimeCustomDeltaPropertyCondition

Source/Runtime/Engine/Public/Net/RepLayout.h, строка 1873 · prototype

```
const ELifetimeCondition FRepLayout::GetLifetimeCustomDeltaPropertyCondition(const uint16 RepIndCustomDeltaPropertyIndex) const
```

[Разбор связанной реализации](symbols-1349.md#sym-1348933)

<a id="sym-1379749"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 17 · prototype

```
DECLARE_DELEGATE_TwoParams(FPreStartNextPlaylistReplay,const struct FReplayPlaylistTracker &,struct FReplayPlaylistUpdatedOptions &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FPreStartNextPlaylistReplay,const struct FReplayPlaylistTracker &,struct FReplayPlaylistUpdatedOptions &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1379750"></a>

## FReplayPlaylistTracker::~FReplayPlaylistTracker

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 54 · function

```
FReplayPlaylistTracker::~FReplayPlaylistTracker()
```

AST · строки 54–59

```
57 Записывает в bIsStartingReplay значение false
58 Вызывает Reset()
```

<a id="sym-1379751"></a>

## FReplayPlaylistTracker::IsOnLastReplay

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 62 · function

```
const int32 FReplayPlaylistTracker::IsOnLastReplay() const
```

AST · строки 62–65

```
64 Возвращает GetCurrentReplay() == GetNumReplays()
```

<a id="sym-1379752"></a>

## FReplayPlaylistTracker::GetNumReplays

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 68 · function

```
const int32 FReplayPlaylistTracker::GetNumReplays() const
```

Возвращает результат Playlist.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает Playlist.Num()
```

<a id="sym-1379753"></a>

## FReplayPlaylistTracker::GetCurrentReplay

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 74 · function

```
const int32 FReplayPlaylistTracker::GetCurrentReplay() const
```

AST · строки 74–77

```
76 Возвращает CurrentReplay
```

<a id="sym-1379754"></a>

## FReplayPlaylistTracker::GetPlaylist

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 80 · function

```
const TArrayView<const FString> FReplayPlaylistTracker::GetPlaylist() const
```

AST · строки 80–83

```
82 Возвращает Playlist
```

<a id="sym-1379755"></a>

## FReplayPlaylistTracker::GetAdditionalOptions

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 86 · function

```
const TArrayView<const FString> FReplayPlaylistTracker::GetAdditionalOptions() const
```

AST · строки 86–89

```
88 Возвращает AdditionalOptions
```

<a id="sym-1379756"></a>

## FReplayPlaylistTracker::GetWorldOverride

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 92 · function

```
class:UWorld * FReplayPlaylistTracker::GetWorldOverride() const
```

Возвращает результат WorldOverride.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает WorldOverride.Get()
```

<a id="sym-1379757"></a>

## FReplayPlaylistTracker::GetGameInstance

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 98 · function

```
class:UGameInstance * FReplayPlaylistTracker::GetGameInstance() const
```

Возвращает результат GameInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает GameInstance.Get()
```

<a id="sym-1379758"></a>

## FReplayPlaylistTracker::FReplayPlaylistTracker

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 105 · prototype

```
FReplayPlaylistTracker::FReplayPlaylistTracker(const FReplayPlaylistParams & Params,class UGameInstance * InGameInstance)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339953)

<a id="sym-1379759"></a>

## FReplayPlaylistTracker::Reset

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 107 · prototype

```
void FReplayPlaylistTracker::Reset()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339954)

<a id="sym-1379760"></a>

## FReplayPlaylistTracker::Start

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 109 · prototype

```
bool FReplayPlaylistTracker::Start()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339955)

<a id="sym-1379761"></a>

## FReplayPlaylistTracker::Restart

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 111 · prototype

```
bool FReplayPlaylistTracker::Restart()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339956)

<a id="sym-1379762"></a>

## FReplayPlaylistTracker::Quit

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 113 · prototype

```
void FReplayPlaylistTracker::Quit()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339959)

<a id="sym-1379763"></a>

## FReplayPlaylistTracker::PlayNextReplay

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 115 · prototype

```
void FReplayPlaylistTracker::PlayNextReplay()
```

[Разбор связанной реализации](symbols-1340.md#sym-1339961)

<a id="sym-1379764"></a>

## FReplayPlaylistTracker::OnDemoPlaybackFailed

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 118 · prototype

```
void FReplayPlaylistTracker::OnDemoPlaybackFailed(UWorld * InWorld,const UE::Net::TNetResult<EReplayResult> & Result)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339957)

Комментарий исходника

```
Called if an error occurs *after* the replay was requested to start (successfully), but before the replay actually starts.
```

<a id="sym-1379765"></a>

## FReplayPlaylistTracker::OnDemoStopped

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 121 · prototype

```
void FReplayPlaylistTracker::OnDemoStopped(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339958)

Комментарий исходника

```
Called when the DemoNetDriver hits a Hard Stop, like an error or a user requesting a stop.
```

<a id="sym-1379766"></a>

## FReplayPlaylistTracker::OnDemoPlaybackFinished

Source/Runtime/Engine/Public/Net/ReplayPlaylistTracker.h, строка 124 · prototype

```
void FReplayPlaylistTracker::OnDemoPlaybackFinished(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339960)

Комментарий исходника

```
Called when a replay has reached its end.
```

<a id="sym-1379767"></a>

## DECLARE_NETRESULT_ENUM

Source/Runtime/Engine/Public/Net/ReplayResult.h, строка 25 · prototype

```
DECLARE_NETRESULT_ENUM(EReplayResult)
```

[Одноимённые определения макроса](macros.md#macro-344)

<a id="sym-1379768"></a>

## LexToString

Source/Runtime/Engine/Public/Net/ReplayResult.h, строка 27 · prototype

```
const TCHAR * LexToString(EReplayResult Result)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339962)

<a id="sym-1379769"></a>

## UNetworkSubsystem::GetNetConditionGroupManager

Source/Runtime/Engine/Public/Net/Subsystems/NetworkSubsystem.h, строка 18 · function

```
UE::Net::FNetConditionGroupManager & UNetworkSubsystem::GetNetConditionGroupManager()
```

Границы Ctags · строки 18–18

```
18 Возвращает GroupsManager
```

<a id="sym-1379770"></a>

## UNetworkSubsystem::GetNetConditionGroupManager

Source/Runtime/Engine/Public/Net/Subsystems/NetworkSubsystem.h, строка 21 · function

```
const UE::Net::FNetConditionGroupManager & UNetworkSubsystem::GetNetConditionGroupManager() const
```

Границы Ctags · строки 21–21

```
21 Возвращает GroupsManager
```

<a id="sym-1379771"></a>

## UNetworkSubsystem::DoesSupportWorldType

Source/Runtime/Engine/Public/Net/Subsystems/NetworkSubsystem.h, строка 26 · function

```
bool UNetworkSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-1379772"></a>

## UNetworkSubsystem::Serialize

Source/Runtime/Engine/Public/Net/Subsystems/NetworkSubsystem.h, строка 30 · prototype

```
void UNetworkSubsystem::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339964)

<a id="sym-1379773"></a>

## FNetworkTrafficAnalyzer::FNetworkTrafficAnalyzer

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 40 · prototype

```
FNetworkTrafficAnalyzer::FNetworkTrafficAnalyzer(FNetworkCongestionControl * InTrafficControlModule)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339973)

<a id="sym-1379774"></a>

## FNetworkTrafficAnalyzer::OnAck

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 42 · prototype

```
void FNetworkTrafficAnalyzer::OnAck(const FAckSample & AckSample)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339975)

<a id="sym-1379775"></a>

## FNetworkTrafficAnalyzer::OnSend

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 43 · prototype

```
void FNetworkTrafficAnalyzer::OnSend(const FSeqSample & SeqSample)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339974)

<a id="sym-1379776"></a>

## FNetworkTrafficAnalyzer::GetLatestRTT

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 45 · function

```
double FNetworkTrafficAnalyzer::GetLatestRTT() const
```

AST · строки 45–45

```
45 Возвращает LatestRTT
```

<a id="sym-1379777"></a>

## FNetworkTrafficAnalyzer::GetBytesInFlight

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 46 · function

```
uint32 FNetworkTrafficAnalyzer::GetBytesInFlight() const
```

AST · строки 46–46

```
46 Возвращает BytesInFlight
```

<a id="sym-1379778"></a>

## FNetworkTrafficAnalyzer::GetPacketsInFlight

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 47 · function

```
uint32 FNetworkTrafficAnalyzer::GetPacketsInFlight() const
```

AST · строки 47–47

```
47 Возвращает (uint32)OutPacketRecords.Count()
```

<a id="sym-1379779"></a>

## FNetworkCongestionControl::FNetworkCongestionControl

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 81 · prototype

```
FNetworkCongestionControl::FNetworkCongestionControl(double ConfiguredNetSpeed,uint32 MaxPackets)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339966)

<a id="sym-1379780"></a>

## FNetworkCongestionControl::OnAck

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 83 · prototype

```
void FNetworkCongestionControl::OnAck(const FAckSample & AckSample)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339969)

<a id="sym-1379781"></a>

## FNetworkCongestionControl::IsReadyToSend

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 84 · prototype

```
bool FNetworkCongestionControl::IsReadyToSend(double Timestamp) const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339970)

<a id="sym-1379782"></a>

## FNetworkCongestionControl::OnSend

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 85 · prototype

```
void FNetworkCongestionControl::OnSend(const FSeqSample & SeqSample)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339971)

<a id="sym-1379783"></a>

## FNetworkCongestionControl::UpdateMinRTT

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 95 · prototype

```
void FNetworkCongestionControl::UpdateMinRTT(double Timestamp)
```

[Разбор связанной реализации](symbols-1340.md#sym-1339967)

<a id="sym-1379784"></a>

## FNetworkCongestionControl::GetMinRTT

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 96 · prototype

```
double FNetworkCongestionControl::GetMinRTT() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339968)

<a id="sym-1379785"></a>

## FNetworkCongestionControl::GetCongestionWindow

Source/Runtime/Engine/Public/Net/TrafficControl.h, строка 97 · prototype

```
double FNetworkCongestionControl::GetCongestionWindow() const
```

[Разбор связанной реализации](symbols-1340.md#sym-1339972)

<a id="sym-1379786"></a>

## BestSignedDifference

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 36 · function

```
int32 BestSignedDifference(int32 Value,int32 Reference,int32 Max)
```

AST · строки 36–39

```
38 Возвращает ((Value-Reference+Max/2) & (Max-1)) - Max/2
```

<a id="sym-1379787"></a>

## MakeRelative

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 40 · function

```
int32 MakeRelative(int32 Value,int32 Reference,int32 Max)
```

AST · строки 40–43

```
42 Возвращает Reference + BestSignedDifference(Value,Reference,Max)
```

<a id="sym-1379788"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 46 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPreActorDestroyReplayScrub,AActor *)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreActorDestroyReplayScrub,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379789"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 49 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FPreReplayScrub,UWorld *)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreReplayScrub,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379790"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 52 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FReplayScrubTeardown,UWorld *)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FReplayScrubTeardown,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379791"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 54 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnWriteGameSpecificDemoHeader,TArray<FString> &)
```

Явное объявление · строки 54–54

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWriteGameSpecificDemoHeader,TArray<FString> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379792"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 55 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnProcessGameSpecificDemoHeader,const TArray<FString> &,FString &)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProcessGameSpecificDemoHeader,const TArray<FString> &,FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1379793"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 58 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnWriteGameSpecificFrameData,UWorld *,float,FDemoFrameDataMap &)
```

Явное объявление · строки 58–58

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnWriteGameSpecificFrameData,UWorld *,float,FDemoFrameDataMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1379794"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 59 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnProcessGameSpecificFrameData,UWorld *,float,const FDemoFrameDataMap &)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnProcessGameSpecificFrameData,UWorld *,float,const FDemoFrameDataMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1379795"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 62 · prototype

```
DECLARE_DELEGATE_OneParam(FGetOverridableVersionDataForDemoHeaderReadDelegate,FOverridableReplayVersionData &)
```

Явное объявление · строки 62–62

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetOverridableVersionDataForDemoHeaderReadDelegate,FOverridableReplayVersionData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379796"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 63 · prototype

```
DECLARE_DELEGATE_OneParam(FGetOverridableVersionDataForDemoHeaderWriteDelegate,FOverridableReplayVersionData &)
```

Явное объявление · строки 63–63

```
Объявляет одноадресный делегат. Аргументы объявления — (FGetOverridableVersionDataForDemoHeaderWriteDelegate,FOverridableReplayVersionData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379797"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 65 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnReplayStartedDelegate,UWorld *)
```

Явное объявление · строки 65–65

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReplayStartedDelegate,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379798"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 69 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS DECLARE_MULTICAST_DELEGATE_TwoParams(FOnReplayStartFailureDelegate,UWorld *,EDemoPlayFailure::Type)
```

Явное объявление · строки 69–69

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReplayStartFailureDelegate,UWorld *,EDemoPlayFailure::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1379799"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 72 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS DECLARE_MULTICAST_DELEGATE_TwoParams(FOnReplayPlaybackFailureDelegate,UWorld *,const UE::Net::TNetResult<EReplayResult> &)
```

Явное объявление · строки 72–72

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReplayPlaybackFailureDelegate,UWorld *,const UE::Net::TNetResult<EReplayResult> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1379800"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 74 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnReplayScrubCompleteDelegate,UWorld *)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReplayScrubCompleteDelegate,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379801"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 75 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnReplayPlaybackCompleteDelegate,UWorld *)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReplayPlaybackCompleteDelegate,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379802"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 76 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnReplayRecordingStartAttemptDelegate,UWorld *)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReplayRecordingStartAttemptDelegate,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379803"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 77 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnReplayRecordingCompleteDelegate,UWorld *)
```

Явное объявление · строки 77–77

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReplayRecordingCompleteDelegate,UWorld *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1379804"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 78 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPauseChannelsChangedDelegate,UWorld *,bool)
```

Явное объявление · строки 78–78

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPauseChannelsChangedDelegate,UWorld *,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1379805"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 79 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnReplayIDChangedDelegate,UWorld *,const FString &)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnReplayIDChangedDelegate,UWorld *,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1379806"></a>

## NetworkingPrivate::FRepPropertyDescriptor::FRepPropertyDescriptor

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 158 · function

```
NetworkingPrivate::FRepPropertyDescriptor::FRepPropertyDescriptor(const FProperty * Property)
```

AST · строки 158–163

```
159 Инициализирует — : PropertyName(TEXT("")) , RepIndex(Property->RepIndex) , ArrayDim(Property->ArrayDim)
162 Пустое тело функции.
```

<a id="sym-1379807"></a>

## NetworkingPrivate::FRepPropertyDescriptor::FRepPropertyDescriptor

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 165 · function

```
NetworkingPrivate::FRepPropertyDescriptor::FRepPropertyDescriptor(const TCHAR * InPropertyName,const int32 InRepIndex,const int32 InArrayDim)
```

AST · строки 165–170

```
166 Инициализирует — : PropertyName(InPropertyName) , RepIndex(InRepIndex) , ArrayDim(InArrayDim)
169 Пустое тело функции.
```

<a id="sym-1379808"></a>

## NetworkingPrivate::FRepPropertyDescriptor::UE_NONCOPYABLE

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 177 · prototype

```
NetworkingPrivate::FRepPropertyDescriptor::UE_NONCOPYABLE(FRepPropertyDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1379809"></a>

## NetworkingPrivate::FRepPropertyDescriptor::operator new

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 179 · prototype

```
void * NetworkingPrivate::FRepPropertyDescriptor::operator new(size_t)
```

Явное объявление · строки 179–179

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379810"></a>

## NetworkingPrivate::FRepPropertyDescriptor::operator new[]

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 180 · prototype

```
void * NetworkingPrivate::FRepPropertyDescriptor::operator new[](size_t)
```

Явное объявление · строки 180–180

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379811"></a>

## NetworkingPrivate::FRepPropertyDescriptor::operator delete

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 181 · prototype

```
void NetworkingPrivate::FRepPropertyDescriptor::operator delete(void *)
```

Явное объявление · строки 181–181

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379812"></a>

## NetworkingPrivate::FRepPropertyDescriptor::operator delete[]

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 182 · prototype

```
void NetworkingPrivate::FRepPropertyDescriptor::operator delete[](void *)
```

Явное объявление · строки 182–182

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379813"></a>

## NetworkingPrivate::FRepClassDescriptor::FRepClassDescriptor

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 187 · function

```
NetworkingPrivate::FRepClassDescriptor::FRepClassDescriptor(const TCHAR * InClassName,const int32 InStartRepIndex,const int32 InEndRepIndex)
```

AST · строки 187–192

```
188 Инициализирует — : ClassName(InClassName) , StartRepIndex(InStartRepIndex) , EndRepIndex(InEndRepIndex)
191 Пустое тело функции.
```

<a id="sym-1379814"></a>

## NetworkingPrivate::FRepClassDescriptor::UE_NONCOPYABLE

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 200 · prototype

```
NetworkingPrivate::FRepClassDescriptor::UE_NONCOPYABLE(FRepClassDescriptor)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1379815"></a>

## NetworkingPrivate::FRepClassDescriptor::operator new

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 202 · prototype

```
void * NetworkingPrivate::FRepClassDescriptor::operator new(size_t)
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379816"></a>

## NetworkingPrivate::FRepClassDescriptor::operator new[]

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 203 · prototype

```
void * NetworkingPrivate::FRepClassDescriptor::operator new[](size_t)
```

Явное объявление · строки 203–203

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379817"></a>

## NetworkingPrivate::FRepClassDescriptor::operator delete

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 204 · prototype

```
void NetworkingPrivate::FRepClassDescriptor::operator delete(void *)
```

Явное объявление · строки 204–204

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379818"></a>

## NetworkingPrivate::FRepClassDescriptor::operator delete[]

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 205 · prototype

```
void NetworkingPrivate::FRepClassDescriptor::operator delete[](void *)
```

Явное объявление · строки 205–205

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1379819"></a>

## ValidateReplicatedClassInheritance

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 213 · function

```
bool ValidateReplicatedClassInheritance()
```

AST · строки 213–216

```
215 Возвращает std::is_base_of_v<BaseClass, DerivedClass>
```

<a id="sym-1379820"></a>

## GetReplicatedProperty

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 219 · function

```
FProperty * GetReplicatedProperty(const UClass * CallingClass,const UClass * PropClass,const FName & PropName)
```

AST · строки 219–229

```
221 Объявляет — FProperty* TheProperty = FindFieldChecked<FProperty>(PropClass, PropName);
222 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
223   Если (!(TheProperty->PropertyFlags & CPF_Net))
225     Вызывает UE_LOGF(LogNet, Fatal,"Attempt to replicate property '%ls' that was not tagged to replicate! Please use 'Replicated' or 'ReplicatedUsing' keyword in the UPROPERTY() declaration.", *TheProperty->GetFullName())
228 Возвращает TheProperty
```

<a id="sym-1379821"></a>

## RegisterReplicatedLifetimeProperty

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 360 · prototype

```
void RegisterReplicatedLifetimeProperty(const FProperty * ReplicatedProperty,TArray<FLifetimeProperty> & OutLifetimeProps,const FDoRepLifetimeParams & Params)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359287)

<a id="sym-1379822"></a>

## RegisterReplicatedLifetimeProperty

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 365 · prototype

```
void RegisterReplicatedLifetimeProperty(const NetworkingPrivate::FRepPropertyDescriptor & PropertyDescriptor,TArray<FLifetimeProperty> & OutLifetimeProps,const FDoRepLifetimeParams & Params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1379823"></a>

## CGetFastArrayCreateReplicationFragmentFuncable::Requires

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 376 · prototype

```
decltype(FastArray->GetFastArrayCreateReplicationFragmentFunction ()) CGetFastArrayCreateReplicationFragmentFuncable::Requires(T * FastArray)
```

Реализация для этой записи пока не установлена.

<a id="sym-1379824"></a>

## FixupParams

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 380 · function

```
TEnableIf<TModels_V<CGetFastArrayCreateReplicationFragmentFuncable,T>,const FDoRepLifetimeParams>::Type FixupParams(const FDoRepLifetimeParams & Params)
```

AST · строки 380–391

```
383 Если (Params.CreateAndRegisterReplicationFragmentFunction)
385   Возвращает Params
388 Объявляет — FDoRepLifetimeParams NewParams(Params);
389 Записывает в NewParams.CreateAndRegisterReplicationFragmentFunction значение T::GetFastArrayCreateReplicationFragmentFunction()
390 Возвращает NewParams
```

<a id="sym-1379825"></a>

## FixupParams

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 394 · function

```
TEnableIf<!TModels_V<CGetFastArrayCreateReplicationFragmentFuncable,T>,const FDoRepLifetimeParams &>::Type FixupParams(const FDoRepLifetimeParams & Params)
```

AST · строки 394–397

```
396 Возвращает Params
```

<a id="sym-1379826"></a>

## DisableReplicatedLifetimeProperty

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 444 · prototype

```
void DisableReplicatedLifetimeProperty(const UClass * ThisClass,const UClass * PropertyClass,FName PropertyName,TArray<FLifetimeProperty> & OutLifetimeProps)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359292)

<a id="sym-1379827"></a>

## DisableAllReplicatedPropertiesOfClass

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 445 · prototype

```
void DisableAllReplicatedPropertiesOfClass(const UClass * ThisClass,const UClass * ClassToDisable,EFieldIteratorFlags::SuperClassFlags SuperClassBehavior,TArray<FLifetimeProperty> & OutLifetimeProps)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359301)

<a id="sym-1379828"></a>

## DisableReplicatedLifetimeProperty

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 447 · prototype

```
void DisableReplicatedLifetimeProperty(const NetworkingPrivate::FRepPropertyDescriptor & PropertyDescriptor,TArray<FLifetimeProperty> & OutLifetimeProps)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359291)

<a id="sym-1379829"></a>

## DisableAllReplicatedPropertiesOfClass

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 448 · prototype

```
void DisableAllReplicatedPropertiesOfClass(const NetworkingPrivate::FRepClassDescriptor & ClassDescriptor,EFieldIteratorFlags::SuperClassFlags SuperClassBehavior,TArray<FLifetimeProperty> & OutLifetimeProps)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359299)

<a id="sym-1379830"></a>

## ResetReplicatedLifetimeProperty

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 488 · prototype

```
void ResetReplicatedLifetimeProperty(const UClass * ThisClass,const UClass * PropertyClass,FName PropertyName,ELifetimeCondition LifetimeCondition,TArray<FLifetimeProperty> & OutLifetimeProps)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359295)

<a id="sym-1379831"></a>

## ResetReplicatedLifetimeProperty

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 495 · prototype

```
void ResetReplicatedLifetimeProperty(const NetworkingPrivate::FRepPropertyDescriptor & PropertyDescriptor,ELifetimeCondition LifetimeCondition,TArray<FLifetimeProperty> & OutLifetimeProps)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359293)

<a id="sym-1379832"></a>

## ResetReplicatedLifetimeProperty

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 500 · prototype

```
void ResetReplicatedLifetimeProperty(const UClass * ThisClass,const UClass * PropertyClass,FName PropertyName,const FDoRepLifetimeParams & Params,TArray<FLifetimeProperty> & OutLifetimeProps)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359296)

<a id="sym-1379833"></a>

## ResetReplicatedLifetimeProperty

Source/Runtime/Engine/Public/Net/UnrealNetwork.h, строка 507 · prototype

```
void ResetReplicatedLifetimeProperty(const NetworkingPrivate::FRepPropertyDescriptor & PropertyDescriptor,const FDoRepLifetimeParams & Params,TArray<FLifetimeProperty> & OutLifetimeProps)
```

[Разбор связанной реализации](symbols-1360.md#sym-1359297)

<a id="sym-1379834"></a>

## TSequenceHistory::TSequenceHistory

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 28 · prototype

```
TSequenceHistory::TSequenceHistory()
```

[Разбор связанной реализации](symbols-1380.md#sym-1379845)

<a id="sym-1379835"></a>

## TSequenceHistory::TSequenceHistory

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 31 · prototype

```
TSequenceHistory::TSequenceHistory(WordT Value,SIZE_T Count=1)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379846)

<a id="sym-1379836"></a>

## TSequenceHistory::Data

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 32 · function

```
WordT * TSequenceHistory::Data()
```

AST · строки 32–32

```
32 Возвращает &Storage[0]
```

<a id="sym-1379837"></a>

## TSequenceHistory::Data

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 33 · function

```
const WordT * TSequenceHistory::Data() const
```

AST · строки 33–33

```
33 Возвращает &Storage[0]
```

<a id="sym-1379838"></a>

## TSequenceHistory::Reset

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 37 · prototype

```
void TSequenceHistory::Reset()
```

[Разбор связанной реализации](symbols-1380.md#sym-1379847)

Комментарий исходника

```
Reset
```

<a id="sym-1379839"></a>

## TSequenceHistory::AddDeliveryStatus

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 40 · prototype

```
void TSequenceHistory::AddDeliveryStatus(bool Delivered)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379848)

Комментарий исходника

```
Store delivery status, oldest will be dropped
```

<a id="sym-1379840"></a>

## TSequenceHistory::IsDelivered

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 43 · prototype

```
bool TSequenceHistory::IsDelivered(SIZE_T Index) const
```

[Разбор связанной реализации](symbols-1380.md#sym-1379849)

Комментарий исходника

```
Query the status of a specific index, index 0 is last stored status
```

<a id="sym-1379841"></a>

## TSequenceHistory::operator ==

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 45 · function

```
bool TSequenceHistory::operator ==(const TSequenceHistory & Other) const
```

AST · строки 45–45

```
45 Возвращает FMemory::Memcmp(Storage, Other.Storage, WordCount * sizeof (WordT)) == 0
```

<a id="sym-1379842"></a>

## TSequenceHistory::operator !=

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 47 · function

```
bool TSequenceHistory::operator !=(const TSequenceHistory & Other) const
```

AST · строки 47–47

```
47 Возвращает FMemory::Memcmp(Storage, Other.Storage, WordCount * sizeof (WordT)) != 0
```

<a id="sym-1379843"></a>

## TSequenceHistory::Write

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 50 · prototype

```
void TSequenceHistory::Write(FBitWriter & Writer,SIZE_T NumWords) const
```

[Разбор связанной реализации](symbols-1380.md#sym-1379850)

Комментарий исходника

```
Write history to BitStream
```

<a id="sym-1379844"></a>

## TSequenceHistory::Read

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 53 · prototype

```
void TSequenceHistory::Read(FBitReader & Reader,SIZE_T NumWords)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379851)

Комментарий исходника

```
Read history from BitStream
```

<a id="sym-1379845"></a>

## TSequenceHistory::TSequenceHistory

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 72 · function

```
TSequenceHistory::TSequenceHistory()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает Reset()
```

<a id="sym-1379846"></a>

## TSequenceHistory::TSequenceHistory

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 79 · function

```
TSequenceHistory::TSequenceHistory(WordT Value,SIZE_T Count)
```

AST · строки 79–86

```
81 Вызывает Reset()
82 Цикл — for (SIZE_T CurrentWordIt = 0; CurrentWordIt < Count; ++CurrentWordIt)
84   Записывает в Storage[CurrentWordIt] значение Value
```

<a id="sym-1379847"></a>

## TSequenceHistory::Reset

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 90 · function

```
void TSequenceHistory::Reset()
```

AST · строки 90–93

```
92 Вызывает FPlatformMemory::Memset(&Storage[0], 0, WordCount * sizeof(WordT))
```

<a id="sym-1379848"></a>

## TSequenceHistory::AddDeliveryStatus

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 96 · function

```
void TSequenceHistory::AddDeliveryStatus(bool Delivered)
```

AST · строки 96–109

```
98 Объявляет — WordT Carry = Delivered ? 1u : 0u;
99 Объявляет — const WordT ValueMask = 1u << (BitsPerWord - 1);
101 Цикл — for (SIZE_T CurrentWordIt = 0; CurrentWordIt < WordCount; ++CurrentWordIt)
103   Объявляет — const WordT OldValue = Carry;
106   Записывает в Carry значение (Storage[CurrentWordIt] & ValueMask) >> (BitsPerWord - 1)
107   Записывает в Storage[CurrentWordIt] значение (Storage[CurrentWordIt] << 1u) | OldValue
```

<a id="sym-1379849"></a>

## TSequenceHistory::IsDelivered

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 112 · function

```
bool TSequenceHistory::IsDelivered(SIZE_T Index) const
```

AST · строки 112–120

```
114 Вызывает check(Index < Size)
116 Объявляет — const SIZE_T WordIndex = Index / BitsPerWord;
117 Объявляет — const WordT WordMask = (WordT(1) << (Index & (BitsPerWord - 1)));
119 Возвращает (Storage[WordIndex] & WordMask) != 0u
```

<a id="sym-1379850"></a>

## TSequenceHistory::Write

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 123 · function

```
void TSequenceHistory::Write(FBitWriter & Writer,SIZE_T NumWords) const
```

AST · строки 123–131

```
125 Записывает в NumWords значение FPlatformMath::Min(NumWords, WordCount)
126 Цикл — for (SIZE_T CurrentWordIt = 0; CurrentWordIt < NumWords; ++CurrentWordIt)
128   Объявляет — WordT temp = Storage[CurrentWordIt];
129   Операция — Writer << temp
```

<a id="sym-1379851"></a>

## TSequenceHistory::Read

Source/Runtime/Engine/Public/Net/Util/SequenceHistory.h, строка 134 · function

```
void TSequenceHistory::Read(FBitReader & Reader,SIZE_T NumWords)
```

AST · строки 134–141

```
136 Записывает в NumWords значение FPlatformMath::Min(NumWords, WordCount)
137 Цикл — for (SIZE_T CurrentWordIt = 0; CurrentWordIt < NumWords; ++CurrentWordIt)
139   Операция — Reader << Storage[CurrentWordIt]
```

<a id="sym-1379852"></a>

## TSequenceNumber::TSequenceNumber

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 28 · function

```
TSequenceNumber::TSequenceNumber()
```

AST · строки 28–28

```
28 Инициализирует — : Value(0u)
28 Пустое тело функции.
```

<a id="sym-1379853"></a>

## TSequenceNumber::TSequenceNumber

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 31 · function

```
TSequenceNumber::TSequenceNumber(SequenceT ValueIn)
```

AST · строки 31–31

```
31 Инициализирует — : Value(ValueIn & SeqNumberMask)
31 Пустое тело функции.
```

<a id="sym-1379854"></a>

## TSequenceNumber::Get

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 34 · function

```
SequenceT TSequenceNumber::Get() const
```

AST · строки 34–34

```
34 Возвращает Value
```

<a id="sym-1379855"></a>

## TSequenceNumber::Diff

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 37 · prototype

```
DifferenceT TSequenceNumber::Diff(TSequenceNumber A,TSequenceNumber B)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379869)

Комментарий исходника

```
Diff between sequence numbers (A - B) only valid if (A - B) < SeqNumberHalf
```

<a id="sym-1379856"></a>

## TSequenceNumber::operator >

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 40 · function

```
bool TSequenceNumber::operator >(const TSequenceNumber & Other) const
```

AST · строки 40–40

```
40 Возвращает (Value != Other.Value) && (((Value - Other.Value) & SeqNumberMask) < SeqNumberHalf)
```

<a id="sym-1379857"></a>

## TSequenceNumber::operator >=

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 43 · function

```
bool TSequenceNumber::operator >=(const TSequenceNumber & Other) const
```

AST · строки 43–43

```
43 Возвращает ((Value - Other.Value) & SeqNumberMask) < SeqNumberHalf
```

<a id="sym-1379858"></a>

## TSequenceNumber::operator ++

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 46 · function

```
TSequenceNumber & TSequenceNumber::operator ++()
```

Границы Ctags · строки 46–46

```
46 Вызывает Increment(1u)
46 Возвращает *this
```

<a id="sym-1379859"></a>

## TSequenceNumber::operator ++

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 49 · function

```
TSequenceNumber TSequenceNumber::operator ++(int)
```

AST · строки 49–49

```
49 Объявляет — TSequenceNumber Tmp(*this);
49 Вызывает Increment(1u)
49 Возвращает Tmp
```

<a id="sym-1379860"></a>

## TSequenceNumber::Increment

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 52 · function

```
void TSequenceNumber::Increment(SequenceT InValue)
```

AST · строки 52–52

```
52 Записывает в *this значение TSequenceNumber(Value + InValue)
```

<a id="sym-1379861"></a>

## operator <

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 55 · function

```
bool operator <(const TSequenceNumber & Lhs,const TSequenceNumber & Rhs)
```

AST · строки 55–58

```
57 Возвращает !(Lhs >= Rhs)
```

<a id="sym-1379862"></a>

## operator <=

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 60 · function

```
bool operator <=(const TSequenceNumber & Lhs,const TSequenceNumber & Rhs)
```

AST · строки 60–63

```
62 Возвращает !(Lhs > Rhs)
```

<a id="sym-1379863"></a>

## operator ==

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 66 · function

```
bool operator ==(const TSequenceNumber & Lhs,const TSequenceNumber & Rhs)
```

AST · строки 66–69

```
68 Возвращает Lhs.Get() == Rhs.Get()
```

<a id="sym-1379864"></a>

## operator !=

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 71 · function

```
bool operator !=(const TSequenceNumber & Lhs,const TSequenceNumber & Rhs)
```

AST · строки 71–74

```
73 Возвращает Lhs.Get() != Rhs.Get()
```

<a id="sym-1379865"></a>

## operator +

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 76 · function

```
const TSequenceNumber operator +(const TSequenceNumber & Lhs,const TSequenceNumber & Rhs)
```

AST · строки 76–79

```
78 Возвращает TSequenceNumber(Lhs.Get() + Rhs.Get())
```

<a id="sym-1379866"></a>

## operator -

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 81 · function

```
const TSequenceNumber operator -(const TSequenceNumber & Lhs,const TSequenceNumber & Rhs)
```

AST · строки 81–84

```
83 Возвращает TSequenceNumber(Lhs.Get() - Rhs.Get())
```

<a id="sym-1379867"></a>

## operator +

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 86 · function

```
const TSequenceNumber operator +(const TSequenceNumber & Lhs,SequenceType Rhs)
```

AST · строки 86–89

```
88 Возвращает TSequenceNumber(Lhs.Get() + Rhs)
```

<a id="sym-1379868"></a>

## operator -

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 91 · function

```
const TSequenceNumber operator -(const TSequenceNumber & Lhs,SequenceType Rhs)
```

AST · строки 91–94

```
93 Возвращает TSequenceNumber(Lhs.Get() - Rhs)
```

<a id="sym-1379869"></a>

## TSequenceNumber::Diff

Source/Runtime/Engine/Public/Net/Util/SequenceNumber.h, строка 98 · function

```
TSequenceNumber<NumBits,SequenceType>::DifferenceT TSequenceNumber::Diff(TSequenceNumber A,TSequenceNumber B)
```

AST · строки 98–106

```
100 Объявляет — constexpr SIZE_T ShiftValue = sizeof(DifferenceT)*8 - NumBits;
102 Объявляет — const SequenceT ValueA = A.Value;
103 Объявляет — const SequenceT ValueB = B.Value;
105 Возвращает (DifferenceT)((ValueA - ValueB) << ShiftValue) >> ShiftValue
```

<a id="sym-1379870"></a>

## FVoiceSettings::FVoiceSettings

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 65 · function

```
FVoiceSettings::FVoiceSettings()
```

AST · строки 65–70

```
66 Инициализирует — : ComponentToAttachTo(nullptr) , AttenuationSettings(nullptr) , SourceEffectChain(nullptr)
69 Пустое тело функции.
```

<a id="sym-1379871"></a>

## UVOIPTalker::UVOIPTalker

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 81 · prototype

```
UVOIPTalker::UVOIPTalker(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360625)

Комментарий исходника

```
Constructor and destructor.
```

<a id="sym-1379872"></a>

## UVOIPTalker::~UVOIPTalker

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 82 · prototype

```
UVOIPTalker::~UVOIPTalker()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360626)

<a id="sym-1379873"></a>

## UVOIPTalker::CreateTalkerForPlayer

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 86 · prototype

```
UVOIPTalker * UVOIPTalker::CreateTalkerForPlayer(APlayerState * OwningState)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360627)

Комментарий исходника

```
function for creating and registering a UVOIPTalker.
```

<a id="sym-1379874"></a>

## UVOIPTalker::RegisterWithPlayerState

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 92 · prototype

```
void UVOIPTalker::RegisterWithPlayerState(APlayerState * OwningState)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360628)

Комментарий исходника

```
This function sets up this talker with a specific player.
It is necessary to use this to properly control a specific player's voice
and receive events.
```

<a id="sym-1379875"></a>

## UVOIPTalker::GetVoiceLevel

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 97 · prototype

```
float UVOIPTalker::GetVoiceLevel()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360631)

Комментарий исходника

```
Get the current level of how loud this player is speaking. Will return 0.0
if player is not talking.
```

<a id="sym-1379876"></a>

## UVOIPTalker::OnTalkingBegin

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 100 · function

```
void UVOIPTalker::OnTalkingBegin(UAudioComponent * AudioComponent)
```

Передаёт управление BPOnTalkingBegin с аргументами AudioComponent. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает BPOnTalkingBegin(AudioComponent)
```

<a id="sym-1379877"></a>

## UVOIPTalker::OnTalkingEnd

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 103 · function

```
void UVOIPTalker::OnTalkingEnd()
```

Передаёт управление BPOnTalkingEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает BPOnTalkingEnd()
```

<a id="sym-1379878"></a>

## UVOIPTalker::OnAudioComponentEnvelopeValue

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 107 · prototype

```
void UVOIPTalker::OnAudioComponentEnvelopeValue(const UAudioComponent * InAudioComponent,const float EnvelopeValue)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360629)

Комментарий исходника

```
This is used by the VoiceEngineImpl to notify this VOIPTalker what the voice audio component's current level is.
This should not be called outside of the voice engine.
```

<a id="sym-1379879"></a>

## UVOIPTalker::OnComponentDestroyed

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 110 · prototype

```
void UVOIPTalker::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360630)

Комментарий исходника

```
Overridden to ensure that instances of UVOIPTalker unregister themselves from the static VoiceTalkerMap.
```

<a id="sym-1379880"></a>

## UVOIPTalker::BPOnTalkingBegin

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 115 · prototype

```
void UVOIPTalker::BPOnTalkingBegin(UAudioComponent * AudioComponent)
```

Явное объявление · строки 115–115

```
115 Событие UVOIPTalker::BPOnTalkingBegin допускает переопределение в Blueprint. Нативная точка реализации — BPOnTalkingBegin_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1361.md#sym-1360632)

<a id="sym-1379881"></a>

## UVOIPTalker::BPOnTalkingEnd

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 119 · prototype

```
void UVOIPTalker::BPOnTalkingEnd()
```

Явное объявление · строки 119–119

```
119 Событие UVOIPTalker::BPOnTalkingEnd допускает переопределение в Blueprint. Нативная точка реализации — BPOnTalkingEnd_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1361.md#sym-1360633)

<a id="sym-1379882"></a>

## UVOIPTalker::UnregisterFromVoiceTalkerMap

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 123 · prototype

```
void UVOIPTalker::UnregisterFromVoiceTalkerMap()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360634)

Комментарий исходника

```
This function removes this player component from the VoiceTalkerMap.
```

<a id="sym-1379883"></a>

## UVOIPStatics::GetVoiceSampleRate

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 150 · prototype

```
int32 UVOIPStatics::GetVoiceSampleRate()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360606)

Комментарий исходника

```
Returns the voice sample rate specified in Audio Settings.
```

<a id="sym-1379884"></a>

## UVOIPStatics::GetVoiceNumChannels

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 151 · prototype

```
int32 UVOIPStatics::GetVoiceNumChannels()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360607)

<a id="sym-1379885"></a>

## UVOIPStatics::GetMaxVoiceDataSize

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 154 · prototype

```
uint32 UVOIPStatics::GetMaxVoiceDataSize()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360608)

Комментарий исходника

```
Returns the max voice data size per packet, uncompressed, and compressed based on the voice sample rate specified in Audio Settings.
```

<a id="sym-1379886"></a>

## UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 155 · prototype

```
uint32 UVOIPStatics::GetMaxUncompressedVoiceDataSizePerChannel()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360609)

<a id="sym-1379887"></a>

## UVOIPStatics::GetMaxCompressedVoiceDataSize

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 156 · prototype

```
uint32 UVOIPStatics::GetMaxCompressedVoiceDataSize()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360610)

<a id="sym-1379888"></a>

## UVOIPStatics::GetRemoteTalkerTimeoutDuration

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 159 · prototype

```
float UVOIPStatics::GetRemoteTalkerTimeoutDuration()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360611)

Комментарий исходника

```
Returns the amount of time that must pass since a VOIP talker has been updated before it's queued data is reset.
```

<a id="sym-1379889"></a>

## UVOIPStatics::GetAudioEncodingHint

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 162 · prototype

```
EAudioEncodeHint UVOIPStatics::GetAudioEncodingHint()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360612)

Комментарий исходника

```
Returns the desired encoding type. Currently not exposed as a configured settings.
```

<a id="sym-1379890"></a>

## UVOIPStatics::GetBufferingDelay

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 165 · prototype

```
float UVOIPStatics::GetBufferingDelay()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360613)

Комментарий исходника

```
Returns the amount of seconds to spend buffering specified by AudioSettings.
```

<a id="sym-1379891"></a>

## UVOIPStatics::GetVoiceNoiseGateLevel

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 168 · prototype

```
float UVOIPStatics::GetVoiceNoiseGateLevel()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360614)

Комментарий исходника

```
Returns the noise gate threshold we use for incoming audio.
```

<a id="sym-1379892"></a>

## UVOIPStatics::GetNumBufferedPackets

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 171 · prototype

```
int32 UVOIPStatics::GetNumBufferedPackets()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360615)

Комментарий исходника

```
returns the amount of packets to allocate memory for based on the buffering delay.
```

<a id="sym-1379893"></a>

## UVOIPStatics::GetPlayerStateFromUniqueNetId

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 174 · prototype

```
APlayerState * UVOIPStatics::GetPlayerStateFromUniqueNetId(UWorld * InWorld,const FUniqueNetIdWrapper & InPlayerId)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360616)

Комментарий исходника

```
returns pointer to a player state
```

<a id="sym-1379894"></a>

## UVOIPStatics::SetMicThreshold

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 178 · prototype

```
void UVOIPStatics::SetMicThreshold(float InThreshold)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360617)

Комментарий исходника

```
This function sets the Mic threshold for VOIP chat.
```

<a id="sym-1379895"></a>

## UVOIPStatics::SetVOIPTalkerForPlayer

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 181 · prototype

```
void UVOIPStatics::SetVOIPTalkerForPlayer(const FUniqueNetIdWrapper & InPlayerId,UVOIPTalker * InTalker)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360618)

Комментарий исходника

```
Sets up a VOIP talker to be accessed for a specific player when they are talking.
```

<a id="sym-1379896"></a>

## UVOIPStatics::GetVOIPTalkerForPlayer

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 184 · prototype

```
UVOIPTalker * UVOIPStatics::GetVOIPTalkerForPlayer(const FUniqueNetIdWrapper & InUniqueId,FVoiceSettings & OutSettings,UWorld * InWorld=nullptr,APlayerState ** OutPlayerState=nullptr)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360619)

Комментарий исходника

```
These functions retrieve a pointer to a VOIPTalker associated with a specific player, if there is one available.
```

<a id="sym-1379897"></a>

## UVOIPStatics::GetVOIPTalkerForPlayer

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 185 · prototype

```
UVOIPTalker * UVOIPStatics::GetVOIPTalkerForPlayer(const FUniqueNetIdWrapper & InPlayerId)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360620)

<a id="sym-1379898"></a>

## UVOIPStatics::IsVOIPTalkerStillAlive

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 188 · prototype

```
bool UVOIPStatics::IsVOIPTalkerStillAlive(UVOIPTalker * InTalker)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360621)

Комментарий исходника

```
This is used to check whether a VOIPTalker has been removed from the TalkerMap before using it.
```

<a id="sym-1379899"></a>

## UVOIPStatics::ResetPlayerVoiceTalker

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 191 · prototype

```
void UVOIPStatics::ResetPlayerVoiceTalker(APlayerState * InPlayerState)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360622)

Комментарий исходника

```
Removes a player's voice talker. This is done by a UVOIPTalker on destruction.
```

<a id="sym-1379900"></a>

## UVOIPStatics::ResetPlayerVoiceTalker

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 192 · prototype

```
void UVOIPStatics::ResetPlayerVoiceTalker(const FUniqueNetIdWrapper & InPlayerId)
```

[Разбор связанной реализации](symbols-1361.md#sym-1360623)

<a id="sym-1379901"></a>

## UVOIPStatics::ClearAllSettings

Source/Runtime/Engine/Public/Net/VoiceConfig.h, строка 195 · prototype

```
void UVOIPStatics::ClearAllSettings()
```

[Разбор связанной реализации](symbols-1361.md#sym-1360624)

Комментарий исходника

```
Clear all pointers to VOIPTalkers.
```

<a id="sym-1379902"></a>

## FVoicePacket::FVoicePacket

Source/Runtime/Engine/Public/Net/VoiceDataCommon.h, строка 30 · function

```
FVoicePacket::FVoicePacket()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1379903"></a>

## FVoicePacket::~FVoicePacket

Source/Runtime/Engine/Public/Net/VoiceDataCommon.h, строка 35 · prototype

```
FVoicePacket::~FVoicePacket()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1379904"></a>

## FVoicePacket::FVoicePacket

Source/Runtime/Engine/Public/Net/VoiceDataCommon.h, строка 43 · function

```
FVoicePacket::FVoicePacket(const FVoicePacket & Other)
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-1379905"></a>

## FVoicePacket::GetTotalPacketSize

Source/Runtime/Engine/Public/Net/VoiceDataCommon.h, строка 48 · prototype

```
uint16 FVoicePacket::GetTotalPacketSize()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1379906"></a>

## FVoicePacket::GetBufferSize

Source/Runtime/Engine/Public/Net/VoiceDataCommon.h, строка 51 · prototype

```
uint16 FVoicePacket::GetBufferSize()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1379907"></a>

## FVoicePacket::GetSender

Source/Runtime/Engine/Public/Net/VoiceDataCommon.h, строка 54 · prototype

```
FUniqueNetIdPtr FVoicePacket::GetSender()
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1379908"></a>

## FVoicePacket::IsReliable

Source/Runtime/Engine/Public/Net/VoiceDataCommon.h, строка 57 · prototype

```
bool FVoicePacket::IsReliable()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1379909"></a>

## FVoicePacket::Serialize

Source/Runtime/Engine/Public/Net/VoiceDataCommon.h, строка 64 · prototype

```
void FVoicePacket::Serialize(class FArchive & Ar)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1379910"></a>

## FVoicePacket::GetSampleCounter

Source/Runtime/Engine/Public/Net/VoiceDataCommon.h, строка 67 · function

```
uint64 FVoicePacket::GetSampleCounter() const
```

AST · строки 67–70

```
69 Возвращает 0
```

<a id="sym-1379911"></a>

## FODSCManager::FODSCManager

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 31 · prototype

```
FODSCManager::FODSCManager()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340612)

Комментарий исходника

```
Constructor
```

<a id="sym-1379912"></a>

## FODSCManager::~FODSCManager

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 36 · prototype

```
FODSCManager::~FODSCManager()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340614)

Комментарий исходника

```
Destructor
```

<a id="sym-1379913"></a>

## FODSCManager::Tick

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 47 · prototype

```
bool FODSCManager::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340617)

Комментарий исходника

```
FTSTicker callback

@param DeltaSeconds - time in seconds since the last tick

@return false if no longer needs ticking
```

<a id="sym-1379914"></a>

## FODSCManager::AddThreadedRequest

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 58 · prototype

```
void FODSCManager::AddThreadedRequest(const TArray<FString> & MaterialsToCompile,const FString & ShaderTypesToLoad,EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type QualityLevel,ODSCRecompileCommand RecompileCommandType,const FString & RequestedMaterialName=FString (),const FShaderCompilerFlags & ExtraCompilerFlags=FShaderCompilerFlags ())
```

[Разбор связанной реализации](symbols-1341.md#sym-1340618)

Комментарий исходника

```
Add a request to compile a shader.  The results are submitted and processed in an async manner.

@param MaterialsToCompile - List of material names to submit compiles for.
@param ShaderPlatform - Which shader platform to compile for.
@param RecompileCommandType - Whether we should recompile changed or global shaders.

@return false if no longer needs ticking
```

<a id="sym-1379915"></a>

## FODSCManager::AddThreadedShaderPipelineRequest

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 83 · prototype

```
void FODSCManager::AddThreadedShaderPipelineRequest(EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type QualityLevel,const FMaterial * Material,const FString & VertexFactoryName,const FString & PipelineName,const TArray<FString> & ShaderTypeNames,int32 PermutationId,const TArray<FShaderId> & RequestShaderIds)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340619)

Комментарий исходника

```
Add a request to compile a pipeline of shaders.  The results are submitted and processed in an async manner.

@param ShaderPlatform - Which shader platform to compile for.
@param FeatureLevel - Which feature level to compile for.
@param QualityLevel - Which material quality level to compile for.
@param MaterialName - The name of the material to compile.
@param VertexFactoryName - The name of the vertex factory type we should compile.
@param PipelineName - The name of the shader pipeline we should compile.
@param ShaderTypeNames - The shader type names of all the shader stages in the pipeline.
@param PermutationId - The permutation ID of the shader we should compile.

@return false if no longer needs ticking
```

<a id="sym-1379916"></a>

## FODSCManager::AddThreadedShaderPipelineRequest

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 96 · function

```
void FODSCManager::AddThreadedShaderPipelineRequest(EShaderPlatform ShaderPlatform,ERHIFeatureLevel::Type FeatureLevel,EMaterialQualityLevel::Type QualityLevel,const FString & MaterialName,const FString & VertexFactoryName,const FString & PipelineName,const TArray<FString> & ShaderTypeNames,int32 PermutationId)
```

AST · строки 96–105

```
105 Пустое тело функции.
```

<a id="sym-1379917"></a>

## FODSCManager::IsHandlingRequests

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 108 · function

```
bool FODSCManager::IsHandlingRequests() const
```

Результат определяет оператор != для левого операнда Thread и правого операнда nullptr.

AST · строки 108–108

```
108 Возвращает Thread != nullptr
```

<a id="sym-1379918"></a>

## FODSCManager::RegisterMaterialInstance

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 110 · prototype

```
void FODSCManager::RegisterMaterialInstance(const UMaterialInstance * MI)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340621)

<a id="sym-1379919"></a>

## FODSCManager::UnregisterMaterialInstance

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 111 · prototype

```
void FODSCManager::UnregisterMaterialInstance(const UMaterialInstance * MI)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340622)

<a id="sym-1379920"></a>

## FODSCManager::IsODSCEnabled

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 114 · prototype

```
bool FODSCManager::IsODSCEnabled()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340620)

Комментарий исходника

```
Check options to see if ODSC could be active in this session
```

<a id="sym-1379921"></a>

## FODSCManager::IsODSCActive

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 117 · prototype

```
bool FODSCManager::IsODSCActive()
```

[Разбор связанной реализации](symbols-1380.md#sym-1379944)

Комментарий исходника

```
Check if it is currently running
```

<a id="sym-1379922"></a>

## FODSCManager::ShouldForceRecompile

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 118 · prototype

```
bool FODSCManager::ShouldForceRecompile(const FMaterialShaderMap * MaterialShaderMap,const FMaterial * Material)
```

[Разбор связанной реализации](symbols-1380.md#sym-1379945)

<a id="sym-1379923"></a>

## FODSCManager::SuspendODSCForceRecompile

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 120 · prototype

```
void FODSCManager::SuspendODSCForceRecompile()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340624)

<a id="sym-1379924"></a>

## FODSCManager::ResumeODSCForceRecompile

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 121 · prototype

```
void FODSCManager::ResumeODSCForceRecompile()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340625)

<a id="sym-1379925"></a>

## FODSCManager::TryLoadGlobalShaders

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 122 · prototype

```
void FODSCManager::TryLoadGlobalShaders(EShaderPlatform ShaderPlatform)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340631)

<a id="sym-1379926"></a>

## FODSCManager::ReportODSCError

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 124 · prototype

```
void FODSCManager::ReportODSCError(const FString & InErrorMessage)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340632)

<a id="sym-1379927"></a>

## FODSCManager::UseDefaultMaterialOnRecompile

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 125 · prototype

```
bool FODSCManager::UseDefaultMaterialOnRecompile()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340633)

<a id="sym-1379928"></a>

## FODSCManager::CheckIfRequestAlreadySent

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 127 · prototype

```
bool FODSCManager::CheckIfRequestAlreadySent(const TArray<FShaderId> & RequestShaderIds,const FMaterial * Material) const
```

[Разбор связанной реализации](symbols-1341.md#sym-1340627)

<a id="sym-1379929"></a>

## FODSCManager::UnregisterMaterialName

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 129 · prototype

```
void FODSCManager::UnregisterMaterialName(const FMaterial * Material)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340628)

<a id="sym-1379930"></a>

## FODSCManager::RegisterMaterialShaderMaps

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 130 · prototype

```
void FODSCManager::RegisterMaterialShaderMaps(const FString & MaterialName,const TArray<TRefCountPtr<FMaterialShaderMap>> & LoadedShaderMaps)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340629)

<a id="sym-1379931"></a>

## FODSCManager::FindMaterialShaderMap

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 131 · prototype

```
FMaterialShaderMap * FODSCManager::FindMaterialShaderMap(const FString & MaterialName,const FMaterialShaderMapId & ShaderMapId)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340630)

<a id="sym-1379932"></a>

## FODSCManager::SetCurrentPrimitiveSceneInfo

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 132 · prototype

```
void FODSCManager::SetCurrentPrimitiveSceneInfo(FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340610)

<a id="sym-1379933"></a>

## FODSCManager::ResetCurrentPrimitiveSceneInfo

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 133 · prototype

```
void FODSCManager::ResetCurrentPrimitiveSceneInfo()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340611)

<a id="sym-1379934"></a>

## FODSCManager::OnEnginePreExit

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 138 · prototype

```
void FODSCManager::OnEnginePreExit()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340615)

<a id="sym-1379935"></a>

## FODSCManager::StopThread

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 139 · prototype

```
void FODSCManager::StopThread()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340616)

<a id="sym-1379936"></a>

## FODSCManager::HasAsyncLoadingInstances

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 141 · prototype

```
bool FODSCManager::HasAsyncLoadingInstances()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340623)

<a id="sym-1379937"></a>

## FODSCManager::ShouldForceRecompileInternal

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 142 · prototype

```
bool FODSCManager::ShouldForceRecompileInternal(const FMaterialShaderMap * MaterialShaderMap,const FMaterial * Material)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340626)

<a id="sym-1379938"></a>

## FODSCManager::RetrieveErrorMessage

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 144 · prototype

```
void FODSCManager::RetrieveErrorMessage(FString & OutErrorMessage)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340634)

<a id="sym-1379939"></a>

## FODSCManager::ClearErrorMessage

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 145 · prototype

```
void FODSCManager::ClearErrorMessage()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340635)

<a id="sym-1379940"></a>

## FODSCPrimitiveSceneInfoScope::FODSCPrimitiveSceneInfoScope

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 162 · function

```
FODSCPrimitiveSceneInfoScope::FODSCPrimitiveSceneInfoScope(FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

Передаёт управление FODSCManager::SetCurrentPrimitiveSceneInfo с аргументами PrimitiveSceneInfo. Сам вызов записан как отдельная инструкция.

AST · строки 162–165

```
164 Вызывает FODSCManager::SetCurrentPrimitiveSceneInfo(PrimitiveSceneInfo)
```

<a id="sym-1379941"></a>

## FODSCPrimitiveSceneInfoScope::~FODSCPrimitiveSceneInfoScope

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 167 · function

```
FODSCPrimitiveSceneInfoScope::~FODSCPrimitiveSceneInfoScope()
```

Передаёт управление FODSCManager::ResetCurrentPrimitiveSceneInfo без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает FODSCManager::ResetCurrentPrimitiveSceneInfo()
```

<a id="sym-1379942"></a>

## FODSCSuspendForceRecompileScope::FODSCSuspendForceRecompileScope

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 175 · function

```
FODSCSuspendForceRecompileScope::FODSCSuspendForceRecompileScope()
```

Передаёт управление FODSCManager::SuspendODSCForceRecompile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает FODSCManager::SuspendODSCForceRecompile()
```

<a id="sym-1379943"></a>

## FODSCSuspendForceRecompileScope::~FODSCSuspendForceRecompileScope

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 180 · function

```
FODSCSuspendForceRecompileScope::~FODSCSuspendForceRecompileScope()
```

Передаёт управление FODSCManager::ResumeODSCForceRecompile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает FODSCManager::ResumeODSCForceRecompile()
```

<a id="sym-1379944"></a>

## FODSCManager::IsODSCActive

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 189 · function

```
bool FODSCManager::IsODSCActive()
```

AST · строки 189–192

```
191 Возвращает GODSCManager && GODSCManager->IsHandlingRequests()
```

<a id="sym-1379945"></a>

## FODSCManager::ShouldForceRecompile

Source/Runtime/Engine/Public/ODSC/ODSCManager.h, строка 194 · function

```
bool FODSCManager::ShouldForceRecompile(const FMaterialShaderMap * MaterialShaderMap,const FMaterial * Material)
```

AST · строки 194–197

```
196 Возвращает FODSCManager::IsODSCActive() && GODSCManager->ShouldForceRecompileInternal(MaterialShaderMap, Material)
```

<a id="sym-1379946"></a>

## FObjectAsTraceIdProxyArchive::FObjectAsTraceIdProxyArchive

Source/Runtime/Engine/Public/ObjectAsTraceIdProxyArchive.h, строка 32 · prototype

```
FObjectAsTraceIdProxyArchive::FObjectAsTraceIdProxyArchive(FArchive & InInnerArchive)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340716)

Комментарий исходника

```
Creates and initializes a new instance.

@param InInnerArchive - The inner archive to proxy.
```

<a id="sym-1379947"></a>

## FObjectAsTraceIdProxyArchive::operator <<

Source/Runtime/Engine/Public/ObjectAsTraceIdProxyArchive.h, строка 36 · prototype

```
FArchive & FObjectAsTraceIdProxyArchive::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340719)

<a id="sym-1379948"></a>

## FObjectAsTraceIdProxyArchive::operator <<

Source/Runtime/Engine/Public/ObjectAsTraceIdProxyArchive.h, строка 37 · prototype

```
FArchive & FObjectAsTraceIdProxyArchive::operator <<(FWeakObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340720)

<a id="sym-1379949"></a>

## FObjectAsTraceIdProxyArchive::operator <<

Source/Runtime/Engine/Public/ObjectAsTraceIdProxyArchive.h, строка 38 · prototype

```
FArchive & FObjectAsTraceIdProxyArchive::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340721)

<a id="sym-1379950"></a>

## FObjectAsTraceIdProxyArchive::operator <<

Source/Runtime/Engine/Public/ObjectAsTraceIdProxyArchive.h, строка 39 · prototype

```
FArchive & FObjectAsTraceIdProxyArchive::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340722)

<a id="sym-1379951"></a>

## FObjectAsTraceIdProxyArchive::operator <<

Source/Runtime/Engine/Public/ObjectAsTraceIdProxyArchive.h, строка 40 · prototype

```
FArchive & FObjectAsTraceIdProxyArchive::operator <<(FObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340723)

<a id="sym-1379952"></a>

## FObjectAsTraceIdProxyArchive::Write

Source/Runtime/Engine/Public/ObjectAsTraceIdProxyArchive.h, строка 42 · prototype

```
void FObjectAsTraceIdProxyArchive::Write(const UObject * Object)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340718)

<a id="sym-1379953"></a>

## TObjectCacheIterator::TObjectCacheIterator

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 36 · function

```
TObjectCacheIterator::TObjectCacheIterator(TArray<T * > && InObjectArray)
```

AST · строки 36–40

```
37 Инициализирует — : OwnedArray(MoveTemp(InObjectArray)) , ArrayView(OwnedArray)
39 Пустое тело функции.
```

<a id="sym-1379954"></a>

## TObjectCacheIterator::TObjectCacheIterator

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 45 · function

```
TObjectCacheIterator::TObjectCacheIterator(TArrayView<T * > InArrayView)
```

AST · строки 45–48

```
46 Инициализирует — : ArrayView(InArrayView)
47 Пустое тело функции.
```

<a id="sym-1379955"></a>

## TObjectCacheIterator::IsEmpty

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 50 · function

```
const int32 TObjectCacheIterator::IsEmpty() const
```

Возвращает результат ArrayView.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает ArrayView.IsEmpty()
```

<a id="sym-1379956"></a>

## TObjectCacheIterator::begin

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 56 · function

```
T ** TObjectCacheIterator::begin() const
```

Возвращает результат ArrayView.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает ArrayView.begin()
```

<a id="sym-1379957"></a>

## TObjectCacheIterator::end

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 57 · function

```
T ** TObjectCacheIterator::end() const
```

Возвращает результат ArrayView.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает ArrayView.end()
```

<a id="sym-1379958"></a>

## FObjectCacheContext::GetPrimitiveComponents

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 74 · prototype

```
TObjectCacheIterator<IPrimitiveComponent> FObjectCacheContext::GetPrimitiveComponents()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340761)

<a id="sym-1379959"></a>

## FObjectCacheContext::GetStaticMeshComponents

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 75 · prototype

```
TObjectCacheIterator<IStaticMeshComponent> FObjectCacheContext::GetStaticMeshComponents()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340776)

<a id="sym-1379960"></a>

## FObjectCacheContext::GetSkinnedMeshComponents

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 76 · prototype

```
TObjectCacheIterator<ISkinnedMeshComponent> FObjectCacheContext::GetSkinnedMeshComponents()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340767)

<a id="sym-1379961"></a>

## FObjectCacheContext::GetSkinnedMeshComponents

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 77 · prototype

```
TObjectCacheIterator<ISkinnedMeshComponent> FObjectCacheContext::GetSkinnedMeshComponents(USkinnedAsset * InSkinnedAsset)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340768)

<a id="sym-1379962"></a>

## FObjectCacheContext::GetInstancedSkinnedMeshComponents

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 78 · prototype

```
TObjectCacheIterator<UInstancedSkinnedMeshComponent> FObjectCacheContext::GetInstancedSkinnedMeshComponents()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340771)

<a id="sym-1379963"></a>

## FObjectCacheContext::GetInstancedSkinnedMeshComponents

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 79 · prototype

```
TObjectCacheIterator<UInstancedSkinnedMeshComponent> FObjectCacheContext::GetInstancedSkinnedMeshComponents(UTransformProviderData * InTransformProvider)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340772)

<a id="sym-1379964"></a>

## FObjectCacheContext::GetStaticMeshComponents

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 80 · prototype

```
TObjectCacheIterator<IStaticMeshComponent> FObjectCacheContext::GetStaticMeshComponents(UStaticMesh * InStaticMesh)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340777)

<a id="sym-1379965"></a>

## FObjectCacheContext::GetMaterialsAffectedByTexture

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 81 · prototype

```
TObjectCacheIterator<UMaterialInterface> FObjectCacheContext::GetMaterialsAffectedByTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340780)

<a id="sym-1379966"></a>

## FObjectCacheContext::GetMaterialsAffectedByTextureCollection

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 82 · prototype

```
TObjectCacheIterator<UMaterialInterface> FObjectCacheContext::GetMaterialsAffectedByTextureCollection(UTextureCollection * InTextureCollection)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340781)

<a id="sym-1379967"></a>

## FObjectCacheContext::GetPrimitivesAffectedByMaterial

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 83 · prototype

```
TObjectCacheIterator<IPrimitiveComponent> FObjectCacheContext::GetPrimitivesAffectedByMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340786)

<a id="sym-1379968"></a>

## FObjectCacheContext::GetPrimitivesAffectedByMaterials

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 84 · prototype

```
TObjectCacheIterator<IPrimitiveComponent> FObjectCacheContext::GetPrimitivesAffectedByMaterials(TArrayView<UMaterialInterface * > InMaterials)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340785)

<a id="sym-1379969"></a>

## FObjectCacheContext::GetUsedTextures

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 85 · prototype

```
TObjectCacheIterator<UTexture> FObjectCacheContext::GetUsedTextures(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340762)

<a id="sym-1379970"></a>

## FObjectCacheContext::GetUsedTextureCollections

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 86 · prototype

```
TObjectCacheIterator<UTextureCollection> FObjectCacheContext::GetUsedTextureCollections(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340763)

<a id="sym-1379971"></a>

## FObjectCacheContext::GetUsedMaterials

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 87 · prototype

```
TObjectCacheIterator<UMaterialInterface> FObjectCacheContext::GetUsedMaterials(IPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340775)

<a id="sym-1379972"></a>

## FObjectCacheContext::GetMaterialsAffectedByMaterials

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 88 · prototype

```
TObjectCacheIterator<UMaterialInterface> FObjectCacheContext::GetMaterialsAffectedByMaterials(TArrayView<UMaterialInterface * > InMaterials)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340784)

<a id="sym-1379973"></a>

## FObjectCacheContext::GetTexturesAffectedByTexture

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 90 · prototype

```
TObjectCacheIterator<UTexture> FObjectCacheContext::GetTexturesAffectedByTexture(UTexture * InTexture)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340782)

<a id="sym-1379974"></a>

## FObjectCacheContext::FObjectCacheContext

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 95 · prototype

```
FObjectCacheContext::FObjectCacheContext()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1379975"></a>

## FObjectCacheContext::TComponentTypeCache::Get

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 113 · prototype

```
TObjectCacheIterator<UComponentType> FObjectCacheContext::TComponentTypeCache::Get()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340764)

<a id="sym-1379976"></a>

## FObjectCacheContext::TComponentTypeCache::Get

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 116 · prototype

```
TObjectCacheIterator<UComponentType> FObjectCacheContext::TComponentTypeCache::Get(UAssetType * AssetType,GetNumFuncType GetNumFunc,GetFuncType GetFunc)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340765)

<a id="sym-1379977"></a>

## FObjectCacheContext::TComponentTypeCache::GetSet

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 119 · prototype

```
const TSet<UComponentType * > & FObjectCacheContext::TComponentTypeCache::GetSet(UAssetType * AssetType,GetNumFuncType GetNumFunc,GetFuncType GetFunc)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340766)

<a id="sym-1379978"></a>

## FObjectCacheContextScope::FObjectCacheContextScope

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 136 · prototype

```
FObjectCacheContextScope::FObjectCacheContextScope()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340787)

<a id="sym-1379979"></a>

## FObjectCacheContextScope::~FObjectCacheContextScope

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 137 · prototype

```
FObjectCacheContextScope::~FObjectCacheContextScope()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340788)

<a id="sym-1379980"></a>

## FObjectCacheContextScope::GetContext

Source/Runtime/Engine/Public/ObjectCacheContext.h, строка 138 · prototype

```
FObjectCacheContext & FObjectCacheContextScope::GetContext()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340789)

<a id="sym-1379981"></a>

## FObjectCacheEventSink::BeginQueueNotifyEvents

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 23 · prototype

```
void FObjectCacheEventSink::BeginQueueNotifyEvents()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340804)

Комментарий исходника

```
For parallel processing.  Calling BeginQueueNotifyEvents will prevent notify events from being processed, an instead placed in a list for later processing.
While other threads are actively updating the events, the main thread should process those events using this ProcessQueuedNotifyEvents
When parallel processing is complete, calling EndQueueNotifyEvents will flush all events, and return to normal in place processing.
```

<a id="sym-1379982"></a>

## FObjectCacheEventSink::ProcessQueuedNotifyEvents

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 24 · prototype

```
void FObjectCacheEventSink::ProcessQueuedNotifyEvents()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340805)

<a id="sym-1379983"></a>

## FObjectCacheEventSink::EndQueueNotifyEvents

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 25 · prototype

```
void FObjectCacheEventSink::EndQueueNotifyEvents()
```

[Разбор связанной реализации](symbols-1341.md#sym-1340806)

<a id="sym-1379984"></a>

## FObjectCacheEventSink::NotifyUsedMaterialsChanged_Concurrent

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 27 · prototype

```
void FObjectCacheEventSink::NotifyUsedMaterialsChanged_Concurrent(const IPrimitiveComponent * PrimitiveComponent,const TArray<UMaterialInterface * > & UsedMaterials)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340809)

<a id="sym-1379985"></a>

## FObjectCacheEventSink::NotifyRenderStateChanged_Concurrent

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 28 · prototype

```
void FObjectCacheEventSink::NotifyRenderStateChanged_Concurrent(UActorComponent *)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340810)

<a id="sym-1379986"></a>

## FObjectCacheEventSink::NotifyRenderStateChanged_Concurrent

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 29 · prototype

```
void FObjectCacheEventSink::NotifyRenderStateChanged_Concurrent(IPrimitiveComponent *)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340811)

<a id="sym-1379987"></a>

## FObjectCacheEventSink::NotifyMaterialChanged_Concurrent

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 30 · prototype

```
void FObjectCacheEventSink::NotifyMaterialChanged_Concurrent(UMaterialInterface *)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340812)

<a id="sym-1379988"></a>

## FObjectCacheEventSink::NotifyReferencedTextureChanged_Concurrent

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 31 · function

```
void FObjectCacheEventSink::NotifyReferencedTextureChanged_Concurrent(UMaterialInterface * InMaterial)
```

Передаёт управление NotifyMaterialChanged_Concurrent с аргументами InMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает NotifyMaterialChanged_Concurrent(InMaterial)
```

<a id="sym-1379989"></a>

## FObjectCacheEventSink::NotifyStaticMeshChanged_Concurrent

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 35 · prototype

```
void FObjectCacheEventSink::NotifyStaticMeshChanged_Concurrent(IStaticMeshComponent *)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340813)

<a id="sym-1379990"></a>

## FObjectCacheEventSink::NotifySkinnedMeshChanged_Concurrent

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 36 · prototype

```
void FObjectCacheEventSink::NotifySkinnedMeshChanged_Concurrent(ISkinnedMeshComponent *)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340814)

<a id="sym-1379991"></a>

## FObjectCacheEventSink::NotifyMaterialDestroyed_Concurrent

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 37 · prototype

```
void FObjectCacheEventSink::NotifyMaterialDestroyed_Concurrent(UMaterialInterface *)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340808)

<a id="sym-1379992"></a>

## FObjectCacheEventSink::NotifyCompositeTextureChanged_Concurrent

Source/Runtime/Engine/Public/ObjectCacheEventSink.h, строка 38 · prototype

```
void FObjectCacheEventSink::NotifyCompositeTextureChanged_Concurrent(UTexture *)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340807)

<a id="sym-1379993"></a>

## FObjectEditorUtils::GetCategoryText

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 22 · prototype

```
FText FObjectEditorUtils::GetCategoryText(const FName InName)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340829)

Комментарий исходника

```
Gets the category text from this category FName

@param	InName Category FName we want the text for
@return	Category text for the provided category name
```

<a id="sym-1379994"></a>

## FObjectEditorUtils::GetCategoryText

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 30 · prototype

```
FText FObjectEditorUtils::GetCategoryText(const FField * InField)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340830)

Комментарий исходника

```
Gets the category this field belongs to.

@param	InField	Field we want the category name of.
@return	Category name of the given field.
```

<a id="sym-1379995"></a>

## FObjectEditorUtils::GetCategoryText

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 38 · prototype

```
FText FObjectEditorUtils::GetCategoryText(const UField * InField)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340831)

Комментарий исходника

```
Gets the category this field belongs to.

@param	InField	Field we want the category name of.
@return	Category name of the given field.
```

<a id="sym-1379996"></a>

## FObjectEditorUtils::GetCategory

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 46 · prototype

```
FString FObjectEditorUtils::GetCategory(const FField * InField)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340832)

Комментарий исходника

```
Gets the category this field belongs to.

@param	InField	Field we want the category name of.
@return	Category name of the given field.
```

<a id="sym-1379997"></a>

## FObjectEditorUtils::GetCategory

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 54 · prototype

```
FString FObjectEditorUtils::GetCategory(const UField * InField)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340833)

Комментарий исходника

```
Gets the category this field belongs to.

@param	InField	Field we want the category name of.
@return	Category name of the given field.
```

<a id="sym-1379998"></a>

## FObjectEditorUtils::GetCategoryFName

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 63 · prototype

```
FName FObjectEditorUtils::GetCategoryFName(const FField * InField)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340834)

Комментарий исходника

```
Gets the FName of the category this field belongs to.  
Note, this value is suitable for comparison against other categories but NOT suitable as a display name since it is not localized

@param	InField	Field we want the category name of.
@return	Category name of the given field.
```

<a id="sym-1379999"></a>

## FObjectEditorUtils::GetCategoryFName

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 72 · prototype

```
FName FObjectEditorUtils::GetCategoryFName(const UField * InField)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340835)

Комментарий исходника

```
Gets the FName of the category this field belongs to.  
Note, this value is suitable for comparison against other categories but NOT suitable as a display name since it is not localized

@param	InField	Field we want the category name of.
@return	Category name of the given field.
```

<a id="sym-1380000"></a>

## FObjectEditorUtils::IsFunctionHiddenFromClass

Source/Runtime/Engine/Public/ObjectEditorUtils.h, строка 82 · prototype

```
bool FObjectEditorUtils::IsFunctionHiddenFromClass(const UFunction * InFunction,const UClass * Class)
```

[Разбор связанной реализации](symbols-1341.md#sym-1340836)

Комментарий исходника

```
Query if a function is flagged as hidden from the given class either by category or by function name

@param	InFunction	Function to check
@param	InClass		Class to check hidden if the function is hidden in

@return	true if the function is hidden in the specified class.
```

