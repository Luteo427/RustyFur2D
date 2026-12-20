# Записи 1300001–1301000

[По модулям](README.md) · [Предыдущий том](symbols-1300.md) · [Следующий том](symbols-1302.md)

<a id="sym-1300001"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 216 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FActorOnComponentsReplaced,const FReplacementComponentMap &)
```

Явное объявление · строки 216–216

```
Объявляет многоадресный делегат. Аргументы объявления — (FActorOnComponentsReplaced,const FReplacementComponentMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1300002"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 220 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnProcessEvent,AActor *,UFunction *,void *)
```

Явное объявление · строки 220–220

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnProcessEvent,AActor *,UFunction *,void *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1300003"></a>

## TInlineComponentArray::TInlineComponentArray

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 233 · function

```
TInlineComponentArray::TInlineComponentArray()
```

AST · строки 233–233

```
233 Инициализирует — : Super()
233 Пустое тело функции.
```

<a id="sym-1300004"></a>

## TInlineComponentArray::TInlineComponentArray

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 234 · prototype

```
TInlineComponentArray::TInlineComponentArray(const AActor * Actor,bool bIncludeFromChildActors=false)
```

[Разбор связанной реализации](symbols-1301.md#sym-1300710)

<a id="sym-1300005"></a>

## AActor::AActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 288 · prototype

```
AActor::AActor()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311792)

Комментарий исходника

```
Default constructor for AActor
```

<a id="sym-1300006"></a>

## AActor::AActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 291 · prototype

```
AActor::AActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311793)

Комментарий исходника

```
Constructor for AActor that takes an ObjectInitializer for backward compatibility
```

<a id="sym-1300007"></a>

## AActor::InitializeDefaults

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 295 · prototype

```
void AActor::InitializeDefaults()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311794)

Комментарий исходника

```
Called from the constructor to initialize the class to its default settings
```

<a id="sym-1300008"></a>

## AActor::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 306 · prototype

```
void AActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312482)

Комментарий исходника

```
Returns the properties used for network replication, this needs to be overridden by all actor classes with native replicated properties
```

<a id="sym-1300009"></a>

## AActor::GetReplicatedCustomConditionState

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 309 · prototype

```
void AActor::GetReplicatedCustomConditionState(FCustomPropertyConditionState & OutActiveState) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312483)

Комментарий исходника

```
Called when this actor begins replicating to initialize the state of custom property conditions
```

<a id="sym-1300010"></a>

## AActor::OnRep_ReplicateMovement

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 337 · prototype

```
void AActor::OnRep_ReplicateMovement()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311955)

Комментарий исходника

```
Called on client when updated bReplicateMovement value is received for this actor.
```

<a id="sym-1300011"></a>

## AActor::ShouldDuplicateInPIE

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 340 · function

```
bool AActor::ShouldDuplicateInPIE() const
```

Возвращает результат применения оператора ! к bIgnoreInPIE.

AST · строки 340–340

```
340 Возвращает !bIgnoreInPIE
```

<a id="sym-1300012"></a>

## AActor::ShouldForceDuplicateInPIE

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 341 · function

```
bool AActor::ShouldForceDuplicateInPIE() const
```

AST · строки 341–341

```
341 Возвращает bForceDuplicateInPIE
```

<a id="sym-1300013"></a>

## AActor::ShouldCallPreReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 404 · prototype

```
bool AActor::ShouldCallPreReplication() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311961)

Комментарий исходника

```
If true, PreReplication will be called on this actor before each potential replication.
```

<a id="sym-1300014"></a>

## AActor::ShouldCallPreReplicationForReplay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 407 · prototype

```
bool AActor::ShouldCallPreReplicationForReplay() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311963)

Комментарий исходника

```
If true, PreReplicationForReplay will be called on this actor before each potential replication.
```

<a id="sym-1300015"></a>

## AActor::SetCallPreReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 411 · prototype

```
void AActor::SetCallPreReplication(bool bCall)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311960)

Комментарий исходника

```
Set whether or not we should make calls to PreReplication.
```

<a id="sym-1300016"></a>

## AActor::SetCallPreReplicationForReplay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 414 · prototype

```
void AActor::SetCallPreReplicationForReplay(bool bCall)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311962)

Комментарий исходника

```
Set whether or not we should make calls to PreReplicationForReplay.
```

<a id="sym-1300017"></a>

## AActor::GetTearOff

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 417 · function

```
bool AActor::GetTearOff() const
```

AST · строки 417–420

```
419 Возвращает bTearOff
```

<a id="sym-1300018"></a>

## AActor::IsInAnyEditLevelInstance

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 425 · function

```
bool AActor::IsInAnyEditLevelInstance() const
```

AST · строки 425–428

```
427 Возвращает IsInEditLevelInstance() || IsInPropertyOverrideLevelInstance()
```

<a id="sym-1300019"></a>

## AActor::IsInEditLevelInstance

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 431 · function

```
bool AActor::IsInEditLevelInstance() const
```

AST · строки 431–434

```
433 Возвращает GetLevelInstanceType() == ELevelInstanceType::LevelInstanceEdit
```

<a id="sym-1300020"></a>

## AActor::IsInPropertyOverrideLevelInstance

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 437 · function

```
bool AActor::IsInPropertyOverrideLevelInstance() const
```

AST · строки 437–440

```
439 Возвращает GetLevelInstanceType() == ELevelInstanceType::LevelInstancePropertyOverride
```

<a id="sym-1300021"></a>

## AActor::IsInEditLevelInstanceHierarchy

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 443 · function

```
bool AActor::IsInEditLevelInstanceHierarchy() const
```

AST · строки 443–446

```
445 Возвращает EnumHasAnyFlags(GetLevelInstanceFlags(), ELevelInstanceFlags::IsInEditHierarchy)
```

<a id="sym-1300022"></a>

## AActor::HasLevelInstancePropertyOverrides

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 449 · function

```
bool AActor::HasLevelInstancePropertyOverrides() const
```

AST · строки 449–452

```
451 Возвращает EnumHasAnyFlags(GetLevelInstanceFlags(), ELevelInstanceFlags::HasPropertyOverrides)
```

<a id="sym-1300023"></a>

## AActor::HasEditableLevelLevelInstancePropertyOverrides

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 455 · function

```
bool AActor::HasEditableLevelLevelInstancePropertyOverrides() const
```

AST · строки 455–458

```
457 Возвращает EnumHasAnyFlags(GetLevelInstanceFlags(), ELevelInstanceFlags::HasEditablePropertyOverrides)
```

<a id="sym-1300024"></a>

## AActor::IsInLevelInstance

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 461 · function

```
bool AActor::IsInLevelInstance() const
```

AST · строки 461–464

```
463 Возвращает GetLevelInstanceType() != ELevelInstanceType::None
```

<a id="sym-1300025"></a>

## AActor::GetLevelInstanceType

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 467 · prototype

```
ELevelInstanceType AActor::GetLevelInstanceType() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312320)

Комментарий исходника

```
Whether this actor belongs to a level instance or not and what type of level instance.
```

<a id="sym-1300026"></a>

## AActor::GetLevelInstanceFlags

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 470 · prototype

```
ELevelInstanceFlags AActor::GetLevelInstanceFlags() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312321)

Комментарий исходника

```
Flags related to level instances for this actor.
```

<a id="sym-1300027"></a>

## AActor::TearOff

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 475 · prototype

```
void AActor::TearOff()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311964)

Комментарий исходника

```
Networking - Server - TearOff this actor to stop replication to clients. Will set bTearOff to true.
```

<a id="sym-1300028"></a>

## AActor::HasNetOwner

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 573 · prototype

```
bool AActor::HasNetOwner() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311919)

Комментарий исходника

```
Does this actor have an owner responsible for replication? (APlayerController typically)

@return true if this actor can call RPCs or false if no such owner chain exists
```

<a id="sym-1300029"></a>

## AActor::HasLocalNetOwner

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 580 · prototype

```
bool AActor::HasLocalNetOwner() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311918)

Комментарий исходника

```
Does this actor have a locally controlled owner responsible for replication? (APlayerController typically)

@return true if this actor can call RPCs or false if no such owner chain exists
```

<a id="sym-1300030"></a>

## AActor::GetAutoDestroyWhenFinished

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 582 · function

```
bool AActor::GetAutoDestroyWhenFinished() const
```

AST · строки 582–582

```
582 Возвращает bAutoDestroyWhenFinished
```

<a id="sym-1300031"></a>

## AActor::SetAutoDestroyWhenFinished

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 585 · prototype

```
void AActor::SetAutoDestroyWhenFinished(bool bVal)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311920)

<a id="sym-1300032"></a>

## AActor::SetRemoteRoleForBackwardsCompat

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 596 · function

```
void AActor::SetRemoteRoleForBackwardsCompat(const ENetRole InRemoteRole)
```

Выполняет присваивание RemoteRole из InRemoteRole. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 596–596

```
596 Записывает в RemoteRole значение InRemoteRole
```

<a id="sym-1300033"></a>

## AActor::OnRep_Owner

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 600 · prototype

```
void AActor::OnRep_Owner()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312509)

Комментарий исходника

```
Called when owner changes, does nothing by default but can be overridden
```

<a id="sym-1300034"></a>

## AActor::GetUpdateOverlapsMethodDuringLevelStreaming

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 721 · prototype

```
EActorUpdateOverlapsMethod AActor::GetUpdateOverlapsMethodDuringLevelStreaming() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312029)

Комментарий исходника

```
Get the method used to UpdateOverlaps() when loaded via level streaming. Resolves the 'UseConfigDefault' option to the class default specified in config.
```

<a id="sym-1300035"></a>

## AActor::UpdateInitialOverlaps

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 744 · prototype

```
void AActor::UpdateInitialOverlaps(bool bFromLevelStreaming)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312032)

Комментарий исходника

```
Internal helper to update Overlaps during Actor initialization/BeginPlay correctly based on the UpdateOverlapsMethodDuringLevelStreaming and bGenerateOverlapEventsDuringLevelStreaming settings.
```

<a id="sym-1300036"></a>

## AActor::SetReplicates

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 759 · prototype

```
void AActor::SetReplicates(bool bInReplicates)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312022)

Комментарий исходника

```
Set whether this actor replicates to network clients. When this actor is spawned on the server it will be sent to clients as well.
Properties flagged for replication will update on clients if they change on the server.
Internally changes the RemoteRole property and handles the cases where the actor needs to be added to the network actor list.
@param bInReplicates Whether this Actor replicates to network clients.
@see https://docs.unrealengine.com/InteractiveExperiences/Networking/Actors
```

<a id="sym-1300037"></a>

## AActor::SetReplicateMovement

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 766 · prototype

```
void AActor::SetReplicateMovement(bool bInReplicateMovement)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312023)

Комментарий исходника

```
Set whether this actor's movement replicates to network clients.
@param bInReplicateMovement Whether this Actor's movement replicates to clients.
```

<a id="sym-1300038"></a>

## AActor::SetAutonomousProxy

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 769 · prototype

```
void AActor::SetAutonomousProxy(const bool bInAutonomousProxy,const bool bAllowForcePropertyCompare=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312024)

Комментарий исходника

```
Sets whether or not this Actor is an autonomous proxy, which is an actor on a network client that is controlled by a user on that client.
```

<a id="sym-1300039"></a>

## AActor::CopyRemoteRoleFrom

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 772 · prototype

```
void AActor::CopyRemoteRoleFrom(const AActor * CopyFromActor)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312025)

Комментарий исходника

```
Copies RemoteRole from another Actor and adds this actor to the list of network actors if necessary.
```

<a id="sym-1300040"></a>

## AActor::GetLocalRole

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 776 · function

```
ENetRole AActor::GetLocalRole() const
```

AST · строки 776–776

```
776 Возвращает Role
```

<a id="sym-1300041"></a>

## AActor::GetRemoteRole

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 780 · prototype

```
ENetRole AActor::GetRemoteRole() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300724)

Комментарий исходника

```
Returns how much control the remote machine has over this actor.
```

<a id="sym-1300042"></a>

## AActor::SetNetAddressable

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 786 · prototype

```
void AActor::SetNetAddressable()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312506)

Комментарий исходника

```
Allows this actor to be net-addressable by full path name, even if the actor was spawned after map load.
@note: The caller is required to ensure that this actor's name is stable between server/client. Must be called before FinishSpawning
```

<a id="sym-1300043"></a>

## AActor::GetAttachmentReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 855 · function

```
const struct FRepAttachment & AActor::GetAttachmentReplication() const
```

Границы Ctags · строки 855–855

```
855 Возвращает AttachmentReplication
```

<a id="sym-1300044"></a>

## AActor::OnRep_AttachmentReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 859 · prototype

```
void AActor::OnRep_AttachmentReplication()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311924)

Комментарий исходника

```
Called on client when updated AttachmentReplication value is received for this actor.
```

<a id="sym-1300045"></a>

## AActor::SetPhysicsReplicationMode

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 924 · prototype

```
void AActor::SetPhysicsReplicationMode(const EPhysicsReplicationMode ReplicationMode)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312517)

Комментарий исходника

```
Set the physics replication mode of this body, via EPhysicsReplicationMode
```

<a id="sym-1300046"></a>

## AActor::GetPhysicsReplicationMode

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 928 · prototype

```
EPhysicsReplicationMode AActor::GetPhysicsReplicationMode()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312518)

Комментарий исходника

```
Get the physics replication mode of this body, via EPhysicsReplicationMode
```

<a id="sym-1300047"></a>

## AActor::RegisterAsFocalPointInPhysicsReplicationLOD

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 932 · prototype

```
void AActor::RegisterAsFocalPointInPhysicsReplicationLOD() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312519)

Комментарий исходника

```
Register this actors root components physics object as a focal particle in Physics Repliocation LOD
```

<a id="sym-1300048"></a>

## AActor::UnregisterAsFocalPointInPhysicsReplicationLOD

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 936 · prototype

```
void AActor::UnregisterAsFocalPointInPhysicsReplicationLOD() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312520)

Комментарий исходника

```
Unregister this actors root components physics object from being a focal particle in Physics Repliocation LOD
```

<a id="sym-1300049"></a>

## AActor::CanTriggerResimulation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 940 · prototype

```
bool AActor::CanTriggerResimulation() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312516)

Комментарий исходника

```
Can this body trigger a resimulation when Physics Prediction is enabled
```

<a id="sym-1300050"></a>

## AActor::GetResimulationThreshold

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 944 · prototype

```
float AActor::GetResimulationThreshold() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312521)

Комментарий исходника

```
Get the error threshold in centimeters before this object should enforce a resimulation to trigger.
```

<a id="sym-1300051"></a>

## AActor::SetNetDriverName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 961 · prototype

```
void AActor::SetNetDriverName(FName NewNetDriverName)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312074)

Комментарий исходника

```
Set the name of the net driver associated with this actor.  Will move the actor out of the list of network actors from the old net driver and add it to the new list
@param NewNetDriverName name of the new net driver association
```

<a id="sym-1300052"></a>

## AActor::GetNetDriverName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 964 · function

```
FName AActor::GetNetDriverName() const
```

AST · строки 964–964

```
964 Возвращает NetDriverName
```

<a id="sym-1300053"></a>

## AActor::IsUsingRegisteredSubObjectList

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 970 · function

```
bool AActor::IsUsingRegisteredSubObjectList() const
```

AST · строки 970–970

```
970 Возвращает bReplicateUsingRegisteredSubObjectList
```

<a id="sym-1300054"></a>

## AActor::ReplicateSubobjects

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 978 · prototype

```
bool AActor::ReplicateSubobjects(class UActorChannel * Channel,class FOutBunch * Bunch,FReplicationFlags * RepFlags)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312484)

Комментарий исходника

```
Method that allows an actor to replicate subobjects on its actor channel. 
Must return true if any data was serialized into the bunch.
This method is used only when bReplicateUsingRegisteredSubObjectList is false.
Otherwise this function is not called and only the ReplicatedSubObjects list is used.
```

<a id="sym-1300055"></a>

## AActor::OnSubobjectCreatedFromReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 981 · prototype

```
void AActor::OnSubobjectCreatedFromReplication(UObject * NewSubobject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312504)

Комментарий исходника

```
Called on the actor when a new subobject is dynamically created via replication
```

<a id="sym-1300056"></a>

## AActor::OnSubobjectDestroyFromReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 984 · prototype

```
void AActor::OnSubobjectDestroyFromReplication(UObject * Subobject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312505)

Комментарий исходника

```
Called on the actor when a subobject is dynamically destroyed via replication
```

<a id="sym-1300057"></a>

## AActor::PreReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 990 · prototype

```
void AActor::PreReplication(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311878)

Комментарий исходника

```
Called on the actor right before replication occurs. 
Only called on Server, and for autonomous proxies if recording a Client Replay.
```

<a id="sym-1300058"></a>

## AActor::PreReplicationForReplay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 996 · prototype

```
void AActor::PreReplicationForReplay(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311880)

Комментарий исходника

```
Called on the actor right before replication occurs.
Called for everyone when recording a Client Replay, including Simulated Proxies.
```

<a id="sym-1300059"></a>

## AActor::RewindForReplay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1002 · prototype

```
void AActor::RewindForReplay()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311881)

Комментарий исходника

```
Called on the actor before checkpoint data is applied during a replay.
Only called if bReplayRewindable is set.
```

<a id="sym-1300060"></a>

## AActor::CallPreReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1005 · prototype

```
void AActor::CallPreReplication(UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311879)

Комментарий исходника

```
Called by the networking system to call PreReplication on this actor and its components using the given NetDriver to find or create RepChangedPropertyTrackers.
```

<a id="sym-1300061"></a>

## AActor::OnRep_Instigator

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1015 · prototype

```
void AActor::OnRep_Instigator()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311954)

Комментарий исходника

```
Called on clients when Instigator is replicated.
```

<a id="sym-1300062"></a>

## AActor::GetHLODLayer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1038 · prototype

```
class:UHLODLayer * AActor::GetHLODLayer() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312281)

Комментарий исходника

```
Return the HLOD layer that should include this actor.
```

<a id="sym-1300063"></a>

## AActor::SetHLODLayer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1041 · prototype

```
void AActor::SetHLODLayer(class UHLODLayer * InHLODLayer)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312282)

Комментарий исходника

```
Specify in which HLOD layer this actor should be included.
```

<a id="sym-1300064"></a>

## AActor::GetHLODLayerPropertyName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1044 · function

```
const FName AActor::GetHLODLayerPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами AActor, HLODLayer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1044–1044

```
1044 Возвращает GET_MEMBER_NAME_CHECKED(AActor, HLODLayer)
```

<a id="sym-1300065"></a>

## AActor::SetRayTracingGroupId

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1049 · prototype

```
void AActor::SetRayTracingGroupId(int32 InRaytracingGroupId)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312153)

Комментарий исходника

```
Specify a RayTracingGroupId for this actors. Components with invalid RayTracingGroupId will inherit the actors.
```

<a id="sym-1300066"></a>

## AActor::GetRayTracingGroupId

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1053 · prototype

```
int32 AActor::GetRayTracingGroupId() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312154)

Комментарий исходника

```
Return the RayTracingGroupId for this actor.
```

<a id="sym-1300067"></a>

## AActor::AllowReceiveTickEventOnDedicatedServer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1068 · function

```
bool AActor::AllowReceiveTickEventOnDedicatedServer() const
```

AST · строки 1068–1068

```
1068 Возвращает bAllowReceiveTickEventOnDedicatedServer
```

<a id="sym-1300068"></a>

## AActor::IsRunningUserConstructionScript

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1071 · function

```
bool AActor::IsRunningUserConstructionScript() const
```

AST · строки 1071–1071

```
1071 Возвращает bRunningUserConstructionScript
```

<a id="sym-1300069"></a>

## AActor::SetPackageExternal

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1154 · prototype

```
void AActor::SetPackageExternal(bool bExternal,bool bShouldDirty=true,UPackage * ActorExternalPackage=nullptr)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312284)

Комментарий исходника

```
Set the actor packaging mode.
@param bExternal will set the actor packaging mode to external if true, to internal otherwise
@param bShouldDirty should dirty or not the level package
@param ActorExternalPackage if non-null and bExternal is true, will use the provided package instead of creating one
```

<a id="sym-1300070"></a>

## AActor::ShouldLevelKeepRefIfExternal

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1160 · function

```
bool AActor::ShouldLevelKeepRefIfExternal() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1160–1160

```
1160 Возвращает false
```

<a id="sym-1300071"></a>

## AActor::IsMainWorldOnly

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1166 · prototype

```
bool AActor::IsMainWorldOnly() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312283)

Комментарий исходника

```
Whether this actor should be ignored when it is not loaded as part of the Main World (Persistent Level).
eg. Will not be loaded through Level Instances.
```

<a id="sym-1300072"></a>

## AActor::GetRuntimeGrid

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1171 · function

```
FName AActor::GetRuntimeGrid() const
```

AST · строки 1171–1171

```
1171 Возвращает RuntimeGrid
```

<a id="sym-1300073"></a>

## AActor::SetRuntimeGrid

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1174 · function

```
void AActor::SetRuntimeGrid(FName InRuntimeGrid)
```

Выполняет присваивание RuntimeGrid из InRuntimeGrid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1174–1174

```
1174 Записывает в RuntimeGrid значение InRuntimeGrid
```

<a id="sym-1300074"></a>

## AActor::GetRuntimeGridPropertyName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1177 · function

```
const FName AActor::GetRuntimeGridPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами AActor, RuntimeGrid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1177–1177

```
1177 Возвращает GET_MEMBER_NAME_CHECKED(AActor, RuntimeGrid)
```

<a id="sym-1300075"></a>

## AActor::GetActorGuid

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1180 · function

```
const FGuid & AActor::GetActorGuid() const
```

Границы Ctags · строки 1180–1180

```
1180 Возвращает ActorGuid
```

<a id="sym-1300076"></a>

## AActor::GetActorInstanceGuid

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1183 · function

```
const FGuid & AActor::GetActorInstanceGuid() const
```

Границы Ctags · строки 1183–1183

```
1183 Возвращает ActorInstanceGuid.IsValid() ? ActorInstanceGuid : ActorGuid
```

<a id="sym-1300077"></a>

## AActor::GetContentBundleGuid

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1186 · function

```
const FGuid & AActor::GetContentBundleGuid() const
```

Границы Ctags · строки 1186–1186

```
1186 Возвращает ContentBundleGuid
```

<a id="sym-1300078"></a>

## AActor::IsLockLocation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1189 · prototype

```
bool AActor::IsLockLocation() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312285)

Комментарий исходника

```
Returns true if actor location should be locked.
```

<a id="sym-1300079"></a>

## AActor::SetLockLocation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1192 · function

```
void AActor::SetLockLocation(bool bInLockLocation)
```

Выполняет присваивание bLockLocation из bInLockLocation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1192–1192

```
1192 Записывает в bLockLocation значение bInLockLocation
```

<a id="sym-1300080"></a>

## AActor::OnPlayFromHere

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1195 · prototype

```
void AActor::OnPlayFromHere()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312286)

Комментарий исходника

```
Called on actor which initiated the PIE session
```

<a id="sym-1300081"></a>

## AActor::CanPlayFromHere

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1197 · function

```
bool AActor::CanPlayFromHere() const
```

AST · строки 1197–1197

```
1197 Возвращает bCanPlayFromHere
```

<a id="sym-1300082"></a>

## AActor::CreateClassActorDesc

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1202 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> AActor::CreateClassActorDesc() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312287)

Комментарий исходника

```
Creates an uninitialized actor descriptor from this actor. Meant to be called on the class CDO.
```

<a id="sym-1300083"></a>

## AActor::CreateActorDesc

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1208 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> AActor::CreateActorDesc() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312288)

Комментарий исходника

```
Creates an initialized actor descriptor from this actor.
```

<a id="sym-1300084"></a>

## AActor::GetActorDescProperties

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1213 · prototype

```
void AActor::GetActorDescProperties(FPropertyPairsMap & PropertyPairsMap) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312289)

Комментарий исходника

```
Add properties to the actor desc.
```

<a id="sym-1300085"></a>

## AActor::StaticCreateClassActorDesc

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1218 · prototype

```
TUniquePtr<class FWorldPartitionActorDesc> AActor::StaticCreateClassActorDesc(const TSubclassOf<AActor> & ActorClass)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312291)

Комментарий исходника

```
Creates an uninitialized actor descriptor from a specific class.
```

<a id="sym-1300086"></a>

## AActor::OnLoadedActorAddedToLevel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1221 · function

```
void AActor::OnLoadedActorAddedToLevel()
```

AST · строки 1221–1221

```
1221 Пустое тело функции.
```

<a id="sym-1300087"></a>

## AActor::OnLoadedActorRemovedFromLevel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1224 · function

```
void AActor::OnLoadedActorRemovedFromLevel()
```

AST · строки 1224–1224

```
1224 Пустое тело функции.
```

<a id="sym-1300088"></a>

## AActor::GetActorNameOrLabel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1242 · function

```
FString AActor::GetActorNameOrLabel() const
```

AST · строки 1242–1251

```
1244 Ветка препроцессора — #if WITH_EDITORONLY_DATA || ACTOR_HAS_LABELS
1245   Если (!ActorLabel.IsEmpty())
1247     Возвращает ActorLabel
1250 Возвращает GetName()
```

<a id="sym-1300089"></a>

## AActor::GetActorLabelView

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1253 · function

```
FStringView AActor::GetActorLabelView() const
```

AST · строки 1253–1260

```
1255 Ветка препроцессора — #if WITH_EDITORONLY_DATA || ACTOR_HAS_LABELS
1256   Возвращает ActorLabel
1257   Ветка препроцессора — #else
1258     Возвращает FStringView()
```

<a id="sym-1300090"></a>

## AActor::EnableInput

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1422 · prototype

```
void AActor::EnableInput(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312033)

Комментарий исходника

```
Pushes this actor on to the stack of input being handled by a PlayerController.
@param PlayerController The PlayerController whose input events we want to receive.
```

<a id="sym-1300091"></a>

## AActor::CreateInputComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1429 · prototype

```
void AActor::CreateInputComponent(TSubclassOf<UInputComponent> InputComponentToCreate)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312034)

Комментарий исходника

```
Creates an input component from the input component passed in
@param InputComponentToCreate The UInputComponent to create.
```

<a id="sym-1300092"></a>

## AActor::DisableInput

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1436 · prototype

```
void AActor::DisableInput(class APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312035)

Комментарий исходника

```
Removes this actor from the stack of input being handled by a PlayerController.
@param PlayerController The PlayerController whose input events we no longer want to receive. If null, this actor will stop receiving input from all PlayerControllers.
```

<a id="sym-1300093"></a>

## AActor::GetInputAxisValue

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1440 · prototype

```
float AActor::GetInputAxisValue(const FName InputAxisName) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312036)

Комментарий исходника

```
Gets the value of the input axis if input is enabled for this actor.
```

<a id="sym-1300094"></a>

## AActor::GetInputAxisKeyValue

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1444 · prototype

```
float AActor::GetInputAxisKeyValue(const FKey InputAxisKey) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312037)

Комментарий исходника

```
Gets the value of the input axis key if input is enabled for this actor.
```

<a id="sym-1300095"></a>

## AActor::GetInputVectorAxisValue

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1448 · prototype

```
FVector AActor::GetInputVectorAxisValue(const FKey InputAxisKey) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312038)

Комментарий исходника

```
Gets the value of the input axis key if input is enabled for this actor.
```

<a id="sym-1300096"></a>

## AActor::GetInstigator

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1452 · prototype

```
APawn * AActor::GetInstigator() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311984)

Комментарий исходника

```
Returns the instigator for this actor, or nullptr if there is none.
```

<a id="sym-1300097"></a>

## AActor::GetInstigator

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1459 · function

```
T * AActor::GetInstigator() const
```

AST · строки 1459–1462

```
1461 Возвращает Cast<T>(GetInstigator())
```

<a id="sym-1300098"></a>

## AActor::GetInstigatorController

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1466 · prototype

```
AController * AActor::GetInstigatorController() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311985)

Комментарий исходника

```
Returns the instigator's controller for this actor, or nullptr if there is none.
```

<a id="sym-1300099"></a>

## AActor::GetInstigatorController

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1473 · function

```
T * AActor::GetInstigatorController() const
```

AST · строки 1473–1476

```
1475 Возвращает Cast<T>(GetInstigatorController())
```

<a id="sym-1300100"></a>

## AActor::ActorTypeIsMainWorldOnly

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1482 · function

```
bool AActor::ActorTypeIsMainWorldOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1482–1482

```
1482 Возвращает false
```

<a id="sym-1300101"></a>

## AActor::ResolveDataLayerAssets

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1483 · prototype

```
TArray<const UDataLayerAsset * > AActor::ResolveDataLayerAssets(const TArray<TSoftObjectPtr<UDataLayerAsset>> & InDataLayerAssets) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312326)

<a id="sym-1300102"></a>

## AActor::AddDataLayer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1485 · prototype

```
bool AActor::AddDataLayer(const UDataLayerInstance * DataLayerInstance)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312322)

<a id="sym-1300103"></a>

## AActor::RemoveDataLayer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1486 · prototype

```
bool AActor::RemoveDataLayer(const UDataLayerInstance * DataLayerInstance)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312323)

<a id="sym-1300104"></a>

## AActor::CanAddDataLayer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1487 · prototype

```
bool AActor::CanAddDataLayer(const UDataLayerInstance * InDataLayerInstance,FText * OutReason=nullptr) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312343)

<a id="sym-1300105"></a>

## AActor::ForceLoadDataLayerAssets

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1488 · prototype

```
void AActor::ForceLoadDataLayerAssets() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312329)

<a id="sym-1300106"></a>

## AActor::RemoveAllDataLayers

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1490 · prototype

```
TArray<const UDataLayerInstance * > AActor::RemoveAllDataLayers()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312324)

<a id="sym-1300107"></a>

## AActor::SupportsDataLayerType

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1491 · prototype

```
bool AActor::SupportsDataLayerType(TSubclassOf<UDataLayerInstance> DataLayerType) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312342)

<a id="sym-1300108"></a>

## AActor::GetDataLayerInstancesForLevel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1493 · prototype

```
TArray<const UDataLayerInstance * > AActor::GetDataLayerInstancesForLevel() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312333)

<a id="sym-1300109"></a>

## AActor::GetDataLayerInstanceNames

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1494 · prototype

```
TArray<FName> AActor::GetDataLayerInstanceNames() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312331)

<a id="sym-1300110"></a>

## AActor::IsPropertyChangedAffectingDataLayers

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1495 · prototype

```
bool AActor::IsPropertyChangedAffectingDataLayers(FPropertyChangedEvent & PropertyChangedEvent) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312339)

<a id="sym-1300111"></a>

## AActor::FixupDataLayers

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1496 · prototype

```
void AActor::FixupDataLayers(bool bRevertChangesOnLockedDataLayer=false)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312334)

<a id="sym-1300112"></a>

## AActor::GetDataLayerAssetsPropertyName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1497 · function

```
const FName AActor::GetDataLayerAssetsPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами AActor, DataLayerAssets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1497–1497

```
1497 Возвращает GET_MEMBER_NAME_CHECKED(AActor, DataLayerAssets)
```

<a id="sym-1300113"></a>

## AActor::GetExternalDataLayerAssetPropertyName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1498 · function

```
const FName AActor::GetExternalDataLayerAssetPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами AActor, ExternalDataLayerAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1498–1498

```
1498 Возвращает GET_MEMBER_NAME_CHECKED(AActor, ExternalDataLayerAsset)
```

<a id="sym-1300114"></a>

## AActor::GetDataLayerPropertyName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1501 · function

```
const FName AActor::GetDataLayerPropertyName()
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1501–1501

```
1501 Возвращает FName()
```

<a id="sym-1300115"></a>

## AActor::GetDataLayerAssets

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1503 · prototype

```
TArray<const UDataLayerAsset * > AActor::GetDataLayerAssets(bool bIncludeExternalDataLayerAsset=true) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312330)

<a id="sym-1300116"></a>

## AActor::HasExternalContent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1504 · prototype

```
bool AActor::HasExternalContent() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312332)

<a id="sym-1300117"></a>

## AActor::ActorTypeSupportsDataLayer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1506 · function

```
bool AActor::ActorTypeSupportsDataLayer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1506–1506

```
1506 Возвращает true
```

<a id="sym-1300118"></a>

## AActor::ActorTypeSupportsExternalDataLayer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1507 · function

```
bool AActor::ActorTypeSupportsExternalDataLayer() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1507–1507

```
1507 Возвращает true
```

<a id="sym-1300119"></a>

## AActor::GetActorDataLayers

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1512 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FActorDataLayer> const & AActor::GetActorDataLayers() const
```

Границы Ctags · строки 1512–1512

```
1512 Возвращает DataLayers
```

<a id="sym-1300120"></a>

## AActor::GetDataLayerInstances

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1517 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS TArray<const UDataLayerInstance * > AActor::GetDataLayerInstances() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312172)

<a id="sym-1300121"></a>

## AActor::ContainsDataLayer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1519 · prototype

```
bool AActor::ContainsDataLayer(const UDataLayerAsset * DataLayerAsset) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312175)

<a id="sym-1300122"></a>

## AActor::ContainsDataLayer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1520 · prototype

```
bool AActor::ContainsDataLayer(const UDataLayerInstance * DataLayerInstance) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312174)

<a id="sym-1300123"></a>

## AActor::HasDataLayers

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1521 · prototype

```
bool AActor::HasDataLayers() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312177)

<a id="sym-1300124"></a>

## AActor::HasContentBundle

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1522 · prototype

```
bool AActor::HasContentBundle() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312178)

<a id="sym-1300125"></a>

## AActor::GetExternalDataLayerAsset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1523 · prototype

```
const UExternalDataLayerAsset * AActor::GetExternalDataLayerAsset() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312176)

<a id="sym-1300126"></a>

## AActor::GetDataLayerInstancesInternal

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1526 · prototype

```
TArray<const UDataLayerInstance * > AActor::GetDataLayerInstancesInternal(bool bUseLevelContext,bool bIncludeParentDataLayers=true) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312173)

<a id="sym-1300127"></a>

## AActor::GetWorldPartitionRuntimeCell

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1527 · prototype

```
const IWorldPartitionCell * AActor::GetWorldPartitionRuntimeCell() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312179)

<a id="sym-1300128"></a>

## AActor::SupportsIncrementalPreRegisterComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1530 · function

```
bool AActor::SupportsIncrementalPreRegisterComponents() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1530–1533

```
1532 Возвращает true
```

<a id="sym-1300129"></a>

## AActor::SupportsIncrementalPreUnregisterComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1536 · prototype

```
bool AActor::SupportsIncrementalPreUnregisterComponents() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312098)

Комментарий исходника

```
Whether actor supports incremental pre-unregister of components.
```

<a id="sym-1300130"></a>

## AActor::IncrementalPreRegisterComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1539 · prototype

```
void AActor::IncrementalPreRegisterComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312100)

Комментарий исходника

```
Incrementally pre-registers components associated with this actor (used during level streaming).
```

<a id="sym-1300131"></a>

## AActor::HasPreRegisteredAllComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1542 · function

```
bool AActor::HasPreRegisteredAllComponents() const
```

AST · строки 1542–1542

```
1542 Возвращает bHasPreRegisteredAllComponents
```

<a id="sym-1300132"></a>

## AActor::IncrementalPreUnregisterComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1545 · prototype

```
void AActor::IncrementalPreUnregisterComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312099)

Комментарий исходника

```
Incrementally pre-unregisters components associated with this actor (used during level streaming).
```

<a id="sym-1300133"></a>

## AActor::GetTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1555 · function

```
const FTransform & AActor::GetTransform() const
```

Возвращает результат ActorToWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1555–1558

```
1557 Возвращает ActorToWorld()
```

<a id="sym-1300134"></a>

## AActor::ActorToWorld

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1561 · function

```
const FTransform & AActor::ActorToWorld() const
```

Границы Ctags · строки 1561–1564

```
1563 Возвращает (RootComponent ? RootComponent->GetComponentTransform() : FTransform::Identity)
```

<a id="sym-1300135"></a>

## AActor::K2_GetActorLocation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1568 · prototype

```
FVector AActor::K2_GetActorLocation() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300711)

Комментарий исходника

```
Returns the location of the RootComponent of this Actor
```

<a id="sym-1300136"></a>

## AActor::K2_SetActorLocation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1585 · prototype

```
bool AActor::K2_SetActorLocation(FVector NewLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312130)

Комментарий исходника

```
Move the Actor to the specified location.
@param NewLocation	The new location to move the Actor to.
@param bSweep		Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
					Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport		Whether we teleport the physics state (if physics collision is enabled for this object).
					If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
					If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
					If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                     Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated. 
                     Setting the location without teleporting will not update the location of simulated child/attached components.
@param SweepHitResult	The hit result from the move if swept.
@return	Whether the location was successfully set (if not swept), or whether movement occurred at all (if swept).
```

<a id="sym-1300137"></a>

## AActor::K2_GetActorRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1589 · prototype

```
FRotator AActor::K2_GetActorRotation() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300712)

Комментарий исходника

```
Returns rotation of the RootComponent of this Actor.
```

<a id="sym-1300138"></a>

## AActor::GetActorForwardVector

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1593 · prototype

```
FVector AActor::GetActorForwardVector() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300714)

Комментарий исходника

```
Get the forward (X) vector (length 1.0) from this Actor, in world space.
```

<a id="sym-1300139"></a>

## AActor::GetActorUpVector

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1597 · prototype

```
FVector AActor::GetActorUpVector() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300715)

Комментарий исходника

```
Get the up (Z) vector (length 1.0) from this Actor, in world space.
```

<a id="sym-1300140"></a>

## AActor::GetActorRightVector

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1601 · prototype

```
FVector AActor::GetActorRightVector() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300716)

Комментарий исходника

```
Get the right (Y) vector (length 1.0) from this Actor, in world space.
```

<a id="sym-1300141"></a>

## AActor::GetActorBounds

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1611 · prototype

```
void AActor::GetActorBounds(bool bOnlyCollidingComponents,FVector & Origin,FVector & BoxExtent,bool bIncludeFromChildActors=false) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312069)

Комментарий исходника

```
Returns the bounding box of all components that make up this Actor (excluding ChildActorComponents).
@param	bOnlyCollidingComponents	If true, will only return the bounding box for components with collision enabled.
@param	Origin						Set to the center of the actor in world space
@param	BoxExtent					Set to half the actor's size in 3d space
@param	bIncludeFromChildActors		If true then recurse in to ChildActor components
```

<a id="sym-1300142"></a>

## AActor::K2_GetRootComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1615 · prototype

```
USceneComponent * AActor::K2_GetRootComponent() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300713)

Комментарий исходника

```
Returns the RootComponent of this Actor
```

<a id="sym-1300143"></a>

## AActor::GetVelocity

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1619 · prototype

```
FVector AActor::GetVelocity() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311821)

Комментарий исходника

```
Returns velocity (in cm/s (Unreal Units/second) of the rootcomponent if it is either using physics or has an associated MovementComponent
```

<a id="sym-1300144"></a>

## AActor::SetActorLocation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1636 · prototype

```
bool AActor::SetActorLocation(const FVector & NewLocation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312039)

Комментарий исходника

```
Move the actor instantly to the specified location. 

@param NewLocation	The new location to teleport the Actor to.
@param bSweep		Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
					Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param Teleport		How we teleport the physics state (if physics collision is enabled for this object).
					If equal to ETeleportType::TeleportPhysics, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
					If equal to ETeleportType::None, physics velocity is updated based on the change in position (affecting ragdoll parts).
					If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                     Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated. 
                     Setting the location without teleporting will not update the location of simulated child/attached components.
@param OutSweepHitResult The hit result from the move if swept.
@return	Whether the location was successfully set if not swept, or whether movement occurred if swept.
```

<a id="sym-1300145"></a>

## AActor::K2_SetActorRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1650 · prototype

```
bool AActor::K2_SetActorRotation(FRotator NewRotation,bool bTeleportPhysics)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312131)

Комментарий исходника

```
Set the Actor's rotation instantly to the specified rotation.

@param	NewRotation	The new rotation for the Actor.
@param	bTeleportPhysics Whether we teleport the physics state (if physics collision is enabled for this object).
		If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
		If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
         Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated. 
         Setting the rotation without teleporting will not update the rotation of simulated child/attached components.
@return	Whether the rotation was successfully set.
```

<a id="sym-1300146"></a>

## AActor::SetActorRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1663 · prototype

```
bool AActor::SetActorRotation(FRotator NewRotation,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312040)

Комментарий исходника

```
Set the Actor's rotation instantly to the specified rotation.

@param	NewRotation	The new rotation for the Actor.
@param	Teleport	How we teleport the physics state (if physics collision is enabled for this object).
					If equal to ETeleportType::TeleportPhysics, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
					If equal to ETeleportType::None, physics velocity is updated based on the change in position (affecting ragdoll parts).
                     Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated.
                     Setting the rotation without teleporting will not update the rotation of simulated child/attached components.
@return	Whether the rotation was successfully set.
```

<a id="sym-1300147"></a>

## AActor::SetActorRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1664 · prototype

```
bool AActor::SetActorRotation(const FQuat & NewRotation,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312041)

<a id="sym-1300148"></a>

## AActor::K2_SetActorLocationAndRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1683 · prototype

```
bool AActor::K2_SetActorLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312132)

Комментарий исходника

```
Move the actor instantly to the specified location and rotation.

@param NewLocation		The new location to teleport the Actor to.
@param NewRotation		The new rotation for the Actor.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                         Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated. 
                         Setting the location without teleporting will not update the location of simulated child/attached components.
@param SweepHitResult	The hit result from the move if swept.
@return	Whether the rotation was successfully set.
```

<a id="sym-1300149"></a>

## AActor::SetActorLocationAndRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1701 · prototype

```
bool AActor::SetActorLocationAndRotation(FVector NewLocation,FRotator NewRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312042)

Комментарий исходника

```
Move the actor instantly to the specified location and rotation.

@param NewLocation		The new location to teleport the Actor to.
@param NewRotation		The new rotation for the Actor.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param Teleport			How we teleport the physics state (if physics collision is enabled for this object).
						If equal to ETeleportType::TeleportPhysics, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If equal to ETeleportType::None, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                         Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated.
                         Setting the location without teleporting will not update the location of simulated child/attached components.
@param OutSweepHitResult	The hit result from the move if swept.
@return	Whether the rotation was successfully set.
```

<a id="sym-1300150"></a>

## AActor::SetActorLocationAndRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1702 · prototype

```
bool AActor::SetActorLocationAndRotation(FVector NewLocation,const FQuat & NewRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312043)

<a id="sym-1300151"></a>

## AActor::SetActorScale3D

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1706 · prototype

```
void AActor::SetActorScale3D(FVector NewScale3D)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312044)

Комментарий исходника

```
Set the Actor's world-space scale.
```

<a id="sym-1300152"></a>

## AActor::GetActorScale3D

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1710 · prototype

```
FVector AActor::GetActorScale3D() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312045)

Комментарий исходника

```
Returns the Actor's world-space scale.
```

<a id="sym-1300153"></a>

## AActor::GetDistanceTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1714 · prototype

```
float AActor::GetDistanceTo(const AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312122)

Комментарий исходника

```
Returns the distance from this Actor to OtherActor.
```

<a id="sym-1300154"></a>

## AActor::GetSquaredDistanceTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1718 · prototype

```
float AActor::GetSquaredDistanceTo(const AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312123)

Комментарий исходника

```
Returns the squared distance from this Actor to OtherActor.
```

<a id="sym-1300155"></a>

## AActor::GetHorizontalDistanceTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1722 · prototype

```
float AActor::GetHorizontalDistanceTo(const AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312124)

Комментарий исходника

```
Returns the distance from this Actor to OtherActor, ignoring Z.
```

<a id="sym-1300156"></a>

## AActor::GetSquaredHorizontalDistanceTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1726 · prototype

```
float AActor::GetSquaredHorizontalDistanceTo(const AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312125)

Комментарий исходника

```
Returns the squared distance from this Actor to OtherActor, ignoring Z.
```

<a id="sym-1300157"></a>

## AActor::GetVerticalDistanceTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1730 · prototype

```
float AActor::GetVerticalDistanceTo(const AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312126)

Комментарий исходника

```
Returns the distance from this Actor to OtherActor, ignoring XY.
```

<a id="sym-1300158"></a>

## AActor::GetDotProductTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1734 · prototype

```
float AActor::GetDotProductTo(const AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312127)

Комментарий исходника

```
Returns the dot product from this Actor to OtherActor. Returns -2.0 on failure. Returns 0.0 for coincidental actors.
```

<a id="sym-1300159"></a>

## AActor::GetHorizontalDotProductTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1738 · prototype

```
float AActor::GetHorizontalDotProductTo(const AActor * OtherActor) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312128)

Комментарий исходника

```
Returns the dot product from this Actor to OtherActor, ignoring Z. Returns -2.0 on failure. Returns 0.0 for coincidental actors.
```

<a id="sym-1300160"></a>

## AActor::K2_AddActorWorldOffset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1755 · prototype

```
void AActor::K2_AddActorWorldOffset(FVector DeltaLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312133)

Комментарий исходника

```
Adds a delta to the location of this actor in world space.

@param DeltaLocation		The change in location.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                         Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated.
                         Setting the location without teleporting will not update the location of simulated child/attached components.
@param SweepHitResult	The hit result from the move if swept.
```

<a id="sym-1300161"></a>

## AActor::AddActorWorldOffset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1756 · prototype

```
void AActor::AddActorWorldOffset(FVector DeltaLocation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312046)

<a id="sym-1300162"></a>

## AActor::K2_AddActorWorldRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1772 · prototype

```
void AActor::K2_AddActorWorldRotation(FRotator DeltaRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312134)

Комментарий исходника

```
Adds a delta to the rotation of this actor in world space.

@param DeltaRotation		The change in rotation.
@param bSweep			Whether to sweep to the target rotation (not currently supported for rotation).
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                         Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated.
                         Setting the rotation without teleporting will not update the rotation of simulated child/attached components.
@param SweepHitResult	The hit result from the move if swept.
```

<a id="sym-1300163"></a>

## AActor::AddActorWorldRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1773 · prototype

```
void AActor::AddActorWorldRotation(FRotator DeltaRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312047)

<a id="sym-1300164"></a>

## AActor::AddActorWorldRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1774 · prototype

```
void AActor::AddActorWorldRotation(const FQuat & DeltaRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312048)

<a id="sym-1300165"></a>

## AActor::K2_AddActorWorldTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1778 · prototype

```
void AActor::K2_AddActorWorldTransform(const FTransform & DeltaTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312135)

Комментарий исходника

```
Adds a delta to the transform of this actor in world space. Ignores scale and sets it to (1,1,1).
```

<a id="sym-1300166"></a>

## AActor::AddActorWorldTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1779 · prototype

```
void AActor::AddActorWorldTransform(const FTransform & DeltaTransform,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312049)

<a id="sym-1300167"></a>

## AActor::K2_AddActorWorldTransformKeepScale

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1783 · prototype

```
void AActor::K2_AddActorWorldTransformKeepScale(const FTransform & DeltaTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312136)

Комментарий исходника

```
Adds a delta to the transform of this actor in world space. Scale is unchanged.
```

<a id="sym-1300168"></a>

## AActor::AddActorWorldTransformKeepScale

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1784 · prototype

```
void AActor::AddActorWorldTransformKeepScale(const FTransform & DeltaTransform,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312050)

<a id="sym-1300169"></a>

## AActor::K2_SetActorTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1799 · prototype

```
bool AActor::K2_SetActorTransform(const FTransform & NewTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312137)

Комментарий исходника

```
Set the Actors transform to the specified one.
@param NewTransform		The new transform.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                         Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated.
                         Setting the transform without teleporting will not update the transform of simulated child/attached components.
```

<a id="sym-1300170"></a>

## AActor::SetActorTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1800 · prototype

```
bool AActor::SetActorTransform(const FTransform & NewTransform,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312051)

<a id="sym-1300171"></a>

## AActor::K2_AddActorLocalOffset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1815 · prototype

```
void AActor::K2_AddActorLocalOffset(FVector DeltaLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312138)

Комментарий исходника

```
Adds a delta to the location of this component in its local reference frame.
@param DelatLocation		The change in location in local space.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                         Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated.
                         Setting the location without teleporting will not update the location of simulated child/attached components.
```

<a id="sym-1300172"></a>

## AActor::AddActorLocalOffset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1816 · prototype

```
void AActor::AddActorLocalOffset(FVector DeltaLocation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312052)

<a id="sym-1300173"></a>

## AActor::K2_AddActorLocalRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1831 · prototype

```
void AActor::K2_AddActorLocalRotation(FRotator DeltaRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312139)

Комментарий исходника

```
Adds a delta to the rotation of this component in its local reference frame
@param DeltaRotation		The change in rotation in local space.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                         Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated.
                         Setting the rotation without teleporting will not update the rotation of simulated child/attached components.
```

<a id="sym-1300174"></a>

## AActor::AddActorLocalRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1832 · prototype

```
void AActor::AddActorLocalRotation(FRotator DeltaRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312053)

<a id="sym-1300175"></a>

## AActor::AddActorLocalRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1833 · prototype

```
void AActor::AddActorLocalRotation(const FQuat & DeltaRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312054)

<a id="sym-1300176"></a>

## AActor::K2_AddActorLocalTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1848 · prototype

```
void AActor::K2_AddActorLocalTransform(const FTransform & NewTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312140)

Комментарий исходника

```
Adds a delta to the transform of this component in its local reference frame
@param NewTransform		The change in transform in local space.
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                         Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated.
                         Setting the transform without teleporting will not update the transform of simulated child/attached components.
```

<a id="sym-1300177"></a>

## AActor::AddActorLocalTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1849 · prototype

```
void AActor::AddActorLocalTransform(const FTransform & NewTransform,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312055)

<a id="sym-1300178"></a>

## AActor::K2_SetActorRelativeLocation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1864 · prototype

```
void AActor::K2_SetActorRelativeLocation(FVector NewRelativeLocation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312141)

Комментарий исходника

```
Set the actor's RootComponent to the specified relative location.
@param NewRelativeLocation	New relative location of the actor's root component
@param bSweep				Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
							Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport				Whether we teleport the physics state (if physics collision is enabled for this object).
							If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
							If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
							If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                             Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated. 
                             Setting the location without teleporting will not update the location of simulated child/attached components.
```

<a id="sym-1300179"></a>

## AActor::SetActorRelativeLocation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1865 · prototype

```
void AActor::SetActorRelativeLocation(FVector NewRelativeLocation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312056)

<a id="sym-1300180"></a>

## AActor::K2_SetActorRelativeRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1880 · prototype

```
void AActor::K2_SetActorRelativeRotation(FRotator NewRelativeRotation,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312142)

Комментарий исходника

```
Set the actor's RootComponent to the specified relative rotation
@param NewRelativeRotation	New relative rotation of the actor's root component
@param bSweep				Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
							Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport				Whether we teleport the physics state (if physics collision is enabled for this object).
							If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
							If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
							If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                             Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated.
                             Setting the rotation without teleporting will not update the rotation of simulated child/attached components.
```

<a id="sym-1300181"></a>

## AActor::SetActorRelativeRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1881 · prototype

```
void AActor::SetActorRelativeRotation(FRotator NewRelativeRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312057)

<a id="sym-1300182"></a>

## AActor::SetActorRelativeRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1882 · prototype

```
void AActor::SetActorRelativeRotation(const FQuat & NewRelativeRotation,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312058)

<a id="sym-1300183"></a>

## AActor::K2_SetActorRelativeTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1897 · prototype

```
void AActor::K2_SetActorRelativeTransform(const FTransform & NewRelativeTransform,bool bSweep,FHitResult & SweepHitResult,bool bTeleport)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312143)

Комментарий исходника

```
Set the actor's RootComponent to the specified relative transform
@param NewRelativeTransform		New relative transform of the actor's root component
@param bSweep			Whether we sweep to the destination location, triggering overlaps along the way and stopping short of the target if blocked by something.
						Only the root component is swept and checked for blocking collision, child components move without sweeping. If collision is off, this has no effect.
@param bTeleport			Whether we teleport the physics state (if physics collision is enabled for this object).
						If true, physics velocity for this object is unchanged (so ragdoll parts are not affected by change in location).
						If false, physics velocity is updated based on the change in position (affecting ragdoll parts).
						If CCD is on and not teleporting, this will affect objects along the entire swept volume.
                         Note that when teleporting, any child/attached components will be teleported too, maintaining their current offset even if they are being simulated. 
                         Setting the transform without teleporting will not update the transform of simulated child/attached components.
```

<a id="sym-1300184"></a>

## AActor::SetActorRelativeTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1898 · prototype

```
void AActor::SetActorRelativeTransform(const FTransform & NewRelativeTransform,bool bSweep=false,FHitResult * OutSweepHitResult=nullptr,ETeleportType Teleport=ETeleportType::None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312059)

<a id="sym-1300185"></a>

## AActor::SetActorRelativeScale3D

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1905 · prototype

```
void AActor::SetActorRelativeScale3D(FVector NewRelativeScale)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312060)

Комментарий исходника

```
Set the actor's RootComponent to the specified relative scale 3d
@param NewRelativeScale	New scale to set the actor's RootComponent to
```

<a id="sym-1300186"></a>

## AActor::GetActorRelativeScale3D

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1909 · prototype

```
FVector AActor::GetActorRelativeScale3D() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312061)

Комментарий исходника

```
Return the actor's relative scale 3d
```

<a id="sym-1300187"></a>

## AActor::MarkNeedsRecomputeBoundsOnceForGame

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1915 · prototype

```
void AActor::MarkNeedsRecomputeBoundsOnceForGame()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312062)

Комментарий исходника

```
Marks the bounds of all SceneComponents attached to this actor which have `bComputeBoundsOnceForGame` as needing to be recomputed the next time UpdateBounds is called. 
This might be necessary if the bounds that were cached on cook no longer reflect the actor's transform (ex. if level transform is applied).
```

<a id="sym-1300188"></a>

## AActor::SetActorHiddenInGame

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1922 · prototype

```
void AActor::SetActorHiddenInGame(bool bNewHidden)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312064)

Комментарий исходника

```
Sets the actor to be hidden in the game
@param	bNewHidden	Whether or not to hide the actor and all its components
```

<a id="sym-1300189"></a>

## AActor::SetActorEnableCollision

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1926 · prototype

```
void AActor::SetActorEnableCollision(bool bNewActorEnableCollision)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312065)

Комментарий исходника

```
Allows enabling/disabling collision for the whole actor
```

<a id="sym-1300190"></a>

## AActor::GetActorEnableCollision

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1930 · prototype

```
bool AActor::GetActorEnableCollision() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300720)

Комментарий исходника

```
Get current state of collision for the whole actor
```

<a id="sym-1300191"></a>

## AActor::K2_DestroyActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1934 · prototype

```
void AActor::K2_DestroyActor()
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

[Разбор связанной реализации](symbols-1313.md#sym-1312067)

Комментарий исходника

```
Destroy the actor
```

<a id="sym-1300192"></a>

## AActor::HasAuthority

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1938 · prototype

```
bool AActor::HasAuthority() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300721)

Комментарий исходника

```
Returns whether this actor has network authority
```

<a id="sym-1300193"></a>

## AActor::AddComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1957 · prototype

```
UActorComponent * AActor::AddComponent(FName TemplateName,bool bManualAttachment,const FTransform & RelativeTransform,const UObject * ComponentTemplateContext,bool bDeferredFinish=false)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312210)

Комментарий исходника

```
Creates a new component and assigns ownership to the Actor this is 
called for. Automatic attachment causes the first component created to 
become the root, and all subsequent components to be attached under that 
root. When bManualAttachment is set, automatic attachment is 
skipped and it is up to the user to attach the resulting component (or 
set it up as the root) themselves.

@see UK2Node_AddComponent	DO NOT CALL MANUALLY - BLUEPRINT INTERNAL USE ONLY (for Add Component nodes)

@param TemplateName					The name of the Component Template to use.
@param bManualAttachment				Whether manual or automatic attachment is to be used
@param RelativeTransform				The relative transform between the new component and its attach parent (automatic only)
@param ComponentTemplateContext		Optional UBlueprintGeneratedClass reference to use to find the template in. If null (or not a BPGC), component is sought in this Actor's class
@param bDeferredFinish				Whether or not to immediately complete the creation and registration process for this component. Will be false if there are expose on spawn properties being set
```

<a id="sym-1300194"></a>

## AActor::AddComponentByClass

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1975 · prototype

```
UActorComponent * AActor::AddComponentByClass(TSubclassOf<UActorComponent> Class,bool bManualAttachment,const FTransform & RelativeTransform,bool bDeferredFinish)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312211)

Комментарий исходника

```
Creates a new component and assigns ownership to the Actor this is
called for. Automatic attachment causes the first component created to
become the root, and all subsequent components to be attached under that
root. When bManualAttachment is set, automatic attachment is
skipped and it is up to the user to attach the resulting component (or
set it up as the root) themselves.

@see UK2Node_AddComponentByClass		DO NOT CALL MANUALLY - BLUEPRINT INTERNAL USE ONLY (for Add Component nodes)

@param Class						The class of component to create
@param bManualAttachment				Whether manual or automatic attachment is to be used
@param RelativeTransform				The relative transform between the new component and its attach parent (automatic only)
@param bDeferredFinish				Whether or not to immediately complete the creation and registration process for this component. Will be false if there are expose on spawn properties being set
```

<a id="sym-1300195"></a>

## AActor::FinishAddComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1988 · prototype

```
void AActor::FinishAddComponent(UActorComponent * Component,bool bManualAttachment,const FTransform & RelativeTransform)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312212)

Комментарий исходника

```
Completes the creation of a new actor component. Called either from blueprint after
expose on spawn properties are set, or directly from AddComponent

@see UK2Node_AddComponent	DO NOT CALL MANUALLY - BLUEPRINT INTERNAL USE ONLY (for Add Component nodes)

@param Component						The component created in AddComponent to finish creation of
@param bManualAttachment				Whether manual or automatic attachment is to be used
@param RelativeTransform				The relative transform between the new component and its attach parent (automatic only)
```

<a id="sym-1300196"></a>

## AActor::K2_AttachRootComponentTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 1993 · prototype

```
void AActor::K2_AttachRootComponentTo(USceneComponent * InParent,FName InSocketName=NAME_None,EAttachLocation::Type AttachLocationType=EAttachLocation::KeepRelativeOffset,bool bWeldSimulatedBodies=true)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311921)

Комментарий исходника

```
DEPRECATED - Use AttachToComponent() instead
```

<a id="sym-1300197"></a>

## AActor::K2_AttachToComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2006 · prototype

```
bool AActor::K2_AttachToComponent(USceneComponent * Parent,FName SocketName,EAttachmentRule LocationRule,EAttachmentRule RotationRule,EAttachmentRule ScaleRule,bool bWeldSimulatedBodies)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311922)

Комментарий исходника

```
Attaches the RootComponent of this Actor to the supplied component, optionally at a named socket. It is not valid to call this on components that are not Registered.
@param Parent					Parent to attach to.
@param SocketName				Optional socket to attach to on the parent.
@param LocationRule				How to handle translation when attaching.
@param RotationRule				How to handle rotation when attaching.
@param ScaleRule					How to handle scale when attaching.
@param bWeldSimulatedBodies		Whether to weld together simulated physics bodies. This transfers the shapes in the welded object into the parent (if simulated), which can result in permanent changes that persist even after subsequently detaching.
@return							Whether the attachment was successful or not
```

<a id="sym-1300198"></a>

## AActor::AttachToComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2015 · prototype

```
bool AActor::AttachToComponent(USceneComponent * Parent,const FAttachmentTransformRules & AttachmentRules,FName SocketName=NAME_None)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311923)

Комментарий исходника

```
Attaches the RootComponent of this Actor to the supplied component, optionally at a named socket. It is not valid to call this on components that are not Registered.
@param  Parent					Parent to attach to.
@param  AttachmentRules			How to handle transforms and welding when attaching.
@param  SocketName				Optional socket to attach to on the parent.
@return							Whether the attachment was successful or not
```

<a id="sym-1300199"></a>

## AActor::K2_AttachRootComponentToActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2020 · prototype

```
void AActor::K2_AttachRootComponentToActor(AActor * InParentActor,FName InSocketName=NAME_None,EAttachLocation::Type AttachLocationType=EAttachLocation::KeepRelativeOffset,bool bWeldSimulatedBodies=true)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311925)

Комментарий исходника

```
DEPRECATED - Use AttachToActor() instead
```

<a id="sym-1300200"></a>

## AActor::AttachToActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2029 · prototype

```
bool AActor::AttachToActor(AActor * ParentActor,const FAttachmentTransformRules & AttachmentRules,FName SocketName=NAME_None)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311927)

Комментарий исходника

```
Attaches the RootComponent of this Actor to the RootComponent of the supplied actor, optionally at a named socket.
@param ParentActor				Actor to attach this actor's RootComponent to
@param AttachmentRules			How to handle transforms and modification when attaching.
@param SocketName				Socket name to attach to, if any
@return							Whether the attachment was successful or not
```

<a id="sym-1300201"></a>

## AActor::K2_AttachToActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2042 · prototype

```
bool AActor::K2_AttachToActor(AActor * ParentActor,FName SocketName,EAttachmentRule LocationRule,EAttachmentRule RotationRule,EAttachmentRule ScaleRule,bool bWeldSimulatedBodies)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311926)

Комментарий исходника

```
Attaches the RootComponent of this Actor to the supplied actor, optionally at a named socket.
@param ParentActor				Actor to attach this actor's RootComponent to
@param SocketName				Socket name to attach to, if any
@param LocationRule				How to handle translation when attaching.
@param RotationRule				How to handle rotation when attaching.
@param ScaleRule					How to handle scale when attaching.
@param bWeldSimulatedBodies		Whether to weld together simulated physics bodies.This transfers the shapes in the welded object into the parent (if simulated), which can result in permanent changes that persist even after subsequently detaching.
@return							Whether the attachment was successful or not
```

<a id="sym-1300202"></a>

## AActor::DetachRootComponentFromParent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2047 · prototype

```
void AActor::DetachRootComponentFromParent(bool bMaintainWorldPosition=true)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311928)

Комментарий исходника

```
DEPRECATED - Use DetachFromActor() instead
```

<a id="sym-1300203"></a>

## AActor::K2_DetachFromActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2056 · prototype

```
void AActor::K2_DetachFromActor(EDetachmentRule LocationRule=EDetachmentRule::KeepRelative,EDetachmentRule RotationRule=EDetachmentRule::KeepRelative,EDetachmentRule ScaleRule=EDetachmentRule::KeepRelative)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311929)

Комментарий исходника

```
Detaches the RootComponent of this Actor from any SceneComponent it is currently attached to. 
@param  LocationRule				How to handle translation when detaching.
@param  RotationRule				How to handle rotation when detaching.
@param  ScaleRule				How to handle scale when detaching.
```

<a id="sym-1300204"></a>

## AActor::DetachFromActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2062 · prototype

```
void AActor::DetachFromActor(const FDetachmentTransformRules & DetachmentRules)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311930)

Комментарий исходника

```
Detaches the RootComponent of this Actor from any SceneComponent it is currently attached to. 
@param  DetachmentRules			How to handle transforms when detaching.
```

<a id="sym-1300205"></a>

## AActor::DetachAllSceneComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2069 · prototype

```
void AActor::DetachAllSceneComponents(class USceneComponent * InParentComponent,const FDetachmentTransformRules & DetachmentRules)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311931)

Комментарий исходника

```
Detaches all SceneComponents in this Actor from the supplied parent SceneComponent.
@param InParentComponent		SceneComponent to detach this actor's components from
@param DetachmentRules			Rules to apply when detaching components
```

<a id="sym-1300206"></a>

## AActor::ActorHasTag

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2073 · prototype

```
bool AActor::ActorHasTag(FName Tag) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311937)

Комментарий исходника

```
See if this actor's Tags array contains the supplied name tag
```

<a id="sym-1300207"></a>

## AActor::GetActorTimeDilation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2084 · prototype

```
float AActor::GetActorTimeDilation() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312120)

Комментарий исходника

```
Get ActorTimeDilation - this can be used for input control or speed control for slomo.
We don't want to scale input globally because input can be used for UI, which do not care for TimeDilation.
```

<a id="sym-1300208"></a>

## AActor::GetActorTimeDilation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2089 · prototype

```
float AActor::GetActorTimeDilation(const UWorld & ActorWorld) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312121)

Комментарий исходника

```
More efficient version that takes the Actor's current world.
```

<a id="sym-1300209"></a>

## AActor::AddTickPrerequisiteActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2093 · prototype

```
void AActor::AddTickPrerequisiteActor(AActor * PrerequisiteActor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311825)

Комментарий исходника

```
Make this actor tick after PrerequisiteActor. This only applies to this actor's tick function; dependencies for owned components must be set up separately if desired.
```

<a id="sym-1300210"></a>

## AActor::AddTickPrerequisiteComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2097 · prototype

```
void AActor::AddTickPrerequisiteComponent(UActorComponent * PrerequisiteComponent)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311826)

Комментарий исходника

```
Make this actor tick after PrerequisiteComponent. This only applies to this actor's tick function; dependencies for owned components must be set up separately if desired.
```

<a id="sym-1300211"></a>

## AActor::RemoveTickPrerequisiteActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2101 · prototype

```
void AActor::RemoveTickPrerequisiteActor(AActor * PrerequisiteActor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311827)

Комментарий исходника

```
Remove tick dependency on PrerequisiteActor.
```

<a id="sym-1300212"></a>

## AActor::RemoveTickPrerequisiteComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2105 · prototype

```
void AActor::RemoveTickPrerequisiteComponent(UActorComponent * PrerequisiteComponent)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311828)

Комментарий исходника

```
Remove tick dependency on PrerequisiteComponent.
```

<a id="sym-1300213"></a>

## AActor::GetTickableWhenPaused

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2109 · prototype

```
bool AActor::GetTickableWhenPaused()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311829)

Комментарий исходника

```
Gets whether this actor can tick when paused.
```

<a id="sym-1300214"></a>

## AActor::SetTickableWhenPaused

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2113 · prototype

```
void AActor::SetTickableWhenPaused(bool bTickableWhenPaused)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311830)

Комментарий исходника

```
Sets whether this actor can tick when paused.
```

<a id="sym-1300215"></a>

## AActor::GetGameTimeSinceCreation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2117 · prototype

```
float AActor::GetGameTimeSinceCreation() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312144)

Комментарий исходника

```
The number of seconds (in game time) since this Actor was created, relative to Get Game Time In Seconds.
```

<a id="sym-1300216"></a>

## AActor::ReceiveBeginPlay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2122 · prototype

```
void AActor::ReceiveBeginPlay()
```

Явное объявление · строки 2122–2122

```
2122 Объявляет событие AActor::ReceiveBeginPlay для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300217"></a>

## AActor::BeginPlay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2125 · prototype

```
void AActor::BeginPlay()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312031)

Комментарий исходника

```
Overridable native event for when play begins for this actor.
```

<a id="sym-1300218"></a>

## AActor::ReceiveEndPlay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2129 · prototype

```
void AActor::ReceiveEndPlay(EEndPlayReason::Type EndPlayReason)
```

Явное объявление · строки 2129–2129

```
2129 Объявляет событие AActor::ReceiveEndPlay для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300219"></a>

## AActor::EndPlay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2132 · prototype

```
void AActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311957)

Комментарий исходника

```
Overridable function called whenever this actor is being removed from a level
```

<a id="sym-1300220"></a>

## AActor::DispatchBeginPlay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2136 · prototype

```
void AActor::DispatchBeginPlay(bool bFromLevelStreaming=false)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312030)

Комментарий исходника

```
Initiate a begin play call on this Actor, will handle calling in the correct order.
```

<a id="sym-1300221"></a>

## AActor::IsActorInitialized

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2139 · function

```
bool AActor::IsActorInitialized() const
```

AST · строки 2139–2139

```
2139 Возвращает bActorInitialized
```

<a id="sym-1300222"></a>

## AActor::IsActorBeginningPlay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2142 · function

```
bool AActor::IsActorBeginningPlay() const
```

Результат определяет оператор == для левого операнда ActorHasBegunPlay и правого операнда EActorBeginPlayState::BeginningPlay.

AST · строки 2142–2142

```
2142 Возвращает ActorHasBegunPlay == EActorBeginPlayState::BeginningPlay
```

<a id="sym-1300223"></a>

## AActor::HasActorBegunPlay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2145 · function

```
bool AActor::HasActorBegunPlay() const
```

Результат определяет оператор == для левого операнда ActorHasBegunPlay и правого операнда EActorBeginPlayState::HasBegunPlay.

AST · строки 2145–2145

```
2145 Возвращает ActorHasBegunPlay == EActorBeginPlayState::HasBegunPlay
```

<a id="sym-1300224"></a>

## AActor::IsActorBeginningPlayFromLevelStreaming

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2148 · function

```
bool AActor::IsActorBeginningPlayFromLevelStreaming() const
```

AST · строки 2148–2148

```
2148 Возвращает bActorBeginningPlayFromLevelStreaming
```

<a id="sym-1300225"></a>

## AActor::IsActorBeingDestroyed

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2152 · function

```
bool AActor::IsActorBeingDestroyed() const
```

AST · строки 2152–2155

```
2154 Возвращает bActorIsBeingDestroyed
```

<a id="sym-1300226"></a>

## AActor::HasActorRegisteredAllComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2161 · function

```
bool AActor::HasActorRegisteredAllComponents() const
```

AST · строки 2161–2161

```
2161 Возвращает bHasRegisteredAllComponents
```

<a id="sym-1300227"></a>

## AActor::SetHasActorRegisteredAllComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2164 · function

```
void AActor::SetHasActorRegisteredAllComponents()
```

Выполняет присваивание bHasRegisteredAllComponents из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2164–2164

```
2164 Записывает в bHasRegisteredAllComponents значение true
```

<a id="sym-1300228"></a>

## AActor::ReceiveAnyDamage

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2168 · prototype

```
void AActor::ReceiveAnyDamage(float Damage,const class UDamageType * DamageType,class AController * InstigatedBy,AActor * DamageCauser)
```

Явное объявление · строки 2168–2168

```
2168 Объявляет событие AActor::ReceiveAnyDamage для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300229"></a>

## AActor::ReceiveRadialDamage

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2172 · prototype

```
void AActor::ReceiveRadialDamage(float DamageReceived,const class UDamageType * DamageType,FVector Origin,const struct FHitResult & HitInfo,class AController * InstigatedBy,AActor * DamageCauser)
```

Явное объявление · строки 2172–2172

```
2172 Объявляет событие AActor::ReceiveRadialDamage для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300230"></a>

## AActor::ReceivePointDamage

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2176 · prototype

```
void AActor::ReceivePointDamage(float Damage,const class UDamageType * DamageType,FVector HitLocation,FVector HitNormal,class UPrimitiveComponent * HitComponent,FName BoneName,FVector ShotFromDirection,class AController * InstigatedBy,AActor * DamageCauser,const FHitResult & HitInfo)
```

Явное объявление · строки 2176–2176

```
2176 Объявляет событие AActor::ReceivePointDamage для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300231"></a>

## AActor::ReceiveTick

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2180 · prototype

```
void AActor::ReceiveTick(float DeltaSeconds)
```

Явное объявление · строки 2180–2180

```
2180 Объявляет событие AActor::ReceiveTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300232"></a>

## AActor::ReceiveAsyncPhysicsTick

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2184 · prototype

```
void AActor::ReceiveAsyncPhysicsTick(float DeltaSeconds,float SimSeconds)
```

Явное объявление · строки 2184–2184

```
2184 Объявляет событие AActor::ReceiveAsyncPhysicsTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300233"></a>

## AActor::NotifyActorBeginOverlap

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2191 · prototype

```
void AActor::NotifyActorBeginOverlap(AActor * OtherActor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311903)

Комментарий исходника

```
Event when this actor overlaps another actor, for example a player walking into a trigger.
For events when objects have a blocking collision, for example a player hitting a wall, see 'Hit' events.
@note Components on both this and the other Actor must have bGenerateOverlapEvents set to true to generate overlap events.
```

<a id="sym-1300234"></a>

## AActor::ReceiveActorBeginOverlap

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2198 · prototype

```
void AActor::ReceiveActorBeginOverlap(AActor * OtherActor)
```

Явное объявление · строки 2198–2198

```
2198 Объявляет событие AActor::ReceiveActorBeginOverlap для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300235"></a>

## AActor::NotifyActorEndOverlap

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2204 · prototype

```
void AActor::NotifyActorEndOverlap(AActor * OtherActor)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311904)

Комментарий исходника

```
Event when an actor no longer overlaps another actor, and they have separated. 
@note Components on both this and the other Actor must have bGenerateOverlapEvents set to true to generate overlap events.
```

<a id="sym-1300236"></a>

## AActor::ReceiveActorEndOverlap

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2210 · prototype

```
void AActor::ReceiveActorEndOverlap(AActor * OtherActor)
```

Явное объявление · строки 2210–2210

```
2210 Объявляет событие AActor::ReceiveActorEndOverlap для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300237"></a>

## AActor::NotifyActorBeginCursorOver

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2213 · prototype

```
void AActor::NotifyActorBeginCursorOver()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311905)

Комментарий исходника

```
Event when this actor has the mouse moved over it with the clickable interface.
```

<a id="sym-1300238"></a>

## AActor::ReceiveActorBeginCursorOver

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2216 · prototype

```
void AActor::ReceiveActorBeginCursorOver()
```

Явное объявление · строки 2216–2216

```
2216 Объявляет событие AActor::ReceiveActorBeginCursorOver для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300239"></a>

## AActor::NotifyActorEndCursorOver

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2219 · prototype

```
void AActor::NotifyActorEndCursorOver()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311906)

Комментарий исходника

```
Event when this actor has the mouse moved off of it with the clickable interface.
```

<a id="sym-1300240"></a>

## AActor::ReceiveActorEndCursorOver

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2222 · prototype

```
void AActor::ReceiveActorEndCursorOver()
```

Явное объявление · строки 2222–2222

```
2222 Объявляет событие AActor::ReceiveActorEndCursorOver для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300241"></a>

## AActor::NotifyActorOnClicked

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2225 · prototype

```
void AActor::NotifyActorOnClicked(FKey ButtonPressed=EKeys::LeftMouseButton)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311907)

Комментарий исходника

```
Event when this actor is clicked by the mouse when using the clickable interface.
```

<a id="sym-1300242"></a>

## AActor::ReceiveActorOnClicked

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2228 · prototype

```
void AActor::ReceiveActorOnClicked(FKey ButtonPressed=EKeys::LeftMouseButton)
```

Явное объявление · строки 2228–2228

```
2228 Объявляет событие AActor::ReceiveActorOnClicked для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300243"></a>

## AActor::NotifyActorOnReleased

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2231 · prototype

```
void AActor::NotifyActorOnReleased(FKey ButtonReleased=EKeys::LeftMouseButton)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311908)

Комментарий исходника

```
Event when this actor is under the mouse when left mouse button is released while using the clickable interface.
```

<a id="sym-1300244"></a>

## AActor::ReceiveActorOnReleased

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2234 · prototype

```
void AActor::ReceiveActorOnReleased(FKey ButtonReleased=EKeys::LeftMouseButton)
```

Явное объявление · строки 2234–2234

```
2234 Объявляет событие AActor::ReceiveActorOnReleased для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300245"></a>

## AActor::NotifyActorOnInputTouchBegin

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2237 · prototype

```
void AActor::NotifyActorOnInputTouchBegin(const ETouchIndex::Type FingerIndex)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311909)

Комментарий исходника

```
Event when this actor is touched when click events are enabled.
```

<a id="sym-1300246"></a>

## AActor::ReceiveActorOnInputTouchBegin

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2240 · prototype

```
void AActor::ReceiveActorOnInputTouchBegin(const ETouchIndex::Type FingerIndex)
```

Явное объявление · строки 2240–2240

```
2240 Объявляет событие AActor::ReceiveActorOnInputTouchBegin для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300247"></a>

## AActor::NotifyActorOnInputTouchEnd

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2243 · prototype

```
void AActor::NotifyActorOnInputTouchEnd(const ETouchIndex::Type FingerIndex)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311910)

Комментарий исходника

```
Event when this actor is under the finger when untouched when click events are enabled.
```

<a id="sym-1300248"></a>

## AActor::ReceiveActorOnInputTouchEnd

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2246 · prototype

```
void AActor::ReceiveActorOnInputTouchEnd(const ETouchIndex::Type FingerIndex)
```

Явное объявление · строки 2246–2246

```
2246 Объявляет событие AActor::ReceiveActorOnInputTouchEnd для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300249"></a>

## AActor::NotifyActorOnInputTouchEnter

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2249 · prototype

```
void AActor::NotifyActorOnInputTouchEnter(const ETouchIndex::Type FingerIndex)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311911)

Комментарий исходника

```
Event when this actor has a finger moved over it with the clickable interface.
```

<a id="sym-1300250"></a>

## AActor::ReceiveActorOnInputTouchEnter

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2252 · prototype

```
void AActor::ReceiveActorOnInputTouchEnter(const ETouchIndex::Type FingerIndex)
```

Явное объявление · строки 2252–2252

```
2252 Объявляет событие AActor::ReceiveActorOnInputTouchEnter для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300251"></a>

## AActor::NotifyActorOnInputTouchLeave

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2255 · prototype

```
void AActor::NotifyActorOnInputTouchLeave(const ETouchIndex::Type FingerIndex)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311912)

Комментарий исходника

```
Event when this actor has a finger moved off of it with the clickable interface.
```

<a id="sym-1300252"></a>

## AActor::ReceiveActorOnInputTouchLeave

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2258 · prototype

```
void AActor::ReceiveActorOnInputTouchLeave(const ETouchIndex::Type FingerIndex)
```

Явное объявление · строки 2258–2258

```
2258 Объявляет событие AActor::ReceiveActorOnInputTouchLeave для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300253"></a>

## AActor::GetOverlappingActors

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2266 · prototype

```
void AActor::GetOverlappingActors(TArray<AActor * > & OverlappingActors,TSubclassOf<AActor> ClassFilter=nullptr) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311899)

Комментарий исходника

```
Returns list of actors this actor is overlapping (any component overlapping any component). Does not return itself.
@param OverlappingActors		[out] Returned list of overlapping actors
@param ClassFilter			[optional] If set, only returns actors of this class or subclasses
```

<a id="sym-1300254"></a>

## AActor::GetOverlappingActors

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2273 · prototype

```
void AActor::GetOverlappingActors(TSet<AActor * > & OverlappingActors,TSubclassOf<AActor> ClassFilter=nullptr) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311900)

Комментарий исходника

```
Returns set of actors this actor is overlapping (any component overlapping any component). Does not return itself.
@param OverlappingActors		[out] Returned list of overlapping actors
@param ClassFilter			[optional] If set, only returns actors of this class or subclasses
```

<a id="sym-1300255"></a>

## AActor::GetOverlappingComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2277 · prototype

```
void AActor::GetOverlappingComponents(TArray<UPrimitiveComponent * > & OverlappingComponents) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311901)

Комментарий исходника

```
Returns list of components this actor is overlapping.
```

<a id="sym-1300256"></a>

## AActor::GetOverlappingComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2280 · prototype

```
void AActor::GetOverlappingComponents(TSet<UPrimitiveComponent * > & OverlappingComponents) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311902)

Комментарий исходника

```
Returns set of components this actor is overlapping.
```

<a id="sym-1300257"></a>

## AActor::NotifyHit

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2291 · prototype

```
void AActor::NotifyHit(class UPrimitiveComponent * MyComp,AActor * Other,class UPrimitiveComponent * OtherComp,bool bSelfMoved,FVector HitLocation,FVector HitNormal,FVector NormalImpulse,const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311913)

Комментарий исходника

```
Event when this actor bumps into a blocking object, or blocks another actor that bumps into it.
This could happen due to things like Character movement, using Set Location with 'sweep' enabled, or physics simulation.
For events when objects overlap (e.g. walking into a trigger) see the 'Overlap' event.

@note For collisions during physics simulation to generate hit events, 'Simulation Generates Hit Events' must be enabled.
@note When receiving a hit from another object's movement (bSelfMoved is false), the directions of 'Hit.Normal' and 'Hit.ImpactNormal'
will be adjusted to indicate force from the other object against this object.
```

<a id="sym-1300258"></a>

## AActor::ReceiveHit

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2303 · prototype

```
void AActor::ReceiveHit(class UPrimitiveComponent * MyComp,AActor * Other,class UPrimitiveComponent * OtherComp,bool bSelfMoved,FVector HitLocation,FVector HitNormal,FVector NormalImpulse,const FHitResult & Hit)
```

Явное объявление · строки 2303–2303

```
2303 Объявляет событие AActor::ReceiveHit для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300259"></a>

## AActor::SetLifeSpan

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2307 · prototype

```
void AActor::SetLifeSpan(float InLifespan)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

[Разбор связанной реализации](symbols-1313.md#sym-1312116)

Комментарий исходника

```
Set the lifespan of this actor. When it expires the object will be destroyed. If requested lifespan is 0, the timer is cleared and the actor will not be destroyed.
```

<a id="sym-1300260"></a>

## AActor::GetLifeSpan

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2311 · prototype

```
float AActor::GetLifeSpan() const
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

[Разбор связанной реализации](symbols-1313.md#sym-1312117)

Комментарий исходника

```
Get the remaining lifespan of this actor. If zero is returned the actor lives forever.
```

<a id="sym-1300261"></a>

## AActor::UserConstructionScript

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2318 · prototype

```
void AActor::UserConstructionScript()
```

Явное объявление · строки 2318–2318

```
2318 Объявляет событие AActor::UserConstructionScript для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300262"></a>

## AActor::Destroy

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2327 · prototype

```
bool AActor::Destroy(bool bNetForce=false,bool bShouldModifyLevel=true)
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

[Разбор связанной реализации](symbols-1313.md#sym-1312066)

Комментарий исходника

```
Destroy this actor. Returns true if the actor is destroyed or already marked for destruction, false if indestructible.
Destruction is latent. It occurs at the end of the tick.
@param	bNetForce				[opt] Ignored unless called during play.  Default is false.
@param	bShouldModifyLevel		[opt] If true, Modify() the level before removing the actor.  Default is true.	
@returns	true if destroyed or already marked for destruction, false if indestructible.
```

<a id="sym-1300263"></a>

## AActor::ReceiveDestroyed

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2331 · prototype

```
void AActor::ReceiveDestroyed()
```

Явное объявление · строки 2331–2331

```
2331 Объявляет событие AActor::ReceiveDestroyed для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300264"></a>

## AActor::CheckDefaultSubobjectsInternal

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2342 · prototype

```
bool AActor::CheckDefaultSubobjectsInternal() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311800)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1300265"></a>

## AActor::PostInitProperties

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2343 · prototype

```
void AActor::PostInitProperties()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311805)

<a id="sym-1300266"></a>

## AActor::ProcessEvent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2344 · prototype

```
void AActor::ProcessEvent(UFunction * Function,void * Parameters)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311842)

<a id="sym-1300267"></a>

## AActor::GetFunctionCallspace

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2345 · prototype

```
int32 AActor::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312075)

<a id="sym-1300268"></a>

## AActor::CallRemoteFunction

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2346 · prototype

```
bool AActor::CallRemoteFunction(UFunction * Function,void * Parameters,FOutParmRec * OutParms,FFrame * Stack)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312076)

<a id="sym-1300269"></a>

## AActor::Serialize

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2347 · prototype

```
void AActor::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311832)

<a id="sym-1300270"></a>

## AActor::PostLoad

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2348 · prototype

```
void AActor::PostLoad()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311833)

<a id="sym-1300271"></a>

## AActor::PostLoadSubobjects

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2349 · prototype

```
void AActor::PostLoadSubobjects(FObjectInstancingGraph * OuterInstanceGraph)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311834)

<a id="sym-1300272"></a>

## AActor::PostMigrate

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2351 · prototype

```
void AActor::PostMigrate(const struct FUObjectMigrationContext & MigrationContext)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311836)

<a id="sym-1300273"></a>

## AActor::IsMigrationRoot

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2352 · prototype

```
bool AActor::IsMigrationRoot() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311840)

<a id="sym-1300274"></a>

## AActor::GetPreferredRemoteServer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2361 · prototype

```
FRemoteServerId AActor::GetPreferredRemoteServer() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311841)

Комментарий исходника

```
Returns the server this actor should live on for push migration (ownership change).
Override for class-specific behavior (e.g., Controller follows Pawn).
Default:
 - If the Actor is local and movable, use GetPreferredServerDelegate for game-specific implementation.
 - Otherwise, report the current owner server (no change).
```

<a id="sym-1300275"></a>

## AActor::BeginDestroy

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2369 · prototype

```
void AActor::BeginDestroy()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311831)

<a id="sym-1300276"></a>

## AActor::Rename

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2370 · prototype

```
bool AActor::Rename(const TCHAR * NewName=nullptr,UObject * NewOuter=nullptr,ERenameFlags Flags=REN_None)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311870)

<a id="sym-1300277"></a>

## AActor::PostRename

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2371 · prototype

```
void AActor::PostRename(UObject * OldOuter,const FName OldName)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312145)

<a id="sym-1300278"></a>

## AActor::CanBeInCluster

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2372 · prototype

```
bool AActor::CanBeInCluster() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311806)

<a id="sym-1300279"></a>

## AActor::AddReferencedObjects

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2373 · prototype

```
void AActor::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311807)

<a id="sym-1300280"></a>

## AActor::IsEditorOnly

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2374 · prototype

```
bool AActor::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311808)

<a id="sym-1300281"></a>

## AActor::IsEditorOnlyLoadedInPIE

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2375 · function

```
bool AActor::IsEditorOnlyLoadedInPIE() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2375–2375

```
2375 Возвращает false
```

<a id="sym-1300282"></a>

## AActor::IsRuntimeOnly

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2376 · function

```
bool AActor::IsRuntimeOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2376–2376

```
2376 Возвращает false
```

<a id="sym-1300283"></a>

## AActor::IsAsset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2377 · prototype

```
bool AActor::IsAsset() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311809)

<a id="sym-1300284"></a>

## AActor::PreSaveRoot

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2379 · prototype

```
void AActor::PreSaveRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311810)

<a id="sym-1300285"></a>

## AActor::PostSaveRoot

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2380 · prototype

```
void AActor::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311811)

<a id="sym-1300286"></a>

## AActor::PreSave

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2381 · prototype

```
void AActor::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311812)

<a id="sym-1300287"></a>

## AActor::IsMainPackageActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2384 · prototype

```
bool AActor::IsMainPackageActor() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311865)

Комментарий исходника

```
Used to check if Actor is the main actor of a package (currently Child Actors are not)
```

<a id="sym-1300288"></a>

## AActor::FindActorInPackage

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2386 · prototype

```
AActor * AActor::FindActorInPackage(UPackage * InPackage,bool bEvenIfPendingKill=true)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311866)

<a id="sym-1300289"></a>

## AActor::Modify

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2389 · prototype

```
bool AActor::Modify(bool bAlwaysMarkDirty=true)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311889)

<a id="sym-1300290"></a>

## AActor::GetAssetRegistryTags

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2390 · prototype

```
void AActor::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311813)

<a id="sym-1300291"></a>

## AActor::NeedsLoadForTargetPlatform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2391 · prototype

```
bool AActor::NeedsLoadForTargetPlatform(const ITargetPlatform * TargetPlatform) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311814)

<a id="sym-1300292"></a>

## AActor::PreEditChange

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2392 · prototype

```
void AActor::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312233)

<a id="sym-1300293"></a>

## AActor::CanEditChange

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2393 · prototype

```
bool AActor::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312235)

<a id="sym-1300294"></a>

## AActor::PostEditChangeProperty

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2394 · prototype

```
void AActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312236)

<a id="sym-1300295"></a>

## AActor::PreEditUndo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2395 · prototype

```
void AActor::PreEditUndo()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312256)

<a id="sym-1300296"></a>

## AActor::PostEditUndo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2396 · prototype

```
void AActor::PostEditUndo()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312259)

<a id="sym-1300297"></a>

## AActor::PostEditImport

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2397 · prototype

```
void AActor::PostEditImport()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312014)

<a id="sym-1300298"></a>

## AActor::PostTransacted

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2398 · prototype

```
void AActor::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312258)

<a id="sym-1300299"></a>

## AActor::IsSelectedInEditor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2399 · prototype

```
bool AActor::IsSelectedInEditor() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312015)

<a id="sym-1300300"></a>

## AActor::FDuplicationSeedInterface::FDuplicationSeedInterface

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2405 · function

```
AActor::FDuplicationSeedInterface::FDuplicationSeedInterface(TMap<UObject *,UObject * > & InDuplicationSeed)
```

AST · строки 2405–2405

```
2405 Пустое тело функции.
```

<a id="sym-1300301"></a>

## AActor::FDuplicationSeedInterface::AddEntry

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2408 · function

```
void AActor::FDuplicationSeedInterface::AddEntry(UObject * Source,UObject * Dest)
```

AST · строки 2408–2408

```
2408 Пустое тело функции.
```

<a id="sym-1300302"></a>

## AActor::PopulatePIEDuplicationSeed

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2414 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void AActor::PopulatePIEDuplicationSeed(FDuplicationSeedInterface & DupSeed)
```

AST · строки 2414–2414

```
2414 Пустое тело функции.
```

<a id="sym-1300303"></a>

## AActor::IsDefaultPreviewEnabled

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2418 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool AActor::IsDefaultPreviewEnabled() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2418–2421

```
2420 Возвращает true
```

<a id="sym-1300304"></a>

## AActor::IsUserManaged

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2424 · function

```
bool AActor::IsUserManaged() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2424–2424

```
2424 Возвращает true
```

<a id="sym-1300305"></a>

## AActor::CanDeleteSelectedActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2427 · prototype

```
bool AActor::CanDeleteSelectedActor(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312012)

Комментарий исходника

```
When selected can this actor be deleted?
```

<a id="sym-1300306"></a>

## AActor::CanReplaceSelectedActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2430 · prototype

```
bool AActor::CanReplaceSelectedActor(FText & OutReason) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312013)

Комментарий исходника

```
When selected can this actor be replaced
```

<a id="sym-1300307"></a>

## AActor::SupportsExternalPackaging

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2433 · prototype

```
bool AActor::SupportsExternalPackaging() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312016)

Комментарий исходника

```
Does this actor supports external packaging?
```

<a id="sym-1300308"></a>

## AActor::FactoryTransactionAnnotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2440 · prototype

```
TSharedPtr<ITransactionObjectAnnotation> AActor::FactoryTransactionAnnotation(const ETransactionAnnotationCreationMode InCreationMode) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312255)

<a id="sym-1300309"></a>

## AActor::PostEditUndo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2441 · prototype

```
void AActor::PostEditUndo(TSharedPtr<ITransactionObjectAnnotation> TransactionAnnotation)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312261)

<a id="sym-1300310"></a>

## AActor::ReregisterComponentsWhenModified

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2444 · prototype

```
bool AActor::ReregisterComponentsWhenModified() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312239)

Комментарий исходника

```
Returns true if the component is allowed to re-register its components when modified. False for CDOs or PIE instances.
```

<a id="sym-1300311"></a>

## AActor::PostEditMove

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2447 · prototype

```
void AActor::PostEditMove(bool bFinished)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312238)

Комментарий исходника

```
Called after an actor has been moved in the editor
```

<a id="sym-1300312"></a>

## AActor::PreRenameFromRoot

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2452 · function

```
void AActor::PreRenameFromRoot(const FWorldRenameFromRootContext & RenameContext)
```

AST · строки 2452–2452

```
2452 Пустое тело функции.
```

<a id="sym-1300313"></a>

## AActor::PostRenameFromRoot

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2453 · function

```
void AActor::PostRenameFromRoot(const FWorldRenameFromRootContext & RenameContext)
```

AST · строки 2453–2453

```
2453 Пустое тело функции.
```

<a id="sym-1300314"></a>

## AActor::PreDuplicateFromRoot

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2455 · function

```
void AActor::PreDuplicateFromRoot(FObjectDuplicationParameters & DupParams)
```

AST · строки 2455–2455

```
2455 Пустое тело функции.
```

<a id="sym-1300315"></a>

## AActor::PreSaveFromRoot

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2456 · prototype

```
void AActor::PreSaveFromRoot(FObjectPreSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311868)

<a id="sym-1300316"></a>

## AActor::PostSaveFromRoot

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2457 · prototype

```
void AActor::PostSaveFromRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311869)

<a id="sym-1300317"></a>

## AActor::CanEditChangeComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2460 · prototype

```
bool AActor::CanEditChangeComponent(const UActorComponent * Component,const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312234)

<a id="sym-1300318"></a>

## AActor::GatherCurrentMovement

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2467 · prototype

```
void AActor::GatherCurrentMovement()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312481)

Комментарий исходника

```
Fills ReplicatedMovement property
```

<a id="sym-1300319"></a>

## AActor::IsOwnedBy

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2470 · function

```
bool AActor::IsOwnedBy(const AActor * TestOwner) const
```

AST · строки 2470–2478

```
2472 Цикл — for( const AActor* Arg=this; Arg; Arg=Arg->Owner )
2474   Если ( Arg == TestOwner )
2475     Возвращает true
2477 Возвращает false
```

<a id="sym-1300320"></a>

## AActor::GetRootComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2481 · function

```
USceneComponent * AActor::GetRootComponent() const
```

AST · строки 2481–2481

```
2481 Возвращает RootComponent
```

<a id="sym-1300321"></a>

## AActor::GetDefaultAttachComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2487 · function

```
USceneComponent * AActor::GetDefaultAttachComponent() const
```

Возвращает результат GetRootComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2487–2487

```
2487 Возвращает GetRootComponent()
```

<a id="sym-1300322"></a>

## AActor::SetRootComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2493 · prototype

```
bool AActor::SetRootComponent(USceneComponent * NewRootComponent)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312068)

Комментарий исходника

```
Sets root component to be the specified component.  NewRootComponent's owner should be this actor.
@return true if successful
```

<a id="sym-1300323"></a>

## AActor::GetActorTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2496 · function

```
const FTransform & AActor::GetActorTransform() const
```

Границы Ctags · строки 2496–2499

```
2498 Возвращает TemplateGetActorTransform(ToRawPtr(RootComponent))
```

<a id="sym-1300324"></a>

## AActor::GetActorLocation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2502 · function

```
FVector AActor::GetActorLocation() const
```

AST · строки 2502–2505

```
2504 Возвращает TemplateGetActorLocation(ToRawPtr(RootComponent))
```

<a id="sym-1300325"></a>

## AActor::GetActorRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2508 · function

```
FRotator AActor::GetActorRotation() const
```

AST · строки 2508–2511

```
2510 Возвращает TemplateGetActorRotation(ToRawPtr(RootComponent))
```

<a id="sym-1300326"></a>

## AActor::GetActorScale

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2514 · function

```
FVector AActor::GetActorScale() const
```

AST · строки 2514–2517

```
2516 Возвращает TemplateGetActorScale(ToRawPtr(RootComponent))
```

<a id="sym-1300327"></a>

## AActor::GetActorQuat

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2520 · function

```
FQuat AActor::GetActorQuat() const
```

AST · строки 2520–2523

```
2522 Возвращает TemplateGetActorQuat(ToRawPtr(RootComponent))
```

<a id="sym-1300328"></a>

## AActor::SetPivotOffset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2527 · function

```
void AActor::SetPivotOffset(const FVector & InPivotOffset)
```

Выполняет присваивание PivotOffset из InPivotOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2527–2530

```
2529 Записывает в PivotOffset значение InPivotOffset
```

<a id="sym-1300329"></a>

## AActor::GetPivotOffset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2533 · function

```
FVector AActor::GetPivotOffset() const
```

AST · строки 2533–2536

```
2535 Возвращает PivotOffset
```

<a id="sym-1300330"></a>

## AActor::GetStreamingBounds

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2546 · prototype

```
void AActor::GetStreamingBounds(FBox & OutRuntimeBounds,FBox & OutEditorBounds) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311850)

Комментарий исходника

```
Returns the bounding boxes of all components that make up this Actor for loading at runtime and editor.

This function differs from GetActorBounds because it will return a valid origin and an empty extent if this actor
doesn't have primitive components.

@see GetActorBounds()
```

<a id="sym-1300331"></a>

## AActor::GetStreamingBounds

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2549 · prototype

```
FBox AActor::GetStreamingBounds() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311853)

<a id="sym-1300332"></a>

## AActor::ApplyWorldOffset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2562 · prototype

```
void AActor::ApplyWorldOffset(const FVector & InOffset,bool bWorldShift)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311857)

Комментарий исходника

```
Called by owning level to shift an actor location and all relevant data structures by specified delta
 
@param InOffset		Offset vector to shift actor location
@param bWorldShift	Whether this call is part of whole world shifting
```

<a id="sym-1300333"></a>

## AActor::IsLevelBoundsRelevant

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2565 · function

```
bool AActor::IsLevelBoundsRelevant() const
```

AST · строки 2565–2565

```
2565 Возвращает bRelevantForLevelBounds
```

<a id="sym-1300334"></a>

## AActor::IsHLODRelevant

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2568 · prototype

```
bool AActor::IsHLODRelevant() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312146)

Комментарий исходника

```
Indicates whether this actor contributes to the HLOD generation.
```

<a id="sym-1300335"></a>

## AActor::HasHLODRelevantComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2571 · prototype

```
bool AActor::HasHLODRelevantComponents() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312147)

Комментарий исходника

```
Indicates whether this actor can provide HLOD relevant components.
```

<a id="sym-1300336"></a>

## AActor::GetHLODRelevantComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2574 · prototype

```
TArray<UActorComponent * > AActor::GetHLODRelevantComponents() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312149)

Комментарий исходника

```
Return the list of components to use when building the HLOD representation of this actor.
```

<a id="sym-1300337"></a>

## AActor::SetLODParent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2581 · prototype

```
void AActor::SetLODParent(class UPrimitiveComponent * InLODParent,float InParentDrawDistance)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312152)

Комментарий исходника

```
Set LOD Parent component for all of our components, normally associated with an ALODActor. 
@param InLODParent			This component used to compute visibility when hierarchical LOD is enabled. 
@param InParentDrawDistance	Updates the MinDrawDistances of the LODParent
```

<a id="sym-1300338"></a>

## AActor::EditorApplyTranslation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2591 · prototype

```
void AActor::EditorApplyTranslation(const FVector & DeltaTranslation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312262)

Комментарий исходника

```
Called by ApplyDeltaToActor to perform an actor class-specific operation based on widget manipulation.
The default implementation is simply to translate the actor's location.
```

<a id="sym-1300339"></a>

## AActor::EditorApplyRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2597 · prototype

```
void AActor::EditorApplyRotation(const FRotator & DeltaRotation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312263)

Комментарий исходника

```
Called by ApplyDeltaToActor to perform an actor class-specific operation based on widget manipulation.
The default implementation is simply to modify the actor's rotation.
```

<a id="sym-1300340"></a>

## AActor::EditorApplyScale

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2603 · prototype

```
void AActor::EditorApplyScale(const FVector & DeltaScale,const FVector * PivotLocation,bool bAltDown,bool bShiftDown,bool bCtrlDown)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312264)

Комментарий исходника

```
Called by ApplyDeltaToActor to perform an actor class-specific operation based on widget manipulation.
The default implementation is simply to modify the actor's draw scale.
```

<a id="sym-1300341"></a>

## AActor::EditorApplyMirror

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2606 · prototype

```
void AActor::EditorApplyMirror(const FVector & MirrorScale,const FVector & PivotLocation)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312265)

Комментарий исходника

```
Called by MirrorActors to perform a mirroring operation on the actor
```

<a id="sym-1300342"></a>

## AActor::EditorGetUnderlyingActors

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2609 · prototype

```
void AActor::EditorGetUnderlyingActors(TSet<AActor * > & OutUnderlyingActors) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312266)

Комментарий исходника

```
Get underlying actors
```

<a id="sym-1300343"></a>

## AActor::IsHiddenEdAtStartup

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2613 · function

```
bool AActor::IsHiddenEdAtStartup() const
```

AST · строки 2613–2616

```
2615 Возвращает bHiddenEd
```

<a id="sym-1300344"></a>

## AActor::IsHiddenEd

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2620 · prototype

```
bool AActor::IsHiddenEd() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312267)

Комментарий исходника

```
Returns true if this actor is hidden in the editor viewports, also checking temporary flags.
```

<a id="sym-1300345"></a>

## AActor::SetIsTemporarilyHiddenInEditor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2627 · prototype

```
void AActor::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312268)

Комментарий исходника

```
Explicitly sets whether or not this actor is hidden in the editor for the duration of the current editor session
@param bIsHidden	True if the actor is hidden
```

<a id="sym-1300346"></a>

## AActor::SetIsHiddenEdLayer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2630 · prototype

```
bool AActor::SetIsHiddenEdLayer(bool bIsHiddenEdLayer)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312269)

Комментарий исходника

```
Changes bHiddenEdLayer flag and returns true if flag changed.
```

<a id="sym-1300347"></a>

## AActor::SupportsLayers

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2633 · prototype

```
bool AActor::SupportsLayers() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312270)

Комментарий исходника

```
Returns true if the actor supports modifications to its Layers property
```

<a id="sym-1300348"></a>

## AActor::IsForceExternalActorLevelReferenceForPIE

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2636 · prototype

```
bool AActor::IsForceExternalActorLevelReferenceForPIE() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312271)

Комментарий исходника

```
Returns if level should keep a reference to the external actor for PIE (used for always loaded actors).
```

<a id="sym-1300349"></a>

## AActor::SetForceExternalActorLevelReferenceForPIE

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2638 · function

```
void AActor::SetForceExternalActorLevelReferenceForPIE(bool bValue)
```

AST · строки 2638–2644

```
2640 Если (IsPackageExternal())
2642   Записывает в bForceExternalActorLevelReferenceForPIE значение bValue
```

<a id="sym-1300350"></a>

## AActor::GetIsSpatiallyLoaded

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2647 · prototype

```
bool AActor::GetIsSpatiallyLoaded() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311855)

Комментарий исходника

```
Returns true if this actor is spatially loaded.
```

<a id="sym-1300351"></a>

## AActor::SetIsSpatiallyLoaded

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2650 · function

```
void AActor::SetIsSpatiallyLoaded(bool bInIsSpatiallyLoaded)
```

AST · строки 2650–2657

```
2652 Если (bIsSpatiallyLoaded != bInIsSpatiallyLoaded)
2654   Вызывает check(CanChangeIsSpatiallyLoadedFlag())
2655   Записывает в bIsSpatiallyLoaded значение bInIsSpatiallyLoaded
```

<a id="sym-1300352"></a>

## AActor::CanChangeIsSpatiallyLoadedFlag

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2660 · prototype

```
bool AActor::CanChangeIsSpatiallyLoadedFlag() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311856)

Комментарий исходника

```
Returns true if this actor allows changing the spatially loaded flag.
```

<a id="sym-1300353"></a>

## AActor::GetIsSpatiallyLoadedPropertyName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2663 · function

```
const FName AActor::GetIsSpatiallyLoadedPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами AActor, bIsSpatiallyLoaded. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2663–2663

```
2663 Возвращает GET_MEMBER_NAME_CHECKED(AActor, bIsSpatiallyLoaded)
```

<a id="sym-1300354"></a>

## AActor::IsTemporarilyHiddenInEditor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2670 · prototype

```
bool AActor::IsTemporarilyHiddenInEditor(bool bIncludeParent=false) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312078)

Комментарий исходника

```
Returns whether or not this actor was explicitly hidden in the editor for the duration of the current editor session
@param bIncludeParent - Whether to recurse up child actor hierarchy or not
```

<a id="sym-1300355"></a>

## AActor::IsEditable

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2674 · prototype

```
bool AActor::IsEditable() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312272)

Комментарий исходника

```
Returns true if this actor is allowed to be displayed, selected and manipulated by the editor.
```

<a id="sym-1300356"></a>

## AActor::IsSelectable

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2678 · prototype

```
bool AActor::IsSelectable() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312273)

Комментарий исходника

```
Returns true if this actor can EVER be selected in a level in the editor.  Can be overridden by specific actors to make them unselectable.
```

<a id="sym-1300357"></a>

## AActor::IsListedInSceneOutliner

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2681 · prototype

```
bool AActor::IsListedInSceneOutliner() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312274)

Комментарий исходника

```
Returns true if this actor should be shown in the scene outliner
```

<a id="sym-1300358"></a>

## AActor::EditorCanAttachTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2684 · prototype

```
bool AActor::EditorCanAttachTo(const AActor * InParent,FText & OutReason) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312275)

Комментарий исходника

```
Returns true if this actor is allowed to be attached to the given actor
```

<a id="sym-1300359"></a>

## AActor::EditorCanAttachFrom

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2687 · prototype

```
bool AActor::EditorCanAttachFrom(const AActor * InChild,FText & OutReason) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312276)

Комментарий исходника

```
Returns true if this actor is allowed to be attached from the given actor
```

<a id="sym-1300360"></a>

## AActor::EditorCanDetachFrom

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2690 · function

```
bool AActor::EditorCanDetachFrom(const AActor * InParent,FText & OutReason) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2690–2690

```
2690 Возвращает true
```

<a id="sym-1300361"></a>

## AActor::GetSceneOutlinerParent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2693 · prototype

```
AActor * AActor::GetSceneOutlinerParent() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312277)

Комментарий исходника

```
Returns the actor attachement parent that should be used in the scene outliner
```

<a id="sym-1300362"></a>

## AActor::GetSceneOutlinerPackage

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2698 · prototype

```
UPackage * AActor::GetSceneOutlinerPackage() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312278)

<a id="sym-1300363"></a>

## AActor::GetSceneOutlinerItemPackage

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2702 · prototype

```
UPackage * AActor::GetSceneOutlinerItemPackage() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312279)

Комментарий исходника

```
Returns the actor item package that should be used in the scene outliner
```

<a id="sym-1300364"></a>

## AActor::GetSceneOutlinerTopParentPackage

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2705 · prototype

```
UPackage * AActor::GetSceneOutlinerTopParentPackage() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312280)

Комментарий исходника

```
Returns the actor top parent package that should be used in the scene outliner
```

<a id="sym-1300365"></a>

## AActor::ShouldExport

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2708 · function

```
bool AActor::ShouldExport()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2708–2708

```
2708 Возвращает true
```

<a id="sym-1300366"></a>

## AActor::ShouldImport

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2711 · function

```
bool AActor::ShouldImport(FStringView ActorPropString,bool IsMovingLevel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2711–2711

```
2711 Возвращает true
```

<a id="sym-1300367"></a>

## AActor::EditorReplacedActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2714 · prototype

```
void AActor::EditorReplacedActor(AActor * OldActor)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312312)

Комментарий исходника

```
Called by ReplaceSelectedActors to allow a new actor to copy properties from an old actor when it is replaced
```

<a id="sym-1300368"></a>

## AActor::CheckForErrors

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2720 · prototype

```
void AActor::CheckForErrors()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312316)

Комментарий исходника

```
Function that gets called from within Map_Check to allow this actor to check itself
for any potential errors and register them with map check dialog.
```

<a id="sym-1300369"></a>

## AActor::CheckForDeprecated

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2726 · prototype

```
void AActor::CheckForDeprecated()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312315)

Комментарий исходника

```
Function that gets called from within Map_Check to allow this actor to check itself
for any potential errors and register them with map check dialog.
```

<a id="sym-1300370"></a>

## AActor::GetDefaultActorLabel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2730 · prototype

```
FString AActor::GetDefaultActorLabel() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312292)

Комментарий исходника

```
Returns this actor's default label (does not include any numeric suffix).  Actor labels are only available in development builds.
```

<a id="sym-1300371"></a>

## AActor::GetActorLabel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2734 · prototype

```
const FString & AActor::GetActorLabel(bool bCreateIfNone=true) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312293)

Комментарий исходника

```
Returns this actor's current label.  Actor labels are only available in development builds.
```

<a id="sym-1300372"></a>

## AActor::SetActorLabel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2742 · prototype

```
void AActor::SetActorLabel(const FString & NewActorLabel,bool bMarkDirty=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312294)

Комментарий исходника

```
Assigns a new label to this actor.  Actor labels are only available in development builds.
@param	NewActorLabel	The new label string to assign to the actor.  If empty, the actor will have a default label.
@param	bMarkDirty		If true the actor's package will be marked dirty for saving.  Otherwise it will not be.  You should pass false for this parameter if dirtying is not allowed (like during loads)
```

<a id="sym-1300373"></a>

## AActor::ClearActorLabel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2745 · prototype

```
void AActor::ClearActorLabel()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312297)

Комментарий исходника

```
Advanced - clear the actor label.
```

<a id="sym-1300374"></a>

## AActor::SetInitialActorLabel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2748 · prototype

```
void AActor::SetInitialActorLabel(FStringView InitialLabel)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312295)

Комментарий исходника

```
Advanced - only to be called by UWorld::SpawnActor to set an initial label for this actor
```

<a id="sym-1300375"></a>

## AActor::IsActorLabelEditable

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2754 · prototype

```
bool AActor::IsActorLabelEditable() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312296)

Комментарий исходника

```
Returns if this actor's current label is editable.  Actor labels are only available in development builds.
@return	The editable status of the actor's label
```

<a id="sym-1300376"></a>

## AActor::GetFolderPath

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2758 · prototype

```
FName AActor::GetFolderPath() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312306)

Комментарий исходника

```
Returns this actor's folder path. Actor folder paths are only available in development builds.
```

<a id="sym-1300377"></a>

## AActor::GetFolderGuid

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2764 · prototype

```
FGuid AActor::GetFolderGuid(bool bDirectAccess=false) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312305)

Комментарий исходника

```
Returns actor folder guid. If level is not using actor folder objects, returns an invalid guid. 
@param bDirectAccess If true, returns the raw value without testing if level uses Actor Folders.
```

<a id="sym-1300378"></a>

## AActor::GetFolderRootObject

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2767 · prototype

```
FFolder::FRootObject AActor::GetFolderRootObject() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312299)

Комментарий исходника

```
Returns the actor's folder root object. Null, is interpreted as the actor's world.
```

<a id="sym-1300379"></a>

## AActor::FixupActorFolder

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2770 · prototype

```
void AActor::FixupActorFolder()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312304)

Комментарий исходника

```
Detects and fixes invalid actor folder
```

<a id="sym-1300380"></a>

## AActor::CreateOrUpdateActorFolder

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2773 · prototype

```
bool AActor::CreateOrUpdateActorFolder()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312302)

Комментарий исходника

```
Creates or updates actor's folder object if necessary. Returns false if an error occured while creating folder.
```

<a id="sym-1300381"></a>

## AActor::GetFolder

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2776 · prototype

```
FFolder AActor::GetFolder() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312298)

Комментарий исходника

```
Returns a FFolder that contains the actor  folder path and its folder root object.
```

<a id="sym-1300382"></a>

## AActor::SetFolderPath

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2783 · prototype

```
void AActor::SetFolderPath(const FName & NewFolderPath)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312307)

Комментарий исходника

```
Assigns a new folder to this actor. Actor folder paths are only available in development builds.
@param	NewFolderPath		The new folder to assign to the actor.
```

<a id="sym-1300383"></a>

## AActor::SetFolderPath_Recursively

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2789 · prototype

```
void AActor::SetFolderPath_Recursively(const FName & NewFolderPath)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312310)

Комментарий исходника

```
Assigns a new folder to this actor and any attached children. Actor folder paths are only available in development builds.
@param	NewFolderPath		The new folder to assign to the actors.
```

<a id="sym-1300384"></a>

## AActor::GetReferencedContentObjects

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2796 · prototype

```
bool AActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312317)

Комментарий исходника

```
Used by the "Sync to Content Browser" right-click menu option in the editor.
@param	Objects	Array to add content object references to.
@return	Whether the object references content (all overrides of this function should return true)
```

<a id="sym-1300385"></a>

## AActor::GetSoftReferencedContentObjects

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2799 · prototype

```
bool AActor::GetSoftReferencedContentObjects(TArray<FSoftObjectPath> & SoftObjects) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312318)

Комментарий исходника

```
Similar to GetReferencedContentObjects, but for soft referenced objects
```

<a id="sym-1300386"></a>

## AActor::OpenAssetEditor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2802 · function

```
bool AActor::OpenAssetEditor()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2802–2802

```
2802 Возвращает false
```

<a id="sym-1300387"></a>

## AActor::GetNumUncachedStaticLightingInteractions

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2805 · prototype

```
const int32 AActor::GetNumUncachedStaticLightingInteractions() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312129)

Комментарий исходника

```
Returns NumUncachedStaticLightingInteractions for this actor
```

<a id="sym-1300388"></a>

## AActor::GetCustomIconName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2808 · function

```
FName AActor::GetCustomIconName() const
```

AST · строки 2808–2808

```
2808 Возвращает NAME_None
```

<a id="sym-1300389"></a>

## AActor::ShouldCookOptimizedBPComponentData

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2811 · function

```
bool AActor::ShouldCookOptimizedBPComponentData() const
```

AST · строки 2811–2814

```
2813 Возвращает bOptimizeBPComponentData
```

<a id="sym-1300390"></a>

## AActor::SetBrowseToAssetOverride

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2818 · prototype

```
void AActor::SetBrowseToAssetOverride(const FString & PackageName)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311815)

Комментарий исходника

```
Sets metadata on the Actor that allows it to point to a different asset than its source when browsing in the Content Browser
```

<a id="sym-1300391"></a>

## AActor::GetBrowseToAssetOverride

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2821 · prototype

```
const FString & AActor::GetBrowseToAssetOverride() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311816)

Комментарий исходника

```
Gets metadata on the Actor that says which package to show in the Content Browser when browsing to it, or an empty string if there is no override
```

<a id="sym-1300392"></a>

## AActor::GetNetPriority

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2835 · prototype

```
float AActor::GetNetPriority(const FVector & ViewPos,const FVector & ViewDir,class AActor * Viewer,AActor * ViewTarget,UActorChannel * InChannel,float Time,bool bLowBandwidth)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312466)

Комментарий исходника

```
Function used to prioritize actors when deciding which to replicate
@param ViewPos		Position of the viewer
@param ViewDir		Vector direction of viewer
@param Viewer		"net object" owned by the client for whom net priority is being determined (typically player controller)
@param ViewTarget	The actor that is currently being viewed/controlled by Viewer, usually a pawn
@param InChannel		Channel on which this actor is being replicated.
@param Time			Time since actor was last replicated
@param bLowBandwidth True if low bandwidth of viewer
@return				Priority of this actor for replication, higher is more important
```

<a id="sym-1300393"></a>

## AActor::GetReplayPriority

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2847 · prototype

```
float AActor::GetReplayPriority(const FVector & ViewPos,const FVector & ViewDir,class AActor * Viewer,AActor * ViewTarget,UActorChannel * const InChannel,float Time)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312467)

Комментарий исходника

```
Similar to GetNetPriority, but will only be used for prioritizing actors while recording a replay.
@param ViewPos		Position of the viewer
@param ViewDir		Vector direction of viewer
@param Viewer		"net object" owned by the client for whom net priority is being determined (typically player controller)
@param ViewTarget	The actor that is currently being viewed/controlled by Viewer, usually a pawn
@param InChannel		Channel on which this actor is being replicated.
@param Time			Time since actor was last replicated
@return				Priority of this actor for replays, higher is more important
```

<a id="sym-1300394"></a>

## AActor::GetNetDormancy

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2850 · prototype

```
bool AActor::GetNetDormancy(const FVector & ViewPos,const FVector & ViewDir,class AActor * Viewer,AActor * ViewTarget,UActorChannel * InChannel,float Time,bool bLowBandwidth)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312468)

Комментарий исходника

```
Returns true if the actor should be dormant for a specific net connection. Only checked for DORM_DormantPartial
```

<a id="sym-1300395"></a>

## AActor::OnActorChannelOpen

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2857 · function

```
void AActor::OnActorChannelOpen(class FInBunch & InBunch,class UNetConnection * Connection)
```

Границы Ctags · строки 2857–2857

```
2857 Пустое тело функции.
```

<a id="sym-1300396"></a>

## AActor::UseShortConnectTimeout

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2864 · function

```
bool AActor::UseShortConnectTimeout() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2864–2864

```
2864 Возвращает false
```

<a id="sym-1300397"></a>

## AActor::OnSerializeNewActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2870 · function

```
void AActor::OnSerializeNewActor(class FOutBunch & OutBunch)
```

Границы Ctags · строки 2870–2870

```
2870 Пустое тело функции.
```

<a id="sym-1300398"></a>

## AActor::OnNetCleanup

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2876 · function

```
void AActor::OnNetCleanup(class UNetConnection * Connection)
```

Границы Ctags · строки 2876–2876

```
2876 Пустое тело функции.
```

<a id="sym-1300399"></a>

## AActor::ExchangeNetRoles

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2879 · prototype

```
void AActor::ExchangeNetRoles(bool bRemoteOwner)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312027)

Комментарий исходника

```
Swaps Role and RemoteRole if client
```

<a id="sym-1300400"></a>

## AActor::SwapRoles

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2882 · prototype

```
void AActor::SwapRoles()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312028)

Комментарий исходника

```
Calls this to swap the Role and RemoteRole.  Only call this if you know what you're doing!
```

<a id="sym-1300401"></a>

## AActor::RegisterAllActorTickFunctions

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2890 · prototype

```
void AActor::RegisterAllActorTickFunctions(bool bRegister,bool bDoComponents)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311860)

Комментарий исходника

```
When called, will call the virtual call chain to register all of the tick functions for both the actor and optionally all components
Do not override this function or make it virtual
@param bRegister - true to register, false, to unregister
@param bDoComponents - true to also apply the change to all components
```

<a id="sym-1300402"></a>

## AActor::SetActorTickEnabled

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2898 · prototype

```
void AActor::SetActorTickEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311861)

Комментарий исходника

```
Set this actor's tick functions to be enabled or disabled. Only has an effect if the function is registered
This only modifies the tick function on actor itself
@param	bEnabled	Whether it should be enabled or not
```

<a id="sym-1300403"></a>

## AActor::IsActorTickEnabled

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2902 · prototype

```
bool AActor::IsActorTickEnabled() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311862)

Комментарий исходника

```
Returns whether this actor has tick enabled or not
```

<a id="sym-1300404"></a>

## AActor::SetActorTickInterval

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2909 · prototype

```
void AActor::SetActorTickInterval(float TickInterval)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311863)

Комментарий исходника

```
Sets the tick interval of this actor's primary tick function. Will not enable a disabled tick function. Takes effect on next tick. 
@param TickInterval	The rate at which this actor should be ticking
```

<a id="sym-1300405"></a>

## AActor::GetActorTickInterval

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2913 · prototype

```
float AActor::GetActorTickInterval() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311864)

Комментарий исходника

```
Returns the tick interval of this actor's primary tick function
```

<a id="sym-1300406"></a>

## AActor::TickActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2921 · prototype

```
void AActor::TickActor(float DeltaTime,enum ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311875)

Комментарий исходника

```
Dispatches the once-per frame Tick() function for this actor
@param	DeltaTime			The time slice of this tick
@param	TickType			The type of tick that is happening
@param	ThisTickFunction	The tick function that is firing, useful for getting the completion handle
```

<a id="sym-1300407"></a>

## AActor::AsyncPhysicsTickActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2930 · function

```
void AActor::AsyncPhysicsTickActor(float DeltaTime,float SimTime)
```

Передаёт управление ReceiveAsyncPhysicsTick с аргументами DeltaTime, SimTime. Сам вызов записан как отдельная инструкция.

AST · строки 2930–2930

```
2930 Вызывает ReceiveAsyncPhysicsTick(DeltaTime, SimTime)
```

<a id="sym-1300408"></a>

## AActor::PostActorCreated

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2937 · prototype

```
void AActor::PostActorCreated()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311882)

Комментарий исходника

```
Called when an actor is done spawning into the world (from UWorld::SpawnActor), both in the editor and during gameplay
For actors with a root component, the location and rotation will have already been set.
This is called before calling construction scripts, but after native components have been created
```

<a id="sym-1300409"></a>

## AActor::LifeSpanExpired

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2940 · prototype

```
void AActor::LifeSpanExpired()
```

[Подробный разбор функции](../Жизненный-цикл-актора.md)

[Разбор связанной реализации](symbols-1313.md#sym-1312115)

Комментарий исходника

```
Called when the lifespan of an actor expires (if it has one).
```

<a id="sym-1300410"></a>

## AActor::PreNetReceive

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2943 · prototype

```
void AActor::PreNetReceive()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312469)

Комментарий исходника

```
Always called immediately before properties are received from the remote.
```

<a id="sym-1300411"></a>

## AActor::PostNetReceive

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2946 · prototype

```
void AActor::PostNetReceive()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312470)

Комментарий исходника

```
Always called immediately after properties are received from the remote.
```

<a id="sym-1300412"></a>

## AActor::PostNetReceiveRole

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2949 · prototype

```
void AActor::PostNetReceiveRole()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312471)

Комментарий исходника

```
Always called immediately after a new Role is received from the remote.
```

<a id="sym-1300413"></a>

## AActor::IsNameStableForNetworking

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2952 · prototype

```
bool AActor::IsNameStableForNetworking() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312507)

Комментарий исходника

```
IsNameStableForNetworking means an object can be referred to its path name (relative to outer) over the network
```

<a id="sym-1300414"></a>

## AActor::IsSupportedForNetworking

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2955 · prototype

```
bool AActor::IsSupportedForNetworking() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312508)

Комментарий исходника

```
IsSupportedForNetworking means an object can be referenced over the network
```

<a id="sym-1300415"></a>

## AActor::PostNetInit

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2958 · prototype

```
void AActor::PostNetInit()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312026)

Комментарий исходника

```
Always called immediately after spawning and reading in replicated properties
```

<a id="sym-1300416"></a>

## AActor::OnRep_ReplicatedMovement

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2962 · prototype

```
void AActor::OnRep_ReplicatedMovement()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312472)

Комментарий исходника

```
ReplicatedMovement struct replication event
```

<a id="sym-1300417"></a>

## AActor::PostNetReceiveLocationAndRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2965 · prototype

```
void AActor::PostNetReceiveLocationAndRotation()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312473)

Комментарий исходника

```
Update location and rotation from ReplicatedMovement. Not called for simulated physics!
```

<a id="sym-1300418"></a>

## AActor::PostNetReceiveVelocity

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2968 · prototype

```
void AActor::PostNetReceiveVelocity(const FVector & NewVelocity)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312474)

Комментарий исходника

```
Update velocity - typically from ReplicatedMovement, not called for simulated physics!
```

<a id="sym-1300419"></a>

## AActor::PostNetReceivePhysicState

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2971 · prototype

```
void AActor::PostNetReceivePhysicState()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312475)

Комментарий исходника

```
Update and smooth simulated physic state, replaces PostNetReceiveLocation() and PostNetReceiveVelocity()
```

<a id="sym-1300420"></a>

## AActor::SetFakeNetPhysicsState

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2976 · prototype

```
void AActor::SetFakeNetPhysicsState(bool bShouldSleep)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312476)

Комментарий исходника

```
Set the current state as a faked networked physics state for physics replication
Limited for use with actors using EPhysicsReplicationMode::PredictiveInterpolation only.
@param bShouldSleep  Should the replication force the object to sleep
```

<a id="sym-1300421"></a>

## AActor::SyncReplicatedPhysicsSimulation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2980 · prototype

```
void AActor::SyncReplicatedPhysicsSimulation()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312477)

Комментарий исходника

```
Sync IsSimulatingPhysics() with ReplicatedMovement.bRepPhysics
```

<a id="sym-1300422"></a>

## AActor::SetOwner

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2988 · prototype

```
void AActor::SetOwner(AActor * NewOwner)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311917)

Комментарий исходника

```
Set the owner of this Actor, used primarily for network replication. 
@param NewOwner	The Actor who takes over ownership of this Actor
```

<a id="sym-1300423"></a>

## AActor::GetOwner

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2992 · prototype

```
AActor * AActor::GetOwner() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300722)

Комментарий исходника

```
Get the owner of this Actor, used primarily for network replication.
```

<a id="sym-1300424"></a>

## AActor::GetOwner

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 2996 · function

```
T * AActor::GetOwner() const
```

AST · строки 2996–2999

```
2998 Возвращает Cast<T>(GetOwner())
```

<a id="sym-1300425"></a>

## AActor::CheckStillInWorld

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3005 · prototype

```
bool AActor::CheckStillInWorld()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311894)

Комментарий исходника

```
This will check to see if the Actor is still in the world.  It will check things like
the KillZ, outside world bounds, etc. and handle the situation.
```

<a id="sym-1300426"></a>

## AActor::IsDataValid

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3009 · prototype

```
EDataValidationResult AActor::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312319)

Комментарий исходника

```
Returns Valid if this object has data validation rules set up for it and the data for this object is valid. Returns Invalid if it does not pass the rules. Returns NotValidated if no rules are set for this object.
```

<a id="sym-1300427"></a>

## AActor::ClearComponentOverlaps

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3020 · prototype

```
void AActor::ClearComponentOverlaps()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311896)

Комментарий исходника

```
Dispatch all EndOverlap for all of the Actor's PrimitiveComponents. 
Generally used when removing the Actor from the world.
```

<a id="sym-1300428"></a>

## AActor::UpdateOverlaps

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3026 · prototype

```
void AActor::UpdateOverlaps(bool bDoNotifies=true)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311897)

Комментарий исходника

```
Queries world and updates overlap detection state for this actor.
@param bDoNotifies		True to dispatch being/end overlap notifications when these events occur.
```

<a id="sym-1300429"></a>

## AActor::IsOverlappingActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3034 · prototype

```
bool AActor::IsOverlappingActor(const AActor * Other) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311898)

Комментарий исходника

```
Check whether any component of this Actor is overlapping any component of another Actor.
@param Other The other Actor to test against
@return Whether any component of this Actor is overlapping any component of another Actor.
```

<a id="sym-1300430"></a>

## AActor::IsRootComponentStatic

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3037 · prototype

```
bool AActor::IsRootComponentStatic() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311942)

Комментарий исходника

```
See if the root component has ModifyFrequency of MF_Static
```

<a id="sym-1300431"></a>

## AActor::IsRootComponentStationary

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3040 · prototype

```
bool AActor::IsRootComponentStationary() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311943)

Комментарий исходника

```
See if the root component has Mobility of EComponentMobility::Stationary
```

<a id="sym-1300432"></a>

## AActor::IsRootComponentMovable

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3043 · prototype

```
bool AActor::IsRootComponentMovable() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311944)

Комментарий исходника

```
See if the root component has Mobility of EComponentMobility::Movable
```

<a id="sym-1300433"></a>

## AActor::GetPhysicsVolume

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3046 · prototype

```
APhysicsVolume * AActor::GetPhysicsVolume() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311945)

Комментарий исходника

```
Get the physics volume that is currently applied to this Actor (there can only ever be one)
```

<a id="sym-1300434"></a>

## AActor::CanEverTick

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3052 · function

```
bool AActor::CanEverTick() const
```

AST · строки 3052–3052

```
3052 Возвращает PrimaryActorTick.bCanEverTick
```

<a id="sym-1300435"></a>

## AActor::Tick

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3060 · prototype

```
void AActor::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311876)

Комментарий исходника

```
Function called every frame on this Actor. Override this function to implement custom logic to be executed every frame.
Note that Tick is disabled by default, and you will need to check PrimaryActorTick.bCanEverTick is set to true to enable it.

@param	DeltaSeconds	Game time elapsed during last frame modified by the time dilation
```

<a id="sym-1300436"></a>

## AActor::ShouldTickIfViewportsOnly

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3063 · prototype

```
bool AActor::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311877)

Комментарий исходника

```
If true, actor is ticked even if TickType==LEVELTICK_ViewportsOnly
```

<a id="sym-1300437"></a>

## AActor::IsWithinNetRelevancyDistance

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3077 · prototype

```
bool AActor::IsWithinNetRelevancyDistance(const FVector & SrcLocation) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312478)

Комментарий исходника

```
Determines whether or not the distance between the given SrcLocation and the Actor's location
is within the net relevancy distance. Actors outside relevancy distance may not be replicated.

@param SrcLocation	Location to test against.
@return True if the actor is within net relevancy distance, false otherwise.
```

<a id="sym-1300438"></a>

## AActor::IsNetRelevantFor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3089 · prototype

```
bool AActor::IsNetRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312479)

Комментарий исходника

```
Checks to see if this actor is relevant for a specific network connection

@param RealViewer - is the "controlling net object" associated with the client for which network relevancy is being checked (typically player controller)
@param ViewTarget - is the Actor being used as the point of view for the RealViewer
@param SrcLocation - is the viewing location

@return bool - true if this actor is network relevant to the client associated with RealViewer
```

<a id="sym-1300439"></a>

## AActor::IsReplayRelevantFor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3100 · prototype

```
bool AActor::IsReplayRelevantFor(const AActor * RealViewer,const AActor * ViewTarget,const FVector & SrcLocation,const float CullDistanceSquared) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312480)

Комментарий исходника

```
Checks to see if this actor is relevant for a recorded replay

@param RealViewer - is the "controlling net object" associated with the client for which network relevancy is being checked (typically player controller)
@param ViewTarget - is the Actor being used as the point of view for the RealViewer
@param SrcLocation - is the viewing location

@return bool - true if this actor is replay relevant to the client associated with RealViewer
```

<a id="sym-1300440"></a>

## AActor::IsRelevancyOwnerFor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3111 · prototype

```
bool AActor::IsRelevancyOwnerFor(const AActor * ReplicatedActor,const AActor * ActorOwner,const AActor * ConnectionActor) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311947)

Комментарий исходника

```
Check if this actor is the owner when doing relevancy checks for actors marked bOnlyRelevantToOwner

@param ReplicatedActor - the actor we're doing a relevancy test on
@param ActorOwner - the owner of ReplicatedActor
@param ConnectionActor - the controller of the connection that we're doing relevancy checks for

@return bool - true if this actor should be considered the owner
```

<a id="sym-1300441"></a>

## AActor::PostSpawnInitialize

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3114 · prototype

```
void AActor::PostSpawnInitialize(FTransform const & SpawnTransform,AActor * InOwner,APawn * InInstigator,bool bRemoteOwned,bool bNoFail,bool bDeferConstruction,ESpawnActorScaleMethod TransformScaleMethod=ESpawnActorScaleMethod::MultiplyWithRoot)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312019)

Комментарий исходника

```
Called after the actor is spawned in the world.  Responsible for setting up actor for play.
```

<a id="sym-1300442"></a>

## AActor::FinishSpawning

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3117 · prototype

```
void AActor::FinishSpawning(const FTransform & Transform,bool bIsDefaultTransform=false,const FComponentInstanceDataCache * InstanceDataCache=nullptr,ESpawnActorScaleMethod TransformScaleMethod=ESpawnActorScaleMethod::OverrideRootScale)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312020)

Комментарий исходника

```
Called to finish the spawning process, generally in the case of deferred spawning
```

<a id="sym-1300443"></a>

## AActor::PostActorConstruction

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3120 · prototype

```
void AActor::PostActorConstruction()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312021)

Комментарий исходника

```
Called after the actor has run its construction. Responsible for finishing the actor spawn process.
```

<a id="sym-1300444"></a>

## AActor::PreInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3124 · prototype

```
void AActor::PreInitializeComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312119)

Комментарий исходника

```
Called right before components are initialized, only called during gameplay
```

<a id="sym-1300445"></a>

## AActor::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3127 · prototype

```
void AActor::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312118)

Комментарий исходника

```
Allow actors to initialize themselves on the C++ side after all of their components have been initialized, only called during gameplay
```

<a id="sym-1300446"></a>

## AActor::DispatchPhysicsCollisionHit

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3131 · prototype

```
void AActor::DispatchPhysicsCollisionHit(const struct FRigidBodyCollisionInfo & MyInfo,const struct FRigidBodyCollisionInfo & OtherInfo,const FCollisionImpactData & RigidCollisionData)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312077)

Комментарий исходника

```
Dispatches ReceiveHit virtual and OnComponentHit delegate
```

<a id="sym-1300447"></a>

## AActor::GetNetOwner

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3134 · prototype

```
const AActor * AActor::GetNetOwner() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300723)

Комментарий исходника

```
Return the actor responsible for replication, if any. Typically the player controller
```

<a id="sym-1300448"></a>

## AActor::GetNetOwningPlayer

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3137 · prototype

```
class:UPlayer * AActor::GetNetOwningPlayer()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311873)

Комментарий исходника

```
Return the owning UPlayer (if any) of this actor if it's role is ROLE_Authority. This will be a local player, a net connection, or nullptr.
```

<a id="sym-1300449"></a>

## AActor::GetNetOwningPlayerAnyRole

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3140 · prototype

```
class:UPlayer * AActor::GetNetOwningPlayerAnyRole()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311872)

Комментарий исходника

```
Return the owning UPlayer (if any) of this actor, regardless of it's current role. This will be a local player, a net connection, or nullptr.
```

<a id="sym-1300450"></a>

## AActor::GetNetConnection

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3146 · prototype

```
class:UNetConnection * AActor::GetNetConnection() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311871)

Комментарий исходника

```
Get the owning connection used for communicating between client/server 
@return NetConnection to the client or server for this actor
```

<a id="sym-1300451"></a>

## AActor::DestroyNetworkActorHandled

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3154 · prototype

```
bool AActor::DestroyNetworkActorHandled()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311874)

Комментарий исходника

```
Called by DestroyActor(), gives actors a chance to op out of actor destruction
Used by network code to have the net connection timeout/cleanup first

@return true if DestroyActor() should not continue with actor destruction, false otherwise
```

<a id="sym-1300452"></a>

## AActor::GetNetMode

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3160 · prototype

```
ENetMode AActor::GetNetMode() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300725)

Комментарий исходника

```
Get the network mode (dedicated server, client, standalone, etc) for this actor.
@see IsNetMode()
```

<a id="sym-1300453"></a>

## AActor::IsNetMode

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3167 · prototype

```
bool AActor::IsNetMode(ENetMode Mode) const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300726)

Комментарий исходника

```
Test whether net mode is the given mode.
In optimized non-editor builds this can be more efficient than GetNetMode()
because it can check the static build flags without considering PIE.
```

<a id="sym-1300454"></a>

## AActor::GetNetDriver

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3170 · prototype

```
class:UNetDriver * AActor::GetNetDriver() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312073)

Комментарий исходника

```
Returns the net driver that this actor is bound to, may be null
```

<a id="sym-1300455"></a>

## AActor::SetNetDormancy

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3174 · prototype

```
void AActor::SetNetDormancy(ENetDormancy NewDormancy)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311949)

Комментарий исходника

```
Puts actor in dormant networking state
```

<a id="sym-1300456"></a>

## AActor::FlushNetDormancy

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3178 · prototype

```
void AActor::FlushNetDormancy()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311950)

Комментарий исходника

```
Forces dormant actor to replicate but doesn't change NetDormancy state (i.e., they will go dormant again if left dormant)
```

<a id="sym-1300457"></a>

## AActor::ForcePropertyCompare

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3181 · prototype

```
void AActor::ForcePropertyCompare()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311951)

Комментарий исходника

```
Forces properties on this actor to do a compare for one frame (rather than share shadow state)
```

<a id="sym-1300458"></a>

## AActor::IsChildActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3185 · prototype

```
bool AActor::IsChildActor() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312089)

Комментарий исходника

```
Returns whether this Actor was spawned by a child actor component
```

<a id="sym-1300459"></a>

## AActor::IsSelectionParentOfAttachedActors

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3188 · prototype

```
bool AActor::IsSelectionParentOfAttachedActors() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312079)

Комментарий исходника

```
Returns whether this actor can select its attached actors
```

<a id="sym-1300460"></a>

## AActor::IsSelectionChild

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3191 · prototype

```
bool AActor::IsSelectionChild() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312080)

Комментарий исходника

```
Returns whether this Actor is part of another's actor selection
```

<a id="sym-1300461"></a>

## AActor::GetSelectionParent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3194 · prototype

```
AActor * AActor::GetSelectionParent() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312081)

Комментарий исходника

```
Returns immediate selection parent
```

<a id="sym-1300462"></a>

## AActor::GetRootSelectionParent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3197 · prototype

```
AActor * AActor::GetRootSelectionParent() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312083)

Комментарий исходника

```
Returns top most selection parent
```

<a id="sym-1300463"></a>

## AActor::SupportsSubRootSelection

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3200 · prototype

```
bool AActor::SupportsSubRootSelection() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312082)

Комментарий исходника

```
Returns true if actor can be selected as a sub selection of its root selection parent
```

<a id="sym-1300464"></a>

## AActor::IsActorOrSelectionParentSelected

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3203 · prototype

```
bool AActor::IsActorOrSelectionParentSelected() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312084)

Комментарий исходника

```
Returns if actor or selection parent is selected
```

<a id="sym-1300465"></a>

## AActor::PushSelectionToProxies

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3206 · prototype

```
void AActor::PushSelectionToProxies()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312085)

Комментарий исходника

```
Push Selection to actor
```

<a id="sym-1300466"></a>

## AActor::PushLevelInstanceEditingStateToProxies

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3210 · prototype

```
void AActor::PushLevelInstanceEditingStateToProxies(bool bInEditingState)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312087)

Комментарий исходника

```
Push Foundation Editing state to primitive scene proxy
```

<a id="sym-1300467"></a>

## AActor::GetAllChildActors

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3218 · prototype

```
void AActor::GetAllChildActors(TArray<AActor * > & ChildActors,bool bIncludeDescendants=true) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312092)

Комментарий исходника

```
Returns a list of all actors spawned by our Child Actor Components, including children of children. 
This does not return the contents of the Children array
```

<a id="sym-1300468"></a>

## AActor::GetParentComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3222 · prototype

```
UChildActorComponent * AActor::GetParentComponent() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312090)

Комментарий исходника

```
If this Actor was created by a Child Actor Component returns that Child Actor Component
```

<a id="sym-1300469"></a>

## AActor::GetParentActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3226 · prototype

```
AActor * AActor::GetParentActor() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312091)

Комментарий исходника

```
If this Actor was created by a Child Actor Component returns the Actor that owns that Child Actor Component
```

<a id="sym-1300470"></a>

## AActor::RegisterAllComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3229 · prototype

```
void AActor::RegisterAllComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312095)

Комментарий исходника

```
Ensure that all the components in the Components array are registered
```

<a id="sym-1300471"></a>

## AActor::PreRegisterAllComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3232 · prototype

```
void AActor::PreRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312009)

Комментарий исходника

```
Called before all the components in the Components array are registered, called both in editor and during gameplay
```

<a id="sym-1300472"></a>

## AActor::PostRegisterAllComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3238 · prototype

```
void AActor::PostRegisterAllComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312010)

Комментарий исходника

```
Called after all the components in the Components array are registered, called both in editor and during gameplay.
bHasRegisteredAllComponents must be set true prior to calling this function.
```

<a id="sym-1300473"></a>

## AActor::HasDeferredComponentRegistration

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3241 · function

```
bool AActor::HasDeferredComponentRegistration() const
```

AST · строки 3241–3241

```
3241 Возвращает bHasDeferredComponentRegistration
```

<a id="sym-1300474"></a>

## AActor::HasValidRootComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3244 · prototype

```
bool AActor::HasValidRootComponent() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312102)

Комментарий исходника

```
Returns true if Actor has a registered root component
```

<a id="sym-1300475"></a>

## AActor::UnregisterAllComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3250 · prototype

```
void AActor::UnregisterAllComponents(bool bForReregister=false)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312093)

Комментарий исходника

```
Unregister all currently registered components
@param bForReregister If true, RegisterAllComponents will be called immediately after this so some slow operations can be avoided
```

<a id="sym-1300476"></a>

## AActor::PostUnregisterAllComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3253 · prototype

```
void AActor::PostUnregisterAllComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312094)

Комментарий исходника

```
Called after all currently registered components are cleared
```

<a id="sym-1300477"></a>

## AActor::ReregisterAllComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3256 · prototype

```
void AActor::ReregisterAllComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312104)

Комментарий исходника

```
Will reregister all components on this actor. Does a lot of work - should only really be used in editor, generally use UpdateComponentTransforms or MarkComponentsRenderStateDirty.
```

<a id="sym-1300478"></a>

## AActor::HandleRegisterComponentWithWorld

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3259 · prototype

```
void AActor::HandleRegisterComponentWithWorld(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312110)

Комментарий исходника

```
Finish initializing the component and register tick functions and beginplay if it's the proper time to do so.
```

<a id="sym-1300479"></a>

## AActor::IncrementalRegisterComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3267 · prototype

```
bool AActor::IncrementalRegisterComponents(int32 NumComponentsToRegister,FRegisterComponentContext * Context=nullptr)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312101)

Комментарий исходника

```
Incrementally registers components associated with this actor, used during level streaming

@param NumComponentsToRegister  Number of components to register in this run, 0 for all
@return true when all components were registered for this actor
```

<a id="sym-1300480"></a>

## AActor::MarkComponentsRenderStateDirty

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3270 · prototype

```
void AActor::MarkComponentsRenderStateDirty()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312107)

Комментарий исходника

```
Flags all component's render state as dirty
```

<a id="sym-1300481"></a>

## AActor::UpdateComponentTransforms

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3273 · prototype

```
void AActor::UpdateComponentTransforms()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312105)

Комментарий исходника

```
Update all components transforms
```

<a id="sym-1300482"></a>

## AActor::UpdateComponentVisibility

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3276 · prototype

```
void AActor::UpdateComponentVisibility()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312106)

Комментарий исходника

```
Update all components visibility state
```

<a id="sym-1300483"></a>

## AActor::InitializeComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3279 · prototype

```
void AActor::InitializeComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312108)

Комментарий исходника

```
Iterate over components array and call InitializeComponent, which happens once per actor
```

<a id="sym-1300484"></a>

## AActor::UninitializeComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3282 · prototype

```
void AActor::UninitializeComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312109)

Комментарий исходника

```
Iterate over components array and call UninitializeComponent, called when the actor is ending play
```

<a id="sym-1300485"></a>

## AActor::DrawDebugComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3285 · prototype

```
void AActor::DrawDebugComponents(FColor const & BaseColor=FColor::White) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312111)

Комментарий исходника

```
Debug rendering to visualize the component tree for this actor.
```

<a id="sym-1300486"></a>

## AActor::MarkComponentsAsGarbage

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3291 · prototype

```
void AActor::MarkComponentsAsGarbage(bool bModify=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312103)

Комментарий исходника

```
Called to mark all components as garbage when the actor is being destroyed

 @param bModify if True, Modify will be called on actor before marking components
```

<a id="sym-1300487"></a>

## AActor::IsPendingKillPending

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3298 · function

```
bool AActor::IsPendingKillPending() const
```

AST · строки 3298–3301

```
3300 Возвращает bActorIsBeingDestroyed || !IsValidChecked(this)
```

<a id="sym-1300488"></a>

## AActor::InvalidateLightingCache

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3304 · function

```
void AActor::InvalidateLightingCache()
```

AST · строки 3304–3310

```
3306 Если (GIsEditor && !GIsDemoMode)
3308   Вызывает InvalidateLightingCacheDetailed(false)
```

<a id="sym-1300489"></a>

## AActor::InvalidateLightingCacheDetailed

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3313 · prototype

```
void AActor::InvalidateLightingCacheDetailed(bool bTranslationOnly)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312112)

Комментарий исходника

```
Invalidates anything produced by the last lighting build.
```

<a id="sym-1300490"></a>

## AActor::TeleportTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3326 · prototype

```
bool AActor::TeleportTo(const FVector & DestLocation,const FRotator & DestRotation,bool bIsATest=false,bool bNoCheck=false)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311823)

Комментарий исходника

```
Used for adding actors to levels or teleporting them to a new location.
The result of this function is independent of the actor's current location and rotation.
If the actor doesn't fit exactly at the location specified, tries to slightly move it out of walls and such if bNoCheck is false.

@param DestLocation The target destination point
@param DestRotation The target rotation at the destination
@param bIsATest is true if this is a test movement, which shouldn't cause any notifications (used by AI pathfinding, for example)
@param bNoCheck is true if we should skip checking for encroachment in the world or other actors
@return true if the actor has been successfully moved, or false if it couldn't fit.
```

<a id="sym-1300491"></a>

## AActor::K2_TeleportTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3336 · prototype

```
bool AActor::K2_TeleportTo(FVector DestLocation,FRotator DestRotation)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311824)

Комментарий исходника

```
Teleport this actor to a new location. If the actor doesn't fit exactly at the location specified, tries to slightly move it out of walls and such.

@param DestLocation The target destination point
@param DestRotation The target rotation at the destination
@return true if the actor has been successfully moved, or false if it couldn't fit.
```

<a id="sym-1300492"></a>

## AActor::TeleportSucceeded

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3339 · function

```
void AActor::TeleportSucceeded(bool bIsATest)
```

AST · строки 3339–3339

```
3339 Пустое тело функции.
```

<a id="sym-1300493"></a>

## AActor::ActorLineTraceSingle

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3350 · prototype

```
bool AActor::ActorLineTraceSingle(struct FHitResult & OutHit,const FVector & Start,const FVector & End,ECollisionChannel TraceChannel,const struct FCollisionQueryParams & Params) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312113)

Комментарий исходника

```
Trace a ray against the Components of this Actor and return the first blocking hit
@param  OutHit          First blocking hit found
@param  Start           Start location of the ray
@param  End             End location of the ray
@param  TraceChannel    The 'channel' that this ray is in, used to determine which components to hit
@param  Params          Additional parameters used for the trace
@return TRUE if a blocking hit is found
```

<a id="sym-1300494"></a>

## AActor::ActorGetDistanceToCollision

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3364 · prototype

```
float AActor::ActorGetDistanceToCollision(const FVector & Point,ECollisionChannel TraceChannel,FVector & ClosestPointOnCollision,UPrimitiveComponent ** OutPrimitiveComponent=nullptr) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312114)

Комментарий исходника

```
returns Distance to closest Body Instance surface. 
Checks against all components of this Actor having valid collision and blocking TraceChannel.

@param Point						World 3D vector
@param TraceChannel				The 'channel' used to determine which components to consider.
@param ClosestPointOnCollision	Point on the surface of collision closest to Point
@param OutPrimitiveComponent		PrimitiveComponent ClosestPointOnCollision is on.

@return		Success if returns > 0.f, if returns 0.f, it is either not convex or inside of the point
			If returns < 0.f, this Actor does not have any primitive with collision
```

<a id="sym-1300495"></a>

## AActor::IsInLevel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3367 · prototype

```
bool AActor::IsInLevel(const class ULevel * TestLevel) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311938)

Комментарий исходника

```
Returns true if this actor is contained by TestLevel.
```

<a id="sym-1300496"></a>

## AActor::GetLevel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3371 · prototype

```
ULevel * AActor::GetLevel() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311939)

Комментарий исходника

```
Return the ULevel that this Actor is part of.
```

<a id="sym-1300497"></a>

## AActor::GetLevelTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3375 · prototype

```
FTransform AActor::GetLevelTransform() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311940)

Комментарий исходника

```
Return the FTransform of the level this actor is a part of.
```

<a id="sym-1300498"></a>

## AActor::ClearCrossLevelReferences

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3378 · prototype

```
void AActor::ClearCrossLevelReferences()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311822)

Комментарий исходника

```
Do anything needed to clear out cross level references; Called from ULevel::PreSave
```

<a id="sym-1300499"></a>

## AActor::RouteEndPlay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3381 · prototype

```
void AActor::RouteEndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311956)

Комментарий исходника

```
Non-virtual function to evaluate which portions of the EndPlay process should be dispatched for each actor
```

<a id="sym-1300500"></a>

## AActor::IsBasedOnActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3388 · prototype

```
bool AActor::IsBasedOnActor(const AActor * Other) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311888)

Комментарий исходника

```
Iterates up the movement base chain to see whether or not this Actor is based on the given Actor, defaults to checking attachment
@param Other the Actor to test for
@return true if this Actor is based on Other Actor
```

<a id="sym-1300501"></a>

## AActor::IsAttachedTo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3395 · prototype

```
bool AActor::IsAttachedTo(const AActor * Other) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311887)

Комментарий исходника

```
Iterates up the attachment chain to see whether or not this Actor is attached to the given Actor
@param Other the Actor to test for
@return true if this Actor is attached on Other Actor
```

<a id="sym-1300502"></a>

## AActor::GetPlacementExtent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3398 · prototype

```
FVector AActor::GetPlacementExtent() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311958)

Комментарий исходника

```
Get the extent used when placing this actor in the editor, used for 'pulling back' hit.
```

<a id="sym-1300503"></a>

## AActor::SeedAllRandomStreams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3406 · prototype

```
void AActor::SeedAllRandomStreams()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312190)

Комментарий исходника

```
Find all FRandomStream structs in this Actor and generate new random seeds for them.
```

<a id="sym-1300504"></a>

## AActor::ResetPropertiesForConstruction

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3410 · prototype

```
void AActor::ResetPropertiesForConstruction()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312192)

Комментарий исходника

```
Reset private properties to defaults, and all FRandomStream structs in this Actor, so they will start their sequence of random numbers again.
```

<a id="sym-1300505"></a>

## AActor::HasNonTrivialUserConstructionScript

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3413 · prototype

```
bool AActor::HasNonTrivialUserConstructionScript() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312196)

Комментарий исходника

```
Returns true if the actor's class has a non trivial user construction script.
```

<a id="sym-1300506"></a>

## AActor::RerunConstructionScripts

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3417 · prototype

```
void AActor::RerunConstructionScripts()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312197)

Комментарий исходника

```
Rerun construction scripts, destroying all autogenerated components; will attempt to preserve the root component location.
```

<a id="sym-1300507"></a>

## AActor::DebugShowComponentHierarchy

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3425 · prototype

```
void AActor::DebugShowComponentHierarchy(const TCHAR * Info,bool bShowPosition=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312240)

Комментарий исходника

```
Debug helper to show the component hierarchy of this actor.
@param Info			Optional String to display at top of info
@param bShowPosition	If true, will display component's position in world space
```

<a id="sym-1300508"></a>

## AActor::DebugShowOneComponentHierarchy

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3428 · prototype

```
void AActor::DebugShowOneComponentHierarchy(USceneComponent * SceneComp,int32 & NestLevel,bool bShowPosition)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312241)

Комментарий исходника

```
Debug helper for showing the component hierarchy of one component
```

<a id="sym-1300509"></a>

## AActor::ExecuteConstruction

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3439 · prototype

```
bool AActor::ExecuteConstruction(const FTransform & Transform,const struct FRotationConversionCache * TransformRotationCache,const class FComponentInstanceDataCache * InstanceDataCache,bool bIsDefaultTransform=false,ESpawnActorScaleMethod TransformScaleMethod=ESpawnActorScaleMethod::OverrideRootScale)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312203)

Комментарий исходника

```
Run any construction script for this Actor. Will call OnConstruction.
@param	Transform			The transform to construct the actor at.
@param   TransformRotationCache Optional rotation cache to use when applying the transform.
@param	InstanceDataCache	Optional cache of state to apply to newly created components (e.g. precomputed lighting)
@param	bIsDefaultTransform	Whether or not the given transform is a "default" transform, in which case it can be overridden by template defaults

@return Returns false if the hierarchy was not error free and we've put the Actor is disaster recovery mode
```

<a id="sym-1300510"></a>

## AActor::OnConstruction

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3445 · function

```
void AActor::OnConstruction(const FTransform & Transform)
```

AST · строки 3445–3445

```
3445 Пустое тело функции.
```

<a id="sym-1300511"></a>

## AActor::FinishAndRegisterComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3451 · prototype

```
void AActor::FinishAndRegisterComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312205)

Комментарий исходника

```
Helper function to register the specified component, and add it to the serialized components array
@param	Component	Component to be finalized
```

<a id="sym-1300512"></a>

## AActor::CreateComponentFromTemplate

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3454 · prototype

```
UActorComponent * AActor::CreateComponentFromTemplate(UActorComponent * Template,const FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312207)

Комментарий исходника

```
Util to create a component based on a template
```

<a id="sym-1300513"></a>

## AActor::CreateComponentFromTemplateData

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3455 · prototype

```
UActorComponent * AActor::CreateComponentFromTemplateData(const struct FBlueprintCookedComponentInstancingData * TemplateData,const FName InName=NAME_None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312208)

<a id="sym-1300514"></a>

## AActor::DestroyConstructedComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3458 · prototype

```
void AActor::DestroyConstructedComponents()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312194)

Комментарий исходника

```
Destroys the constructed components.
```

<a id="sym-1300515"></a>

## AActor::RegisterReplicationFragments

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3460 · prototype

```
void AActor::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312510)

<a id="sym-1300516"></a>

## AActor::FillReplicationParams

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3468 · prototype

```
void AActor::FillReplicationParams(const FFillReplicationParamsContext & Context,FActorReplicationParams & OutParams)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312511)

Комментарий исходника

```
Called if using iris replication right before an actor start replicating, override to provide custom actor replication parameters
```

<a id="sym-1300517"></a>

## AActor::OnReplicationStartedForIris

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3478 · prototype

```
void AActor::OnReplicationStartedForIris(const FOnReplicationStartedParams &)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312512)

Комментарий исходника

```
Called if using iris replication after an actor has started to replicate with iris replication, Normally this will occur right before BeginPlay, but might will also be called later if SetReplicates(true) is called and the object is not already replicating
```

<a id="sym-1300518"></a>

## AActor::OnStopReplicationForIris

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3487 · prototype

```
void AActor::OnStopReplicationForIris(const FOnStopReplicationParams &)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312513)

Комментарий исходника

```
Called if using iris replication when we are about to stop replicating an actor, typically called from EndPlay() for actors that should be replicated during their lifespan
```

<a id="sym-1300519"></a>

## AActor::BeginReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3494 · function

```
void AActor::BeginReplication()
```

AST · строки 3494–3494

```
3494 Пустое тело функции.
```

<a id="sym-1300520"></a>

## AActor::EndReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3500 · function

```
void AActor::EndReplication(EEndPlayReason::Type EndPlayReason)
```

AST · строки 3500–3500

```
3500 Пустое тело функции.
```

<a id="sym-1300521"></a>

## AActor::BeginReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3507 · function

```
void AActor::BeginReplication(const FActorReplicationParams & Params)
```

AST · строки 3507–3507

```
3507 Пустое тело функции.
```

<a id="sym-1300522"></a>

## AActor::UpdateOwningNetConnection

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3515 · prototype

```
void AActor::UpdateOwningNetConnection()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312514)

Комментарий исходника

```
Pushes the owning NetConnection for the actor and all of its children to the replication system.
This information decides whether properties with owner conditionals are replicated or not.
```

<a id="sym-1300523"></a>

## AActor::UpdateReplicatePhysicsCondition

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3524 · prototype

```
void AActor::UpdateReplicatePhysicsCondition()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312515)

Комментарий исходника

```
Updates the ReplicatePhysics condition. That information needs to be pushed to the ReplicationSystem.
```

<a id="sym-1300524"></a>

## AActor::RegisterActorTickFunctions

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3531 · prototype

```
void AActor::RegisterActorTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311859)

Комментарий исходника

```
Virtual call chain to register all tick functions for the actor class hierarchy
@param bRegister - true to register, false, to unregister
```

<a id="sym-1300525"></a>

## AActor::ProcessUserConstructionScript

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3534 · prototype

```
void AActor::ProcessUserConstructionScript()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312204)

Комментарий исходника

```
Runs UserConstructionScript, delays component registration until it's complete.
```

<a id="sym-1300526"></a>

## AActor::CheckActorComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3537 · prototype

```
bool AActor::CheckActorComponents() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311801)

Комментарий исходника

```
Checks components for validity, implemented in AActor
```

<a id="sym-1300527"></a>

## AActor::PostCreateBlueprintComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3540 · prototype

```
void AActor::PostCreateBlueprintComponent(UActorComponent * NewActorComp)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312215)

Комментарий исходника

```
Called after instancing a new Blueprint Component from either a template or cooked data.
```

<a id="sym-1300528"></a>

## AActor::CheckComponentInstanceName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3544 · prototype

```
void AActor::CheckComponentInstanceName(const FName InName)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312213)

Комментарий исходника

```
Checks for and resolve any name conflicts prior to instancing a new Blueprint Component.
```

<a id="sym-1300529"></a>

## AActor::GetAttachParentActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3548 · prototype

```
AActor * AActor::GetAttachParentActor() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311932)

Комментарий исходника

```
Walk up the attachment chain from RootComponent until we encounter a different actor, and return it. If we are not attached to a component in a different actor, returns nullptr
```

<a id="sym-1300530"></a>

## AActor::GetAttachParentSocketName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3552 · prototype

```
FName AActor::GetAttachParentSocketName() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311933)

Комментарий исходника

```
Walk up the attachment chain from RootComponent until we encounter a different actor, and return the socket name in the component. If we are not attached to a component in a different actor, returns NAME_None
```

<a id="sym-1300531"></a>

## AActor::ForEachAttachedActors

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3555 · prototype

```
void AActor::ForEachAttachedActors(TFunctionRef<bool (class AActor *)> Functor) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311934)

Комментарий исходника

```
Call a functor for Actors which are attached directly to a component in this actor. Functor should return true to carry on, false to abort.
```

<a id="sym-1300532"></a>

## AActor::GetAttachedActors

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3559 · prototype

```
void AActor::GetAttachedActors(TArray<AActor * > & OutActors,bool bResetArray=true,bool bRecursivelyIncludeAttachedActors=false) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311935)

Комментарий исходника

```
Find all Actors which are attached directly to a component in this actor
```

<a id="sym-1300533"></a>

## AActor::SetTickGroup

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3566 · prototype

```
void AActor::SetTickGroup(ETickingGroup NewTickGroup)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311895)

Комментарий исходника

```
Sets the ticking group for this actor.
@param NewTickGroup the new value to assign
```

<a id="sym-1300534"></a>

## AActor::Destroyed

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3569 · prototype

```
void AActor::Destroyed()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311959)

Комментарий исходника

```
Called when this actor is explicitly being destroyed during gameplay or in the editor, not called during level streaming or gameplay ending
```

<a id="sym-1300535"></a>

## AActor::DispatchBlockingHit

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3572 · prototype

```
void AActor::DispatchBlockingHit(UPrimitiveComponent * MyComp,UPrimitiveComponent * OtherComp,bool bSelfMoved,FHitResult const & Hit)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311977)

Комментарий исходника

```
Call ReceiveHit, as well as delegates on Actor and Component
```

<a id="sym-1300536"></a>

## AActor::FellOutOfWorld

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3575 · prototype

```
void AActor::FellOutOfWorld(const class UDamageType & dmgType)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311967)

Комментарий исходника

```
Called when the actor falls out of the world 'safely' (below KillZ and such)
```

<a id="sym-1300537"></a>

## AActor::OutsideWorldBounds

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3578 · prototype

```
void AActor::OutsideWorldBounds()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311980)

Комментарий исходника

```
Called when the Actor is outside the hard limit on world bounds
```

<a id="sym-1300538"></a>

## AActor::GetComponentsBoundingBox

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3585 · prototype

```
FBox AActor::GetComponentsBoundingBox(bool bNonColliding=false,bool bIncludeFromChildActors=false) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311890)

Комментарий исходника

```
Returns the world space bounding box of all components in this Actor.
@param bNonColliding Indicates that you want to include non-colliding components in the bounding box
@param bIncludeFromChildActors If true then recurse in to ChildActor components and find components of the appropriate type in those Actors as well
```

<a id="sym-1300539"></a>

## AActor::CalculateComponentsBoundingBoxInLocalSpace

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3592 · prototype

```
FBox AActor::CalculateComponentsBoundingBoxInLocalSpace(bool bNonColliding=false,bool bIncludeFromChildActors=false) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311892)

Комментарий исходника

```
Calculates the actor space bounding box of all components in this Actor.  This is slower than GetComponentsBoundingBox(), because the local bounds of the components are not cached -- they are recalculated every time this function is called.
@param bNonColliding Indicates that you want to include non-colliding components in the bounding box
@param bIncludeFromChildActors If true then recurse in to ChildActor components and find components of the appropriate type in those Actors as well
```

<a id="sym-1300540"></a>

## AActor::GetComponentsBoundingCylinder

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3599 · prototype

```
void AActor::GetComponentsBoundingCylinder(float & CollisionRadius,float & CollisionHalfHeight,bool bNonColliding=false,bool bIncludeFromChildActors=false) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311883)

Комментарий исходника

```
Get half-height/radius of a big axis-aligned cylinder around this actors registered colliding components, or all registered components if bNonColliding is false. 
@param bNonColliding Indicates that you want to include non-colliding components in the bounding cylinder
@param bIncludeFromChildActors If true then recurse in to ChildActor components and find components of the appropriate type in those Actors as well
```

<a id="sym-1300541"></a>

## AActor::GetSimpleCollisionCylinder

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3605 · prototype

```
void AActor::GetSimpleCollisionCylinder(float & CollisionRadius,float & CollisionHalfHeight) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311885)

Комментарий исходника

```
Get axis-aligned cylinder around this actor, used for simple collision checks (ie Pawns reaching a destination).
If IsRootComponentCollisionRegistered() returns true, just returns its bounding cylinder, otherwise falls back to GetComponentsBoundingCylinder.
```

<a id="sym-1300542"></a>

## AActor::GetSimpleCollisionRadius

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3608 · prototype

```
float AActor::GetSimpleCollisionRadius() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300717)

Комментарий исходника

```
Returns the radius of the collision cylinder from GetSimpleCollisionCylinder().
```

<a id="sym-1300543"></a>

## AActor::GetSimpleCollisionHalfHeight

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3611 · prototype

```
float AActor::GetSimpleCollisionHalfHeight() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300718)

Комментарий исходника

```
Returns the half height of the collision cylinder from GetSimpleCollisionCylinder().
```

<a id="sym-1300544"></a>

## AActor::GetSimpleCollisionCylinderExtent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3614 · prototype

```
FVector AActor::GetSimpleCollisionCylinderExtent() const
```

[Разбор связанной реализации](symbols-1301.md#sym-1300719)

Комментарий исходника

```
Returns collision extents vector for this Actor, based on GetSimpleCollisionCylinder().
```

<a id="sym-1300545"></a>

## AActor::IsRootComponentCollisionRegistered

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3617 · prototype

```
bool AActor::IsRootComponentCollisionRegistered() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311886)

Комментарий исходника

```
Returns true if the root component is registered and has collision enabled.
```

<a id="sym-1300546"></a>

## AActor::TornOff

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3623 · prototype

```
void AActor::TornOff()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311965)

Комментарий исходника

```
Networking - called on client when actor is torn off (bTearOff==true), meaning it's no longer replicated to clients.
@see bTearOff
```

<a id="sym-1300547"></a>

## AActor::GetComponentsCollisionResponseToChannel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3634 · prototype

```
ECollisionResponse AActor::GetComponentsCollisionResponseToChannel(ECollisionChannel Channel) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311991)

Комментарий исходника

```
Get Collision Response to the passed in Channel for all components
It returns Max of state - i.e. if Component A overlaps, but if Component B blocks, it will return block as response
if Component A ignores, but if Component B overlaps, it will return overlap
```

<a id="sym-1300548"></a>

## AActor::DisableComponentsSimulatePhysics

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3637 · prototype

```
void AActor::DisableComponentsSimulatePhysics()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312008)

Комментарий исходника

```
Stop all simulation from all components in this actor
```

<a id="sym-1300549"></a>

## AActor::GetWorldSettings

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3643 · prototype

```
class:AWorldSettings * AActor::GetWorldSettings() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312070)

Комментарий исходника

```
Returns the WorldSettings for the World the actor is in
If you'd like to know what UWorld this placed actor (not dynamic spawned actor) belong to, use GetTypedOuter<UWorld>()
```

<a id="sym-1300550"></a>

## AActor::CanBeBaseForCharacter

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3649 · prototype

```
bool AActor::CanBeBaseForCharacter(class APawn * Pawn) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311981)

Комментарий исходника

```
Return true if the given Pawn can be "based" on this actor (ie walk on it).
@param Pawn - The pawn that wants to be based on this actor
```

<a id="sym-1300551"></a>

## AActor::TakeDamage

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3660 · prototype

```
float AActor::TakeDamage(float DamageAmount,struct FDamageEvent const & DamageEvent,class AController * EventInstigator,AActor * DamageCauser)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311971)

Комментарий исходника

```
Apply damage to this actor.
@see https://www.unrealengine.com/blog/damage-in-ue4
@param DamageAmount		How much damage to apply
@param DamageEvent		Data package that fully describes the damage received.
@param EventInstigator	The Controller responsible for the damage.
@param DamageCauser		The Actor that directly caused the damage (e.g. the projectile that exploded, the rock that landed on you)
@return					The amount of damage actually applied.
```

<a id="sym-1300552"></a>

## AActor::InternalTakeRadialDamage

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3663 · prototype

```
float AActor::InternalTakeRadialDamage(float Damage,struct FRadialDamageEvent const & RadialDamageEvent,class AController * EventInstigator,AActor * DamageCauser)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311972)

<a id="sym-1300553"></a>

## AActor::InternalTakePointDamage

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3664 · prototype

```
float AActor::InternalTakePointDamage(float Damage,struct FPointDamageEvent const & PointDamageEvent,class AController * EventInstigator,AActor * DamageCauser)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311973)

<a id="sym-1300554"></a>

## AActor::BecomeViewTarget

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3668 · prototype

```
void AActor::BecomeViewTarget(class APlayerController * PC)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311982)

Комментарий исходника

```
Called when this actor becomes the given PlayerController's ViewTarget. Triggers the Blueprint event K2_OnBecomeViewTarget.
```

<a id="sym-1300555"></a>

## AActor::EndViewTarget

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3671 · prototype

```
void AActor::EndViewTarget(class APlayerController * PC)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311983)

Комментарий исходника

```
Called when this actor is no longer the given PlayerController's ViewTarget. Also triggers the Blueprint event K2_OnEndViewTarget.
```

<a id="sym-1300556"></a>

## AActor::K2_OnBecomeViewTarget

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3675 · prototype

```
void AActor::K2_OnBecomeViewTarget(class APlayerController * PC)
```

Явное объявление · строки 3675–3675

```
3675 Объявляет событие AActor::K2_OnBecomeViewTarget для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300557"></a>

## AActor::K2_OnEndViewTarget

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3679 · prototype

```
void AActor::K2_OnEndViewTarget(class APlayerController * PC)
```

Явное объявление · строки 3679–3679

```
3679 Объявляет событие AActor::K2_OnEndViewTarget для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300558"></a>

## AActor::CalcCamera

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3687 · prototype

```
void AActor::CalcCamera(float DeltaTime,struct FMinimalViewInfo & OutResult)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311986)

Комментарий исходника

```
Calculate camera view point, when viewing this actor.

@param	DeltaTime	Delta time seconds since last update
@param	OutResult	Camera configuration
```

<a id="sym-1300559"></a>

## AActor::HasActiveCameraComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3690 · prototype

```
bool AActor::HasActiveCameraComponent(bool bForceFindCamera=false) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311987)

Комментарий исходника

```
Returns true if the actor contains an active camera component
```

<a id="sym-1300560"></a>

## AActor::HasActivePawnControlCameraComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3693 · prototype

```
bool AActor::HasActivePawnControlCameraComponent() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311988)

Комментарий исходника

```
Returns true if the actor contains an active locked to HMD camera component
```

<a id="sym-1300561"></a>

## AActor::GetHumanReadableName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3696 · prototype

```
FString AActor::GetHumanReadableName() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311978)

Комментарий исходника

```
Returns the human readable string representation of an object.
```

<a id="sym-1300562"></a>

## AActor::Reset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3699 · prototype

```
void AActor::Reset()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311966)

Комментарий исходника

```
Reset actor to initial state - used when restarting level without reloading.
```

<a id="sym-1300563"></a>

## AActor::K2_OnReset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3703 · prototype

```
void AActor::K2_OnReset()
```

Явное объявление · строки 3703–3703

```
3703 Объявляет событие AActor::K2_OnReset для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300564"></a>

## AActor::WasRecentlyRendered

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3713 · prototype

```
bool AActor::WasRecentlyRendered(float Tolerance=0.2f) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311915)

Комментарий исходника

```
Returns true if this actor has been rendered "recently", with a tolerance in seconds to define what "recent" means. 
e.g.: If a tolerance of 0.1 is used, this function will return true only if the actor was rendered in the last 0.1 seconds of game time. 

@param Tolerance  How many seconds ago the actor last render time can be and still count as having been "recently" rendered.
@return Whether this actor was recently rendered.
```

<a id="sym-1300565"></a>

## AActor::GetLastRenderTime

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3716 · prototype

```
float AActor::GetLastRenderTime() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311916)

Комментарий исходника

```
Returns the most recent time any of this actor's components were rendered
```

<a id="sym-1300566"></a>

## AActor::ForceNetRelevant

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3719 · prototype

```
void AActor::ForceNetRelevant()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311989)

Комментарий исходника

```
Forces this actor to be net relevant if it is not already by default
```

<a id="sym-1300567"></a>

## AActor::ForceNetUpdate

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3723 · prototype

```
void AActor::ForceNetUpdate()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311948)

Комментарий исходника

```
Force actor to be updated to clients/demo net drivers
```

<a id="sym-1300568"></a>

## AActor::PrestreamTextures

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3732 · prototype

```
void AActor::PrestreamTextures(float Seconds,bool bEnableStreaming,int32 CinematicTextureGroups=0)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311953)

Комментарий исходника

```
Calls PrestreamTextures() for all the actor's meshcomponents.
@param Seconds - Number of seconds to force all mip-levels to be resident
@param bEnableStreaming	- Whether to start (true) or stop (false) streaming
@param CinematicTextureGroups - Bitfield indicating which texture groups that use extra high-resolution mips
```

<a id="sym-1300569"></a>

## AActor::GetActorEyesViewPoint

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3745 · prototype

```
void AActor::GetActorEyesViewPoint(FVector & OutLocation,FRotator & OutRotation) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311990)

Комментарий исходника

```
Returns the point of view of the actor.
Note that this doesn't mean the camera, but the 'eyes' of the actor.
For example, for a Pawn, this would define the eye height location,
and view rotation (which is different from the pawn rotation which has a zeroed pitch component).
A camera first person view will typically use this view point. Most traces (weapon, AI) will be done from this view point.

@param	OutLocation - location of view point
@param	OutRotation - view rotation of actor.
```

<a id="sym-1300570"></a>

## AActor::GetTargetLocation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3751 · prototype

```
FVector AActor::GetTargetLocation(AActor * RequestedBy=nullptr) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311946)

Комментарий исходника

```
Returns the optimal location to fire weapons at this actor
@param RequestedBy - the Actor requesting the target location
```

<a id="sym-1300571"></a>

## AActor::PostRenderFor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3760 · prototype

```
void AActor::PostRenderFor(class APlayerController * PC,class UCanvas * Canvas,FVector CameraPosition,FVector CameraDir)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311952)

Комментарий исходника

```
Hook to allow actors to render HUD overlays for themselves.  Called from AHUD::DrawActorOverlays(). 
@param PC is the PlayerController on whose view this overlay is rendered
@param Canvas is the Canvas on which to draw the overlay
@param CameraPosition Position of Camera
@param CameraDir direction camera is pointing in.
```

<a id="sym-1300572"></a>

## AActor::IsInPersistentLevel

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3763 · prototype

```
bool AActor::IsInPersistentLevel(bool bIncludeLevelStreamingPersistent=false) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311941)

Комментарий исходника

```
Returns whether this Actor is in the persistent level, i.e. not a sublevel
```

<a id="sym-1300573"></a>

## AActor::GetWorld

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3766 · prototype

```
UWorld * AActor::GetWorld() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311817)

Комментарий исходника

```
Getter for the cached world pointer, will return null if the actor is not actually spawned in a level
```

<a id="sym-1300574"></a>

## AActor::GetWorldTimerManager

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3769 · prototype

```
class:FTimerManager & AActor::GetWorldTimerManager() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311818)

Комментарий исходника

```
Get the timer instance from the actors world
```

<a id="sym-1300575"></a>

## AActor::GetGameInstance

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3772 · prototype

```
class:UGameInstance * AActor::GetGameInstance() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311819)

Комментарий исходника

```
Gets the GameInstance that ultimately contains this actor.
```

<a id="sym-1300576"></a>

## AActor::GetGameInstance

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3779 · function

```
T * AActor::GetGameInstance() const
```

AST · строки 3779–3782

```
3781 Возвращает Cast<T>(GetGameInstance())
```

<a id="sym-1300577"></a>

## AActor::IsNetStartupActor

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3785 · prototype

```
bool AActor::IsNetStartupActor() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311820)

Комментарий исходника

```
Returns true if this is a replicated actor that was placed in the map
```

<a id="sym-1300578"></a>

## AActor::FindComponentByClass

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3788 · prototype

```
UActorComponent * AActor::FindComponentByClass(const TSubclassOf<UActorComponent> ComponentClass) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312001)

Комментарий исходника

```
Searches components array and returns first encountered component of the specified class, native version of GetComponentByClass
```

<a id="sym-1300579"></a>

## AActor::GetComponentByClass

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3792 · prototype

```
UActorComponent * AActor::GetComponentByClass(TSubclassOf<UActorComponent> ComponentClass) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312002)

Комментарий исходника

```
Searches components array and returns first encountered component of the specified class
```

<a id="sym-1300580"></a>

## AActor::GetComponentByClass

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3796 · function

```
T * AActor::GetComponentByClass() const
```

AST · строки 3796–3799

```
3798 Возвращает FindComponentByClass<T>()
```

<a id="sym-1300581"></a>

## AActor::K2_GetComponentsByClass

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3807 · prototype

```
TArray<UActorComponent * > AActor::K2_GetComponentsByClass(TSubclassOf<UActorComponent> ComponentClass) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312003)

Комментарий исходника

```
Gets all the components that inherit from the given class.
Currently returns an array of UActorComponent which must be cast to the correct type.
This intended to only be used by blueprints. Use GetComponents() in C++.
```

<a id="sym-1300582"></a>

## AActor::FindComponentByTag

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3811 · prototype

```
UActorComponent * AActor::FindComponentByTag(TSubclassOf<UActorComponent> ComponentClass,FName Tag) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312004)

Комментарий исходника

```
Searches components array and returns first encountered component with a given tag.
```

<a id="sym-1300583"></a>

## AActor::GetComponentsByTag

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3815 · prototype

```
TArray<UActorComponent * > AActor::GetComponentsByTag(TSubclassOf<UActorComponent> ComponentClass,FName Tag) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312005)

Комментарий исходника

```
Gets all the components that inherit from the given class with a given tag.
```

<a id="sym-1300584"></a>

## AActor::FindComponentByInterface

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3818 · prototype

```
UActorComponent * AActor::FindComponentByInterface(const TSubclassOf<UInterface> Interface) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312006)

Комментарий исходника

```
Searches components array and returns first encountered component that implements the given interface.
```

<a id="sym-1300585"></a>

## AActor::GetComponentsByInterface

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3822 · prototype

```
TArray<UActorComponent * > AActor::GetComponentsByInterface(TSubclassOf<UInterface> Interface) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312007)

Комментарий исходника

```
Gets all the components that implements the given interface.
```

<a id="sym-1300586"></a>

## AActor::FindComponentByClass

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3826 · function

```
T * AActor::FindComponentByClass() const
```

AST · строки 3826–3831

```
3828 Операция — static_assert(TPointerIsConvertibleFromTo<T, const UActorComponent>::Value, "'T' template parameter to FindComponentByClass must be derived from UActorComponent");
3830 Возвращает (T*)FindComponentByClass(T::StaticClass())
```

<a id="sym-1300587"></a>

## AActor::FindComponentByTag

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3835 · function

```
T * AActor::FindComponentByTag(const FName & Tag) const
```

AST · строки 3835–3840

```
3837 Операция — static_assert(TPointerIsConvertibleFromTo<T, const UActorComponent>::Value, "'T' template parameter to FindComponentByTag must be derived from UActorComponent");
3839 Возвращает (T*)FindComponentByTag(T::StaticClass(), Tag)
```

<a id="sym-1300588"></a>

## AActor::FindComponentByInterface

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3845 · function

```
T * AActor::FindComponentByInterface() const
```

AST · строки 3845–3848

```
3847 Возвращает (T*)FindComponentByInterface(T::StaticClass())
```

<a id="sym-1300589"></a>

## AActor::FindComponentByInterface

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3852 · function

```
T * AActor::FindComponentByInterface() const
```

AST · строки 3852–3855

```
3854 Возвращает Cast<T>(FindComponentByInterface(T::UClassType::StaticClass()))
```

<a id="sym-1300590"></a>

## AActor::ForEachComponent_Internal

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3865 · function

```
void AActor::ForEachComponent_Internal(TSubclassOf<UActorComponent> InComponentClass,Func InFunc) const
```

AST · строки 3865–3913

```
3867 Если (const UClass* ComponentClass = InComponentClass)
3869   Вызывает check(bClassIsActorComponent == false || ComponentClass == UActorComponent::StaticClass())
3870   Вызывает check(ComponentClass->IsChildOf(ComponentType::StaticClass()))
3873   Если (bIncludeFromChildActors)
3875     Объявляет — TArray<AActor*, TInlineAllocator<NumInlinedActorComponents>> ChildActors;
3876     Перебор — for (UActorComponent* OwnedComponent : OwnedComponents)
3878       Если (OwnedComponent)
3880         Если (bClassIsActorComponent || OwnedComponent->IsA(ComponentClass))
3882           Вызывает InFunc(static_cast<ComponentType *>(OwnedComponent))
3884         Если (UChildActorComponent* ChildActorComponent = Cast<UChildActorComponent>(OwnedComponent))
3886           Если (AActor* ChildActor = ChildActorComponent->GetChildActor())
3888             Вызывает ChildActors.Add(ChildActor)
3894     Перебор — for (AActor* ChildActor : ChildActors)
3896       Вызывает ChildActor->ForEachComponent_Internal<ComponentType, bClassIsActorComponent, bIncludeFromChildActors>(InComponentClass, InFunc)
3899   Иначе
3901     Перебор — for (UActorComponent* OwnedComponent : OwnedComponents)
3903       Если (OwnedComponent)
3905         Если (bClassIsActorComponent || OwnedComponent->IsA(ComponentClass))
3907           Вызывает InFunc(static_cast<ComponentType *>(OwnedComponent))
```

<a id="sym-1300591"></a>

## AActor::ForEachComponent_Internal

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3920 · function

```
void AActor::ForEachComponent_Internal(TSubclassOf<UActorComponent> ComponentClass,bool bIncludeFromChildActors,Func InFunc) const
```

AST · строки 3920–3945

```
3922 Операция — static_assert(TPointerIsConvertibleFromTo<ComponentType, const UActorComponent>::Value, "'ComponentType' template parameter to ForEachComponent must be derived from UActorComponent");
3923 Если (ComponentClass == UActorComponent::StaticClass())
3925   Если (bIncludeFromChildActors)
3927     Вызывает ForEachComponent_Internal<ComponentType, true /*bClassIsActorComponent*/, true /*bIncludeFromChildActors*/>(ComponentClass, InFunc)
3929   Иначе
3931     Вызывает ForEachComponent_Internal<ComponentType, true /*bClassIsActorComponent*/, false /*bIncludeFromChildActors*/>(ComponentClass, InFunc)
3934 Иначе
3936   Если (bIncludeFromChildActors)
3938     Вызывает ForEachComponent_Internal<ComponentType, false /*bClassIsActorComponent*/, true /*bIncludeFromChildActors*/>(ComponentClass, InFunc)
3940   Иначе
3942     Вызывает ForEachComponent_Internal<ComponentType, false /*bClassIsActorComponent*/, false /*bIncludeFromChildActors*/>(ComponentClass, InFunc)
```

<a id="sym-1300592"></a>

## AActor::ForEachComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3955 · function

```
void AActor::ForEachComponent(bool bIncludeFromChildActors,Func InFunc) const
```

AST · строки 3955–3958

```
3957 Вызывает ForEachComponent_Internal<ComponentType>(ComponentType::StaticClass(), bIncludeFromChildActors, InFunc)
```

<a id="sym-1300593"></a>

## AActor::ForEachComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3965 · function

```
void AActor::ForEachComponent(bool bIncludeFromChildActors,Func InFunc) const
```

AST · строки 3965–3968

```
3967 Вызывает ForEachComponent_Internal<UActorComponent>(UActorComponent::StaticClass(), bIncludeFromChildActors, InFunc)
```

<a id="sym-1300594"></a>

## AActor::GetComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3982 · function

```
void AActor::GetComponents(TSubclassOf<UActorComponent> ComponentClass,TArray<ComponentType *,AllocatorType> & OutComponents,bool bIncludeFromChildActors=false) const
```

AST · строки 3982–3989

```
3984 Вызывает OutComponents.Reset()
3985 Вызывает ForEachComponent_Internal<ComponentType>(ComponentClass, bIncludeFromChildActors, [&](ComponentType* InComp) { OutComponents.Add(InComp); })
```

<a id="sym-1300595"></a>

## AActor::GetComponents::__anon084d66a00202

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 3986 · function

```
AActor::GetComponents::__anon084d66a00202(ComponentType* InComp)
```

Передаёт управление OutComponents.Add с аргументами InComp. Сам вызов записан как отдельная инструкция.

Тело лямбды · строки 3986–3988

```
3987 Вызывает OutComponents.Add(InComp)
```

<a id="sym-1300596"></a>

## AActor::GetComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4002 · function

```
void AActor::GetComponents(TArray<ComponentType,AllocatorType> & OutComponents,bool bIncludeFromChildActors=false) const
```

AST · строки 4002–4011

```
4004 Операция — typedef TPointedToType<ComponentType> T;
4006 Вызывает OutComponents.Reset()
4007 Вызывает ForEachComponent_Internal<T>(T::StaticClass(), bIncludeFromChildActors, [&](T* InComp) { OutComponents.Add(InComp); })
```

<a id="sym-1300597"></a>

## AActor::GetComponents::__anon084d66a00302

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4008 · function

```
AActor::GetComponents::__anon084d66a00302(T* InComp)
```

Передаёт управление OutComponents.Add с аргументами InComp. Сам вызов записан как отдельная инструкция.

Тело лямбды · строки 4008–4010

```
4009 Вызывает OutComponents.Add(InComp)
```

<a id="sym-1300598"></a>

## AActor::GetComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4024 · function

```
void AActor::GetComponents(TArray<T *,AllocatorType> & OutComponents,bool bIncludeFromChildActors=false) const
```

AST · строки 4024–4035

```
4030 Вызывает OutComponents.Reset()
4031 Вызывает ForEachComponent_Internal<T>(T::StaticClass(), bIncludeFromChildActors, [&](T* InComp) { OutComponents.Add(InComp); })
```

<a id="sym-1300599"></a>

## AActor::GetComponents::__anon084d66a00402

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4032 · function

```
AActor::GetComponents::__anon084d66a00402(T* InComp)
```

Передаёт управление OutComponents.Add с аргументами InComp. Сам вызов записан как отдельная инструкция.

Тело лямбды · строки 4032–4034

```
4033 Вызывает OutComponents.Add(InComp)
```

<a id="sym-1300600"></a>

## AActor::GetComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4048 · function

```
void AActor::GetComponents(TArray<TObjectPtr<T>,AllocatorType> & OutComponents,bool bIncludeFromChildActors=false) const
```

AST · строки 4048–4055

```
4050 Вызывает OutComponents.Reset()
4051 Вызывает ForEachComponent_Internal<T>(T::StaticClass(), bIncludeFromChildActors, [&](T* InComp) { OutComponents.Add(InComp); })
```

<a id="sym-1300601"></a>

## AActor::GetComponents::__anon084d66a00502

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4052 · function

```
AActor::GetComponents::__anon084d66a00502(T* InComp)
```

Передаёт управление OutComponents.Add с аргументами InComp. Сам вызов записан как отдельная инструкция.

Тело лямбды · строки 4052–4054

```
4053 Вызывает OutComponents.Add(InComp)
```

<a id="sym-1300602"></a>

## AActor::GetComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4069 · function

```
void AActor::GetComponents(TArray<UActorComponent *,AllocatorType> & OutComponents,bool bIncludeFromChildActors=false) const
```

AST · строки 4069–4076

```
4071 Вызывает OutComponents.Reset()
4072 Вызывает ForEachComponent_Internal<UActorComponent>(UActorComponent::StaticClass(), bIncludeFromChildActors, [&](UActorComponent* InComp) { OutComponents.Add(InComp); })
```

<a id="sym-1300603"></a>

## AActor::GetComponents::__anon084d66a00602

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4073 · function

```
AActor::GetComponents::__anon084d66a00602(UActorComponent* InComp)
```

Передаёт управление OutComponents.Add с аргументами InComp. Сам вызов записан как отдельная инструкция.

Тело лямбды · строки 4073–4075

```
4074 Вызывает OutComponents.Add(InComp)
```

<a id="sym-1300604"></a>

## AActor::GetComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4083 · function

```
const TSet<UActorComponent * > & AActor::GetComponents() const
```

Возвращает результат ObjectPtrDecay с аргументами OwnedComponents. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 4083–4086

```
4085 Возвращает ObjectPtrDecay(OwnedComponents)
```

<a id="sym-1300605"></a>

## AActor::AddOwnedComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4093 · prototype

```
void AActor::AddOwnedComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311992)

Комментарий исходника

```
Puts a component in to the OwnedComponents array of the Actor.
The Component must be owned by the Actor or else it will assert
In general this should not need to be called directly by anything other than UActorComponent functions
```

<a id="sym-1300606"></a>

## AActor::RemoveOwnedComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4099 · prototype

```
void AActor::RemoveOwnedComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311993)

Комментарий исходника

```
Removes a component from the OwnedComponents array of the Actor.
In general this should not need to be called directly by anything other than UActorComponent functions
```

<a id="sym-1300607"></a>

## AActor::OwnsComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4103 · prototype

```
bool AActor::OwnsComponent(UActorComponent * Component) const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311994)

Комментарий исходника

```
Utility function for validating that a component is correctly in its Owner's OwnedComponents array
```

<a id="sym-1300608"></a>

## AActor::ResetOwnedComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4110 · prototype

```
void AActor::ResetOwnedComponents()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311802)

Комментарий исходника

```
Force the Actor to clear and rebuild its OwnedComponents array by evaluating all children (recursively) and locating components
In general this should not need to be called directly, but can sometimes be necessary as part of undo/redo code paths.
```

<a id="sym-1300609"></a>

## AActor::ResetOwnedComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4114 · prototype

```
void AActor::ResetOwnedComponents(EAddComponentForReplicationBehavior Type)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311803)

<a id="sym-1300610"></a>

## AActor::UpdateReplicatedComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4119 · prototype

```
void AActor::UpdateReplicatedComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311995)

Комментарий исходника

```
Called when the replicated state of a component changes to update the Actor's cached ReplicatedComponents array
```

<a id="sym-1300611"></a>

## AActor::UpdateAllReplicatedComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4122 · prototype

```
void AActor::UpdateAllReplicatedComponents()
```

[Разбор связанной реализации](symbols-1312.md#sym-1311996)

Комментарий исходника

```
Completely synchronizes the replicated components array so that it contains exactly the number of replicated components currently owned
```

<a id="sym-1300612"></a>

## AActor::AllowActorComponentToReplicate

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4132 · prototype

```
ELifetimeCondition AActor::AllowActorComponentToReplicate(const UActorComponent * ComponentToReplicate) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312485)

Комментарий исходника

```
Allows classes to control if a replicated component can actually be replicated or not in a specific actor class. 
You can also choose a netcondition to filter to whom the component is replicated to.
Called on existing replicated component right before BeginPlay() and after that on every new replicated component added to the OwnedComponent list

@param ComponentToReplicate The replicated component added to the actor.
@return Return COND_None if this component should be replicated to everyone, COND_Never if it should not be replicated at all or any other conditions for specific filtering.
```

<a id="sym-1300613"></a>

## AActor::SetReplicatedComponentNetCondition

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4138 · prototype

```
void AActor::SetReplicatedComponentNetCondition(const UActorComponent * ReplicatedComponent,ELifetimeCondition NetCondition)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312486)

Комментарий исходника

```
Change the network condition of a replicated component but only after BeginPlay. 
Using a network condition can allow you to filter to which client the component gets replicated to.
```

<a id="sym-1300614"></a>

## AActor::GetIsReplicated

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4141 · function

```
bool AActor::GetIsReplicated() const
```

AST · строки 4141–4144

```
4143 Возвращает bReplicates
```

<a id="sym-1300615"></a>

## AActor::GetReplicatedComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4147 · function

```
const TArray<UActorComponent * > & AActor::GetReplicatedComponents() const
```

Границы Ctags · строки 4147–4150

```
4149 Возвращает ReplicatedComponents
```

<a id="sym-1300616"></a>

## AActor::AddReplicatedSubObject

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4158 · prototype

```
void AActor::AddReplicatedSubObject(UObject * SubObject,ELifetimeCondition NetCondition=COND_None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312490)

Комментарий исходника

```
Register a SubObject that will get replicated along with the actor.
The subobject needs to be manually removed from the list before it gets deleted.
@param SubObject The SubObject to replicate
@param NetCondition Optional condition to select which type of connection we will replicate the object to.
```

<a id="sym-1300617"></a>

## AActor::RemoveReplicatedSubObject

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4167 · prototype

```
void AActor::RemoveReplicatedSubObject(UObject * SubObject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312492)

Комментарий исходника

```
Unregister a SubObject to stop replicating it's properties to clients.
This does not remove or delete it from connections where it was already replicated.
By default a replicated subobject gets deleted on clients when the original pointer on the authority becomes invalid.
If you want to immediately remove it from client use the DestroyReplicatedSubObjectOnRemotePeers or TearOffReplicatedSubObject functions instead of this one.
@param SubObject The SubObject to remove
```

<a id="sym-1300618"></a>

## AActor::DestroyReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4176 · prototype

```
void AActor::DestroyReplicatedSubObjectOnRemotePeers(UObject * SubObject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312493)

Комментарий исходника

```
Stop replicating a subobject and tell actor channels to delete the replica of this subobject next time the Actor gets replicated.
Note it is up to the caller to delete the local object on the authority.
If you are using the legacy subobject replication method (ReplicateSubObjects() aka bReplicateUsingRegisteredSubObjectList=false) make sure the
subobject doesn't get replicated there either.
@param SubObject THe SubObject to delete
```

<a id="sym-1300619"></a>

## AActor::DestroyReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4179 · prototype

```
void AActor::DestroyReplicatedSubObjectOnRemotePeers(UActorComponent * OwnerComponent,UObject * SubObject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312494)

Комментарий исходника

```
Similar to the other destroy function but for subobjects owned by an ActorComponent
```

<a id="sym-1300620"></a>

## AActor::TearOffReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4190 · prototype

```
void AActor::TearOffReplicatedSubObjectOnRemotePeers(UObject * SubObject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312496)

Комментарий исходника

```
Stop replicating a subobject and tell actor channels who spawned a replica of this subobject to release ownership over it.
This means that on the remote connection the network engine will stop holding a reference to the subobject and it's up to other systems 
to keep that reference active or the subobject will get garbage collected.
Note that the subobject won't be replicated anymore, so it's final state on the client will be the one from the last replication update sent.
If you are using the legacy subobject replication method (ReplicateSubObjects() aka bReplicateUsingRegisteredSubObjectList=false) make sure the
subobject doesn't get replicated there either.
@param SubObject The SubObject to tear off
```

<a id="sym-1300621"></a>

## AActor::TearOffReplicatedSubObjectOnRemotePeers

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4193 · prototype

```
void AActor::TearOffReplicatedSubObjectOnRemotePeers(UActorComponent * OwnerComponent,UObject * SubObject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312495)

Комментарий исходника

```
Similar to the other tear off function but for subobjects owned by an ActorComponent
```

<a id="sym-1300622"></a>

## AActor::AddActorComponentReplicatedSubObject

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4201 · prototype

```
void AActor::AddActorComponentReplicatedSubObject(UActorComponent * OwnerComponent,UObject * SubObject,ELifetimeCondition NetCondition=COND_None)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312497)

Комментарий исходника

```
Register a SubObject that will get replicated along with the actor component owning it.
The subobject needs to be manually removed from the list before it gets deleted.
@param SubObject The SubObject to replicate
@param NetCondition Optional condition to select which type of connection we will replicate the object to.
```

<a id="sym-1300623"></a>

## AActor::RemoveActorComponentReplicatedSubObject

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4207 · prototype

```
void AActor::RemoveActorComponentReplicatedSubObject(UActorComponent * OwnerComponent,UObject * SubObject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312499)

Комментарий исходника

```
Unregister a SubObject owned by an ActorComponent so it stops being replicated.
@param SubObject The SubObject to remove
```

<a id="sym-1300624"></a>

## AActor::IsReplicatedSubObjectRegistered

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4210 · prototype

```
bool AActor::IsReplicatedSubObjectRegistered(const UObject * SubObject) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312500)

Комментарий исходника

```
Tells if the object has been registered as a replicated subobject of this actor
```

<a id="sym-1300625"></a>

## AActor::IsReplicatedActorComponentRegistered

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4213 · prototype

```
bool AActor::IsReplicatedActorComponentRegistered(const UActorComponent * ReplicatedComponent) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312501)

Комментарий исходника

```
Tells if the component has been registered as a replicated component
```

<a id="sym-1300626"></a>

## AActor::IsActorComponentReplicatedSubObjectRegistered

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4216 · prototype

```
bool AActor::IsActorComponentReplicatedSubObjectRegistered(const UActorComponent * OwnerComponent,const UObject * SubObject) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312502)

Комментарий исходника

```
Tells if an object owned by a component has been registered as a replicated subobject of the component
```

<a id="sym-1300627"></a>

## AActor::GetActorClassDefaultComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4225 · prototype

```
void AActor::GetActorClassDefaultComponents(const TSubclassOf<AActor> & InActorClass,const TSubclassOf<UActorComponent> & InComponentClass,TArray<const UActorComponent * > & OutComponents)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312180)

Комментарий исходника

```
Fetches all the components of ActorClass's CDO, including the ones added via the BP editor (which AActor.GetComponents fails to do for CDOs).
@param InActorClass		Class of AActor for which we will retrieve all components.
@param InComponentClass	Only retrieve components of this type.
@param OutComponents this is where the found components will end up. Note that the preexisting contents of OutComponents will get overridden.
```

<a id="sym-1300628"></a>

## AActor::GetActorClassDefaultComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4233 · prototype

```
const UActorComponent * AActor::GetActorClassDefaultComponent(const TSubclassOf<AActor> & InActorClass,const TSubclassOf<UActorComponent> & InComponentClass)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312184)

Комментарий исходника

```
Fetches the first component of ActorClass's CDO which match the requested component class. Will include the components added via the BP editor (which AActor.GetComponents fails to do for CDOs).
@param InActorClass		Class of AActor for which we will retrieve all components.
@param InComponentClass	Only retrieve components of this type.
@param OutComponents this is where the found components will end up. Note that the preexisting contents of OutComponents will get overridden.
```

<a id="sym-1300629"></a>

## AActor::GetActorClassDefaultComponentByName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4241 · prototype

```
const UActorComponent * AActor::GetActorClassDefaultComponentByName(const TSubclassOf<AActor> & InActorClass,const TSubclassOf<UActorComponent> & InComponentClass,FName InComponentName)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312182)

Комментарий исходника

```
Get the component of ActorClass's CDO that matches the given object name. Will consider all components, including the ones added via the BP editor (which AActor.GetComponents fails to do for CDOs).
@param InActorClass		Class of AActor for which we will search all components.
@param InComponentClass	Only consider components of this type.
@param OutComponents this is where the found components will end up. Note that the preexisting contents of OutComponents will get overridden.
```

<a id="sym-1300630"></a>

## AActor::ForEachComponentOfActorClassDefault

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4249 · prototype

```
void AActor::ForEachComponentOfActorClassDefault(const TSubclassOf<AActor> & InActorClass,const TSubclassOf<UActorComponent> & InComponentClass,TFunctionRef<bool (const UActorComponent *)> InFunc)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312186)

Комментарий исходника

```
Iterate over the components of ActorClass's CDO, including the ones added via the BP editor (which AActor.GetComponents fails to return).
@param InActorClass		Class of AActor for which we will retrieve all components.
@param InComponentClass	Only consider components of this type.
@param InFunc				Code that will be executed for each component. Must return true to continue iteration, or false to stop.
```

<a id="sym-1300631"></a>

## AActor::GetActorClassDefaultComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4256 · function

```
void AActor::GetActorClassDefaultComponents(const TSubclassOf<AActor> & InActorClass,TArray<const TComponentClass * > & OutComponents)
```

AST · строки 4256–4263

```
4258 Вызывает ForEachComponentOfActorClassDefault(InActorClass, TComponentClass::StaticClass(), [&](const UActorComponent* TemplateComponent) { OutComponents.Add(CastChecked<TComponentClass>(TemplateComponent)); return true; })
```

<a id="sym-1300632"></a>

## AActor::GetActorClassDefaultComponents::__anon084d66a00702

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4259 · function

```
AActor::GetActorClassDefaultComponents::__anon084d66a00702(const UActorComponent* TemplateComponent)
```

Тело лямбды · строки 4259–4262

```
4260 Вызывает OutComponents.Add(CastChecked<TComponentClass>(TemplateComponent))
4261 Возвращает true
```

<a id="sym-1300633"></a>

## AActor::GetActorClassDefaultComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4270 · function

```
const TComponentClass * AActor::GetActorClassDefaultComponent(const TSubclassOf<AActor> & InActorClass)
```

AST · строки 4270–4273

```
4272 Возвращает Cast<TComponentClass>(GetActorClassDefaultComponent(InActorClass, TComponentClass::StaticClass()))
```

<a id="sym-1300634"></a>

## AActor::GetActorClassDefaultComponentByName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4280 · function

```
const TComponentClass * AActor::GetActorClassDefaultComponentByName(const TSubclassOf<AActor> & InActorClass,FName InComponentName)
```

AST · строки 4280–4283

```
4282 Возвращает Cast<TComponentClass>(GetActorClassDefaultComponentByName(InActorClass, TComponentClass::StaticClass(), InComponentName))
```

<a id="sym-1300635"></a>

## AActor::ForEachComponentOfActorClassDefault

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4290 · function

```
void AActor::ForEachComponentOfActorClassDefault(const TSubclassOf<AActor> & InActorClass,TFunctionRef<bool (const TComponentClass *)> InFunc)
```

AST · строки 4290–4296

```
4292 Вызывает ForEachComponentOfActorClassDefault(InActorClass, TComponentClass::StaticClass(), [&](const UActorComponent* TemplateComponent) { return InFunc(CastChecked<TComponentClass>(TemplateComponent)); })
```

<a id="sym-1300636"></a>

## AActor::ForEachComponentOfActorClassDefault::__anon084d66a00802

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4293 · function

```
AActor::ForEachComponentOfActorClassDefault::__anon084d66a00802(const UActorComponent* TemplateComponent)
```

Тело лямбды · строки 4293–4295

```
4294 Возвращает InFunc(CastChecked<TComponentClass>(TemplateComponent))
```

<a id="sym-1300637"></a>

## AActor::RemoveReplicatedSubObjectFromList

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4307 · prototype

```
bool AActor::RemoveReplicatedSubObjectFromList(UObject * SubObject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312491)

Комментарий исходника

```
Remove the subobject from the registry list. Returns true if the object was found and removed from the list.
```

<a id="sym-1300638"></a>

## AActor::RemoveActorComponentReplicatedSubObjectFromList

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4310 · prototype

```
bool AActor::RemoveActorComponentReplicatedSubObjectFromList(UActorComponent * OwnerComponent,UObject * SubObject)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312498)

Комментарий исходника

```
Remove the subobject from a component's registry list. Returns true if the object was found and removed from the list.
```

<a id="sym-1300639"></a>

## AActor::AddComponentForReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4313 · prototype

```
void AActor::AddComponentForReplication(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312487)

Комментарий исходника

```
Check if a new component is replicated by the actor and must be registered in the list
```

<a id="sym-1300640"></a>

## AActor::AddComponentForReplication

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4314 · prototype

```
void AActor::AddComponentForReplication(UActorComponent * Component,EAddComponentForReplicationBehavior Type)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312488)

<a id="sym-1300641"></a>

## AActor::RemoveReplicatedComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4317 · prototype

```
void AActor::RemoveReplicatedComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312489)

Комментарий исходника

```
Remove a component from the replicated list
```

<a id="sym-1300642"></a>

## AActor::BuildReplicatedComponentsInfo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4320 · prototype

```
void AActor::BuildReplicatedComponentsInfo()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312503)

Комментарий исходника

```
Constructs the list of replicated components and their netcondition
```

<a id="sym-1300643"></a>

## AActor::AddInstanceComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4348 · prototype

```
void AActor::AddInstanceComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311998)

Комментарий исходника

```
Adds a component to the instance components array
```

<a id="sym-1300644"></a>

## AActor::RemoveInstanceComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4351 · prototype

```
void AActor::RemoveInstanceComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311999)

Комментарий исходника

```
Removes a component from the instance components array
```

<a id="sym-1300645"></a>

## AActor::ClearInstanceComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4354 · prototype

```
void AActor::ClearInstanceComponents(bool bDestroyComponents)
```

[Разбор связанной реализации](symbols-1312.md#sym-1312000)

Комментарий исходника

```
Clears the instance components array
```

<a id="sym-1300646"></a>

## AActor::GetInstanceComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4357 · prototype

```
const TArray<UActorComponent * > & AActor::GetInstanceComponents() const
```

[Разбор связанной реализации](symbols-1312.md#sym-1311997)

Комментарий исходника

```
Returns the instance components array
```

<a id="sym-1300647"></a>

## AActor::MakeNoise

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4378 · prototype

```
void AActor::MakeNoise(float Loudness=1.f,APawn * NoiseInstigator=nullptr,FVector NoiseLocation=FVector::ZeroVector,float MaxRange=0.f,FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311968)

Комментарий исходника

```
Trigger a noise caused by a given Pawn, at a given location.
Note that the NoiseInstigator Pawn MUST have a PawnNoiseEmitterComponent for the noise to be detected by a PawnSensingComponent.
Senders of MakeNoise should have an Instigator if they are not pawns, or pass a NoiseInstigator.

@param Loudness The relative loudness of this noise. Usual range is 0 (no noise) to 1 (full volume). If MaxRange is used, this scales the max range, otherwise it affects the hearing range specified by the sensor.
@param NoiseInstigator Pawn responsible for this noise.  Uses the actor's Instigator if NoiseInstigator is null
@param NoiseLocation Position of noise source.  If zero vector, use the actor's location.
@param MaxRange Max range at which the sound may be heard. A value of 0 indicates no max range (though perception may have its own range). Loudness scales the range. (Note: not supported for legacy PawnSensingComponent, only for AIPerception)
@param Tag Identifier for the noise.
```

<a id="sym-1300648"></a>

## AActor::MakeNoiseImpl

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4381 · prototype

```
void AActor::MakeNoiseImpl(AActor * NoiseMaker,float Loudness,APawn * NoiseInstigator,const FVector & NoiseLocation,float MaxRange,FName Tag)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311969)

Комментарий исходника

```
Default Implementation of MakeNoise
```

<a id="sym-1300649"></a>

## AActor::SetMakeNoiseDelegate

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4384 · prototype

```
void AActor::SetMakeNoiseDelegate(const FMakeNoiseDelegate & NewDelegate)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311970)

Комментарий исходника

```
Modifies the global delegate used for handling MakeNoise
```

<a id="sym-1300650"></a>

## AActor::IsComponentRelevantForNavigation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4390 · function

```
bool AActor::IsComponentRelevantForNavigation(UActorComponent * Component) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 4390–4390

```
4390 Возвращает true
```

<a id="sym-1300651"></a>

## AActor::DisplayDebug

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4413 · prototype

```
void AActor::DisplayDebug(class UCanvas * Canvas,const class FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311979)

Комментарий исходника

```
Draw important Actor variables on canvas.  HUD will call DisplayDebug() on the current ViewTarget when the ShowDebug exec is used

@param Canvas			Canvas to draw on

@param DebugDisplay		Contains information about what debug data to display

@param YL				[in]	Height of the previously drawn line.
						[out]	Height of the last line drawn by this function.

@param YPos				[in]	Y position on Canvas for the previously drawn line. YPos += YL, gives position to draw text for next debug line.
						[out]	Y position on Canvas for the last line drawn by this function.
```

<a id="sym-1300652"></a>

## AActor::GetDebugName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4416 · function

```
FString AActor::GetDebugName(const AActor * Actor)
```

AST · строки 4416–4416

```
4416 Возвращает Actor ? Actor->GetName() : TEXT("NULL")
```

<a id="sym-1300653"></a>

## AActor::InternalDispatchBlockingHit

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4425 · prototype

```
void AActor::InternalDispatchBlockingHit(UPrimitiveComponent * MyComp,UPrimitiveComponent * OtherComp,bool bSelfMoved,FHitResult const & Hit)
```

[Разбор связанной реализации](symbols-1312.md#sym-1311976)

Комментарий исходника

```
Helper that already assumes the Hit info is reversed, and avoids creating a temp FHitResult if possible.
```

<a id="sym-1300654"></a>

## AActor::InternalGetNetMode

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4428 · prototype

```
ENetMode AActor::InternalGetNetMode() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312072)

Комментарий исходника

```
Private version without inlining that does *not* check Dedicated server build flags (which should already have been done).
```

<a id="sym-1300655"></a>

## AActor::InternalPostEditUndo

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4431 · prototype

```
bool AActor::InternalPostEditUndo()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312257)

Комментарий исходника

```
Unified implementation function to be called from the two implementations of PostEditUndo for the AActor specific elements that need to happen.
```

<a id="sym-1300656"></a>

## AActor::IsActorFolderValid

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4438 · prototype

```
bool AActor::IsActorFolderValid() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312301)

<a id="sym-1300657"></a>

## AActor::SetFolderPathInternal

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4439 · prototype

```
void AActor::SetFolderPathInternal(const FName & InNewFolderPath,bool bInBroadcastChange=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312309)

<a id="sym-1300658"></a>

## AActor::SetFolderGuidInternal

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4440 · prototype

```
void AActor::SetFolderGuidInternal(const FGuid & InFolderGuid,bool bInBroadcastChange=true)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312308)

<a id="sym-1300659"></a>

## AActor::GetActorFolder

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4441 · prototype

```
UActorFolder * AActor::GetActorFolder(bool bSkipDeleted=true) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312303)

<a id="sym-1300660"></a>

## AActor::TemplateGetActorTransform

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4457 · function

```
const FTransform & AActor::TemplateGetActorTransform(const T * RootComponent)
```

Границы Ctags · строки 4457–4460

```
4459 Возвращает (RootComponent != nullptr) ? RootComponent->GetComponentTransform() : FTransform::Identity
```

<a id="sym-1300661"></a>

## AActor::TemplateGetActorLocation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4463 · function

```
FVector AActor::TemplateGetActorLocation(const T * RootComponent)
```

AST · строки 4463–4466

```
4465 Возвращает (RootComponent != nullptr) ? RootComponent->GetComponentLocation() : FVector::ZeroVector
```

<a id="sym-1300662"></a>

## AActor::TemplateGetActorRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4469 · function

```
FRotator AActor::TemplateGetActorRotation(const T * RootComponent)
```

AST · строки 4469–4472

```
4471 Возвращает (RootComponent != nullptr) ? RootComponent->GetComponentRotation() : FRotator::ZeroRotator
```

<a id="sym-1300663"></a>

## AActor::TemplateGetActorScale

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4475 · function

```
FVector AActor::TemplateGetActorScale(const T * RootComponent)
```

AST · строки 4475–4478

```
4477 Возвращает (RootComponent != nullptr) ? RootComponent->GetComponentScale() : FVector(1.f,1.f,1.f)
```

<a id="sym-1300664"></a>

## AActor::TemplateGetActorQuat

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4481 · function

```
FQuat AActor::TemplateGetActorQuat(const T * RootComponent)
```

AST · строки 4481–4484

```
4483 Возвращает (RootComponent != nullptr) ? RootComponent->GetComponentQuat() : FQuat(ForceInit)
```

<a id="sym-1300665"></a>

## AActor::TemplateGetActorForwardVector

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4487 · function

```
FVector AActor::TemplateGetActorForwardVector(const T * RootComponent)
```

AST · строки 4487–4490

```
4489 Возвращает (RootComponent != nullptr) ? RootComponent->GetForwardVector() : FVector::ForwardVector
```

<a id="sym-1300666"></a>

## AActor::TemplateGetActorUpVector

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4493 · function

```
FVector AActor::TemplateGetActorUpVector(const T * RootComponent)
```

AST · строки 4493–4496

```
4495 Возвращает (RootComponent != nullptr) ? RootComponent->GetUpVector() : FVector::UpVector
```

<a id="sym-1300667"></a>

## AActor::TemplateGetActorRightVector

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4499 · function

```
FVector AActor::TemplateGetActorRightVector(const T * RootComponent)
```

AST · строки 4499–4502

```
4501 Возвращает (RootComponent != nullptr) ? RootComponent->GetRightVector() : FVector::RightVector
```

<a id="sym-1300668"></a>

## AActor::GetHiddenPropertyName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4512 · function

```
const FName AActor::GetHiddenPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами AActor, bHidden. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4512–4515

```
4514 Возвращает GET_MEMBER_NAME_CHECKED(AActor, bHidden)
```

<a id="sym-1300669"></a>

## AActor::IsHidden

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4523 · function

```
bool AActor::IsHidden() const
```

AST · строки 4523–4526

```
4525 Возвращает bHidden
```

<a id="sym-1300670"></a>

## AActor::SetHidden

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4533 · prototype

```
void AActor::SetHidden(const bool bInHidden)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312155)

Комментарий исходника

```
Sets the value of bHidden without causing other side effects to this instance.

SetActorHiddenInGame is preferred preferred in most cases because it respects virtual behavior.
```

<a id="sym-1300671"></a>

## AActor::GetReplicateMovementPropertyName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4540 · function

```
const FName AActor::GetReplicateMovementPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами AActor, bReplicateMovement. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4540–4543

```
4542 Возвращает GET_MEMBER_NAME_CHECKED(AActor, bReplicateMovement)
```

<a id="sym-1300672"></a>

## AActor::IsReplicatingMovement

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4551 · function

```
bool AActor::IsReplicatingMovement() const
```

AST · строки 4551–4554

```
4553 Возвращает bReplicateMovement
```

<a id="sym-1300673"></a>

## AActor::SetReplicatingMovement

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4557 · prototype

```
void AActor::SetReplicatingMovement(bool bInReplicateMovement)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312156)

Комментарий исходника

```
Sets the value of bReplicateMovement without causing other side effects to this instance.
```

<a id="sym-1300674"></a>

## AActor::GetCanBeDamagedPropertyName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4564 · function

```
const FName AActor::GetCanBeDamagedPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами AActor, bCanBeDamaged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4564–4567

```
4566 Возвращает GET_MEMBER_NAME_CHECKED(AActor, bCanBeDamaged)
```

<a id="sym-1300675"></a>

## AActor::CanBeDamaged

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4575 · function

```
bool AActor::CanBeDamaged() const
```

AST · строки 4575–4578

```
4577 Возвращает bCanBeDamaged
```

<a id="sym-1300676"></a>

## AActor::SetCanBeDamaged

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4581 · prototype

```
void AActor::SetCanBeDamaged(bool bInCanBeDamaged)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312157)

Комментарий исходника

```
Sets the value of bCanBeDamaged without causing other side effects to this instance.
```

<a id="sym-1300677"></a>

## AActor::GetRolePropertyName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4588 · function

```
const FName AActor::GetRolePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами AActor, Role. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4588–4591

```
4590 Возвращает GET_MEMBER_NAME_CHECKED(AActor, Role)
```

<a id="sym-1300678"></a>

## AActor::SetRole

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4596 · prototype

```
void AActor::SetRole(ENetRole InRole)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312158)

Комментарий исходника

```
Sets the value of Role without causing other side effects to this instance.
```

<a id="sym-1300679"></a>

## AActor::GetReplicatedMovement

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4604 · function

```
const FRepMovement & AActor::GetReplicatedMovement() const
```

Границы Ctags · строки 4604–4607

```
4606 Возвращает ReplicatedMovement
```

<a id="sym-1300680"></a>

## AActor::GetReplicatedMovement_Mutable

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4615 · prototype

```
FRepMovement & AActor::GetReplicatedMovement_Mutable()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312159)

Комментарий исходника

```
Gets a reference to ReplicatedMovement with the expectation that it will be modified.

This exists so subclasses don't need to have direct access to the ReplicatedMovement property
so it can be made private later.
```

<a id="sym-1300681"></a>

## AActor::SetReplicatedMovement

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4618 · prototype

```
void AActor::SetReplicatedMovement(const FRepMovement & InReplicatedMovement)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312160)

Комментарий исходника

```
Sets the value of ReplicatedMovement without causing other side effects to this instance.
```

<a id="sym-1300682"></a>

## AActor::SetNetUpdateFrequency

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4624 · prototype

```
void AActor::SetNetUpdateFrequency(float Frequency)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312161)

Комментарий исходника

```
Set the frequency at which this object will be considered for replication.
```

<a id="sym-1300683"></a>

## AActor::GetNetUpdateFrequency

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4630 · prototype

```
float AActor::GetNetUpdateFrequency() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312163)

Комментарий исходника

```
Get the current frequency at which this object will be considered for replication.
```

<a id="sym-1300684"></a>

## AActor::SetMinNetUpdateFrequency

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4636 · prototype

```
void AActor::SetMinNetUpdateFrequency(float MinFrequency)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312164)

Комментарий исходника

```
Set the frequency to throttle down to when replicated properties are changing infrequently.
```

<a id="sym-1300685"></a>

## AActor::GetMinNetUpdateFrequency

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4642 · prototype

```
float AActor::GetMinNetUpdateFrequency() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312165)

Комментарий исходника

```
Get the frequency to throttle down to when replicated properties are changing infrequently.
```

<a id="sym-1300686"></a>

## AActor::SetNetCullDistanceSquared

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4648 · prototype

```
void AActor::SetNetCullDistanceSquared(float DistanceSq)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312166)

Комментарий исходника

```
Set the square of the max distance from the client's viewpoint that this actor is relevant and will be replicated.
```

<a id="sym-1300687"></a>

## AActor::GetNetCullDistanceSquared

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4654 · prototype

```
float AActor::GetNetCullDistanceSquared() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312167)

Комментарий исходника

```
Get the square of the max distance from the client's viewpoint that this actor is relevant and will be replicated.
```

<a id="sym-1300688"></a>

## AActor::GetInstigatorPropertyName

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4661 · function

```
const FName AActor::GetInstigatorPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами AActor, Instigator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4661–4664

```
4663 Возвращает GET_MEMBER_NAME_CHECKED(AActor, Instigator)
```

<a id="sym-1300689"></a>

## AActor::SetInstigator

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4667 · prototype

```
void AActor::SetInstigator(APawn * InInstigator)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312168)

Комментарий исходника

```
Sets the value of Instigator without causing other side effects to this instance.
```

<a id="sym-1300690"></a>

## AActor::SetActorIsPendingPostNetInit

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4670 · function

```
void AActor::SetActorIsPendingPostNetInit(bool bInIsPendingPostNetInit)
```

Выполняет присваивание bActorIsPendingPostNetInit из bInIsPendingPostNetInit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4670–4673

```
4672 Записывает в bActorIsPendingPostNetInit значение bInIsPendingPostNetInit
```

<a id="sym-1300691"></a>

## FMarkActorIsBeingDestroyed::FMarkActorIsBeingDestroyed

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4682 · function

```
FMarkActorIsBeingDestroyed::FMarkActorIsBeingDestroyed(AActor * InActor)
```

Выполняет присваивание InActor->bActorIsBeingDestroyed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4682–4685

```
4684 Записывает в InActor->bActorIsBeingDestroyed значение true
```

<a id="sym-1300692"></a>

## FSetActorWantsDestroyDuringBeginPlay::FSetActorWantsDestroyDuringBeginPlay

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4694 · function

```
FSetActorWantsDestroyDuringBeginPlay::FSetActorWantsDestroyDuringBeginPlay(AActor * InActor)
```

AST · строки 4694–4698

```
4696 Вызывает ensure(InActor->IsActorBeginningPlay())
4697 Записывает в InActor->bActorWantsDestroyDuringBeginPlay значение true
```

<a id="sym-1300693"></a>

## FActorLastRenderTime::Set

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4704 · function

```
void FActorLastRenderTime::Set(AActor * InActor,float LastRenderTime)
```

Передаёт управление InActor->LastRenderTime.SetLastRenderTime с аргументами LastRenderTime. Сам вызов записан как отдельная инструкция.

AST · строки 4704–4707

```
4706 Вызывает InActor->LastRenderTime.SetLastRenderTime(LastRenderTime)
```

<a id="sym-1300694"></a>

## FActorLastRenderTime::GetPtr

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4709 · function

```
FActorLastRenderTime * FActorLastRenderTime::GetPtr(AActor * InActor)
```

AST · строки 4709–4712

```
4711 Возвращает (InActor ? &InActor->LastRenderTime : nullptr)
```

<a id="sym-1300695"></a>

## FActorPreRegistrationAccessor::IncrementalPreRegisterComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4718 · function

```
void FActorPreRegistrationAccessor::IncrementalPreRegisterComponents(AActor * InActor)
```

Передаёт управление InActor->IncrementalPreRegisterComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4718–4721

```
4720 Вызывает InActor->IncrementalPreRegisterComponents()
```

<a id="sym-1300696"></a>

## FActorPreRegistrationAccessor::HasPreRegisteredAllComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4723 · function

```
bool FActorPreRegistrationAccessor::HasPreRegisteredAllComponents(const AActor * InActor)
```

Возвращает результат InActor->HasPreRegisteredAllComponents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4723–4726

```
4725 Возвращает InActor->HasPreRegisteredAllComponents()
```

<a id="sym-1300697"></a>

## FActorPreRegistrationAccessor::IncrementalPreUnregisterComponents

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4728 · function

```
void FActorPreRegistrationAccessor::IncrementalPreUnregisterComponents(AActor * InActor)
```

Передаёт управление InActor->IncrementalPreUnregisterComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 4728–4731

```
4730 Вызывает InActor->IncrementalPreUnregisterComponents()
```

<a id="sym-1300698"></a>

## FSetActorHiddenInSceneOutliner::FSetActorHiddenInSceneOutliner

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4739 · function

```
FSetActorHiddenInSceneOutliner::FSetActorHiddenInSceneOutliner(AActor * InActor,bool bHidden=true)
```

AST · строки 4739–4742

```
4741 Записывает в InActor->bListedInSceneOutliner значение !bHidden
```

<a id="sym-1300699"></a>

## FSetActorGuid::FSetActorGuid

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4754 · function

```
FSetActorGuid::FSetActorGuid(AActor * InActor,const FGuid & InActorGuid)
```

Выполняет присваивание InActor->ActorGuid из InActorGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4754–4757

```
4756 Записывает в InActor->ActorGuid значение InActorGuid
```

<a id="sym-1300700"></a>

## FSetActorReplicates::FSetActorReplicates

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4767 · function

```
FSetActorReplicates::FSetActorReplicates(AActor * InActor,bool bInReplicates)
```

AST · строки 4767–4775

```
4769 Если (InActor->bReplicates != bInReplicates)
4771   Вызывает check(!InActor->bActorInitialized)
4772   Записывает в InActor->bReplicates значение bInReplicates
4773   Записывает в InActor->RemoteRole значение (bInReplicates ? ROLE_SimulatedProxy : ROLE_None)
```

<a id="sym-1300701"></a>

## FSetActorInstanceGuid::FSetActorInstanceGuid

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4782 · function

```
FSetActorInstanceGuid::FSetActorInstanceGuid(AActor * InActor,const FGuid & InActorInstanceGuid)
```

AST · строки 4782–4789

```
4784 Записывает в InActor->ActorInstanceGuid значение InActorInstanceGuid
4785 Если (InActorInstanceGuid == InActor->ActorGuid)
4787   Вызывает InActor->ActorInstanceGuid.Invalidate()
```

<a id="sym-1300702"></a>

## FSetActorFolderPath::FSetActorFolderPath

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4799 · function

```
FSetActorFolderPath::FSetActorFolderPath(AActor * InActor,const FName InFolderPath,bool bInBroadcastChange=true)
```

Передаёт управление InActor->SetFolderPathInternal с аргументами InFolderPath, bInBroadcastChange. Сам вызов записан как отдельная инструкция.

AST · строки 4799–4802

```
4801 Вызывает InActor->SetFolderPathInternal(InFolderPath, bInBroadcastChange)
```

<a id="sym-1300703"></a>

## FSetActorContentBundleGuid::FSetActorContentBundleGuid

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4809 · function

```
FSetActorContentBundleGuid::FSetActorContentBundleGuid(AActor * InActor,const FGuid & InContentBundleGuid)
```

Выполняет присваивание InActor->ContentBundleGuid из InContentBundleGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4809–4812

```
4811 Записывает в InActor->ContentBundleGuid значение InContentBundleGuid
```

<a id="sym-1300704"></a>

## FAssignActorDataLayer::AddDataLayerAsset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4821 · prototype

```
bool FAssignActorDataLayer::AddDataLayerAsset(AActor * InActor,const UDataLayerAsset * InDataLayerAsset)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312345)

<a id="sym-1300705"></a>

## FAssignActorDataLayer::RemoveDataLayerAsset

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4822 · prototype

```
bool FAssignActorDataLayer::RemoveDataLayerAsset(AActor * InActor,const UDataLayerAsset * InDataLayerAsset)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312346)

<a id="sym-1300706"></a>

## FSetActorIsInLevelInstance::FSetActorIsInLevelInstance

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4838 · function

```
FSetActorIsInLevelInstance::FSetActorIsInLevelInstance(AActor * InActor,ELevelInstanceType InLevelInstanceType)
```

Выполняет присваивание InActor->LevelInstanceType из InLevelInstanceType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4838–4841

```
4840 Записывает в InActor->LevelInstanceType значение InLevelInstanceType
```

<a id="sym-1300707"></a>

## FAddActorLevelInstanceFlags::FAddActorLevelInstanceFlags

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4851 · function

```
FAddActorLevelInstanceFlags::FAddActorLevelInstanceFlags(AActor * InActor,ELevelInstanceFlags InFlagsToAdd)
```

Передаёт управление EnumAddFlags с аргументами InActor->LevelInstanceFlags, InFlagsToAdd. Сам вызов записан как отдельная инструкция.

AST · строки 4851–4854

```
4853 Вызывает EnumAddFlags(InActor->LevelInstanceFlags, InFlagsToAdd)
```

<a id="sym-1300708"></a>

## FRemoveActorLevelInstanceFlags::FRemoveActorLevelInstanceFlags

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4864 · function

```
FRemoveActorLevelInstanceFlags::FRemoveActorLevelInstanceFlags(AActor * InActor,ELevelInstanceFlags InFlagsToRemove)
```

Передаёт управление EnumRemoveFlags с аргументами InActor->LevelInstanceFlags, InFlagsToRemove. Сам вызов записан как отдельная инструкция.

AST · строки 4864–4867

```
4866 Вызывает EnumRemoveFlags(InActor->LevelInstanceFlags, InFlagsToRemove)
```

<a id="sym-1300709"></a>

## FActorComponentTickFunction::ExecuteTickHelper

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4877 · function

```
void FActorComponentTickFunction::ExecuteTickHelper(UActorComponent * Target,bool bTickInEditor,float DeltaTime,ELevelTick TickType,const ExecuteTickLambda & ExecuteTickFunc)
```

AST · строки 4877–4895

```
4879 Если (IsValid(Target))
4881   Объявляет — FScopeCycleCounterUObject ComponentScope(Target);
4882   Объявляет — FScopeCycleCounterUObject AdditionalScope(Target->AdditionalStatObject());
4884   Если (Target->bRegistered)
4886     Объявляет — AActor* MyOwner = Target->GetOwner();
4887     Если (TickType != LEVELTICK_ViewportsOnly || bTickInEditor || (MyOwner && MyOwner->ShouldTickIfViewportsOnly()))
4890       Объявляет — const float TimeDilation = (MyOwner ? MyOwner->CustomTimeDilation : 1.f);
4891       Вызывает ExecuteTickFunc(DeltaTime * TimeDilation)
```

<a id="sym-1300710"></a>

## TInlineComponentArray::TInlineComponentArray

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4898 · function

```
TInlineComponentArray::TInlineComponentArray(const AActor * Actor,bool bIncludeFromChildActors)
```

AST · строки 4898–4905

```
4899 Инициализирует — : Super()
4901 Если (Actor)
4903   Вызывает Actor->GetComponents(*this, bIncludeFromChildActors)
```

<a id="sym-1300711"></a>

## AActor::K2_GetActorLocation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4910 · function

```
FVector AActor::K2_GetActorLocation() const
```

Возвращает результат GetActorLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4910–4913

```
4912 Возвращает GetActorLocation()
```

<a id="sym-1300712"></a>

## AActor::K2_GetActorRotation

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4915 · function

```
FRotator AActor::K2_GetActorRotation() const
```

Возвращает результат GetActorRotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4915–4918

```
4917 Возвращает GetActorRotation()
```

<a id="sym-1300713"></a>

## AActor::K2_GetRootComponent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4920 · function

```
USceneComponent * AActor::K2_GetRootComponent() const
```

Возвращает результат GetRootComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4920–4923

```
4922 Возвращает GetRootComponent()
```

<a id="sym-1300714"></a>

## AActor::GetActorForwardVector

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4925 · function

```
FVector AActor::GetActorForwardVector() const
```

AST · строки 4925–4928

```
4927 Возвращает TemplateGetActorForwardVector(ToRawPtr(RootComponent))
```

<a id="sym-1300715"></a>

## AActor::GetActorUpVector

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4930 · function

```
FVector AActor::GetActorUpVector() const
```

AST · строки 4930–4933

```
4932 Возвращает TemplateGetActorUpVector(ToRawPtr(RootComponent))
```

<a id="sym-1300716"></a>

## AActor::GetActorRightVector

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4935 · function

```
FVector AActor::GetActorRightVector() const
```

AST · строки 4935–4938

```
4937 Возвращает TemplateGetActorRightVector(ToRawPtr(RootComponent))
```

<a id="sym-1300717"></a>

## AActor::GetSimpleCollisionRadius

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4941 · function

```
float AActor::GetSimpleCollisionRadius() const
```

AST · строки 4941–4946

```
4943 Объявляет — float Radius, HalfHeight;
4944 Вызывает GetSimpleCollisionCylinder(Radius, HalfHeight)
4945 Возвращает Radius
```

<a id="sym-1300718"></a>

## AActor::GetSimpleCollisionHalfHeight

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4948 · function

```
float AActor::GetSimpleCollisionHalfHeight() const
```

AST · строки 4948–4953

```
4950 Объявляет — float Radius, HalfHeight;
4951 Вызывает GetSimpleCollisionCylinder(Radius, HalfHeight)
4952 Возвращает HalfHeight
```

<a id="sym-1300719"></a>

## AActor::GetSimpleCollisionCylinderExtent

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4955 · function

```
FVector AActor::GetSimpleCollisionCylinderExtent() const
```

AST · строки 4955–4960

```
4957 Объявляет — float Radius, HalfHeight;
4958 Вызывает GetSimpleCollisionCylinder(Radius, HalfHeight)
4959 Возвращает FVector(Radius, Radius, HalfHeight)
```

<a id="sym-1300720"></a>

## AActor::GetActorEnableCollision

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4962 · function

```
bool AActor::GetActorEnableCollision() const
```

AST · строки 4962–4965

```
4964 Возвращает bActorEnableCollision
```

<a id="sym-1300721"></a>

## AActor::HasAuthority

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4967 · function

```
bool AActor::HasAuthority() const
```

AST · строки 4967–4970

```
4969 Возвращает (GetLocalRole() == ROLE_Authority)
```

<a id="sym-1300722"></a>

## AActor::GetOwner

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4972 · function

```
AActor * AActor::GetOwner() const
```

AST · строки 4972–4975

```
4974 Возвращает Owner
```

<a id="sym-1300723"></a>

## AActor::GetNetOwner

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4977 · function

```
const AActor * AActor::GetNetOwner() const
```

AST · строки 4977–4982

```
4981 Возвращает Owner
```

<a id="sym-1300724"></a>

## AActor::GetRemoteRole

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4984 · function

```
ENetRole AActor::GetRemoteRole() const
```

AST · строки 4984–4987

```
4986 Возвращает RemoteRole
```

<a id="sym-1300725"></a>

## AActor::GetNetMode

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 4989 · function

```
ENetMode AActor::GetNetMode() const
```

AST · строки 4989–4999

```
4992 Если (IsRunningDedicatedServer() && (NetDriverName == NAME_None || NetDriverName == NAME_GameNetDriver))
4995   Возвращает NM_DedicatedServer
4998 Возвращает InternalGetNetMode()
```

<a id="sym-1300726"></a>

## AActor::IsNetMode

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 5001 · function

```
bool AActor::IsNetMode(ENetMode Mode) const
```

AST · строки 5001–5022

```
5003 Ветка препроцессора — #if UE_EDITOR
5005   Возвращает GetNetMode() == Mode
5006   Ветка препроцессора — #else
5008     Если (Mode == NM_DedicatedServer)
5010       Возвращает IsRunningDedicatedServer()
5012     Иначе
5012       Если (NetDriverName == NAME_None || NetDriverName == NAME_GameNetDriver)
5015         Возвращает !IsRunningDedicatedServer() && (InternalGetNetMode() == Mode)
5017       Иначе
5019         Возвращает (InternalGetNetMode() == Mode)
```

<a id="sym-1300727"></a>

## DEFINE_ACTORDESC_TYPE

Source/Runtime/Engine/Classes/GameFramework/Actor.h, строка 5029 · prototype

```
DEFINE_ACTORDESC_TYPE(AActor,FWorldPartitionActorDesc)
```

[Одноимённые определения макроса](macros.md#macro-388)

<a id="sym-1300728"></a>

## FActorPrimitiveColorHandler::__anon3a8805d60102

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 24 · function

```
FActorPrimitiveColorHandler::__anon3a8805d60102()
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — []
24 Пустое тело функции.
```

<a id="sym-1300729"></a>

## FActorPrimitiveColorHandler::FActorPrimitiveColorHandler

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 38 · prototype

```
UE_API FActorPrimitiveColorHandler::FActorPrimitiveColorHandler()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312436)

<a id="sym-1300730"></a>

## FActorPrimitiveColorHandler::Get

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 39 · prototype

```
UE_API FActorPrimitiveColorHandler & FActorPrimitiveColorHandler::Get()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312438)

<a id="sym-1300731"></a>

## FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 41 · prototype

```
UE_API void FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler(FPrimitiveColorHandler & PrimitiveColorHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1300732"></a>

## FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 42 · prototype

```
UE_API void FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler(FName InHandlerName,const FText & InHandlerText,const FGetColorFunc & InHandlerFunc,const FActivateFunc & InActivateFunc=DefaultFunc,const FText & InHandlerToolTipText=FText ())
```

[Разбор связанной реализации](symbols-1313.md#sym-1312440)

<a id="sym-1300733"></a>

## FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 43 · prototype

```
UE_API void FActorPrimitiveColorHandler::RegisterPrimitiveColorHandler(FName InHandlerName,const FText & InHandlerText,bool bInAvailalbleInEditor,const FGetColorFunc & InHandlerFunc,const FActivateFunc & InActivateFunc=DefaultFunc,const FText & InHandlerToolTipText=FText ())
```

[Разбор связанной реализации](symbols-1313.md#sym-1312441)

<a id="sym-1300734"></a>

## FActorPrimitiveColorHandler::UnregisterPrimitiveColorHandler

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 44 · prototype

```
UE_API void FActorPrimitiveColorHandler::UnregisterPrimitiveColorHandler(FName InHandlerName)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312442)

<a id="sym-1300735"></a>

## FActorPrimitiveColorHandler::GetRegisteredPrimitiveColorHandlers

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 45 · prototype

```
UE_API void FActorPrimitiveColorHandler::GetRegisteredPrimitiveColorHandlers(TArray<FPrimitiveColorHandler> & OutPrimitiveColorHandlers) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312451)

<a id="sym-1300736"></a>

## FActorPrimitiveColorHandler::GetActivePrimitiveColorHandler

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 47 · prototype

```
UE_API FName FActorPrimitiveColorHandler::GetActivePrimitiveColorHandler() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312449)

<a id="sym-1300737"></a>

## FActorPrimitiveColorHandler::SetActivePrimitiveColorHandler

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 48 · prototype

```
UE_API bool FActorPrimitiveColorHandler::SetActivePrimitiveColorHandler(FName InHandlerName,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312443)

<a id="sym-1300738"></a>

## FActorPrimitiveColorHandler::GetActivePrimitiveColorHandlerDisplayName

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 50 · prototype

```
UE_API FText FActorPrimitiveColorHandler::GetActivePrimitiveColorHandlerDisplayName() const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312450)

<a id="sym-1300739"></a>

## FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 52 · prototype

```
UE_API void FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler(FName InHandlerName,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312444)

<a id="sym-1300740"></a>

## FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 53 · prototype

```
UE_API void FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler(FName InHandlerName,const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312446)

<a id="sym-1300741"></a>

## FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 54 · prototype

```
UE_API void FActorPrimitiveColorHandler::RefreshPrimitiveColorHandler(FName InHandlerName,const TArray<UPrimitiveComponent * > & InPrimitiveComponents)
```

[Разбор связанной реализации](symbols-1313.md#sym-1312448)

<a id="sym-1300742"></a>

## FActorPrimitiveColorHandler::GetPrimitiveColor

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 56 · prototype

```
UE_API FLinearColor FActorPrimitiveColorHandler::GetPrimitiveColor(const UPrimitiveComponent * InPrimitiveComponent) const
```

[Разбор связанной реализации](symbols-1313.md#sym-1312452)

<a id="sym-1300743"></a>

## FActorPrimitiveColorHandler::InitActivePrimitiveColorHandler

Source/Runtime/Engine/Classes/GameFramework/ActorPrimitiveColorHandler.h, строка 59 · prototype

```
void FActorPrimitiveColorHandler::InitActivePrimitiveColorHandler()
```

[Разбор связанной реализации](symbols-1313.md#sym-1312437)

<a id="sym-1300744"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Engine/Classes/GameFramework/AsyncActionHandleSaveGame.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnAsyncHandleSaveGame,USaveGame *,SaveGame,bool,bSuccess)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAsyncHandleSaveGame,USaveGame *,SaveGame,bool,bSuccess). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1300745"></a>

## UAsyncActionHandleSaveGame::AsyncSaveGameToSlot

Source/Runtime/Engine/Classes/GameFramework/AsyncActionHandleSaveGame.h, строка 32 · prototype

```
UAsyncActionHandleSaveGame * UAsyncActionHandleSaveGame::AsyncSaveGameToSlot(UObject * WorldContextObject,USaveGame * SaveGameObject,const FString & SlotName,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327424)

Комментарий исходника

```
Schedule an async save to a specific slot. UGameplayStatics::AsyncSaveGameToSlot is the native version of this.
When the save has succeeded or failed, the completed pin is activated with success/failure and the save game object.
Keep in mind that some platforms may not support trying to load and save at the same time.

@param SaveGameObject	Object that contains data about the save game that we want to write out.
@param SlotName			Name of the save game slot to load from.
@param UserIndex			The platform user index that identifies the user doing the saving, ignored on some platforms.
```

<a id="sym-1300746"></a>

## UAsyncActionHandleSaveGame::AsyncLoadGameFromSlot

Source/Runtime/Engine/Classes/GameFramework/AsyncActionHandleSaveGame.h, строка 43 · prototype

```
UAsyncActionHandleSaveGame * UAsyncActionHandleSaveGame::AsyncLoadGameFromSlot(UObject * WorldContextObject,const FString & SlotName,const int32 UserIndex)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327425)

Комментарий исходника

```
Schedule an async load of a specific slot. UGameplayStatics::AsyncLoadGameFromSlot is the native version of this.
When the load has succeeded or failed, the completed pin is activated with success/failure and the newly loaded save game object if valid.
Keep in mind that some platforms may not support trying to load and save at the same time.

@param SlotName			Name of the save game slot to load from.
@param UserIndex			The platform user index that identifies the user doing the saving, ignored on some platforms.
```

<a id="sym-1300747"></a>

## UAsyncActionHandleSaveGame::Activate

Source/Runtime/Engine/Classes/GameFramework/AsyncActionHandleSaveGame.h, строка 50 · prototype

```
void UAsyncActionHandleSaveGame::Activate()
```

[Разбор связанной реализации](symbols-1328.md#sym-1327426)

Комментарий исходника

```
Execute the actual operation
```

<a id="sym-1300748"></a>

## UAsyncActionHandleSaveGame::HandleAsyncSave

Source/Runtime/Engine/Classes/GameFramework/AsyncActionHandleSaveGame.h, строка 71 · prototype

```
void UAsyncActionHandleSaveGame::HandleAsyncSave(const FString & SlotName,const int32 UserIndex,bool bSuccess)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327427)

Комментарий исходника

```
Function callbacks for load/save
```

<a id="sym-1300749"></a>

## UAsyncActionHandleSaveGame::HandleAsyncLoad

Source/Runtime/Engine/Classes/GameFramework/AsyncActionHandleSaveGame.h, строка 72 · prototype

```
void UAsyncActionHandleSaveGame::HandleAsyncLoad(const FString & SlotName,const int32 UserIndex,USaveGame * LoadedSave)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327428)

<a id="sym-1300750"></a>

## UAsyncActionHandleSaveGame::ExecuteCompleted

Source/Runtime/Engine/Classes/GameFramework/AsyncActionHandleSaveGame.h, строка 75 · prototype

```
void UAsyncActionHandleSaveGame::ExecuteCompleted(bool bSuccess)
```

[Разбор связанной реализации](symbols-1328.md#sym-1327429)

Комментарий исходника

```
Called at completion of save/load to execute delegate
```

<a id="sym-1300751"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 35 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FMovementModeChangedSignature,class ACharacter *,Character,EMovementMode,PrevMovementMode,uint8,PreviousCustomMode)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovementModeChangedSignature,class ACharacter *,Character,EMovementMode,PrevMovementMode,uint8,PreviousCustomMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1300752"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 36 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FCharacterMovementUpdatedSignature,float,DeltaSeconds,FVector,OldLocation,FVector,OldVelocity)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FCharacterMovementUpdatedSignature,float,DeltaSeconds,FVector,OldLocation,FVector,OldVelocity). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1300753"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 37 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FCharacterReachedApexSignature)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FCharacterReachedApexSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1300754"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 38 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FLandedSignature,const FHitResult &,Hit)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FLandedSignature,const FHitResult &,Hit). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1300755"></a>

## FRepRootMotionMontage::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 50 · prototype

```
FRepRootMotionMontage::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1300756"></a>

## FRepRootMotionMontage::~FRepRootMotionMontage

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 54 · prototype

```
FRepRootMotionMontage::~FRepRootMotionMontage()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1300757"></a>

## FRepRootMotionMontage::FRepRootMotionMontage

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 55 · prototype

```
FRepRootMotionMontage::FRepRootMotionMontage(const FRepRootMotionMontage &)
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1300758"></a>

## FRepRootMotionMontage::FRepRootMotionMontage

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 56 · prototype

```
FRepRootMotionMontage::FRepRootMotionMontage(FRepRootMotionMontage &&)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1300759"></a>

## FRepRootMotionMontage::operator =

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 57 · prototype

```
FRepRootMotionMontage & FRepRootMotionMontage::operator =(const FRepRootMotionMontage &)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1300760"></a>

## FRepRootMotionMontage::operator =

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 58 · prototype

```
FRepRootMotionMontage & FRepRootMotionMontage::operator =(FRepRootMotionMontage &&)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1300761"></a>

## FRepRootMotionMontage::Clear

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 115 · function

```
void FRepRootMotionMontage::Clear()
```

AST · строки 115–120

```
117 Записывает в bIsActive значение false
118 Записывает в Animation значение nullptr
119 Вызывает AuthoritativeRootMotion.Clear()
```

<a id="sym-1300762"></a>

## FRepRootMotionMontage::HasRootMotion

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 123 · function

```
bool FRepRootMotionMontage::HasRootMotion() const
```

AST · строки 123–126

```
125 Возвращает (Animation != nullptr)
```

<a id="sym-1300763"></a>

## FRepRootMotionMontage::GetAnimMontage

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 128 · prototype

```
UAnimMontage * FRepRootMotionMontage::GetAnimMontage() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318978)

<a id="sym-1300764"></a>

## FSimulatedRootMotionReplicatedMove::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 134 · prototype

```
FSimulatedRootMotionReplicatedMove::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1300765"></a>

## MovementBaseUtility::IsDynamicBase

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 152 · prototype

```
bool MovementBaseUtility::IsDynamicBase(const UPrimitiveComponent * MovementBase)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318863)

Комментарий исходника

```
Determine whether MovementBase can possibly move.
```

<a id="sym-1300766"></a>

## MovementBaseUtility::IsSimulatedBase

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 156 · prototype

```
bool MovementBaseUtility::IsSimulatedBase(const UPrimitiveComponent * MovementBase)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318864)

Комментарий исходника

```
Determine whether MovementBase is simulating or attached to a simulating object.
```

<a id="sym-1300767"></a>

## MovementBaseUtility::UseRelativeLocation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 160 · function

```
bool MovementBaseUtility::UseRelativeLocation(const UPrimitiveComponent * MovementBase)
```

AST с фрагментами · строки 160–165

```
162 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return IsDynamicBase(MovementBase);
164 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1300768"></a>

## MovementBaseUtility::AddTickDependency

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 169 · prototype

```
void MovementBaseUtility::AddTickDependency(FTickFunction & BasedObjectTick,UPrimitiveComponent * NewBase)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318865)

Комментарий исходника

```
Ensure that BasedObjectTick ticks after NewBase
```

<a id="sym-1300769"></a>

## MovementBaseUtility::RemoveTickDependency

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 173 · prototype

```
void MovementBaseUtility::RemoveTickDependency(FTickFunction & BasedObjectTick,UPrimitiveComponent * OldBase)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318866)

Комментарий исходника

```
Remove tick dependency of BasedObjectTick on OldBase
```

<a id="sym-1300770"></a>

## MovementBaseUtility::GetMovementBaseVelocity

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 177 · prototype

```
FVector MovementBaseUtility::GetMovementBaseVelocity(const UPrimitiveComponent * MovementBase,const FName BoneName)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318867)

Комментарий исходника

```
Get the velocity of the given component, first checking the ComponentVelocity and falling back to the physics velocity if necessary.
```

<a id="sym-1300771"></a>

## MovementBaseUtility::GetMovementBaseTangentialVelocity

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 181 · prototype

```
FVector MovementBaseUtility::GetMovementBaseTangentialVelocity(const UPrimitiveComponent * MovementBase,const FName BoneName,const FVector & WorldLocation)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318868)

Комментарий исходника

```
Get the tangential velocity at WorldLocation for the given component.
```

<a id="sym-1300772"></a>

## MovementBaseUtility::GetMovementBaseTransform

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 185 · prototype

```
bool MovementBaseUtility::GetMovementBaseTransform(const UPrimitiveComponent * MovementBase,const FName BoneName,FVector & OutLocation,FQuat & OutQuat)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318869)

Комментарий исходника

```
Get the transform (local-to-world) for the given MovementBase, optionally at the location of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone.
```

<a id="sym-1300773"></a>

## MovementBaseUtility::TransformLocationToWorld

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 189 · prototype

```
bool MovementBaseUtility::TransformLocationToWorld(const UPrimitiveComponent * MovementBase,const FName BoneName,const FVector & LocalLocation,FVector & OutLocationWorldSpace)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318870)

Комментарий исходника

```
Convert a local location to a world location for a given MovementBase. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-1300774"></a>

## MovementBaseUtility::TransformLocationToLocal

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 193 · prototype

```
bool MovementBaseUtility::TransformLocationToLocal(const UPrimitiveComponent * MovementBase,const FName BoneName,const FVector & WorldSpaceLocation,FVector & OutLocalLocation)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318871)

Комментарий исходника

```
Convert a world location to a local location for a given MovementBase, optionally at the location of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-1300775"></a>

## MovementBaseUtility::TransformDirectionToWorld

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 197 · prototype

```
bool MovementBaseUtility::TransformDirectionToWorld(const UPrimitiveComponent * MovementBase,const FName BoneName,const FVector & LocalDirection,FVector & OutDirectionWorldSpace)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318872)

Комментарий исходника

```
Convert a local direction to a world direction for a given MovementBase. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-1300776"></a>

## MovementBaseUtility::TransformDirectionToLocal

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 201 · prototype

```
bool MovementBaseUtility::TransformDirectionToLocal(const UPrimitiveComponent * MovementBase,const FName BoneName,const FVector & WorldSpaceDirection,FVector & OutLocalDirection)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318873)

Комментарий исходника

```
Convert a world direction to a local direction for a given MovementBase, optionally relative to the orientation of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-1300777"></a>

## MovementBaseUtility::IsDynamicBase

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 206 · prototype

```
bool MovementBaseUtility::IsDynamicBase(const FMovementBaseInterfaceData * MovementBase)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318874)

Комментарий исходника

```
Determine whether MovementBase can possibly move.
```

<a id="sym-1300778"></a>

## MovementBaseUtility::IsSimulatedBase

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 209 · prototype

```
bool MovementBaseUtility::IsSimulatedBase(const FMovementBaseInterfaceData * MovementBase)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318875)

Комментарий исходника

```
Determine whether MovementBase is simulating or attached to a simulating object.
```

<a id="sym-1300779"></a>

## MovementBaseUtility::AddTickDependency

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 212 · prototype

```
void MovementBaseUtility::AddTickDependency(FTickFunction & BasedObjectTick,FMovementBaseInterfaceData * MovementBase)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318876)

Комментарий исходника

```
Ensure that BasedObjectTick ticks after NewBase
```

<a id="sym-1300780"></a>

## MovementBaseUtility::RemoveTickDependency

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 215 · prototype

```
void MovementBaseUtility::RemoveTickDependency(FTickFunction & BasedObjectTick,FMovementBaseInterfaceData * MovementBase)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318877)

Комментарий исходника

```
Remove tick dependency of BasedObjectTick on OldBase
```

<a id="sym-1300781"></a>

## MovementBaseUtility::UseRelativeLocation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 218 · function

```
bool MovementBaseUtility::UseRelativeLocation(const FMovementBaseInterfaceData * MovementBase)
```

Возвращает результат IsDynamicBase с аргументами MovementBase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает IsDynamicBase(MovementBase)
```

<a id="sym-1300782"></a>

## MovementBaseUtility::GetMovementBaseVelocity

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 224 · prototype

```
FVector MovementBaseUtility::GetMovementBaseVelocity(const FMovementBaseInterfaceData * MovementBase,const FName BoneName)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318878)

Комментарий исходника

```
Get the velocity of the MovementBase, first checking the ComponentVelocity and falling back to the physics velocity if necessary.
```

<a id="sym-1300783"></a>

## MovementBaseUtility::GetMovementBaseTangentialVelocity

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 227 · prototype

```
FVector MovementBaseUtility::GetMovementBaseTangentialVelocity(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,const FVector & WorldLocation)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318879)

Комментарий исходника

```
Get the tangential velocity at WorldLocation for the MovementBase.
```

<a id="sym-1300784"></a>

## MovementBaseUtility::GetMovementBaseTransform

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 230 · prototype

```
bool MovementBaseUtility::GetMovementBaseTransform(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,FVector & OutLocation,FQuat & OutQuat)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318880)

Комментарий исходника

```
Get the transform (local-to-world) for the given MovementBase, optionally at the location of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone.
```

<a id="sym-1300785"></a>

## MovementBaseUtility::TransformLocationToWorld

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 233 · prototype

```
bool MovementBaseUtility::TransformLocationToWorld(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,const FVector & LocalLocation,FVector & OutLocationWorldSpace)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318881)

Комментарий исходника

```
Convert a local location to a world location for a given MovementBase. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-1300786"></a>

## MovementBaseUtility::TransformLocationToLocal

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 236 · prototype

```
bool MovementBaseUtility::TransformLocationToLocal(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,const FVector & WorldSpaceLocation,FVector & OutLocalLocation)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318882)

Комментарий исходника

```
Convert a world location to a local location for a given MovementBase, optionally at the location of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-1300787"></a>

## MovementBaseUtility::TransformDirectionToWorld

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 239 · prototype

```
bool MovementBaseUtility::TransformDirectionToWorld(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,const FVector & LocalDirection,FVector & OutDirectionWorldSpace)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318883)

Комментарий исходника

```
Convert a local direction to a world direction for a given MovementBase. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-1300788"></a>

## MovementBaseUtility::TransformDirectionToLocal

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 242 · prototype

```
bool MovementBaseUtility::TransformDirectionToLocal(const FMovementBaseInterfaceData * MovementBase,const FName BoneName,const FVector & WorldSpaceDirection,FVector & OutLocalDirection)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318884)

Комментарий исходника

```
Convert a world direction to a local direction for a given MovementBase, optionally relative to the orientation of a bone. Returns false if MovementBase is nullptr, or if BoneName is not a valid bone. Scaling is ignored.
```

<a id="sym-1300789"></a>

## MovementBaseUtility::DoesMovementBaseDataMatch

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 245 · prototype

```
bool MovementBaseUtility::DoesMovementBaseDataMatch(const FMovementBaseInterfaceData * MovementBaseDataA,const FMovementBaseInterfaceData * MovementBaseDataB)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318885)

Комментарий исходника

```
Returns true if movement base data passed in matches. Even if both are invalid.
```

<a id="sym-1300790"></a>

## MovementBaseUtility::IsMovementBaseDataValid

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 248 · prototype

```
bool MovementBaseUtility::IsMovementBaseDataValid(const FMovementBaseInterfaceData * MovementBaseData)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318886)

Комментарий исходника

```
Returns true if MovementBaseData is valid (both not null and underlying FMovementBaseInterfaceData::IsValid check)
```

<a id="sym-1300791"></a>

## MovementBaseUtility::GetMovementBaseDataFromPhysicsOwner

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 251 · prototype

```
FMovementBaseInterfaceData MovementBaseUtility::GetMovementBaseDataFromPhysicsOwner(UObject * PhysicsObjectOwner)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318887)

Комментарий исходника

```
Returns FMovementBaseInterfaceData with movement base data extracted from the PhysicsObjectOwner passed in.
```

<a id="sym-1300792"></a>

## MovementBaseUtility::GetMovementBaseDataFromHitResult

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 254 · prototype

```
FMovementBaseInterfaceData MovementBaseUtility::GetMovementBaseDataFromHitResult(const FHitResult * HitResult)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318888)

Комментарий исходника

```
Returns FMovementBaseInterfaceData with movement base data extracted from the HitResult passed in.
```

<a id="sym-1300793"></a>

## FBasedMovementInfo::GENERATED_USTRUCT_BODY

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 261 · prototype

```
FBasedMovementInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1300794"></a>

## FBasedMovementInfo::~FBasedMovementInfo

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 265 · prototype

```
FBasedMovementInfo::~FBasedMovementInfo()
```

Явное объявление · строки 265–265

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1300795"></a>

## FBasedMovementInfo::FBasedMovementInfo

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 266 · prototype

```
FBasedMovementInfo::FBasedMovementInfo(const FBasedMovementInfo &)
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1300796"></a>

## FBasedMovementInfo::FBasedMovementInfo

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 267 · prototype

```
FBasedMovementInfo::FBasedMovementInfo(FBasedMovementInfo &&)
```

Явное объявление · строки 267–267

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1300797"></a>

## FBasedMovementInfo::operator =

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 268 · prototype

```
FBasedMovementInfo & FBasedMovementInfo::operator =(const FBasedMovementInfo &)
```

Явное объявление · строки 268–268

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1300798"></a>

## FBasedMovementInfo::operator =

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 269 · prototype

```
FBasedMovementInfo & FBasedMovementInfo::operator =(FBasedMovementInfo &&)
```

Явное объявление · строки 269–269

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1300799"></a>

## FBasedMovementInfo::HasRelativeLocation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 310 · function

```
bool FBasedMovementInfo::HasRelativeLocation() const
```

Возвращает результат MovementBaseUtility::UseRelativeLocation с аргументами &MovementBaseInterfaceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает MovementBaseUtility::UseRelativeLocation(&MovementBaseInterfaceData)
```

<a id="sym-1300800"></a>

## FBasedMovementInfo::HasRelativeRotation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 316 · function

```
bool FBasedMovementInfo::HasRelativeRotation() const
```

AST · строки 316–319

```
318 Возвращает bRelativeRotation && HasRelativeLocation()
```

<a id="sym-1300801"></a>

## FBasedMovementInfo::IsBaseUnresolved

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 322 · function

```
bool FBasedMovementInfo::IsBaseUnresolved() const
```

AST · строки 322–325

```
324 Возвращает (!MovementBaseInterfaceData.IsValid()) && bServerHasBaseComponent
```

<a id="sym-1300802"></a>

## ACharacter::ACharacter

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 343 · prototype

```
ACharacter::ACharacter(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1319.md#sym-1318824)

Комментарий исходника

```
Default UObject constructor.
```

<a id="sym-1300803"></a>

## ACharacter::GetLifetimeReplicatedProps

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 345 · prototype

```
void ACharacter::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318940)

<a id="sym-1300804"></a>

## ACharacter::GetReplicatedCustomConditionState

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 347 · prototype

```
void ACharacter::GetReplicatedCustomConditionState(FCustomPropertyConditionState & OutActiveState) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318938)

<a id="sym-1300805"></a>

## ACharacter::ServerMovePacked

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 377 · prototype

```
void ACharacter::ServerMovePacked(const FCharacterServerMovePackedBits & PackedBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1300806"></a>

## ACharacter::ServerMovePacked_Implementation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 378 · prototype

```
void ACharacter::ServerMovePacked_Implementation(const FCharacterServerMovePackedBits & PackedBits)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318953)

<a id="sym-1300807"></a>

## ACharacter::ServerMovePacked_Validate

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 379 · prototype

```
bool ACharacter::ServerMovePacked_Validate(const FCharacterServerMovePackedBits & PackedBits)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318954)

<a id="sym-1300808"></a>

## ACharacter::ClientMoveResponsePacked

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 386 · prototype

```
void ACharacter::ClientMoveResponsePacked(const FCharacterMoveResponsePackedBits & PackedBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-1300809"></a>

## ACharacter::ClientMoveResponsePacked_Implementation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 387 · prototype

```
void ACharacter::ClientMoveResponsePacked_Implementation(const FCharacterMoveResponsePackedBits & PackedBits)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318967)

<a id="sym-1300810"></a>

## ACharacter::ClientMoveResponsePacked_Validate

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 388 · prototype

```
bool ACharacter::ClientMoveResponsePacked_Validate(const FCharacterMoveResponsePackedBits & PackedBits)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318968)

<a id="sym-1300811"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 396 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMove,ServerMovePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicated function sent by client to server - contains client movement and view info.
```

<a id="sym-1300812"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 399 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMove_Implementation,ServerMovePacked_Implementation)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300813"></a>

## ACharacter::ServerMove_Validate

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 401 · prototype

```
bool ACharacter::ServerMove_Validate(float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 CompressedMoveFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318956)

<a id="sym-1300814"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 407 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveNoBase,ServerMovePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicated function sent by client to server. Saves bandwidth over ServerMove() by implying that ClientMovementBase and ClientBaseBoneName are null.
Passes through to CharacterMovement->ServerMove_Implementation() with null base params.
```

<a id="sym-1300815"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 410 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveNoBase_Implementation,ServerMovePacked_Implementation)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300816"></a>

## ACharacter::ServerMoveNoBase_Validate

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 412 · prototype

```
bool ACharacter::ServerMoveNoBase_Validate(float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 CompressedMoveFlags,uint8 ClientRoll,uint32 View,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318958)

<a id="sym-1300817"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 415 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveDual,ServerMovePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicated function sent by client to server - contains client movement and view info for two moves.
```

<a id="sym-1300818"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 418 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveDual_Implementation,ServerMovePacked_Implementation)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300819"></a>

## ACharacter::ServerMoveDual_Validate

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 420 · prototype

```
bool ACharacter::ServerMoveDual_Validate(float TimeStamp0,FVector_NetQuantize10 InAccel0,uint8 PendingFlags,uint32 View0,float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 NewFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318960)

<a id="sym-1300820"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 423 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveDualNoBase,ServerMovePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicated function sent by client to server - contains client movement and view info for two moves.
```

<a id="sym-1300821"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 426 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveDualNoBase_Implementation,ServerMovePacked_Implementation)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300822"></a>

## ACharacter::ServerMoveDualNoBase_Validate

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 428 · prototype

```
bool ACharacter::ServerMoveDualNoBase_Validate(float TimeStamp0,FVector_NetQuantize10 InAccel0,uint8 PendingFlags,uint32 View0,float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 NewFlags,uint8 ClientRoll,uint32 View,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318962)

<a id="sym-1300823"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 431 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveDualHybridRootMotion,ServerMovePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicated function sent by client to server - contains client movement and view info for two moves. First move is non root motion, second is root motion.
```

<a id="sym-1300824"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 434 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveDualHybridRootMotion_Implementation,ServerMovePacked_Implementation)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300825"></a>

## ACharacter::ServerMoveDualHybridRootMotion_Validate

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 436 · prototype

```
bool ACharacter::ServerMoveDualHybridRootMotion_Validate(float TimeStamp0,FVector_NetQuantize10 InAccel0,uint8 PendingFlags,uint32 View0,float TimeStamp,FVector_NetQuantize10 InAccel,FVector_NetQuantize100 ClientLoc,uint8 NewFlags,uint8 ClientRoll,uint32 View,UPrimitiveComponent * ClientMovementBase,FName ClientBaseBoneName,uint8 ClientMovementMode)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318964)

<a id="sym-1300826"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 439 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveOld,ServerMovePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Resending an (important) old move. Process it if not already processed.
```

<a id="sym-1300827"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 442 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ServerMoveOld_Implementation,ServerMovePacked_Implementation)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300828"></a>

## ACharacter::ServerMoveOld_Validate

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 444 · prototype

```
bool ACharacter::ServerMoveOld_Validate(float OldTimeStamp,FVector_NetQuantize10 OldAccel,uint8 OldMoveFlags)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318966)

<a id="sym-1300829"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 447 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAckGoodMove,ClientMoveResponsePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
If no client adjustment is needed after processing received ServerMove(), ack the good move so client can remove it from SavedMoves
```

<a id="sym-1300830"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 450 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAckGoodMove_Implementation,ClientMoveResponsePacked_Implementation)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300831"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 454 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAdjustPosition,ClientMoveResponsePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicate position correction to client, associated with a timestamped servermove.  Client will replay subsequent moves after applying adjustment.
```

<a id="sym-1300832"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 457 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAdjustPosition_Implementation,ClientMoveResponsePacked_Implementation)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300833"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 460 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientVeryShortAdjustPosition,ClientMoveResponsePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300834"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 464 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientVeryShortAdjustPosition_Implementation,ClientMoveResponsePacked_Implementation)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300835"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 468 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAdjustRootMotionPosition,ClientMoveResponsePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicate position correction to client when using root motion for movement. (animation root motion specific)
```

<a id="sym-1300836"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 471 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAdjustRootMotionPosition_Implementation,ClientMoveResponsePacked_Implementation)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300837"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 475 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAdjustRootMotionSourcePosition,ClientMoveResponsePacked)
```

[Одноимённые определения макроса](macros.md#macro-463)

Комментарий исходника

```
Replicate root motion source correction to client when using root motion for movement.
```

<a id="sym-1300838"></a>

## ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 478 · prototype

```
ACharacter::DEPRECATED_CHARACTER_MOVEMENT_RPC(ClientAdjustRootMotionSourcePosition_Implementation,ClientMoveResponsePacked_Implementation)
```

[Одноимённые определения макроса](macros.md#macro-463)

<a id="sym-1300839"></a>

## ACharacter::GetMesh

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 487 · function

```
class:USkeletalMeshComponent * ACharacter::GetMesh() const
```

AST · строки 487–487

```
487 Возвращает Mesh
```

<a id="sym-1300840"></a>

## ACharacter::GetCharacterMovement

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 494 · function

```
T * ACharacter::GetCharacterMovement() const
```

AST · строки 494–497

```
496 Возвращает CastChecked<T>(CharacterMovement, ECastCheckedType::NullAllowed)
```

<a id="sym-1300841"></a>

## ACharacter::GetCharacterMovement

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 498 · function

```
UCharacterMovementComponent * ACharacter::GetCharacterMovement() const
```

AST · строки 498–498

```
498 Возвращает CharacterMovement
```

<a id="sym-1300842"></a>

## ACharacter::GetCapsuleComponent

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 504 · function

```
class:UCapsuleComponent * ACharacter::GetCapsuleComponent() const
```

AST · строки 504–504

```
504 Возвращает CapsuleComponent
```

<a id="sym-1300843"></a>

## ACharacter::GetArrowComponent

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 511 · function

```
class:UArrowComponent * ACharacter::GetArrowComponent() const
```

AST · строки 511–511

```
511 Возвращает ArrowComponent
```

<a id="sym-1300844"></a>

## ACharacter::SetBase

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 516 · prototype

```
void ACharacter::SetBase(UPrimitiveComponent * NewBase,const FName BoneName=NAME_None,bool bNotifyActor=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318889)

Комментарий исходника

```
Sets the component the Character is walking on, used by CharacterMovement walking movement to be able to follow dynamic objects.
```

<a id="sym-1300845"></a>

## ACharacter::SetBase

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 519 · prototype

```
void ACharacter::SetBase(FMovementBaseInterfaceData * MovementBaseInterfaceData,const FName BoneName=NAME_None,bool bNotifyActor=true)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318890)

Комментарий исходника

```
Sets the component the Character is walking on, used by CharacterMovement walking movement to be able to follow dynamic objects.
```

<a id="sym-1300846"></a>

## ACharacter::CacheInitialMeshOffset

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 527 · prototype

```
void ACharacter::CacheInitialMeshOffset(FVector MeshRelativeLocation,FRotator MeshRelativeRotation)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318829)

Комментарий исходника

```
Cache mesh offset from capsule. This is used as the target for network smoothing interpolation, when the mesh is offset with lagged smoothing.
This is automatically called during initialization; call this at runtime if you intend to change the default mesh offset from the capsule.
@see GetBaseTranslationOffset(), GetBaseRotationOffset()
```

<a id="sym-1300847"></a>

## ACharacter::GetReplicatedBasedMovement_Mutable

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 539 · prototype

```
FBasedMovementInfo & ACharacter::GetReplicatedBasedMovement_Mutable()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318893)

Комментарий исходника

```
This is the Replicated version of relative movement. Do not modify on simulated proxies! Returns non-const ReplicatedBasedMovement.
```

<a id="sym-1300848"></a>

## ACharacter::SetReplicatedBasedMovement

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 541 · prototype

```
void ACharacter::SetReplicatedBasedMovement(const FBasedMovementInfo & InReplicatedBasedMovement)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318894)

Комментарий исходника

```
This is the Replicated version of relative movement. Do not modify on simulated proxies! Sets ReplicatedBasedMovement
```

<a id="sym-1300849"></a>

## ACharacter::OnRep_ReplicatedBasedMovement

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 546 · prototype

```
void ACharacter::OnRep_ReplicatedBasedMovement()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318923)

Комментарий исходника

```
Rep notify for ReplicatedBasedMovement
```

<a id="sym-1300850"></a>

## ACharacter::SetReplicateMovement

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 549 · prototype

```
void ACharacter::SetReplicateMovement(bool bInReplicateMovement)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318854)

Комментарий исходника

```
Set whether this actor's movement replicates to network clients.
```

<a id="sym-1300851"></a>

## ACharacter::ShouldReplicateAcceleration

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 553 · function

```
bool ACharacter::ShouldReplicateAcceleration() const
```

Результат определяет оператор != для левого операнда CharacterCVars::EnableCharacterAccelerationReplication и правого операнда 0.

AST · строки 553–553

```
553 Возвращает CharacterCVars::EnableCharacterAccelerationReplication != 0
```

<a id="sym-1300852"></a>

## ACharacter::BaseChange

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 571 · prototype

```
void ACharacter::BaseChange()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318910)

Комментарий исходника

```
Event called after actor's base changes (if SetBase was requested to notify us with bNotifyPawn).
```

<a id="sym-1300853"></a>

## ACharacter::SetReplicatedServerLastTransformUpdateTimeStamp

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 585 · prototype

```
void ACharacter::SetReplicatedServerLastTransformUpdateTimeStamp(const float InReplicatedServerLastTransformUpdateTimeStamp)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318891)

Комментарий исходника

```
This is the value of the CharacterMovement timestamp, and is replicated down to SimulatedProxies to assist with visual smoothing of the character. May not be updated every frame to reduce bandwidth. This function sets ReplicatedServerLastTransformUpdateTimeStamp.
```

<a id="sym-1300854"></a>

## ACharacter::SetReplayLastTransformUpdateTimeStamp

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 588 · prototype

```
void ACharacter::SetReplayLastTransformUpdateTimeStamp(const float InReplayLastTransformUpdateTimeStamp)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318892)

Комментарий исходника

```
This is updated every frame to the latest timestamp, but only replicated to Replays, this is because we want to save positions to the replay replication connection each frame to ensure smooth movement. Sets ReplayLastTransformUpdateTimeStamp.
```

<a id="sym-1300855"></a>

## ACharacter::SetReplicatedGravityDirection

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 591 · prototype

```
void ACharacter::SetReplicatedGravityDirection(const FVector & InReplicatedGravityDirection)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318900)

Комментарий исходника

```
CharacterMovement Custom gravity direction replicated for simulated proxies. This function sets ReplicatedGravityDirection and also marks property as dirty.
```

<a id="sym-1300856"></a>

## ACharacter::OnRep_ReplayLastTransformUpdateTimeStamp

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 594 · prototype

```
void ACharacter::OnRep_ReplayLastTransformUpdateTimeStamp()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318926)

<a id="sym-1300857"></a>

## ACharacter::GetReplicatedServerLastTransformUpdateTimeStamp

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 597 · function

```
float ACharacter::GetReplicatedServerLastTransformUpdateTimeStamp() const
```

AST · строки 597–597

```
597 Возвращает ReplicatedServerLastTransformUpdateTimeStamp
```

<a id="sym-1300858"></a>

## ACharacter::GetReplayLastTransformUpdateTimeStamp

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 600 · function

```
float ACharacter::GetReplayLastTransformUpdateTimeStamp() const
```

AST · строки 600–600

```
600 Возвращает ReplayLastTransformUpdateTimeStamp
```

<a id="sym-1300859"></a>

## ACharacter::GetBasedMovement

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 603 · function

```
const FBasedMovementInfo & ACharacter::GetBasedMovement() const
```

Границы Ctags · строки 603–603

```
603 Возвращает BasedMovement
```

<a id="sym-1300860"></a>

## ACharacter::GetReplicatedBasedMovement

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 606 · function

```
const FBasedMovementInfo & ACharacter::GetReplicatedBasedMovement() const
```

Границы Ctags · строки 606–606

```
606 Возвращает ReplicatedBasedMovement
```

<a id="sym-1300861"></a>

## ACharacter::SaveRelativeBasedMovement

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 609 · prototype

```
void ACharacter::SaveRelativeBasedMovement(const FVector & NewRelativeLocation,const FRotator & NewRotation,bool bRelativeRotation)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318896)

Комментарий исходника

```
Save a new relative location in BasedMovement and a new rotation with is either relative or absolute.
```

<a id="sym-1300862"></a>

## ACharacter::GetReplicatedMovementMode

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 612 · function

```
uint8 ACharacter::GetReplicatedMovementMode() const
```

AST · строки 612–612

```
612 Возвращает ReplicatedMovementMode
```

<a id="sym-1300863"></a>

## ACharacter::GetBaseTranslationOffset

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 616 · function

```
FVector ACharacter::GetBaseTranslationOffset() const
```

AST · строки 616–616

```
616 Возвращает BaseTranslationOffset
```

<a id="sym-1300864"></a>

## ACharacter::GetBaseRotationOffset

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 619 · function

```
FQuat ACharacter::GetBaseRotationOffset() const
```

AST · строки 619–619

```
619 Возвращает BaseRotationOffset
```

<a id="sym-1300865"></a>

## ACharacter::GetBaseRotationOffsetRotator

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 623 · function

```
FRotator ACharacter::GetBaseRotationOffsetRotator() const
```

AST · строки 623–623

```
623 Возвращает GetBaseRotationOffset().Rotator()
```

<a id="sym-1300866"></a>

## ACharacter::GetGravityDirection

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 626 · prototype

```
FVector ACharacter::GetGravityDirection() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318897)

Комментарий исходника

```
Returns vector direction of gravity
```

<a id="sym-1300867"></a>

## ACharacter::GetGravityTransform

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 629 · prototype

```
FQuat ACharacter::GetGravityTransform() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318898)

Комментарий исходника

```
Returns a quaternion transforming from world space into gravity relative space
```

<a id="sym-1300868"></a>

## ACharacter::GetReplicatedGravityDirection

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 632 · prototype

```
FVector ACharacter::GetReplicatedGravityDirection() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318899)

Комментарий исходника

```
Returns replicated gravity direction for simulated proxies
```

<a id="sym-1300869"></a>

## ACharacter::OnRep_IsCrouched

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 654 · prototype

```
void ACharacter::OnRep_IsCrouched()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318851)

Комментарий исходника

```
Handle Crouching replicated from server
```

<a id="sym-1300870"></a>

## ACharacter::SetProxyCharacterMovementActive

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 696 · prototype

```
void ACharacter::SetProxyCharacterMovementActive(bool bInActive)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318852)

<a id="sym-1300871"></a>

## ACharacter::OnRep_IsCharacterMovementActive

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 699 · prototype

```
void ACharacter::OnRep_IsCharacterMovementActive()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318853)

<a id="sym-1300872"></a>

## ACharacter::SetReplicatedMovementMode

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 706 · prototype

```
void ACharacter::SetReplicatedMovementMode(const uint8 InReplicatedMovementMode)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318895)

Комментарий исходника

```
Sets CharacterMovement MovementMode (and custom mode) replicated for simulated proxies. Use CharacterMovementComponent::UnpackNetworkMovementMode() to translate it. This function sets the compressed value of ReplicatedMovementMode.
```

<a id="sym-1300873"></a>

## ACharacter::PostLoad

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 765 · prototype

```
void ACharacter::PostLoad()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318827)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-1300874"></a>

## ACharacter::BeginPlay

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 769 · prototype

```
void ACharacter::BeginPlay()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318828)

Комментарий исходника

```
~ Begin AActor Interface.
```

<a id="sym-1300875"></a>

## ACharacter::ClearCrossLevelReferences

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 770 · prototype

```
void ACharacter::ClearCrossLevelReferences()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318862)

<a id="sym-1300876"></a>

## ACharacter::PreNetReceive

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 771 · prototype

```
void ACharacter::PreNetReceive()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318921)

<a id="sym-1300877"></a>

## ACharacter::PostNetReceive

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 772 · prototype

```
void ACharacter::PostNetReceive()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318922)

<a id="sym-1300878"></a>

## ACharacter::GatherCurrentMovement

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 773 · prototype

```
void ACharacter::GatherCurrentMovement()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318924)

<a id="sym-1300879"></a>

## ACharacter::OnRep_ReplicatedMovement

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 774 · prototype

```
void ACharacter::OnRep_ReplicatedMovement()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318925)

<a id="sym-1300880"></a>

## ACharacter::PostNetReceiveLocationAndRotation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 775 · prototype

```
void ACharacter::PostNetReceiveLocationAndRotation()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318936)

<a id="sym-1300881"></a>

## ACharacter::GetSimpleCollisionCylinder

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 776 · prototype

```
void ACharacter::GetSimpleCollisionCylinder(float & CollisionRadius,float & CollisionHalfHeight) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318834)

<a id="sym-1300882"></a>

## ACharacter::FindComponentByClass

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 777 · prototype

```
UActorComponent * ACharacter::FindComponentByClass(const TSubclassOf<UActorComponent> ComponentClass) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318837)

<a id="sym-1300883"></a>

## ACharacter::TornOff

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 778 · prototype

```
void ACharacter::TornOff()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318907)

<a id="sym-1300884"></a>

## ACharacter::NotifyActorBeginOverlap

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 779 · prototype

```
void ACharacter::NotifyActorBeginOverlap(AActor * OtherActor)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318908)

<a id="sym-1300885"></a>

## ACharacter::NotifyActorEndOverlap

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 780 · prototype

```
void ACharacter::NotifyActorEndOverlap(AActor * OtherActor)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318909)

<a id="sym-1300886"></a>

## ACharacter::FindComponentByClass

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 784 · function

```
T * ACharacter::FindComponentByClass() const
```

AST · строки 784–787

```
786 Возвращает AActor::FindComponentByClass<T>()
```

<a id="sym-1300887"></a>

## ACharacter::GetNavAgentLocation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 790 · prototype

```
FVector ACharacter::GetNavAgentLocation() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318901)

Комментарий исходника

```
~ Begin INavAgentInterface Interface
```

<a id="sym-1300888"></a>

## ACharacter::PostInitializeComponents

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 794 · prototype

```
void ACharacter::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318826)

Комментарий исходника

```
~ Begin APawn Interface.
```

<a id="sym-1300889"></a>

## ACharacter::GetMovementComponent

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 795 · prototype

```
UPawnMovementComponent * ACharacter::GetMovementComponent() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318830)

<a id="sym-1300890"></a>

## ACharacter::GetMovementBase

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 798 · function

```
UPrimitiveComponent * ACharacter::GetMovementBase() const
```

AST · строки 798–798

```
798 Возвращает Cast<UPrimitiveComponent>(GetMovementBaseObject())
```

<a id="sym-1300891"></a>

## ACharacter::GetMovementBaseObject

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 800 · function

```
UObject * ACharacter::GetMovementBaseObject() const
```

Возвращает результат BasedMovement.MovementBaseInterfaceData.GetMovementBaseObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–800

```
800 Возвращает BasedMovement.MovementBaseInterfaceData.GetMovementBaseObject()
```

<a id="sym-1300892"></a>

## ACharacter::GetMovementBaseInterfaceData

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 801 · prototype

```
const FMovementBaseInterfaceData * ACharacter::GetMovementBaseInterfaceData() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318831)

<a id="sym-1300893"></a>

## ACharacter::GetMovementBaseInterfaceData_Mutable

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 802 · prototype

```
FMovementBaseInterfaceData * ACharacter::GetMovementBaseInterfaceData_Mutable()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318832)

<a id="sym-1300894"></a>

## ACharacter::GetDefaultHalfHeight

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 804 · prototype

```
float ACharacter::GetDefaultHalfHeight() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318836)

<a id="sym-1300895"></a>

## ACharacter::TurnOff

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 805 · prototype

```
void ACharacter::TurnOff()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318902)

<a id="sym-1300896"></a>

## ACharacter::Restart

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 806 · prototype

```
void ACharacter::Restart()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318903)

<a id="sym-1300897"></a>

## ACharacter::PawnClientRestart

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 807 · prototype

```
void ACharacter::PawnClientRestart()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318904)

<a id="sym-1300898"></a>

## ACharacter::PossessedBy

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 808 · prototype

```
void ACharacter::PossessedBy(AController * NewController)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318905)

<a id="sym-1300899"></a>

## ACharacter::UnPossessed

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 809 · prototype

```
void ACharacter::UnPossessed()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318906)

<a id="sym-1300900"></a>

## ACharacter::SetupPlayerInputComponent

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 810 · prototype

```
void ACharacter::SetupPlayerInputComponent(class UInputComponent * PlayerInputComponent)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318833)

<a id="sym-1300901"></a>

## ACharacter::DisplayDebug

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 811 · prototype

```
void ACharacter::DisplayDebug(class UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318911)

<a id="sym-1300902"></a>

## ACharacter::RecalculateBaseEyeHeight

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 812 · prototype

```
void ACharacter::RecalculateBaseEyeHeight()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318850)

<a id="sym-1300903"></a>

## ACharacter::UpdateNavigationRelevance

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 813 · prototype

```
void ACharacter::UpdateNavigationRelevance()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318835)

<a id="sym-1300904"></a>

## ACharacter::ApplyDamageMomentum

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 817 · prototype

```
void ACharacter::ApplyDamageMomentum(float DamageTaken,FDamageEvent const & DamageEvent,APawn * PawnInstigator,AActor * DamageCauser)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318861)

Комментарий исходника

```
Apply momentum caused by damage.
```

<a id="sym-1300905"></a>

## ACharacter::Jump

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 828 · prototype

```
void ACharacter::Jump()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318915)

Комментарий исходника

```
Make the character jump on the next update.	 
If you want your character to jump according to the time that the jump key is held,
then you can set JumpMaxHoldTime to some non-zero value. Make sure in this case to
call StopJumping() when you want the jump's z-velocity to stop being applied (such 
as on a button up event), otherwise the character will carry on receiving the 
velocity until JumpKeyHoldTime reaches JumpMaxHoldTime.
```

<a id="sym-1300906"></a>

## ACharacter::StopJumping

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 837 · prototype

```
void ACharacter::StopJumping()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318916)

Комментарий исходника

```
Stop the character from jumping on the next update. 
Call this from an input event (such as a button 'up' event) to cease applying
jump Z-velocity. If this is not called, then jump z-velocity will be applied
until JumpMaxHoldTime is reached.
```

<a id="sym-1300907"></a>

## ACharacter::CanJump

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 847 · prototype

```
bool ACharacter::CanJump() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318841)

Комментарий исходника

```
Check if the character can jump in the current state.

The default implementation may be overridden or extended by implementing the custom CanJump event in Blueprints. 

@Return Whether the character can jump in the current state.
```

<a id="sym-1300908"></a>

## ACharacter::GetProxyIsJumpForceApplied

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 850 · function

```
bool ACharacter::GetProxyIsJumpForceApplied() const
```

AST · строки 850–850

```
850 Возвращает bProxyIsJumpForceApplied
```

<a id="sym-1300909"></a>

## ACharacter::SetProxyIsJumpForceApplied

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 852 · prototype

```
void ACharacter::SetProxyIsJumpForceApplied(const bool bInProxyIsJumpForceApplied)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318844)

Комментарий исходника

```
Set to indicate that this Character is currently under the force of a jump (if JumpMaxHoldTime is non-zero). IsJumpProvidingForce() handles this as well. This function sets bProxyIsJumpForceApplied
```

<a id="sym-1300910"></a>

## ACharacter::IsCrouched

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 855 · prototype

```
bool ACharacter::IsCrouched() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318845)

Комментарий исходника

```
Set by character movement to specify that this Character is currently crouched. This function returns bIsCrouched.
```

<a id="sym-1300911"></a>

## ACharacter::SetIsCrouched

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 857 · prototype

```
void ACharacter::SetIsCrouched(const bool bInIsCrouched)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318846)

Комментарий исходника

```
Specifies whether this Character is currently crouched or not. This function sets bIsCrouched and marks property as dirty.
```

<a id="sym-1300912"></a>

## ACharacter::CanJumpInternal

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 872 · prototype

```
bool ACharacter::CanJumpInternal() const
```

Явное объявление · строки 872–872

```
872 Событие ACharacter::CanJumpInternal допускает переопределение в Blueprint. Нативная точка реализации — CanJumpInternal_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1319.md#sym-1318842)

<a id="sym-1300913"></a>

## ACharacter::CanJumpInternal_Implementation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 873 · prototype

```
bool ACharacter::CanJumpInternal_Implementation() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318842)

<a id="sym-1300914"></a>

## ACharacter::JumpIsAllowedInternal

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 874 · prototype

```
bool ACharacter::JumpIsAllowedInternal() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318843)

<a id="sym-1300915"></a>

## ACharacter::ResetJumpState

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 879 · prototype

```
void ACharacter::ResetJumpState()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318847)

Комментарий исходника

```
Marks character as not trying to jump
```

<a id="sym-1300916"></a>

## ACharacter::IsJumpProvidingForce

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 886 · prototype

```
bool ACharacter::IsJumpProvidingForce() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318849)

Комментарий исходника

```
True if jump is actively providing a force, such as when the jump key is held and the time it has been held is less than JumpMaxHoldTime.
@see CharacterMovement->IsFalling
```

<a id="sym-1300917"></a>

## ACharacter::PlayAnimMontage

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 890 · prototype

```
float ACharacter::PlayAnimMontage(class UAnimMontage * AnimMontage,float InPlayRate=1.f,FName StartSectionName=NAME_None)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318946)

Комментарий исходника

```
Play Animation Montage on the character mesh. Returns the length of the animation montage in seconds, or 0.f if failed to play. *
```

<a id="sym-1300918"></a>

## ACharacter::StopAnimMontage

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 894 · prototype

```
void ACharacter::StopAnimMontage(class UAnimMontage * AnimMontage=nullptr)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318947)

Комментарий исходника

```
Stop Animation Montage. If nullptr, it will stop what's currently active. The Blend Out Time is taken from the montage asset that is being stopped. *
```

<a id="sym-1300919"></a>

## ACharacter::GetCurrentMontage

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 898 · prototype

```
class:UAnimMontage * ACharacter::GetCurrentMontage() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318948)

Комментарий исходника

```
Return current playing Montage *
```

<a id="sym-1300920"></a>

## ACharacter::LaunchCharacter

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 908 · prototype

```
void ACharacter::LaunchCharacter(FVector LaunchVelocity,bool bXYOverride,bool bZOverride)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318912)

Комментарий исходника

```
Set a pending launch velocity on the Character. This velocity will be processed on the next CharacterMovementComponent tick,
and will set it to the "falling" state. Triggers the OnLaunched event.
@PARAM LaunchVelocity is the velocity to impart to the Character
@PARAM bXYOverride if true replace the XY part of the Character's velocity instead of adding to it.
@PARAM bZOverride if true replace the Z component of the Character's velocity instead of adding to it.
```

<a id="sym-1300921"></a>

## ACharacter::OnLaunched

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 912 · prototype

```
void ACharacter::OnLaunched(FVector LaunchVelocity,bool bXYOverride,bool bZOverride)
```

Явное объявление · строки 912–912

```
912 Объявляет событие ACharacter::OnLaunched для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300922"></a>

## ACharacter::OnJumped

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 916 · prototype

```
void ACharacter::OnJumped()
```

Явное объявление · строки 916–916

```
916 Событие ACharacter::OnJumped допускает переопределение в Blueprint. Нативная точка реализации — OnJumped_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1319.md#sym-1318848)

<a id="sym-1300923"></a>

## ACharacter::OnJumped_Implementation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 917 · prototype

```
void ACharacter::OnJumped_Implementation()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318848)

<a id="sym-1300924"></a>

## ACharacter::Falling

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 920 · function

```
void ACharacter::Falling()
```

AST · строки 920–920

```
920 Пустое тело функции.
```

<a id="sym-1300925"></a>

## ACharacter::NotifyJumpApex

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 923 · prototype

```
void ACharacter::NotifyJumpApex()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318839)

Комментарий исходника

```
Called when character's jump reaches Apex. Needs CharacterMovement->bNotifyApex = true
```

<a id="sym-1300926"></a>

## ACharacter::Landed

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 937 · prototype

```
void ACharacter::Landed(const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318840)

Комментарий исходника

```
Called upon landing when falling, to perform actions based on the Hit result. Triggers the OnLanded event.
Note that movement mode is still "Falling" during this event. Current Velocity value is the velocity at the time of landing.
Consider OnMovementModeChanged() as well, as that can be used once the movement mode changes to the new mode (most likely Walking).

@param Hit Result describing the landing that resulted in a valid landing spot.
@see OnMovementModeChanged()
```

<a id="sym-1300927"></a>

## ACharacter::OnLanded

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 959 · prototype

```
void ACharacter::OnLanded(const FHitResult & Hit)
```

Явное объявление · строки 959–959

```
959 Объявляет событие ACharacter::OnLanded для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300928"></a>

## ACharacter::OnWalkingOffLedge

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 972 · prototype

```
void ACharacter::OnWalkingOffLedge(const FVector & PreviousFloorImpactNormal,const FVector & PreviousFloorContactNormal,const FVector & PreviousLocation,float TimeDelta)
```

Явное объявление · строки 972–972

```
972 Событие ACharacter::OnWalkingOffLedge допускает переопределение в Blueprint. Нативная точка реализации — OnWalkingOffLedge_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1319.md#sym-1318838)

<a id="sym-1300929"></a>

## ACharacter::OnWalkingOffLedge_Implementation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 973 · prototype

```
void ACharacter::OnWalkingOffLedge_Implementation(const FVector & PreviousFloorImpactNormal,const FVector & PreviousFloorContactNormal,const FVector & PreviousLocation,float TimeDelta)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318838)

<a id="sym-1300930"></a>

## ACharacter::MoveBlockedBy

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 979 · function

```
void ACharacter::MoveBlockedBy(const FHitResult & Impact)
```

Границы Ctags · строки 979–979

```
979 Пустое тело функции.
```

<a id="sym-1300931"></a>

## ACharacter::Crouch

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 988 · prototype

```
void ACharacter::Crouch(bool bClientSimulation=false)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318856)

Комментарий исходника

```
Request the character to start crouching. The request is processed on the next update of the CharacterMovementComponent.
@see OnStartCrouch
@see IsCrouched
@see CharacterMovement->WantsToCrouch
```

<a id="sym-1300932"></a>

## ACharacter::UnCrouch

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 997 · prototype

```
void ACharacter::UnCrouch(bool bClientSimulation=false)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318857)

Комментарий исходника

```
Request the character to stop crouching. The request is processed on the next update of the CharacterMovementComponent.
@see OnEndCrouch
@see IsCrouched
@see CharacterMovement->WantsToCrouch
```

<a id="sym-1300933"></a>

## ACharacter::CanCrouch

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1001 · prototype

```
bool ACharacter::CanCrouch() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318855)

Комментарий исходника

```
@return true if this character is currently able to crouch (and is not currently crouched)
```

<a id="sym-1300934"></a>

## ACharacter::OnEndCrouch

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1008 · prototype

```
void ACharacter::OnEndCrouch(float HalfHeightAdjust,float ScaledHalfHeightAdjust)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318858)

Комментарий исходника

```
Called when Character stops crouching. Called on non-owned Characters through bIsCrouched replication.
@param	HalfHeightAdjust		difference between default collision half-height, and actual crouched capsule half-height.
@param	ScaledHalfHeightAdjust	difference after component scale is taken in to account.
```

<a id="sym-1300935"></a>

## ACharacter::K2_OnEndCrouch

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1016 · prototype

```
void ACharacter::K2_OnEndCrouch(float HalfHeightAdjust,float ScaledHalfHeightAdjust)
```

Явное объявление · строки 1016–1016

```
1016 Объявляет событие ACharacter::K2_OnEndCrouch для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300936"></a>

## ACharacter::OnStartCrouch

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1023 · prototype

```
void ACharacter::OnStartCrouch(float HalfHeightAdjust,float ScaledHalfHeightAdjust)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318859)

Комментарий исходника

```
Called when Character crouches. Called on non-owned Characters through bIsCrouched replication.
@param	HalfHeightAdjust		difference between default collision half-height, and actual crouched capsule half-height.
@param	ScaledHalfHeightAdjust	difference after component scale is taken in to account.
```

<a id="sym-1300937"></a>

## ACharacter::K2_OnStartCrouch

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1031 · prototype

```
void ACharacter::K2_OnStartCrouch(float HalfHeightAdjust,float ScaledHalfHeightAdjust)
```

Явное объявление · строки 1031–1031

```
1031 Объявляет событие ACharacter::K2_OnStartCrouch для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300938"></a>

## ACharacter::RecalculateCrouchedEyeHeight

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1034 · prototype

```
void ACharacter::RecalculateCrouchedEyeHeight()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318860)

Комментарий исходника

```
Calculates the crouched eye height based on movement component settings
```

<a id="sym-1300939"></a>

## ACharacter::OnMovementModeChanged

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1041 · prototype

```
void ACharacter::OnMovementModeChanged(EMovementMode PrevMovementMode,uint8 PreviousCustomMode=0)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318913)

Комментарий исходника

```
Called from CharacterMovementComponent to notify the character that the movement mode has changed.
@param	PrevMovementMode	Movement mode before the change
@param	PrevCustomMode		Custom mode before the change (applicable if PrevMovementMode is Custom)
```

<a id="sym-1300940"></a>

## ACharacter::K2_OnMovementModeChanged

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1055 · prototype

```
void ACharacter::K2_OnMovementModeChanged(EMovementMode PrevMovementMode,EMovementMode NewMovementMode,uint8 PrevCustomMode,uint8 NewCustomMode)
```

Явное объявление · строки 1055–1055

```
1055 Объявляет событие ACharacter::K2_OnMovementModeChanged для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300941"></a>

## ACharacter::K2_UpdateCustomMovement

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1063 · prototype

```
void ACharacter::K2_UpdateCustomMovement(float DeltaTime)
```

Явное объявление · строки 1063–1063

```
1063 Объявляет событие ACharacter::K2_UpdateCustomMovement для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1300942"></a>

## ACharacter::ShouldNotifyLanded

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1079 · prototype

```
bool ACharacter::ShouldNotifyLanded(const struct FHitResult & Hit)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318914)

Комментарий исходника

```
Returns true if the Landed() event should be called. Used by CharacterMovement to prevent notifications while playing back network moves.
```

<a id="sym-1300943"></a>

## ACharacter::CheckJumpInput

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1082 · prototype

```
void ACharacter::CheckJumpInput(float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318918)

Комментарий исходника

```
Trigger jump if jump button has been pressed.
```

<a id="sym-1300944"></a>

## ACharacter::ClearJumpInput

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1085 · prototype

```
void ACharacter::ClearJumpInput(float DeltaTime)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318919)

Комментарий исходника

```
Update jump input state after having checked input.
```

<a id="sym-1300945"></a>

## ACharacter::GetJumpMaxHoldTime

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1095 · prototype

```
float ACharacter::GetJumpMaxHoldTime() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318920)

Комментарий исходника

```
Get the maximum jump time for the character.
Note that if StopJumping() is not called before the max jump hold time is reached,
then the character will carry on receiving vertical velocity. Therefore it is usually 
best to call StopJumping() when jump input has ceased (such as a button up event).

@return Maximum jump time for the character
```

<a id="sym-1300946"></a>

## ACharacter::CanJumpWhileFalling

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1101 · prototype

```
bool ACharacter::CanJumpWhileFalling() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318917)

Комментарий исходника

```
By default this function returns false, which prevents jumping while in falling state (in many cases, we use this to consume the first jump), 
but subclasses can override this behavior to allow jump to happen while falling under specific conditions they may care about
```

<a id="sym-1300947"></a>

## ACharacter::ClientCheatWalk

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1104 · prototype

```
void ACharacter::ClientCheatWalk()
```

Явное объявление · строки 1104–1104

```
1104 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientCheatWalk_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1319.md#sym-1318949)

<a id="sym-1300948"></a>

## ACharacter::ClientCheatWalk_Implementation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1105 · prototype

```
void ACharacter::ClientCheatWalk_Implementation()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318949)

<a id="sym-1300949"></a>

## ACharacter::ClientCheatFly

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1108 · prototype

```
void ACharacter::ClientCheatFly()
```

Явное объявление · строки 1108–1108

```
1108 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientCheatFly_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1319.md#sym-1318950)

<a id="sym-1300950"></a>

## ACharacter::ClientCheatFly_Implementation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1109 · prototype

```
void ACharacter::ClientCheatFly_Implementation()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318950)

<a id="sym-1300951"></a>

## ACharacter::ClientCheatGhost

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1112 · prototype

```
void ACharacter::ClientCheatGhost()
```

Явное объявление · строки 1112–1112

```
1112 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientCheatGhost_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1319.md#sym-1318951)

<a id="sym-1300952"></a>

## ACharacter::ClientCheatGhost_Implementation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1113 · prototype

```
void ACharacter::ClientCheatGhost_Implementation()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318951)

<a id="sym-1300953"></a>

## ACharacter::RootMotionDebugClientPrintOnScreen

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1116 · prototype

```
void ACharacter::RootMotionDebugClientPrintOnScreen(const FString & InString)
```

Явное объявление · строки 1116–1116

```
1116 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется RootMotionDebugClientPrintOnScreen_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-1319.md#sym-1318952)

<a id="sym-1300954"></a>

## ACharacter::RootMotionDebugClientPrintOnScreen_Implementation

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1117 · prototype

```
void ACharacter::RootMotionDebugClientPrintOnScreen_Implementation(const FString & InString)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318952)

<a id="sym-1300955"></a>

## ACharacter::FindRootMotionRepMove

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1143 · prototype

```
int32 ACharacter::FindRootMotionRepMove(const FAnimMontageInstance & ClientMontageInstance) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318932)

Комментарий исходника

```
Find usable root motion replicated move from our buffer.
Goes through the buffer back in time, to find the first move that clears 'CanUseRootMotionRepMove' below.
Returns index of that move or INDEX_NONE otherwise.
```

<a id="sym-1300956"></a>

## ACharacter::CanUseRootMotionRepMove

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1146 · prototype

```
bool ACharacter::CanUseRootMotionRepMove(const FSimulatedRootMotionReplicatedMove & RootMotionRepMove,const FAnimMontageInstance & ClientMontageInstance) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318933)

Комментарий исходника

```
True if buffered move is usable to teleport client back to.
```

<a id="sym-1300957"></a>

## ACharacter::RestoreReplicatedMove

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1149 · prototype

```
bool ACharacter::RestoreReplicatedMove(const FSimulatedRootMotionReplicatedMove & RootMotionRepMove)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318934)

Комментарий исходника

```
Restore actor to an old buffered move.
```

<a id="sym-1300958"></a>

## ACharacter::OnUpdateSimulatedPosition

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1156 · prototype

```
void ACharacter::OnUpdateSimulatedPosition(const FVector & OldLocation,const FQuat & OldRotation)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318935)

Комментарий исходника

```
Called on client after position update is received to respond to the new location and rotation.
Actual change in location is expected to occur in CharacterMovement->SmoothCorrection(), after which this occurs.
Default behavior is to check for penetration in a blocking object if bClientCheckEncroachmentOnNetUpdate is enabled, and set bSimGravityDisabled=true if so.
```

<a id="sym-1300959"></a>

## ACharacter::GetRepRootMotion

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1163 · function

```
const FRepRootMotionMontage & ACharacter::GetRepRootMotion() const
```

Границы Ctags · строки 1163–1163

```
1163 Возвращает RepRootMotion
```

<a id="sym-1300960"></a>

## ACharacter::GetRepRootMotion_Mutable

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1166 · prototype

```
FRepRootMotionMontage & ACharacter::GetRepRootMotion_Mutable()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318928)

Комментарий исходника

```
Replicated Root Motion montage. Returns non-const RepRootMotion
```

<a id="sym-1300961"></a>

## ACharacter::SetRepRootMotion

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1168 · prototype

```
void ACharacter::SetRepRootMotion(const FRepRootMotionMontage & InRepRootMotion)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318929)

Комментарий исходника

```
Replicated Root Motion montage. Sets RepRootMotion
```

<a id="sym-1300962"></a>

## ACharacter::OnRep_RootMotion

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1172 · prototype

```
void ACharacter::OnRep_RootMotion()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318930)

Комментарий исходника

```
Handles replicated root motion properties on simulated proxies and position correction.
```

<a id="sym-1300963"></a>

## ACharacter::SimulatedRootMotionPositionFixup

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1175 · prototype

```
void ACharacter::SimulatedRootMotionPositionFixup(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318931)

Комментарий исходника

```
Position fix up for Simulated Proxies playing Root Motion
```

<a id="sym-1300964"></a>

## ACharacter::GetRootMotionAnimMontageInstance

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1178 · prototype

```
FAnimMontageInstance * ACharacter::GetRootMotionAnimMontageInstance() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318927)

Комментарий исходника

```
Get FAnimMontageInstance playing RootMotion
```

<a id="sym-1300965"></a>

## ACharacter::IsPlayingRootMotion

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1182 · prototype

```
bool ACharacter::IsPlayingRootMotion() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318941)

Комментарий исходника

```
True if we are playing Anim root motion right now
```

<a id="sym-1300966"></a>

## ACharacter::HasAnyRootMotion

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1186 · prototype

```
bool ACharacter::HasAnyRootMotion() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318942)

Комментарий исходника

```
True if we are playing root motion from any source right now (anim root motion, root motion source)
```

<a id="sym-1300967"></a>

## ACharacter::IsPlayingNetworkedRootMotionMontage

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1193 · prototype

```
bool ACharacter::IsPlayingNetworkedRootMotionMontage() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318943)

Комментарий исходника

```
True if we are playing Root Motion right now, through a Montage with RootMotionMode == ERootMotionMode::RootMotionFromMontagesOnly.
This means code path for networked root motion is enabled.
```

<a id="sym-1300968"></a>

## ACharacter::SetAnimRootMotionTranslationScale

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1196 · prototype

```
void ACharacter::SetAnimRootMotionTranslationScale(float InAnimRootMotionTranslationScale=1.f)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318944)

Комментарий исходника

```
Sets scale to apply to root motion translation on this Character
```

<a id="sym-1300969"></a>

## ACharacter::GetAnimRootMotionTranslationScale

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1200 · prototype

```
float ACharacter::GetAnimRootMotionTranslationScale() const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318945)

Комментарий исходника

```
Scale to apply to root motion translation on this Character. Returns current value of AnimRootMotionScale.
```

<a id="sym-1300970"></a>

## ACharacter::PreReplication

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1206 · prototype

```
void ACharacter::PreReplication(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318937)

Комментарий исходника

```
Called on the actor right before replication occurs.
Only called on Server, and for autonomous proxies if recording a Client Replay.
```

<a id="sym-1300971"></a>

## ACharacter::PreReplicationForReplay

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1212 · prototype

```
void ACharacter::PreReplicationForReplay(IRepChangedPropertyTracker & ChangedPropertyTracker)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318939)

Комментарий исходника

```
Called on the actor right before replication occurs.
Called for everyone when recording a Client Replay, including Simulated Proxies.
```

<a id="sym-1300972"></a>

## ACharacter::FillAsyncInput

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1215 · prototype

```
void ACharacter::FillAsyncInput(FCharacterAsyncInput & Input) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318974)

Комментарий исходника

```
Async simulation API
```

<a id="sym-1300973"></a>

## ACharacter::InitializeAsyncOutput

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1216 · prototype

```
void ACharacter::InitializeAsyncOutput(FCharacterAsyncOutput & Output) const
```

[Разбор связанной реализации](symbols-1319.md#sym-1318975)

<a id="sym-1300974"></a>

## ACharacter::ApplyAsyncOutput

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1217 · prototype

```
void ACharacter::ApplyAsyncOutput(const FCharacterAsyncOutput & Output)
```

[Разбор связанной реализации](symbols-1319.md#sym-1318976)

<a id="sym-1300975"></a>

## ACharacter::UpdateMeshAllowAutonomousTickPose

Source/Runtime/Engine/Classes/GameFramework/Character.h, строка 1220 · prototype

```
void ACharacter::UpdateMeshAllowAutonomousTickPose()
```

[Разбор связанной реализации](symbols-1319.md#sym-1318977)

Комментарий исходника

```
Sets bOnlyAllowAutonomousTickPose based on the character's current state
```

<a id="sym-1300976"></a>

## FCharacterMovementComponentPostPhysicsTickFunction::ExecuteTick

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 67 · prototype

```
void FCharacterMovementComponentPostPhysicsTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320260)

Комментарий исходника

```
Abstract function actually execute the tick. 
@param DeltaTime - frame time to advance, in seconds
@param TickType - kind of tick for this frame
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created
@param MyCompletionGraphEvent - completion event for this task. Useful for holding the completion of this task until certain child tasks are complete.
```

<a id="sym-1300977"></a>

## FCharacterMovementComponentPostPhysicsTickFunction::DiagnosticMessage

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 70 · prototype

```
FString FCharacterMovementComponentPostPhysicsTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320262)

Комментарий исходника

```
Abstract function to describe this tick. Used to print messages about illegal cycles in the dependency graph *
```

<a id="sym-1300978"></a>

## FCharacterMovementComponentPostPhysicsTickFunction::DiagnosticContext

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 72 · prototype

```
FName FCharacterMovementComponentPostPhysicsTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320263)

Комментарий исходника

```
Function used to describe this tick for active tick reporting. *
```

<a id="sym-1300979"></a>

## FCharacterMovementComponentPrePhysicsTickFunction::ExecuteTick

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 99 · prototype

```
void FCharacterMovementComponentPrePhysicsTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320264)

Комментарий исходника

```
Abstract function actually execute the tick.
@param DeltaTime - frame time to advance, in seconds
@param TickType - kind of tick for this frame
@param CurrentThread - thread we are executing on, useful to pass along as new tasks are created
@param MyCompletionGraphEvent - completion event for this task. Useful for holding the completion of this task until certain child tasks are complete.
```

<a id="sym-1300980"></a>

## FCharacterMovementComponentPrePhysicsTickFunction::DiagnosticMessage

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 102 · prototype

```
FString FCharacterMovementComponentPrePhysicsTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-1321.md#sym-1320266)

Комментарий исходника

```
Abstract function to describe this tick. Used to print messages about illegal cycles in the dependency graph *
```

<a id="sym-1300981"></a>

## FCharacterMovementComponentPrePhysicsTickFunction::DiagnosticContext

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 105 · prototype

```
FName FCharacterMovementComponentPrePhysicsTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320267)

Комментарий исходника

```
Function used to describe this tick for active tick reporting. *
```

<a id="sym-1300982"></a>

## UCharacterMovementComponent::UCharacterMovementComponent

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 144 · prototype

```
UCharacterMovementComponent::UCharacterMovementComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1321.md#sym-1320268)

Комментарий исходника

```
Default UObject constructor.
```

<a id="sym-1300983"></a>

## UCharacterMovementComponent::ComputeAnalogInputModifier

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 694 · prototype

```
float UCharacterMovementComponent::ComputeAnalogInputModifier() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320480)

Комментарий исходника

```
Computes the analog input modifier based on current input vector and/or acceleration.
```

<a id="sym-1300984"></a>

## UCharacterMovementComponent::GetLastUpdateLocation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 712 · function

```
FVector UCharacterMovementComponent::GetLastUpdateLocation() const
```

AST · строки 712–712

```
712 Возвращает LastUpdateLocation
```

<a id="sym-1300985"></a>

## UCharacterMovementComponent::GetLastUpdateRotation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 716 · function

```
FRotator UCharacterMovementComponent::GetLastUpdateRotation() const
```

Возвращает результат LastUpdateRotation.Rotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 716–716

```
716 Возвращает LastUpdateRotation.Rotator()
```

<a id="sym-1300986"></a>

## UCharacterMovementComponent::GetLastUpdateQuat

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 719 · function

```
FQuat UCharacterMovementComponent::GetLastUpdateQuat() const
```

AST · строки 719–719

```
719 Возвращает LastUpdateRotation
```

<a id="sym-1300987"></a>

## UCharacterMovementComponent::GetLastUpdateVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 723 · function

```
FVector UCharacterMovementComponent::GetLastUpdateVelocity() const
```

AST · строки 723–723

```
723 Возвращает LastUpdateVelocity
```

<a id="sym-1300988"></a>

## UCharacterMovementComponent::GetServerLastTransformUpdateTimeStamp

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 726 · function

```
float UCharacterMovementComponent::GetServerLastTransformUpdateTimeStamp() const
```

AST · строки 726–726

```
726 Возвращает ServerLastTransformUpdateTimeStamp
```

<a id="sym-1300989"></a>

## UCharacterMovementComponent::GetSimulationTimeStep

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 737 · prototype

```
float UCharacterMovementComponent::GetSimulationTimeStep(float RemainingTime,int32 Iterations) const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320482)

Комментарий исходника

```
Compute remaining time step given remaining time and current iterations.
The last iteration (limited by MaxSimulationIterations) always returns the remaining time, which may violate MaxSimulationTimeStep.

@param RemainingTime		Remaining time in the tick.
@param Iterations		Current iteration of the tick (starting at 1).
@return The remaining time step to use for the next sub-step of iteration.
@see MaxSimulationTimeStep, MaxSimulationIterations
```

<a id="sym-1300990"></a>

## UCharacterMovementComponent::GetLastServerMovementBase

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 907 · function

```
UPrimitiveComponent * UCharacterMovementComponent::GetLastServerMovementBase() const
```

AST · строки 907–907

```
907 Возвращает Cast<UPrimitiveComponent>(LastMovementBaseInterfaceData.PhysicsObjectOwner.Get())
```

<a id="sym-1300991"></a>

## UCharacterMovementComponent::GetLastServerMovementBaseInterfaceData

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 910 · function

```
const FMovementBaseInterfaceData * UCharacterMovementComponent::GetLastServerMovementBaseInterfaceData() const
```

Применяет унарный оператор & к LastMovementBaseInterfaceData и возвращает результат.

AST · строки 910–910

```
910 Возвращает &LastMovementBaseInterfaceData
```

<a id="sym-1300992"></a>

## UCharacterMovementComponent::ShouldCorrectRotation

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1137 · function

```
bool UCharacterMovementComponent::ShouldCorrectRotation() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1137–1137

```
1137 Возвращает false
```

<a id="sym-1300993"></a>

## UCharacterMovementComponent::GetLastUpdateRequestedVelocity

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1158 · prototype

```
FVector UCharacterMovementComponent::GetLastUpdateRequestedVelocity() const
```

[Разбор связанной реализации](symbols-1321.md#sym-1320564)

Комментарий исходника

```
Returns velocity requested by path following
```

<a id="sym-1300994"></a>

## UCharacterMovementComponent::SetAvoidanceGroup

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1169 · prototype

```
void UCharacterMovementComponent::SetAvoidanceGroup(int32 GroupFlags)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320565)

<a id="sym-1300995"></a>

## UCharacterMovementComponent::SetAvoidanceGroupMask

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1172 · prototype

```
void UCharacterMovementComponent::SetAvoidanceGroupMask(const FNavAvoidanceMask & GroupMask)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320566)

<a id="sym-1300996"></a>

## UCharacterMovementComponent::SetGroupsToAvoid

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1179 · prototype

```
void UCharacterMovementComponent::SetGroupsToAvoid(int32 GroupFlags)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320567)

<a id="sym-1300997"></a>

## UCharacterMovementComponent::SetGroupsToAvoidMask

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1182 · prototype

```
void UCharacterMovementComponent::SetGroupsToAvoidMask(const FNavAvoidanceMask & GroupMask)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320568)

<a id="sym-1300998"></a>

## UCharacterMovementComponent::SetGroupsToIgnore

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1189 · prototype

```
void UCharacterMovementComponent::SetGroupsToIgnore(int32 GroupFlags)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320569)

<a id="sym-1300999"></a>

## UCharacterMovementComponent::SetGroupsToIgnoreMask

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1192 · prototype

```
void UCharacterMovementComponent::SetGroupsToIgnoreMask(const FNavAvoidanceMask & GroupMask)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320570)

<a id="sym-1301000"></a>

## UCharacterMovementComponent::SetAvoidanceEnabled

Source/Runtime/Engine/Classes/GameFramework/CharacterMovementComponent.h, строка 1263 · prototype

```
void UCharacterMovementComponent::SetAvoidanceEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-1321.md#sym-1320571)

Комментарий исходника

```
Change avoidance state and registers in RVO manager if needed
```

