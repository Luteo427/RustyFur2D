# Записи 616001–617000

[По модулям](README.md) · [Предыдущий том](symbols-0616.md) · [Следующий том](symbols-0618.md)

<a id="sym-616001"></a>

## UAbilityTask_MoveToLocation::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_MoveToLocation.h, строка 46 · prototype

```
UE_API void UAbilityTask_MoveToLocation::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613209)

<a id="sym-616002"></a>

## UAbilityTask_MoveToLocation::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_MoveToLocation.h, строка 49 · prototype

```
UE_API void UAbilityTask_MoveToLocation::TickTask(float DeltaTime)
```

[Разбор связанной реализации](symbols-0614.md#sym-613211)

Комментарий исходника

```
Tick function for this task, if bTickingTask == true
```

<a id="sym-616003"></a>

## UAbilityTask_MoveToLocation::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_MoveToLocation.h, строка 51 · prototype

```
UE_API void UAbilityTask_MoveToLocation::OnDestroy(bool AbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613213)

<a id="sym-616004"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_NetworkSyncPoint.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FNetworkSyncDelegate)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FNetworkSyncDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616005"></a>

## UAbilityTask_NetworkSyncPoint::OnSignalCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_NetworkSyncPoint.h, строка 36 · prototype

```
UE_API void UAbilityTask_NetworkSyncPoint::OnSignalCallback()
```

[Разбор связанной реализации](symbols-0614.md#sym-613215)

<a id="sym-616006"></a>

## UAbilityTask_NetworkSyncPoint::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_NetworkSyncPoint.h, строка 38 · prototype

```
UE_API void UAbilityTask_NetworkSyncPoint::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613217)

<a id="sym-616007"></a>

## UAbilityTask_NetworkSyncPoint::WaitNetSync

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_NetworkSyncPoint.h, строка 55 · prototype

```
UE_API UAbilityTask_NetworkSyncPoint * UAbilityTask_NetworkSyncPoint::WaitNetSync(UGameplayAbility * OwningAbility,EAbilityTaskNetSyncType SyncType)
```

[Разбор связанной реализации](symbols-0614.md#sym-613216)

Комментарий исходника

```
Synchronize execution flow between Client and Server. Depending on SyncType, the Client and Server will wait for the other to reach this node or another WaitNetSync node in the ability before continuing execution.  

BothWait - Both Client and Server will wait until the other reaches the node. (Whoever gets their first, waits for the other before continueing).
OnlyServerWait - Only server will wait for the client signal. Client will signal and immediately continue without waiting to hear from Server.
OnlyClientWait - Only client will wait for the server signal. Server will signal and immediately continue without waiting to hear from Client.

Note that this is "ability instance wide". These sync points never affect sync points in other abilities. 

In most cases you will have both client and server execution paths connected to the same WaitNetSync node. However it is possible to use separate nodes
for cleanliness of the graph. The "signal" is "ability instance wide".
```

<a id="sym-616008"></a>

## UAbilityTask_NetworkSyncPoint::SyncFinished

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_NetworkSyncPoint.h, строка 59 · prototype

```
UE_API void UAbilityTask_NetworkSyncPoint::SyncFinished()
```

[Разбор связанной реализации](symbols-0614.md#sym-613218)

<a id="sym-616009"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayAnimAndWait.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FPlayAnimWaitSimpleDelegate)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FPlayAnimWaitSimpleDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616010"></a>

## UAbilityTask_PlayAnimAndWait::OnMontageBlendedIn

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayAnimAndWait.h, строка 38 · prototype

```
UE_API void UAbilityTask_PlayAnimAndWait::OnMontageBlendedIn(UAnimMontage * Montage)
```

[Разбор связанной реализации](symbols-0614.md#sym-613220)

<a id="sym-616011"></a>

## UAbilityTask_PlayAnimAndWait::OnMontageBlendingOut

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayAnimAndWait.h, строка 41 · prototype

```
UE_API void UAbilityTask_PlayAnimAndWait::OnMontageBlendingOut(UAnimMontage * Montage,bool bInterrupted)
```

[Разбор связанной реализации](symbols-0614.md#sym-613219)

<a id="sym-616012"></a>

## UAbilityTask_PlayAnimAndWait::OnMontageInterrupted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayAnimAndWait.h, строка 44 · prototype

```
UE_API void UAbilityTask_PlayAnimAndWait::OnMontageInterrupted()
```

[Разбор связанной реализации](symbols-0614.md#sym-613221)

<a id="sym-616013"></a>

## UAbilityTask_PlayAnimAndWait::OnMontageEnded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayAnimAndWait.h, строка 47 · prototype

```
UE_API void UAbilityTask_PlayAnimAndWait::OnMontageEnded(UAnimMontage * Montage,bool bInterrupted)
```

[Разбор связанной реализации](symbols-0614.md#sym-613222)

<a id="sym-616014"></a>

## UAbilityTask_PlayAnimAndWait::CreatePlayAnimAndWaitProxy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayAnimAndWait.h, строка 65 · prototype

```
UE_API UAbilityTask_PlayAnimAndWait * UAbilityTask_PlayAnimAndWait::CreatePlayAnimAndWaitProxy(UGameplayAbility * OwningAbility,FName TaskInstanceName,UAnimSequence * AnimSequence,FName SlotName=NAME_None,float BlendInTime=0.25f,float BlendOutTime=0.25f,float InPlayRate=1.0f,float StartTimeSeconds=0.0f,bool bStopWhenAbilityEnds=true,float AnimRootMotionTranslationScale=1.0f,float InPlayCount=1.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613223)

<a id="sym-616015"></a>

## UAbilityTask_PlayAnimAndWait::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayAnimAndWait.h, строка 68 · prototype

```
UE_API void UAbilityTask_PlayAnimAndWait::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613224)

<a id="sym-616016"></a>

## UAbilityTask_PlayAnimAndWait::ExternalCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayAnimAndWait.h, строка 71 · prototype

```
UE_API void UAbilityTask_PlayAnimAndWait::ExternalCancel()
```

[Разбор связанной реализации](symbols-0614.md#sym-613225)

Комментарий исходника

```
Called when the ability is asked to cancel from an outside node. What this means depends on the individual task. By default, this does nothing other than ending the task.
```

<a id="sym-616017"></a>

## UAbilityTask_PlayAnimAndWait::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayAnimAndWait.h, строка 73 · prototype

```
UE_API FString UAbilityTask_PlayAnimAndWait::GetDebugString() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613228)

<a id="sym-616018"></a>

## UAbilityTask_PlayAnimAndWait::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayAnimAndWait.h, строка 77 · prototype

```
UE_API void UAbilityTask_PlayAnimAndWait::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613226)

<a id="sym-616019"></a>

## UAbilityTask_PlayAnimAndWait::StopPlayingMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayAnimAndWait.h, строка 80 · prototype

```
UE_API bool UAbilityTask_PlayAnimAndWait::StopPlayingMontage()
```

[Разбор связанной реализации](symbols-0614.md#sym-613227)

Комментарий исходника

```
Checks if the ability is playing a montage and stops that montage, returns true if a montage was stopped, false if not.
```

<a id="sym-616020"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayMontageAndWait.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FMontageWaitSimpleDelegate)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FMontageWaitSimpleDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616021"></a>

## UAbilityTask_PlayMontageAndWait::OnMontageBlendedIn

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayMontageAndWait.h, строка 37 · prototype

```
UE_API void UAbilityTask_PlayMontageAndWait::OnMontageBlendedIn(UAnimMontage * Montage)
```

[Разбор связанной реализации](symbols-0614.md#sym-613230)

<a id="sym-616022"></a>

## UAbilityTask_PlayMontageAndWait::OnMontageBlendingOut

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayMontageAndWait.h, строка 40 · prototype

```
UE_API void UAbilityTask_PlayMontageAndWait::OnMontageBlendingOut(UAnimMontage * Montage,bool bInterrupted)
```

[Разбор связанной реализации](symbols-0614.md#sym-613229)

<a id="sym-616023"></a>

## UAbilityTask_PlayMontageAndWait::OnGameplayAbilityCancelled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayMontageAndWait.h, строка 44 · prototype

```
UE_API void UAbilityTask_PlayMontageAndWait::OnGameplayAbilityCancelled()
```

[Разбор связанной реализации](symbols-0614.md#sym-613231)

Комментарий исходника

```
Callback function for when the owning Gameplay Ability is cancelled
```

<a id="sym-616024"></a>

## UAbilityTask_PlayMontageAndWait::OnMontageEnded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayMontageAndWait.h, строка 47 · prototype

```
UE_API void UAbilityTask_PlayMontageAndWait::OnMontageEnded(UAnimMontage * Montage,bool bInterrupted)
```

[Разбор связанной реализации](symbols-0614.md#sym-613232)

<a id="sym-616025"></a>

## UAbilityTask_PlayMontageAndWait::CreatePlayMontageAndWaitProxy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayMontageAndWait.h, строка 66 · prototype

```
UE_API UAbilityTask_PlayMontageAndWait * UAbilityTask_PlayMontageAndWait::CreatePlayMontageAndWaitProxy(UGameplayAbility * OwningAbility,FName TaskInstanceName,UAnimMontage * MontageToPlay,float Rate=1.f,FName StartSection=NAME_None,bool bStopWhenAbilityEnds=true,float AnimRootMotionTranslationScale=1.f,float StartTimeSeconds=0.f,bool bAllowInterruptAfterBlendOut=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613233)

<a id="sym-616026"></a>

## UAbilityTask_PlayMontageAndWait::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayMontageAndWait.h, строка 69 · prototype

```
UE_API void UAbilityTask_PlayMontageAndWait::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613234)

<a id="sym-616027"></a>

## UAbilityTask_PlayMontageAndWait::ExternalCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayMontageAndWait.h, строка 72 · prototype

```
UE_API void UAbilityTask_PlayMontageAndWait::ExternalCancel()
```

[Разбор связанной реализации](symbols-0614.md#sym-613235)

Комментарий исходника

```
Called when the ability is asked to cancel from an outside node. What this means depends on the individual task. By default, this does nothing other than ending the task.
```

<a id="sym-616028"></a>

## UAbilityTask_PlayMontageAndWait::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayMontageAndWait.h, строка 74 · prototype

```
UE_API FString UAbilityTask_PlayMontageAndWait::GetDebugString() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613238)

<a id="sym-616029"></a>

## UAbilityTask_PlayMontageAndWait::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayMontageAndWait.h, строка 78 · prototype

```
UE_API void UAbilityTask_PlayMontageAndWait::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613236)

<a id="sym-616030"></a>

## UAbilityTask_PlayMontageAndWait::StopPlayingMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_PlayMontageAndWait.h, строка 81 · prototype

```
UE_API bool UAbilityTask_PlayMontageAndWait::StopPlayingMontage()
```

[Разбор связанной реализации](symbols-0614.md#sym-613237)

Комментарий исходника

```
Checks if the ability is playing a montage and stops that montage, returns true if a montage was stopped, false if not.
```

<a id="sym-616031"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_Repeat.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FRepeatedActionDelegate,int32,ActionNumber)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FRepeatedActionDelegate,int32,ActionNumber). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616032"></a>

## UAbilityTask_Repeat::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_Repeat.h, строка 28 · prototype

```
UE_API FString UAbilityTask_Repeat::GetDebugString() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613244)

<a id="sym-616033"></a>

## UAbilityTask_Repeat::PerformAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_Repeat.h, строка 30 · prototype

```
UE_API void UAbilityTask_Repeat::PerformAction()
```

[Разбор связанной реализации](symbols-0614.md#sym-613240)

<a id="sym-616034"></a>

## UAbilityTask_Repeat::RepeatAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_Repeat.h, строка 34 · prototype

```
UE_API UAbilityTask_Repeat * UAbilityTask_Repeat::RepeatAction(UGameplayAbility * OwningAbility,float TimeBetweenActions,int32 TotalActionCount)
```

[Разбор связанной реализации](symbols-0614.md#sym-613241)

Комментарий исходника

```
Start a task that repeats an action or set of actions.
```

<a id="sym-616035"></a>

## UAbilityTask_Repeat::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_Repeat.h, строка 36 · prototype

```
UE_API void UAbilityTask_Repeat::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613242)

<a id="sym-616036"></a>

## UAbilityTask_Repeat::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_Repeat.h, строка 46 · prototype

```
UE_API void UAbilityTask_Repeat::OnDestroy(bool AbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613243)

<a id="sym-616037"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_SpawnActor.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FSpawnActorDelegate,AActor *,SpawnedActor)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FSpawnActorDelegate,AActor *,SpawnedActor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616038"></a>

## UAbilityTask_SpawnActor::SpawnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_SpawnActor.h, строка 42 · prototype

```
UE_API UAbilityTask_SpawnActor * UAbilityTask_SpawnActor::SpawnActor(UGameplayAbility * OwningAbility,FGameplayAbilityTargetDataHandle TargetData,TSubclassOf<AActor> Class)
```

[Разбор связанной реализации](symbols-0614.md#sym-613246)

Комментарий исходника

```
Spawn new Actor on the network authority (server)
```

<a id="sym-616039"></a>

## UAbilityTask_SpawnActor::BeginSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_SpawnActor.h, строка 45 · prototype

```
UE_API bool UAbilityTask_SpawnActor::BeginSpawningActor(UGameplayAbility * OwningAbility,FGameplayAbilityTargetDataHandle TargetData,TSubclassOf<AActor> Class,AActor * & SpawnedActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613247)

<a id="sym-616040"></a>

## UAbilityTask_SpawnActor::FinishSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_SpawnActor.h, строка 48 · prototype

```
UE_API void UAbilityTask_SpawnActor::FinishSpawningActor(UGameplayAbility * OwningAbility,FGameplayAbilityTargetDataHandle TargetData,AActor * SpawnedActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613248)

<a id="sym-616041"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_StartAbilityState.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FAbilityStateDelegate)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FAbilityStateDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616042"></a>

## UAbilityTask_StartAbilityState::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_StartAbilityState.h, строка 41 · prototype

```
UE_API void UAbilityTask_StartAbilityState::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613252)

<a id="sym-616043"></a>

## UAbilityTask_StartAbilityState::ExternalCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_StartAbilityState.h, строка 43 · prototype

```
UE_API void UAbilityTask_StartAbilityState::ExternalCancel()
```

[Разбор связанной реализации](symbols-0614.md#sym-613256)

<a id="sym-616044"></a>

## UAbilityTask_StartAbilityState::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_StartAbilityState.h, строка 45 · prototype

```
UE_API FString UAbilityTask_StartAbilityState::GetDebugString() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613257)

<a id="sym-616045"></a>

## UAbilityTask_StartAbilityState::StartAbilityState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_StartAbilityState.h, строка 54 · prototype

```
UE_API UAbilityTask_StartAbilityState * UAbilityTask_StartAbilityState::StartAbilityState(UGameplayAbility * OwningAbility,FName StateName,bool bEndCurrentState=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613251)

Комментарий исходника

```
Starts a new ability state.

@param StateName The name of the state.
@param bEndCurrentState If true, all other active ability states will be ended.
```

<a id="sym-616046"></a>

## UAbilityTask_StartAbilityState::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_StartAbilityState.h, строка 66 · prototype

```
UE_API void UAbilityTask_StartAbilityState::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613253)

<a id="sym-616047"></a>

## UAbilityTask_StartAbilityState::OnEndState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_StartAbilityState.h, строка 68 · prototype

```
void UAbilityTask_StartAbilityState::OnEndState(FName StateNameToEnd)
```

[Разбор связанной реализации](symbols-0614.md#sym-613254)

<a id="sym-616048"></a>

## UAbilityTask_StartAbilityState::OnInterruptState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_StartAbilityState.h, строка 69 · prototype

```
void UAbilityTask_StartAbilityState::OnInterruptState()
```

[Разбор связанной реализации](symbols-0614.md#sym-613255)

<a id="sym-616049"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FVisualizeTargetingDelegate)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FVisualizeTargetingDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616050"></a>

## UAbilityTask_VisualizeTargeting::OnTimeElapsed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 24 · prototype

```
UE_API void UAbilityTask_VisualizeTargeting::OnTimeElapsed()
```

[Разбор связанной реализации](symbols-0614.md#sym-613269)

<a id="sym-616051"></a>

## UAbilityTask_VisualizeTargeting::VisualizeTargeting

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 28 · prototype

```
UE_API UAbilityTask_VisualizeTargeting * UAbilityTask_VisualizeTargeting::VisualizeTargeting(UGameplayAbility * OwningAbility,TSubclassOf<AGameplayAbilityTargetActor> Class,FName TaskInstanceName,float Duration=-1.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613259)

Комментарий исходника

```
Spawns target actor and uses it for visualization.
```

<a id="sym-616052"></a>

## UAbilityTask_VisualizeTargeting::VisualizeTargetingUsingActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 32 · prototype

```
UE_API UAbilityTask_VisualizeTargeting * UAbilityTask_VisualizeTargeting::VisualizeTargetingUsingActor(UGameplayAbility * OwningAbility,AGameplayAbilityTargetActor * TargetActor,FName TaskInstanceName,float Duration=-1.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613260)

Комментарий исходника

```
Visualize target using a specified target actor.
```

<a id="sym-616053"></a>

## UAbilityTask_VisualizeTargeting::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 34 · prototype

```
UE_API void UAbilityTask_VisualizeTargeting::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613261)

<a id="sym-616054"></a>

## UAbilityTask_VisualizeTargeting::BeginSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 37 · prototype

```
UE_API bool UAbilityTask_VisualizeTargeting::BeginSpawningActor(UGameplayAbility * OwningAbility,TSubclassOf<AGameplayAbilityTargetActor> Class,AGameplayAbilityTargetActor * & SpawnedActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613262)

<a id="sym-616055"></a>

## UAbilityTask_VisualizeTargeting::FinishSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 40 · prototype

```
UE_API void UAbilityTask_VisualizeTargeting::FinishSpawningActor(UGameplayAbility * OwningAbility,AGameplayAbilityTargetActor * SpawnedActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613263)

<a id="sym-616056"></a>

## UAbilityTask_VisualizeTargeting::SetDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 44 · prototype

```
UE_API void UAbilityTask_VisualizeTargeting::SetDuration(const float Duration)
```

[Разбор связанной реализации](symbols-0614.md#sym-613264)

<a id="sym-616057"></a>

## UAbilityTask_VisualizeTargeting::ShouldSpawnTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 46 · prototype

```
UE_API bool UAbilityTask_VisualizeTargeting::ShouldSpawnTargetActor() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613265)

<a id="sym-616058"></a>

## UAbilityTask_VisualizeTargeting::InitializeTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 47 · prototype

```
UE_API void UAbilityTask_VisualizeTargeting::InitializeTargetActor(AGameplayAbilityTargetActor * SpawnedActor) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613266)

<a id="sym-616059"></a>

## UAbilityTask_VisualizeTargeting::FinalizeTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 48 · prototype

```
UE_API void UAbilityTask_VisualizeTargeting::FinalizeTargetActor(AGameplayAbilityTargetActor * SpawnedActor) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613267)

<a id="sym-616060"></a>

## UAbilityTask_VisualizeTargeting::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_VisualizeTargeting.h, строка 50 · prototype

```
UE_API void UAbilityTask_VisualizeTargeting::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613268)

<a id="sym-616061"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityActivate.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FWaitAbilityActivateDelegate,UGameplayAbility *,ActivatedAbility)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitAbilityActivateDelegate,UGameplayAbility *,ActivatedAbility). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616062"></a>

## UAbilityTask_WaitAbilityActivate::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityActivate.h, строка 28 · prototype

```
UE_API void UAbilityTask_WaitAbilityActivate::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613274)

<a id="sym-616063"></a>

## UAbilityTask_WaitAbilityActivate::OnAbilityActivate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityActivate.h, строка 31 · prototype

```
UE_API void UAbilityTask_WaitAbilityActivate::OnAbilityActivate(UGameplayAbility * ActivatedAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613275)

<a id="sym-616064"></a>

## UAbilityTask_WaitAbilityActivate::WaitForAbilityActivate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityActivate.h, строка 35 · prototype

```
UE_API UAbilityTask_WaitAbilityActivate * UAbilityTask_WaitAbilityActivate::WaitForAbilityActivate(UGameplayAbility * OwningAbility,FGameplayTag WithTag,FGameplayTag WithoutTag,bool IncludeTriggeredAbilities=false,bool TriggerOnce=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613271)

Комментарий исходника

```
Wait until a new ability (of the same or different type) is activated. Only input based abilities will be counted unless IncludeTriggeredAbilities is true.
```

<a id="sym-616065"></a>

## UAbilityTask_WaitAbilityActivate::WaitForAbilityActivateWithTagRequirements

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityActivate.h, строка 39 · prototype

```
UE_API UAbilityTask_WaitAbilityActivate * UAbilityTask_WaitAbilityActivate::WaitForAbilityActivateWithTagRequirements(UGameplayAbility * OwningAbility,FGameplayTagRequirements TagRequirements,bool IncludeTriggeredAbilities=false,bool TriggerOnce=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613272)

Комментарий исходника

```
Wait until a new ability (of the same or different type) is activated. Only input based abilities will be counted unless IncludeTriggeredAbilities is true. Uses a tag requirements structure to filter abilities.
```

<a id="sym-616066"></a>

## UAbilityTask_WaitAbilityActivate::WaitForAbilityActivate_Query

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityActivate.h, строка 43 · prototype

```
UE_API UAbilityTask_WaitAbilityActivate * UAbilityTask_WaitAbilityActivate::WaitForAbilityActivate_Query(UGameplayAbility * OwningAbility,FGameplayTagQuery Query,bool IncludeTriggeredAbilities=false,bool TriggerOnce=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613273)

Комментарий исходника

```
Wait until a new ability (of the same or different type) is activated. Only input based abilities will be counted unless IncludeTriggeredAbilities is true.
```

<a id="sym-616067"></a>

## UAbilityTask_WaitAbilityActivate::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityActivate.h, строка 55 · prototype

```
UE_API void UAbilityTask_WaitAbilityActivate::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613276)

<a id="sym-616068"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityCommit.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FWaitAbilityCommitDelegate,UGameplayAbility *,ActivatedAbility)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitAbilityCommitDelegate,UGameplayAbility *,ActivatedAbility). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616069"></a>

## UAbilityTask_WaitAbilityCommit::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityCommit.h, строка 25 · prototype

```
UE_API void UAbilityTask_WaitAbilityCommit::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613280)

<a id="sym-616070"></a>

## UAbilityTask_WaitAbilityCommit::OnAbilityCommit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityCommit.h, строка 28 · prototype

```
UE_API void UAbilityTask_WaitAbilityCommit::OnAbilityCommit(UGameplayAbility * ActivatedAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613282)

<a id="sym-616071"></a>

## UAbilityTask_WaitAbilityCommit::WaitForAbilityCommit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityCommit.h, строка 32 · prototype

```
UE_API UAbilityTask_WaitAbilityCommit * UAbilityTask_WaitAbilityCommit::WaitForAbilityCommit(UGameplayAbility * OwningAbility,FGameplayTag WithTag,FGameplayTag WithoutTage,bool TriggerOnce=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613278)

Комментарий исходника

```
Wait until a new ability (of the same or different type) is commited.
```

<a id="sym-616072"></a>

## UAbilityTask_WaitAbilityCommit::WaitForAbilityCommit_Query

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityCommit.h, строка 35 · prototype

```
UE_API UAbilityTask_WaitAbilityCommit * UAbilityTask_WaitAbilityCommit::WaitForAbilityCommit_Query(UGameplayAbility * OwningAbility,FGameplayTagQuery Query,bool TriggerOnce=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613279)

<a id="sym-616073"></a>

## UAbilityTask_WaitAbilityCommit::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAbilityCommit.h, строка 46 · prototype

```
UE_API void UAbilityTask_WaitAbilityCommit::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613281)

<a id="sym-616074"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChange.h, строка 31 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FWaitAttributeChangeDelegate)
```

Явное объявление · строки 31–31

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitAttributeChangeDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616075"></a>

## UAbilityTask_WaitAttributeChange::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChange.h, строка 44 · prototype

```
UE_API void UAbilityTask_WaitAttributeChange::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613286)

<a id="sym-616076"></a>

## UAbilityTask_WaitAttributeChange::OnAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChange.h, строка 46 · prototype

```
UE_API void UAbilityTask_WaitAttributeChange::OnAttributeChange(const FOnAttributeChangeData & CallbackData)
```

[Разбор связанной реализации](symbols-0614.md#sym-613287)

<a id="sym-616077"></a>

## UAbilityTask_WaitAttributeChange::WaitForAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChange.h, строка 50 · prototype

```
UE_API UAbilityTask_WaitAttributeChange * UAbilityTask_WaitAttributeChange::WaitForAttributeChange(UGameplayAbility * OwningAbility,FGameplayAttribute Attribute,FGameplayTag WithSrcTag,FGameplayTag WithoutSrcTag,bool TriggerOnce=true,AActor * OptionalExternalOwner=nullptr)
```

[Разбор связанной реализации](symbols-0614.md#sym-613284)

Комментарий исходника

```
Wait until an attribute changes.
```

<a id="sym-616078"></a>

## UAbilityTask_WaitAttributeChange::WaitForAttributeChangeWithComparison

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChange.h, строка 54 · prototype

```
UE_API UAbilityTask_WaitAttributeChange * UAbilityTask_WaitAttributeChange::WaitForAttributeChangeWithComparison(UGameplayAbility * OwningAbility,FGameplayAttribute InAttribute,FGameplayTag InWithTag,FGameplayTag InWithoutTag,TEnumAsByte<EWaitAttributeChangeComparison::Type> InComparisonType,float InComparisonValue,bool TriggerOnce=true,AActor * OptionalExternalOwner=nullptr)
```

[Разбор связанной реализации](symbols-0614.md#sym-613285)

Комментарий исходника

```
Wait until an attribute changes to pass a given test.
```

<a id="sym-616079"></a>

## UAbilityTask_WaitAttributeChange::GetFocusedASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChange.h, строка 69 · prototype

```
UE_API UAbilitySystemComponent * UAbilityTask_WaitAttributeChange::GetFocusedASC()
```

[Разбор связанной реализации](symbols-0614.md#sym-613288)

<a id="sym-616080"></a>

## UAbilityTask_WaitAttributeChange::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChange.h, строка 71 · prototype

```
UE_API void UAbilityTask_WaitAttributeChange::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613289)

<a id="sym-616081"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.h, строка 16 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FWaitAttributeChangeRatioThresholdDelegate,bool,bMatchesComparison,float,CurrentRatio)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitAttributeChangeRatioThresholdDelegate,bool,bMatchesComparison,float,CurrentRatio). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-616082"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.h, строка 29 · prototype

```
UE_API void UAbilityTask_WaitAttributeChangeRatioThreshold::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613292)

<a id="sym-616083"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::OnNumeratorAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.h, строка 31 · prototype

```
UE_API void UAbilityTask_WaitAttributeChangeRatioThreshold::OnNumeratorAttributeChange(const FOnAttributeChangeData & CallbackData)
```

[Разбор связанной реализации](symbols-0614.md#sym-613296)

<a id="sym-616084"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::OnDenominatorAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.h, строка 32 · prototype

```
UE_API void UAbilityTask_WaitAttributeChangeRatioThreshold::OnDenominatorAttributeChange(const FOnAttributeChangeData & CallbackData)
```

[Разбор связанной реализации](symbols-0614.md#sym-613297)

<a id="sym-616085"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::WaitForAttributeChangeRatioThreshold

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.h, строка 36 · prototype

```
UE_API UAbilityTask_WaitAttributeChangeRatioThreshold * UAbilityTask_WaitAttributeChangeRatioThreshold::WaitForAttributeChangeRatioThreshold(UGameplayAbility * OwningAbility,FGameplayAttribute AttributeNumerator,FGameplayAttribute AttributeDenominator,TEnumAsByte<EWaitAttributeChangeComparison::Type> ComparisonType,float ComparisonValue,bool bTriggerOnce,AActor * OptionalExternalOwner=nullptr)
```

[Разбор связанной реализации](symbols-0614.md#sym-613291)

Комментарий исходника

```
Wait on attribute ratio change meeting a comparison threshold.
```

<a id="sym-616086"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::GetFocusedASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.h, строка 58 · prototype

```
UE_API UAbilitySystemComponent * UAbilityTask_WaitAttributeChangeRatioThreshold::GetFocusedASC()
```

[Разбор связанной реализации](symbols-0614.md#sym-613293)

<a id="sym-616087"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::OnAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.h, строка 60 · prototype

```
UE_API void UAbilityTask_WaitAttributeChangeRatioThreshold::OnAttributeChange()
```

[Разбор связанной реализации](symbols-0614.md#sym-613294)

<a id="sym-616088"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::OnRatioChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.h, строка 61 · prototype

```
UE_API void UAbilityTask_WaitAttributeChangeRatioThreshold::OnRatioChange()
```

[Разбор связанной реализации](symbols-0614.md#sym-613295)

<a id="sym-616089"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.h, строка 63 · prototype

```
UE_API void UAbilityTask_WaitAttributeChangeRatioThreshold::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613299)

<a id="sym-616090"></a>

## UAbilityTask_WaitAttributeChangeRatioThreshold::DoesValuePassComparison

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeRatioThreshold.h, строка 65 · prototype

```
UE_API bool UAbilityTask_WaitAttributeChangeRatioThreshold::DoesValuePassComparison(float ValueNumerator,float ValueDenominator) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613298)

<a id="sym-616091"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FWaitAttributeChangeThresholdDelegate,bool,bMatchesComparison,float,CurrentValue)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitAttributeChangeThresholdDelegate,bool,bMatchesComparison,float,CurrentValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-616092"></a>

## UAbilityTask_WaitAttributeChangeThreshold::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.h, строка 28 · prototype

```
UE_API void UAbilityTask_WaitAttributeChangeThreshold::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613302)

<a id="sym-616093"></a>

## UAbilityTask_WaitAttributeChangeThreshold::OnAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.h, строка 30 · prototype

```
UE_API void UAbilityTask_WaitAttributeChangeThreshold::OnAttributeChange(const FOnAttributeChangeData & CallbackData)
```

[Разбор связанной реализации](symbols-0614.md#sym-613303)

<a id="sym-616094"></a>

## UAbilityTask_WaitAttributeChangeThreshold::WaitForAttributeChangeThreshold

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.h, строка 34 · prototype

```
UE_API UAbilityTask_WaitAttributeChangeThreshold * UAbilityTask_WaitAttributeChangeThreshold::WaitForAttributeChangeThreshold(UGameplayAbility * OwningAbility,FGameplayAttribute Attribute,TEnumAsByte<EWaitAttributeChangeComparison::Type> ComparisonType,float ComparisonValue,bool bTriggerOnce,AActor * OptionalExternalOwner=nullptr)
```

[Разбор связанной реализации](symbols-0614.md#sym-613301)

Комментарий исходника

```
Wait on attribute change meeting a comparison threshold.
```

<a id="sym-616095"></a>

## UAbilityTask_WaitAttributeChangeThreshold::GetFocusedASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.h, строка 49 · prototype

```
UE_API UAbilitySystemComponent * UAbilityTask_WaitAttributeChangeThreshold::GetFocusedASC()
```

[Разбор связанной реализации](symbols-0614.md#sym-613305)

<a id="sym-616096"></a>

## UAbilityTask_WaitAttributeChangeThreshold::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.h, строка 51 · prototype

```
UE_API void UAbilityTask_WaitAttributeChangeThreshold::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613306)

<a id="sym-616097"></a>

## UAbilityTask_WaitAttributeChangeThreshold::DoesValuePassComparison

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitAttributeChangeThreshold.h, строка 53 · prototype

```
UE_API bool UAbilityTask_WaitAttributeChangeThreshold::DoesValuePassComparison(float Value) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613304)

<a id="sym-616098"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitCancel.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FWaitCancelDelegate)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitCancelDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616099"></a>

## UAbilityTask_WaitCancel::OnCancelCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitCancel.h, строка 22 · prototype

```
UE_API void UAbilityTask_WaitCancel::OnCancelCallback()
```

[Разбор связанной реализации](symbols-0614.md#sym-613308)

<a id="sym-616100"></a>

## UAbilityTask_WaitCancel::OnLocalCancelCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitCancel.h, строка 25 · prototype

```
UE_API void UAbilityTask_WaitCancel::OnLocalCancelCallback()
```

[Разбор связанной реализации](symbols-0614.md#sym-613309)

<a id="sym-616101"></a>

## UAbilityTask_WaitCancel::WaitCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitCancel.h, строка 28 · prototype

```
UE_API UAbilityTask_WaitCancel * UAbilityTask_WaitCancel::WaitCancel(UGameplayAbility * OwningAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613310)

<a id="sym-616102"></a>

## UAbilityTask_WaitCancel::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitCancel.h, строка 30 · prototype

```
UE_API void UAbilityTask_WaitCancel::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613311)

<a id="sym-616103"></a>

## UAbilityTask_WaitCancel::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitCancel.h, строка 34 · prototype

```
UE_API void UAbilityTask_WaitCancel::OnDestroy(bool AbilityEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613312)

<a id="sym-616104"></a>

## UAbilityTask_WaitConfirm::OnConfirmCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirm.h, строка 20 · prototype

```
UE_API void UAbilityTask_WaitConfirm::OnConfirmCallback(UGameplayAbility * InAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613314)

<a id="sym-616105"></a>

## UAbilityTask_WaitConfirm::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirm.h, строка 22 · prototype

```
UE_API void UAbilityTask_WaitConfirm::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613316)

<a id="sym-616106"></a>

## UAbilityTask_WaitConfirm::WaitConfirm

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirm.h, строка 26 · prototype

```
UE_API UAbilityTask_WaitConfirm * UAbilityTask_WaitConfirm::WaitConfirm(UGameplayAbility * OwningAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613315)

Комментарий исходника

```
Wait until the server confirms the use of this ability. This is used to gate predictive portions of the ability
```

<a id="sym-616107"></a>

## UAbilityTask_WaitConfirm::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirm.h, строка 30 · prototype

```
UE_API void UAbilityTask_WaitConfirm::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613317)

<a id="sym-616108"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirmCancel.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FWaitConfirmCancelDelegate)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitConfirmCancelDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616109"></a>

## UAbilityTask_WaitConfirmCancel::OnConfirmCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirmCancel.h, строка 29 · prototype

```
UE_API void UAbilityTask_WaitConfirmCancel::OnConfirmCallback()
```

[Разбор связанной реализации](symbols-0614.md#sym-613319)

<a id="sym-616110"></a>

## UAbilityTask_WaitConfirmCancel::OnCancelCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirmCancel.h, строка 32 · prototype

```
UE_API void UAbilityTask_WaitConfirmCancel::OnCancelCallback()
```

[Разбор связанной реализации](symbols-0614.md#sym-613320)

<a id="sym-616111"></a>

## UAbilityTask_WaitConfirmCancel::OnLocalConfirmCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirmCancel.h, строка 35 · prototype

```
UE_API void UAbilityTask_WaitConfirmCancel::OnLocalConfirmCallback()
```

[Разбор связанной реализации](symbols-0614.md#sym-613321)

<a id="sym-616112"></a>

## UAbilityTask_WaitConfirmCancel::OnLocalCancelCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirmCancel.h, строка 38 · prototype

```
UE_API void UAbilityTask_WaitConfirmCancel::OnLocalCancelCallback()
```

[Разбор связанной реализации](symbols-0614.md#sym-613322)

<a id="sym-616113"></a>

## UAbilityTask_WaitConfirmCancel::WaitConfirmCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirmCancel.h, строка 41 · prototype

```
UE_API UAbilityTask_WaitConfirmCancel * UAbilityTask_WaitConfirmCancel::WaitConfirmCancel(UGameplayAbility * OwningAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613323)

<a id="sym-616114"></a>

## UAbilityTask_WaitConfirmCancel::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirmCancel.h, строка 43 · prototype

```
UE_API void UAbilityTask_WaitConfirmCancel::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613324)

<a id="sym-616115"></a>

## UAbilityTask_WaitConfirmCancel::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitConfirmCancel.h, строка 47 · prototype

```
UE_API void UAbilityTask_WaitConfirmCancel::OnDestroy(bool AbilityEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613325)

<a id="sym-616116"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitDelay.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FWaitDelayDelegate)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitDelayDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616117"></a>

## UAbilityTask_WaitDelay::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitDelay.h, строка 21 · prototype

```
UE_API void UAbilityTask_WaitDelay::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613328)

<a id="sym-616118"></a>

## UAbilityTask_WaitDelay::GetDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitDelay.h, строка 24 · prototype

```
UE_API FString UAbilityTask_WaitDelay::GetDebugString() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613330)

Комментарий исходника

```
Return debug string describing task
```

<a id="sym-616119"></a>

## UAbilityTask_WaitDelay::WaitDelay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitDelay.h, строка 28 · prototype

```
UE_API UAbilityTask_WaitDelay * UAbilityTask_WaitDelay::WaitDelay(UGameplayAbility * OwningAbility,float Time)
```

[Разбор связанной реализации](symbols-0614.md#sym-613327)

Комментарий исходника

```
Wait specified time. This is functionally the same as a standard Delay node.
```

<a id="sym-616120"></a>

## UAbilityTask_WaitDelay::OnTimeFinish

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitDelay.h, строка 32 · prototype

```
void UAbilityTask_WaitDelay::OnTimeFinish()
```

[Разбор связанной реализации](symbols-0614.md#sym-613329)

<a id="sym-616121"></a>

## UAbilityTask_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.h, строка 21 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectApplied::OnApplyGameplayEffectCallback(UAbilitySystemComponent * Target,const FGameplayEffectSpec & SpecApplied,FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613333)

<a id="sym-616122"></a>

## UAbilityTask_WaitGameplayEffectApplied::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.h, строка 23 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectApplied::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613332)

<a id="sym-616123"></a>

## UAbilityTask_WaitGameplayEffectApplied::SetExternalActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.h, строка 48 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectApplied::SetExternalActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613336)

<a id="sym-616124"></a>

## UAbilityTask_WaitGameplayEffectApplied::GetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.h, строка 52 · prototype

```
UE_API UAbilitySystemComponent * UAbilityTask_WaitGameplayEffectApplied::GetASC()
```

[Разбор связанной реализации](symbols-0614.md#sym-613337)

<a id="sym-616125"></a>

## UAbilityTask_WaitGameplayEffectApplied::BroadcastDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.h, строка 54 · function

```
void UAbilityTask_WaitGameplayEffectApplied::BroadcastDelegate(AActor * Avatar,FGameplayEffectSpecHandle SpecHandle,FActiveGameplayEffectHandle ActiveHandle)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-616126"></a>

## UAbilityTask_WaitGameplayEffectApplied::RegisterDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.h, строка 55 · function

```
void UAbilityTask_WaitGameplayEffectApplied::RegisterDelegate()
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-616127"></a>

## UAbilityTask_WaitGameplayEffectApplied::RemoveDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.h, строка 56 · function

```
void UAbilityTask_WaitGameplayEffectApplied::RemoveDelegate()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-616128"></a>

## UAbilityTask_WaitGameplayEffectApplied::GetBroadcastingEffectStackString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.h, строка 58 · prototype

```
FString UAbilityTask_WaitGameplayEffectApplied::GetBroadcastingEffectStackString() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613334)

<a id="sym-616129"></a>

## UAbilityTask_WaitGameplayEffectApplied::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied.h, строка 60 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectApplied::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613335)

<a id="sym-616130"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FGameplayEffectAppliedSelfDelegate,AActor *,Source,FGameplayEffectSpecHandle,SpecHandle,FActiveGameplayEffectHandle,ActiveHandle)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FGameplayEffectAppliedSelfDelegate,AActor *,Source,FGameplayEffectSpecHandle,SpecHandle,FActiveGameplayEffectHandle,ActiveHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-616131"></a>

## UAbilityTask_WaitGameplayEffectApplied_Self::WaitGameplayEffectAppliedToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.h, строка 37 · prototype

```
UE_API UAbilityTask_WaitGameplayEffectApplied_Self * UAbilityTask_WaitGameplayEffectApplied_Self::WaitGameplayEffectAppliedToSelf(UGameplayAbility * OwningAbility,const FGameplayTargetDataFilterHandle SourceFilter,FGameplayTagRequirements SourceTagRequirements,FGameplayTagRequirements TargetTagRequirements,FGameplayTagRequirements AssetTagRequirements,FGameplayTagRequirements GrantedTagRequirements,bool TriggerOnce=false,AActor * OptionalExternalOwner=nullptr,bool ListenForPeriodicEffect=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613339)

Комментарий исходника

```
Wait until the owner *receives* a GameplayEffect from a given source (the source may be the owner too!).

@param OwningAbility The ability that executes this task
@param SourceFilter Actor filter for the source actor applying this effect that must be passed to trigger this task
@param SourceTagRequirements Gameplay tag requirements for the source actor applying this effect
@param TargetTagRequirements Gameplay tag requirements for the target actor receiving this effect (self in this case)
@param AssetTagRequirements Requirements for the asset tags of the applied effect: 'Tags this Effect Has' on the GameplayEffect class
@param GrantedTagRequirements Requirements for the tags granted by the applied effect: 'Grant Tags to Target Actor' on the GameplayEffect class
@param TriggerOnce If TriggerOnce is true, this task will only return one time. Otherwise it will return everytime a GE is applied that meets the requirements over the life of the ability.
@param OptionalExternalOwner Can be used to run this task on someone else (not the owner of the ability). By default you can leave this empty.
@param ListenForPeriodicEffects Whether to also fire on periodic ticks of the applied effect
```

<a id="sym-616132"></a>

## UAbilityTask_WaitGameplayEffectApplied_Self::WaitGameplayEffectAppliedToSelf_Query

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.h, строка 54 · prototype

```
UE_API UAbilityTask_WaitGameplayEffectApplied_Self * UAbilityTask_WaitGameplayEffectApplied_Self::WaitGameplayEffectAppliedToSelf_Query(UGameplayAbility * OwningAbility,const FGameplayTargetDataFilterHandle SourceFilter,FGameplayTagQuery SourceTagQuery,FGameplayTagQuery TargetTagQuery,FGameplayTagQuery AssetTagQuery,FGameplayTagQuery GrantedTagQuery,bool TriggerOnce=false,AActor * OptionalExternalOwner=nullptr,bool ListenForPeriodicEffect=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613340)

Комментарий исходника

```
Wait until the owner *receives* a GameplayEffect from a given source (the source may be the owner too!).
This version uses FGameplayTagQuery (more power) instead of FGameplayTagRequirements (faster).

@param OwningAbility The ability that executes this task
@param SourceFilter Actor filter for the source actor applying this effect that must be passed to trigger this task
@param SourceTagQuery Gameplay tag requirements for the source actor applying this effect
@param TargetTagQuery Gameplay tag requirements for the target actor receiving this effect (self in this case)
@param AssetTagQuery Requirements for the asset tags of the applied effect: 'Tags this Effect Has' on the GameplayEffect class
@param GrantedTagQuery Requirements for the tags granted by the applied effect: 'Grant Tags to Target Actor' on the GameplayEffect class
@param TriggerOnce If TriggerOnce is true, this task will only return one time. Otherwise it will return everytime a GE is applied that meets the requirements over the life of the ability.
@param OptionalExternalOwner Can be used to run this task on someone else (not the owner of the ability). By default you can leave this empty.
@param ListenForPeriodicEffects Whether to also fire on periodic ticks of the applied effect
```

<a id="sym-616133"></a>

## UAbilityTask_WaitGameplayEffectApplied_Self::BroadcastDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.h, строка 58 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectApplied_Self::BroadcastDelegate(AActor * Avatar,FGameplayEffectSpecHandle SpecHandle,FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613341)

<a id="sym-616134"></a>

## UAbilityTask_WaitGameplayEffectApplied_Self::RegisterDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.h, строка 59 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectApplied_Self::RegisterDelegate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613342)

<a id="sym-616135"></a>

## UAbilityTask_WaitGameplayEffectApplied_Self::RemoveDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Self.h, строка 60 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectApplied_Self::RemoveDelegate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613343)

<a id="sym-616136"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FGameplayEffectAppliedTargetDelegate,AActor *,Target,FGameplayEffectSpecHandle,SpecHandle,FActiveGameplayEffectHandle,ActiveHandle)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FGameplayEffectAppliedTargetDelegate,AActor *,Target,FGameplayEffectSpecHandle,SpecHandle,FActiveGameplayEffectHandle,ActiveHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-616137"></a>

## UAbilityTask_WaitGameplayEffectApplied_Target::WaitGameplayEffectAppliedToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.h, строка 37 · prototype

```
UE_API UAbilityTask_WaitGameplayEffectApplied_Target * UAbilityTask_WaitGameplayEffectApplied_Target::WaitGameplayEffectAppliedToTarget(UGameplayAbility * OwningAbility,const FGameplayTargetDataFilterHandle TargetFilter,FGameplayTagRequirements SourceTagRequirements,FGameplayTagRequirements TargetTagRequirements,FGameplayTagRequirements AssetTagRequirements,FGameplayTagRequirements GrantedTagRequirements,bool TriggerOnce=false,AActor * OptionalExternalOwner=nullptr,bool ListenForPeriodicEffects=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613345)

Комментарий исходника

```
Wait until the owner (or External Owner) applies a GameplayEffect to a Target (the target may be the owner too!).

@param OwningAbility The ability that executes this task
@param SourceFilter Actor filter for the source actor applying this effect that must be passed to trigger this task
@param SourceTagRequirements Gameplay tag requirements for the source actor applying this effect
@param TargetTagRequirements Gameplay tag requirements for the target actor receiving this effect
@param AssetTagRequirements Requirements for the asset tags of the applied effect: 'Tags this Effect Has' on the GameplayEffect class.
@param GrantedTagRequirements Requirements for the tags granted by the applied effect: 'Grant Tags to Target Actor' on the GameplayEffect class.
@param TriggerOnce If TriggerOnce is true, this task will only return one time. Otherwise it will return everytime a GE is applied that meets the requirements over the life of the ability.
@param OptionalExternalOwner Can be used to run this task on someone else (not the owner of the ability). By default you can leave this empty.
@param ListenForPeriodicEffects Whether to also fire on periodic ticks of the applied effect
```

<a id="sym-616138"></a>

## UAbilityTask_WaitGameplayEffectApplied_Target::WaitGameplayEffectAppliedToTarget_Query

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.h, строка 54 · prototype

```
UE_API UAbilityTask_WaitGameplayEffectApplied_Target * UAbilityTask_WaitGameplayEffectApplied_Target::WaitGameplayEffectAppliedToTarget_Query(UGameplayAbility * OwningAbility,const FGameplayTargetDataFilterHandle SourceFilter,FGameplayTagQuery SourceTagQuery,FGameplayTagQuery TargetTagQuery,FGameplayTagQuery AssetTagQuery,FGameplayTagQuery GrantedTagQuery,bool TriggerOnce=false,AActor * OptionalExternalOwner=nullptr,bool ListenForPeriodicEffect=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613346)

Комментарий исходника

```
Wait until the owner (or External Owner) applies a GameplayEffect to a Target (the target may be the owner too!).
This version uses FGameplayTagQuery (more power) instead of FGameplayTagRequirements (faster).

@param OwningAbility The ability that executes this task
@param SourceFilter Actor filter for the source actor applying this effect that must be passed to trigger this task
@param SourceTagQuery Gameplay tag requirements for the source actor applying this effect
@param TargetTagQuery Gameplay tag requirements for the target actor receiving this effect
@param AssetTagQuery Requirements for the asset tags of the applied effect: 'Tags this Effect Has' on the GameplayEffect class
@param GrantedTagQuery Requirements for the tags granted by the applied effect: 'Grant Tags to Target Actor' on the GameplayEffect class
@param TriggerOnce If TriggerOnce is true, this task will only return one time. Otherwise it will return everytime a GE is applied that meets the requirements over the life of the ability.
@param OptionalExternalOwner Can be used to run this task on someone else (not the owner of the ability). By default you can leave this empty.
@param ListenForPeriodicEffects Whether to also fire on periodic ticks of the applied effect
```

<a id="sym-616139"></a>

## UAbilityTask_WaitGameplayEffectApplied_Target::BroadcastDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.h, строка 58 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectApplied_Target::BroadcastDelegate(AActor * Avatar,FGameplayEffectSpecHandle SpecHandle,FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613347)

<a id="sym-616140"></a>

## UAbilityTask_WaitGameplayEffectApplied_Target::RegisterDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.h, строка 59 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectApplied_Target::RegisterDelegate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613348)

<a id="sym-616141"></a>

## UAbilityTask_WaitGameplayEffectApplied_Target::RemoveDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectApplied_Target.h, строка 60 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectApplied_Target::RemoveDelegate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613349)

<a id="sym-616142"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGameplayEffectBlockedDelegate,FGameplayEffectSpecHandle,BlockedSpec,FActiveGameplayEffectHandle,ImmunityGameplayEffectHandle)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FGameplayEffectBlockedDelegate,FGameplayEffectSpecHandle,BlockedSpec,FActiveGameplayEffectHandle,ImmunityGameplayEffectHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-616143"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::WaitGameplayEffectBlockedByImmunity

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.h, строка 26 · prototype

```
UE_API UAbilityTask_WaitGameplayEffectBlockedImmunity * UAbilityTask_WaitGameplayEffectBlockedImmunity::WaitGameplayEffectBlockedByImmunity(UGameplayAbility * OwningAbility,FGameplayTagRequirements SourceTagRequirements,FGameplayTagRequirements TargetTagRequirements,AActor * OptionalExternalTarget=nullptr,bool OnlyTriggerOnce=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613351)

Комментарий исходника

```
Listens for GE immunity. By default this means "this hero blocked a GE due to immunity". Setting OptionalExternalTarget will listen for a GE being blocked on an external target. Note this only works on the server.
```

<a id="sym-616144"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.h, строка 28 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectBlockedImmunity::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613352)

<a id="sym-616145"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::ImmunityCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.h, строка 30 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectBlockedImmunity::ImmunityCallback(const FGameplayEffectSpec & BlockedSpec,const FActiveGameplayEffect * ImmunityGE)
```

[Разбор связанной реализации](symbols-0614.md#sym-613353)

<a id="sym-616146"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::SetExternalActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.h, строка 38 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectBlockedImmunity::SetExternalActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613355)

<a id="sym-616147"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::GetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.h, строка 42 · prototype

```
UE_API UAbilitySystemComponent * UAbilityTask_WaitGameplayEffectBlockedImmunity::GetASC()
```

[Разбор связанной реализации](symbols-0614.md#sym-613356)

<a id="sym-616148"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::RegisterDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.h, строка 44 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectBlockedImmunity::RegisterDelegate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613357)

<a id="sym-616149"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::RemoveDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.h, строка 45 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectBlockedImmunity::RemoveDelegate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613358)

<a id="sym-616150"></a>

## UAbilityTask_WaitGameplayEffectBlockedImmunity::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectBlockedImmunity.h, строка 47 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectBlockedImmunity::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613354)

<a id="sym-616151"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectRemoved.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FWaitGameplayEffectRemovedDelegate,const FGameplayEffectRemovalInfo &,GameplayEffectRemovalInfo)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitGameplayEffectRemovedDelegate,const FGameplayEffectRemovalInfo &,GameplayEffectRemovalInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616152"></a>

## UAbilityTask_WaitGameplayEffectRemoved::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectRemoved.h, строка 31 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectRemoved::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613361)

<a id="sym-616153"></a>

## UAbilityTask_WaitGameplayEffectRemoved::OnGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectRemoved.h, строка 34 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectRemoved::OnGameplayEffectRemoved(const FGameplayEffectRemovalInfo & InGameplayEffectRemovalInfo)
```

[Разбор связанной реализации](symbols-0614.md#sym-613363)

<a id="sym-616154"></a>

## UAbilityTask_WaitGameplayEffectRemoved::WaitForGameplayEffectRemoved

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectRemoved.h, строка 38 · prototype

```
UE_API UAbilityTask_WaitGameplayEffectRemoved * UAbilityTask_WaitGameplayEffectRemoved::WaitForGameplayEffectRemoved(UGameplayAbility * OwningAbility,FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613360)

Комментарий исходника

```
Wait until the specified gameplay effect is removed.
```

<a id="sym-616155"></a>

## UAbilityTask_WaitGameplayEffectRemoved::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectRemoved.h, строка 44 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectRemoved::OnDestroy(bool AbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613362)

<a id="sym-616156"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectStackChange.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FWaitGameplayEffectStackChangeDelegate,FActiveGameplayEffectHandle,Handle,int32,NewCount,int32,OldCount)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitGameplayEffectStackChangeDelegate,FActiveGameplayEffectHandle,Handle,int32,NewCount,int32,OldCount). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-616157"></a>

## UAbilityTask_WaitGameplayEffectStackChange::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectStackChange.h, строка 31 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectStackChange::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613366)

<a id="sym-616158"></a>

## UAbilityTask_WaitGameplayEffectStackChange::OnGameplayEffectStackChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectStackChange.h, строка 34 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectStackChange::OnGameplayEffectStackChange(FActiveGameplayEffectHandle Handle,int32 NewCount,int32 OldCount)
```

[Разбор связанной реализации](symbols-0614.md#sym-613368)

<a id="sym-616159"></a>

## UAbilityTask_WaitGameplayEffectStackChange::WaitForGameplayEffectStackChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectStackChange.h, строка 38 · prototype

```
UE_API UAbilityTask_WaitGameplayEffectStackChange * UAbilityTask_WaitGameplayEffectStackChange::WaitForGameplayEffectStackChange(UGameplayAbility * OwningAbility,FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613365)

Комментарий исходника

```
Wait until the specified gameplay effect is removed.
```

<a id="sym-616160"></a>

## UAbilityTask_WaitGameplayEffectStackChange::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEffectStackChange.h, строка 44 · prototype

```
UE_API void UAbilityTask_WaitGameplayEffectStackChange::OnDestroy(bool AbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613367)

<a id="sym-616161"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEvent.h, строка 15 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FWaitGameplayEventDelegate,FGameplayEventData,Payload)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitGameplayEventDelegate,FGameplayEventData,Payload). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616162"></a>

## UAbilityTask_WaitGameplayEvent::WaitGameplayEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEvent.h, строка 31 · prototype

```
UE_API UAbilityTask_WaitGameplayEvent * UAbilityTask_WaitGameplayEvent::WaitGameplayEvent(UGameplayAbility * OwningAbility,FGameplayTag EventTag,AActor * OptionalExternalTarget=nullptr,bool OnlyTriggerOnce=false,bool OnlyMatchExact=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613370)

Комментарий исходника

```
Wait until the specified gameplay tag event is triggered. By default this will look at the owner of this ability. OptionalExternalTarget can be set to make this look at another actor's tags for changes
It will keep listening as long as OnlyTriggerOnce = false
If OnlyMatchExact = false it will trigger for nested tags
```

<a id="sym-616163"></a>

## UAbilityTask_WaitGameplayEvent::SetExternalTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEvent.h, строка 33 · prototype

```
UE_API void UAbilityTask_WaitGameplayEvent::SetExternalTarget(AActor * Actor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613374)

<a id="sym-616164"></a>

## UAbilityTask_WaitGameplayEvent::GetTargetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEvent.h, строка 35 · prototype

```
UE_API UAbilitySystemComponent * UAbilityTask_WaitGameplayEvent::GetTargetASC()
```

[Разбор связанной реализации](symbols-0614.md#sym-613375)

<a id="sym-616165"></a>

## UAbilityTask_WaitGameplayEvent::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEvent.h, строка 37 · prototype

```
UE_API void UAbilityTask_WaitGameplayEvent::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613371)

<a id="sym-616166"></a>

## UAbilityTask_WaitGameplayEvent::GameplayEventCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEvent.h, строка 39 · prototype

```
UE_API void UAbilityTask_WaitGameplayEvent::GameplayEventCallback(const FGameplayEventData * Payload)
```

[Разбор связанной реализации](symbols-0614.md#sym-613372)

<a id="sym-616167"></a>

## UAbilityTask_WaitGameplayEvent::GameplayEventContainerCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEvent.h, строка 40 · prototype

```
UE_API void UAbilityTask_WaitGameplayEvent::GameplayEventContainerCallback(FGameplayTag MatchingTag,const FGameplayEventData * Payload)
```

[Разбор связанной реализации](symbols-0614.md#sym-613373)

<a id="sym-616168"></a>

## UAbilityTask_WaitGameplayEvent::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayEvent.h, строка 42 · prototype

```
UE_API void UAbilityTask_WaitGameplayEvent::OnDestroy(bool AbilityEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613376)

<a id="sym-616169"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTag.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FWaitGameplayTagDelegate)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitGameplayTagDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616170"></a>

## UAbilityTask_WaitGameplayTagAdded::WaitGameplayTagAdd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTag.h, строка 27 · prototype

```
UE_API UAbilityTask_WaitGameplayTagAdded * UAbilityTask_WaitGameplayTagAdded::WaitGameplayTagAdd(UGameplayAbility * OwningAbility,FGameplayTag Tag,AActor * InOptionalExternalTarget=nullptr,bool OnlyTriggerOnce=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613378)

Комментарий исходника

```
Wait until the specified gameplay tag is Added. By default this will look at the owner of this ability. OptionalExternalTarget can be set to make this look at another actor's tags for changes. 
 If the tag is already present when this task is started, it will immediately broadcast the Added event. It will keep listening as long as OnlyTriggerOnce = false.
```

<a id="sym-616171"></a>

## UAbilityTask_WaitGameplayTagAdded::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTag.h, строка 29 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagAdded::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613379)

<a id="sym-616172"></a>

## UAbilityTask_WaitGameplayTagAdded::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTag.h, строка 31 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagAdded::GameplayTagCallback(const FGameplayTag Tag,int32 NewCount)
```

[Разбор связанной реализации](symbols-0614.md#sym-613380)

<a id="sym-616173"></a>

## UAbilityTask_WaitGameplayTagRemoved::WaitGameplayTagRemove

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTag.h, строка 47 · prototype

```
UE_API UAbilityTask_WaitGameplayTagRemoved * UAbilityTask_WaitGameplayTagRemoved::WaitGameplayTagRemove(UGameplayAbility * OwningAbility,FGameplayTag Tag,AActor * InOptionalExternalTarget=nullptr,bool OnlyTriggerOnce=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613382)

Комментарий исходника

```
Wait until the specified gameplay tag is Removed. By default this will look at the owner of this ability. OptionalExternalTarget can be set to make this look at another actor's tags for changes. 
 If the tag is not present when this task is started, it will immediately broadcast the Removed event. It will keep listening as long as OnlyTriggerOnce = false.
```

<a id="sym-616174"></a>

## UAbilityTask_WaitGameplayTagRemoved::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTag.h, строка 49 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagRemoved::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613383)

<a id="sym-616175"></a>

## UAbilityTask_WaitGameplayTagRemoved::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTag.h, строка 51 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagRemoved::GameplayTagCallback(const FGameplayTag Tag,int32 NewCount)
```

[Разбор связанной реализации](symbols-0614.md#sym-613384)

<a id="sym-616176"></a>

## UAbilityTask_WaitGameplayTag::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagBase.h, строка 19 · prototype

```
UE_API void UAbilityTask_WaitGameplayTag::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613386)

<a id="sym-616177"></a>

## UAbilityTask_WaitGameplayTag::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagBase.h, строка 22 · prototype

```
UE_API void UAbilityTask_WaitGameplayTag::GameplayTagCallback(const FGameplayTag Tag,int32 NewCount)
```

[Разбор связанной реализации](symbols-0614.md#sym-613387)

<a id="sym-616178"></a>

## UAbilityTask_WaitGameplayTag::SetExternalTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagBase.h, строка 24 · prototype

```
UE_API void UAbilityTask_WaitGameplayTag::SetExternalTarget(AActor * Actor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613390)

<a id="sym-616179"></a>

## UAbilityTask_WaitGameplayTag::GetTargetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagBase.h, строка 30 · prototype

```
UE_API UAbilitySystemComponent * UAbilityTask_WaitGameplayTag::GetTargetASC()
```

[Разбор связанной реализации](symbols-0614.md#sym-613389)

<a id="sym-616180"></a>

## UAbilityTask_WaitGameplayTag::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagBase.h, строка 32 · prototype

```
UE_API void UAbilityTask_WaitGameplayTag::OnDestroy(bool AbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613388)

<a id="sym-616181"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagCountChanged.h, строка 10 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FWaitGameplayTagCountDelegate,int32,TagCount)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitGameplayTagCountDelegate,int32,TagCount). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616182"></a>

## UAbilityTask_WaitGameplayTagCountChanged::WaitGameplayTagCountChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagCountChanged.h, строка 25 · prototype

```
UE_API UAbilityTask_WaitGameplayTagCountChanged * UAbilityTask_WaitGameplayTagCountChanged::WaitGameplayTagCountChange(UGameplayAbility * OwningAbility,FGameplayTag Tag,AActor * InOptionalExternalTarget=nullptr)
```

[Разбор связанной реализации](symbols-0614.md#sym-613391)

Комментарий исходника

```
Wait until the specified gameplay tag count has changed. By default this will look at the owner of this ability. OptionalExternalTarget can be set to make this look at another actor's tags for changes.
```

<a id="sym-616183"></a>

## UAbilityTask_WaitGameplayTagCountChanged::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagCountChanged.h, строка 27 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagCountChanged::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613392)

<a id="sym-616184"></a>

## UAbilityTask_WaitGameplayTagCountChanged::GameplayTagCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagCountChanged.h, строка 28 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagCountChanged::GameplayTagCallback(const FGameplayTag Tag,int32 NewCount)
```

[Разбор связанной реализации](symbols-0614.md#sym-613393)

<a id="sym-616185"></a>

## UAbilityTask_WaitGameplayTagCountChanged::GetTargetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagCountChanged.h, строка 32 · prototype

```
UE_API UAbilitySystemComponent * UAbilityTask_WaitGameplayTagCountChanged::GetTargetASC()
```

[Разбор связанной реализации](symbols-0614.md#sym-613394)

<a id="sym-616186"></a>

## UAbilityTask_WaitGameplayTagCountChanged::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagCountChanged.h, строка 33 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagCountChanged::OnDestroy(bool bAbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613395)

<a id="sym-616187"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.h, строка 10 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FWaitGameplayTagQueryDelegate)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitGameplayTagQueryDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616188"></a>

## UAbilityTask_WaitGameplayTagQuery::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.h, строка 28 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagQuery::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613396)

Комментарий исходника

```
Activates this AbilityTask.
```

<a id="sym-616189"></a>

## UAbilityTask_WaitGameplayTagQuery::SetExternalTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.h, строка 31 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagQuery::SetExternalTarget(const AActor * Actor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613401)

Комментарий исходника

```
Sets the external target that this node whould use for checking tags.
```

<a id="sym-616190"></a>

## UAbilityTask_WaitGameplayTagQuery::WaitGameplayTagQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.h, строка 41 · prototype

```
UE_API UAbilityTask_WaitGameplayTagQuery * UAbilityTask_WaitGameplayTagQuery::WaitGameplayTagQuery(UGameplayAbility * OwningAbility,const FGameplayTagQuery TagQuery,const AActor * InOptionalExternalTarget=nullptr,const EWaitGameplayTagQueryTriggerCondition TriggerCondition=EWaitGameplayTagQueryTriggerCondition::WhenTrue,const bool bOnlyTriggerOnce=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613402)

Комментарий исходника

```
Wait until the given gameplay tag query has become true or false, based on TriggerCondition. 
 By default this will look at the owner of this ability. OptionalExternalTarget can be set to
 make this look at another actor's tags for changes.  If the the tag query already satisfies 
 the TriggerCondition when this task is started, it will immediately broadcast the Triggered 
 event. It will keep listening as long as bOnlyTriggerOnce = false.
```

<a id="sym-616191"></a>

## UAbilityTask_WaitGameplayTagQuery::UpdateTargetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.h, строка 51 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagQuery::UpdateTargetTags(const FGameplayTag Tag,int32 NewCount)
```

[Разбор связанной реализации](symbols-0614.md#sym-613397)

Комментарий исходника

```
This will update the tags in the TargetTags container to reflect that tags that are on the target ASC.
```

<a id="sym-616192"></a>

## UAbilityTask_WaitGameplayTagQuery::EvaluateTagQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.h, строка 54 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagQuery::EvaluateTagQuery()
```

[Разбор связанной реализации](symbols-0614.md#sym-613398)

Комментарий исходника

```
This will evaluate the TargetTags using the given TagQuery, executing the Trigger delegate if needed.
```

<a id="sym-616193"></a>

## UAbilityTask_WaitGameplayTagQuery::GetTargetASC

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.h, строка 57 · prototype

```
UE_API UAbilitySystemComponent * UAbilityTask_WaitGameplayTagQuery::GetTargetASC()
```

[Разбор связанной реализации](symbols-0614.md#sym-613400)

Комментарий исходника

```
This gets the ASC to use to listen to tag changed events.
```

<a id="sym-616194"></a>

## UAbilityTask_WaitGameplayTagQuery::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitGameplayTagQuery.h, строка 60 · prototype

```
UE_API void UAbilityTask_WaitGameplayTagQuery::OnDestroy(bool AbilityIsEnding)
```

[Разбор связанной реализации](symbols-0614.md#sym-613399)

Комментарий исходника

```
This will handle cleaning up any registered delegates.
```

<a id="sym-616195"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitInputPress.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FInputPressDelegate,float,TimeWaited)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FInputPressDelegate,float,TimeWaited). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616196"></a>

## UAbilityTask_WaitInputPress::OnPressCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitInputPress.h, строка 26 · prototype

```
UE_API void UAbilityTask_WaitInputPress::OnPressCallback()
```

[Разбор связанной реализации](symbols-0614.md#sym-613404)

<a id="sym-616197"></a>

## UAbilityTask_WaitInputPress::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitInputPress.h, строка 28 · prototype

```
UE_API void UAbilityTask_WaitInputPress::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613406)

<a id="sym-616198"></a>

## UAbilityTask_WaitInputPress::WaitInputPress

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitInputPress.h, строка 32 · prototype

```
UE_API UAbilityTask_WaitInputPress * UAbilityTask_WaitInputPress::WaitInputPress(UGameplayAbility * OwningAbility,bool bTestAlreadyPressed=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613405)

Комментарий исходника

```
Wait until the user presses the input button for this ability's activation. Returns time this node spent waiting for the press. Will return 0 if input was already down.
```

<a id="sym-616199"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitInputRelease.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FInputReleaseDelegate,float,TimeHeld)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FInputReleaseDelegate,float,TimeHeld). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616200"></a>

## UAbilityTask_WaitInputRelease::OnReleaseCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitInputRelease.h, строка 26 · prototype

```
UE_API void UAbilityTask_WaitInputRelease::OnReleaseCallback()
```

[Разбор связанной реализации](symbols-0614.md#sym-613408)

<a id="sym-616201"></a>

## UAbilityTask_WaitInputRelease::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitInputRelease.h, строка 28 · prototype

```
UE_API void UAbilityTask_WaitInputRelease::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613410)

<a id="sym-616202"></a>

## UAbilityTask_WaitInputRelease::WaitInputRelease

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitInputRelease.h, строка 32 · prototype

```
UE_API UAbilityTask_WaitInputRelease * UAbilityTask_WaitInputRelease::WaitInputRelease(UGameplayAbility * OwningAbility,bool bTestAlreadyReleased=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613409)

Комментарий исходника

```
Wait until the user releases the input button for this ability's activation. Returns time from hitting this node, till release. Will return 0 if input was already released.
```

<a id="sym-616203"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitMovementModeChange.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMovementModeChangedDelegate,EMovementMode,NewMovementMode)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FMovementModeChangedDelegate,EMovementMode,NewMovementMode). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616204"></a>

## UAbilityTask_WaitMovementModeChange::OnMovementModeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitMovementModeChange.h, строка 28 · prototype

```
UE_API void UAbilityTask_WaitMovementModeChange::OnMovementModeChange(ACharacter * Character,EMovementMode PrevMovementMode,uint8 PreviousCustomMode)
```

[Разбор связанной реализации](symbols-0614.md#sym-613414)

<a id="sym-616205"></a>

## UAbilityTask_WaitMovementModeChange::CreateWaitMovementModeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitMovementModeChange.h, строка 34 · prototype

```
UE_API UAbilityTask_WaitMovementModeChange * UAbilityTask_WaitMovementModeChange::CreateWaitMovementModeChange(UGameplayAbility * OwningAbility,EMovementMode NewMode)
```

[Разбор связанной реализации](symbols-0614.md#sym-613412)

Комментарий исходника

```
Wait until movement mode changes (E.g., landing)
```

<a id="sym-616206"></a>

## UAbilityTask_WaitMovementModeChange::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitMovementModeChange.h, строка 36 · prototype

```
UE_API void UAbilityTask_WaitMovementModeChange::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613413)

<a id="sym-616207"></a>

## UAbilityTask_WaitMovementModeChange::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitMovementModeChange.h, строка 39 · prototype

```
UE_API void UAbilityTask_WaitMovementModeChange::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613415)

<a id="sym-616208"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitOverlap.h, строка 11 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FWaitOverlapDelegate,const FGameplayAbilityTargetDataHandle &,TargetData)
```

Явное объявление · строки 11–11

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitOverlapDelegate,const FGameplayAbilityTargetDataHandle &,TargetData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616209"></a>

## UAbilityTask_WaitOverlap::OnHitCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitOverlap.h, строка 30 · prototype

```
UE_API void UAbilityTask_WaitOverlap::OnHitCallback(UPrimitiveComponent * HitComp,AActor * OtherActor,UPrimitiveComponent * OtherComp,FVector NormalImpulse,const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-0614.md#sym-613417)

<a id="sym-616210"></a>

## UAbilityTask_WaitOverlap::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitOverlap.h, строка 32 · prototype

```
UE_API void UAbilityTask_WaitOverlap::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613419)

<a id="sym-616211"></a>

## UAbilityTask_WaitOverlap::WaitForOverlap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitOverlap.h, строка 36 · prototype

```
UE_API UAbilityTask_WaitOverlap * UAbilityTask_WaitOverlap::WaitForOverlap(UGameplayAbility * OwningAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613418)

Комментарий исходника

```
Wait until an overlap occurs. This will need to be better fleshed out so we can specify game specific collision requirements
```

<a id="sym-616212"></a>

## UAbilityTask_WaitOverlap::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitOverlap.h, строка 40 · prototype

```
UE_API void UAbilityTask_WaitOverlap::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613420)

<a id="sym-616213"></a>

## UAbilityTask_WaitOverlap::GetComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitOverlap.h, строка 42 · prototype

```
UPrimitiveComponent * UAbilityTask_WaitOverlap::GetComponent()
```

[Разбор связанной реализации](symbols-0614.md#sym-613421)

<a id="sym-616214"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FWaitTargetDataDelegate,const FGameplayAbilityTargetDataHandle &,Data)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitTargetDataDelegate,const FGameplayAbilityTargetDataHandle &,Data). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616215"></a>

## UAbilityTask_WaitTargetData::OnTargetDataReplicatedCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 35 · prototype

```
UE_API void UAbilityTask_WaitTargetData::OnTargetDataReplicatedCallback(const FGameplayAbilityTargetDataHandle & Data,FGameplayTag ActivationTag)
```

[Разбор связанной реализации](symbols-0614.md#sym-613432)

<a id="sym-616216"></a>

## UAbilityTask_WaitTargetData::OnTargetDataReplicatedCancelledCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 38 · prototype

```
UE_API void UAbilityTask_WaitTargetData::OnTargetDataReplicatedCancelledCallback()
```

[Разбор связанной реализации](symbols-0614.md#sym-613433)

<a id="sym-616217"></a>

## UAbilityTask_WaitTargetData::OnTargetDataReadyCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 41 · prototype

```
UE_API void UAbilityTask_WaitTargetData::OnTargetDataReadyCallback(const FGameplayAbilityTargetDataHandle & Data)
```

[Разбор связанной реализации](symbols-0614.md#sym-613434)

<a id="sym-616218"></a>

## UAbilityTask_WaitTargetData::OnTargetDataCancelledCallback

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 44 · prototype

```
UE_API void UAbilityTask_WaitTargetData::OnTargetDataCancelledCallback(const FGameplayAbilityTargetDataHandle & Data)
```

[Разбор связанной реализации](symbols-0614.md#sym-613435)

<a id="sym-616219"></a>

## UAbilityTask_WaitTargetData::WaitTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 48 · prototype

```
UE_API UAbilityTask_WaitTargetData * UAbilityTask_WaitTargetData::WaitTargetData(UGameplayAbility * OwningAbility,FName TaskInstanceName,TEnumAsByte<EGameplayTargetingConfirmation::Type> ConfirmationType,TSubclassOf<AGameplayAbilityTargetActor> Class)
```

[Разбор связанной реализации](symbols-0614.md#sym-613423)

Комментарий исходника

```
Spawns target actor and waits for it to return valid data or to be canceled.
```

<a id="sym-616220"></a>

## UAbilityTask_WaitTargetData::WaitTargetDataUsingActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 52 · prototype

```
UE_API UAbilityTask_WaitTargetData * UAbilityTask_WaitTargetData::WaitTargetDataUsingActor(UGameplayAbility * OwningAbility,FName TaskInstanceName,TEnumAsByte<EGameplayTargetingConfirmation::Type> ConfirmationType,AGameplayAbilityTargetActor * TargetActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613424)

Комментарий исходника

```
Uses specified target actor and waits for it to return valid data or to be canceled.
```

<a id="sym-616221"></a>

## UAbilityTask_WaitTargetData::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 54 · prototype

```
UE_API void UAbilityTask_WaitTargetData::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613425)

<a id="sym-616222"></a>

## UAbilityTask_WaitTargetData::BeginSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 57 · prototype

```
UE_API bool UAbilityTask_WaitTargetData::BeginSpawningActor(UGameplayAbility * OwningAbility,TSubclassOf<AGameplayAbilityTargetActor> Class,AGameplayAbilityTargetActor * & SpawnedActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613426)

<a id="sym-616223"></a>

## UAbilityTask_WaitTargetData::FinishSpawningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 60 · prototype

```
UE_API void UAbilityTask_WaitTargetData::FinishSpawningActor(UGameplayAbility * OwningAbility,AGameplayAbilityTargetActor * SpawnedActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613427)

<a id="sym-616224"></a>

## UAbilityTask_WaitTargetData::ExternalConfirm

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 63 · prototype

```
UE_API void UAbilityTask_WaitTargetData::ExternalConfirm(bool bEndTask)
```

[Разбор связанной реализации](symbols-0614.md#sym-613436)

Комментарий исходника

```
Called when the ability is asked to confirm from an outside node. What this means depends on the individual task. By default, this does nothing other than ending if bEndTask is true.
```

<a id="sym-616225"></a>

## UAbilityTask_WaitTargetData::ExternalCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 66 · prototype

```
UE_API void UAbilityTask_WaitTargetData::ExternalCancel()
```

[Разбор связанной реализации](symbols-0614.md#sym-613437)

Комментарий исходника

```
Called when the ability is asked to cancel from an outside node. What this means depends on the individual task. By default, this does nothing other than ending the task.
```

<a id="sym-616226"></a>

## UAbilityTask_WaitTargetData::ShouldSpawnTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 70 · prototype

```
UE_API bool UAbilityTask_WaitTargetData::ShouldSpawnTargetActor() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613428)

<a id="sym-616227"></a>

## UAbilityTask_WaitTargetData::InitializeTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 71 · prototype

```
UE_API void UAbilityTask_WaitTargetData::InitializeTargetActor(AGameplayAbilityTargetActor * SpawnedActor) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613429)

<a id="sym-616228"></a>

## UAbilityTask_WaitTargetData::FinalizeTargetActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 72 · prototype

```
UE_API void UAbilityTask_WaitTargetData::FinalizeTargetActor(AGameplayAbilityTargetActor * SpawnedActor) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613430)

<a id="sym-616229"></a>

## UAbilityTask_WaitTargetData::RegisterTargetDataCallbacks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 74 · prototype

```
UE_API void UAbilityTask_WaitTargetData::RegisterTargetDataCallbacks()
```

[Разбор связанной реализации](symbols-0614.md#sym-613431)

<a id="sym-616230"></a>

## UAbilityTask_WaitTargetData::OnDestroy

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 76 · prototype

```
UE_API void UAbilityTask_WaitTargetData::OnDestroy(bool AbilityEnded)
```

[Разбор связанной реализации](symbols-0614.md#sym-613438)

<a id="sym-616231"></a>

## UAbilityTask_WaitTargetData::ShouldReplicateDataToServer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitTargetData.h, строка 78 · prototype

```
UE_API bool UAbilityTask_WaitTargetData::ShouldReplicateDataToServer() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613439)

<a id="sym-616232"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitVelocityChange.h, строка 13 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FWaitVelocityChangeDelegate)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FWaitVelocityChangeDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616233"></a>

## UAbilityTask_WaitVelocityChange::TickTask

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitVelocityChange.h, строка 24 · prototype

```
UE_API void UAbilityTask_WaitVelocityChange::TickTask(float DeltaTime)
```

[Разбор связанной реализации](symbols-0614.md#sym-613441)

<a id="sym-616234"></a>

## UAbilityTask_WaitVelocityChange::CreateWaitVelocityChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitVelocityChange.h, строка 28 · prototype

```
UE_API UAbilityTask_WaitVelocityChange * UAbilityTask_WaitVelocityChange::CreateWaitVelocityChange(UGameplayAbility * OwningAbility,FVector Direction,float MinimumMagnitude)
```

[Разбор связанной реализации](symbols-0614.md#sym-613442)

Комментарий исходника

```
Wait for the actor's movement component velocity to be of minimum magnitude when projected along given direction
```

<a id="sym-616235"></a>

## UAbilityTask_WaitVelocityChange::Activate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/Abilities/Tasks/AbilityTask_WaitVelocityChange.h, строка 30 · prototype

```
UE_API void UAbilityTask_WaitVelocityChange::Activate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613443)

<a id="sym-616236"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 27 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnGameplayTagChangedEventWrapperSignature,const FGameplayTag &,Tag,int32,TagCount)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnGameplayTagChangedEventWrapperSignature,const FGameplayTag &,Tag,int32,TagCount). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-616237"></a>

## FGameplayTagChangedEventWrapperSpec::FGameplayTagChangedEventWrapperSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 32 · prototype

```
FGameplayTagChangedEventWrapperSpec::FGameplayTagChangedEventWrapperSpec(UAbilitySystemComponent * AbilitySystemComponent,FOnGameplayTagChangedEventWrapperSignature InGameplayTagChangedEventWrapperDelegate,EGameplayTagEventType::Type InTagListeningPolicy)
```

[Разбор связанной реализации](symbols-0614.md#sym-613448)

<a id="sym-616238"></a>

## FGameplayTagChangedEventWrapperSpec::~FGameplayTagChangedEventWrapperSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 36 · prototype

```
FGameplayTagChangedEventWrapperSpec::~FGameplayTagChangedEventWrapperSpec()
```

[Разбор связанной реализации](symbols-0614.md#sym-613449)

<a id="sym-616239"></a>

## FGameplayTagChangedEventWrapperSpecHandle::FGameplayTagChangedEventWrapperSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 57 · prototype

```
FGameplayTagChangedEventWrapperSpecHandle::FGameplayTagChangedEventWrapperSpecHandle()
```

[Разбор связанной реализации](symbols-0614.md#sym-613444)

<a id="sym-616240"></a>

## FGameplayTagChangedEventWrapperSpecHandle::FGameplayTagChangedEventWrapperSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 58 · prototype

```
FGameplayTagChangedEventWrapperSpecHandle::FGameplayTagChangedEventWrapperSpecHandle(FGameplayTagChangedEventWrapperSpec * DataPtr)
```

[Разбор связанной реализации](symbols-0614.md#sym-613445)

<a id="sym-616241"></a>

## FGameplayTagChangedEventWrapperSpecHandle::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 63 · prototype

```
bool FGameplayTagChangedEventWrapperSpecHandle::operator ==(FGameplayTagChangedEventWrapperSpecHandle const & Other) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613446)

<a id="sym-616242"></a>

## FGameplayTagChangedEventWrapperSpecHandle::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 64 · prototype

```
bool FGameplayTagChangedEventWrapperSpecHandle::operator !=(FGameplayTagChangedEventWrapperSpecHandle const & Other) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613447)

<a id="sym-616243"></a>

## UAbilitySystemBlueprintLibrary::GetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 75 · prototype

```
UE_API UAbilitySystemComponent * UAbilitySystemBlueprintLibrary::GetAbilitySystemComponent(AActor * Actor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613451)

Комментарий исходника

```
Tries to find an ability system component on the actor, will use AbilitySystemInterface or fall back to a component search
```

<a id="sym-616244"></a>

## UAbilitySystemBlueprintLibrary::SendGameplayEventToActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 83 · prototype

```
UE_API void UAbilitySystemBlueprintLibrary::SendGameplayEventToActor(AActor * Actor,FGameplayTag EventTag,FGameplayEventData Payload)
```

[Разбор связанной реализации](symbols-0614.md#sym-613452)

Комментарий исходника

```
This function can be used to trigger an ability on the actor in question with useful payload data.
NOTE: GetAbilitySystemComponent is called on the actor to find a good component, and if the component isn't
found, the event will not be sent.
```

<a id="sym-616245"></a>

## UAbilitySystemBlueprintLibrary::BindEventWrapperToGameplayTagChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 100 · prototype

```
UE_API FGameplayTagChangedEventWrapperSpecHandle UAbilitySystemBlueprintLibrary::BindEventWrapperToGameplayTagChanged(UAbilitySystemComponent * AbilitySystemComponent,FGameplayTag Tag,FOnGameplayTagChangedEventWrapperSignature GameplayTagChangedEventWrapperDelegate,bool bExecuteImmediatelyIfTagApplied=true,EGameplayTagEventType::Type TagListeningPolicy=EGameplayTagEventType::NewOrRemoved)
```

[Разбор связанной реализации](symbols-0614.md#sym-613453)

Комментарий исходника

```
Binds to changes in the given Tag on the given ASC's owned tags.
Cache off the returned handle and call one of the 'Unbind'...'EventWrapper' fns and pass in the handle when you are finished with the binding.
@param Tag                               FGameplayTag to listen for changes on
@param BindingObject                     UObject owning the Event (usually self)
@param GameplayTagChangedEventWrapperDelegate Tag Changed Event to trigger
@param bExecuteImmediatelyIfTagApplied   If true, the bound event will immediately execute if we already have the tag.
@param TagListeningPolicy                Whether we are listening for any tag change or just applied/removed.
@return                                  FGameplayTagChangedEventWrapperSpecHandle Handle by which this binding request can be unbound.
```

<a id="sym-616246"></a>

## UAbilitySystemBlueprintLibrary::BindEventWrapperToAnyOfGameplayTagsChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 118 · prototype

```
UE_API FGameplayTagChangedEventWrapperSpecHandle UAbilitySystemBlueprintLibrary::BindEventWrapperToAnyOfGameplayTagsChanged(UAbilitySystemComponent * AbilitySystemComponent,const TArray<FGameplayTag> & Tags,FOnGameplayTagChangedEventWrapperSignature GameplayTagChangedEventWrapperDelegate,bool bExecuteImmediatelyIfTagApplied=true,EGameplayTagEventType::Type TagListeningPolicy=EGameplayTagEventType::NewOrRemoved)
```

[Разбор связанной реализации](symbols-0614.md#sym-613455)

Комментарий исходника

```
Binds to changes in the given Tags on the given ASC's owned tags.
Cache off the returned handle and call one of the 'Unbind'...'EventWrapper' fns and pass in the handle when you are finished with the binding.
@param Tags                              TArray of FGameplayTag to listen for changes on
@param BindingObject                     UObject owning the Event (usually self)
@param GameplayTagChangedEventWrapperDelegate Tag Changed Event to trigger
@param bExecuteImmediatelyIfTagApplied   If true, the bound event will immediately execute if we already have the tag.
@param TagListeningPolicy                Whether we are listening for any tag change or just applied/removed.
@return                                  FGameplayTagChangedEventWrapperSpecHandle Handle by which this binding request can be unbound.
```

<a id="sym-616247"></a>

## UAbilitySystemBlueprintLibrary::BindEventWrapperToAnyOfGameplayTagContainerChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 136 · prototype

```
UE_API FGameplayTagChangedEventWrapperSpecHandle UAbilitySystemBlueprintLibrary::BindEventWrapperToAnyOfGameplayTagContainerChanged(UAbilitySystemComponent * AbilitySystemComponent,const FGameplayTagContainer TagContainer,FOnGameplayTagChangedEventWrapperSignature GameplayTagChangedEventWrapperDelegate,bool bExecuteImmediatelyIfTagApplied=true,EGameplayTagEventType::Type TagListeningPolicy=EGameplayTagEventType::NewOrRemoved)
```

[Разбор связанной реализации](symbols-0614.md#sym-613457)

Комментарий исходника

```
Binds to changes in the given TagContainer on the given ASC's owned tags.
Cache off the returned handle and call one of the 'Unbind'...'EventWrapper' fns and pass in the handle when you are finished with the binding.
@param TagContainer                      FGameplayTagContainer of tags to listen for changes on
@param BindingObject                     UObject owning the Event (usually self)
@param GameplayTagChangedEventWrapperDelegate Tag Changed Event to trigger
@param bExecuteImmediatelyIfTagApplied   If true, the bound event will immediately execute if we already have the tag.
@param TagListeningPolicy                Whether we are listening for any tag change or just applied/removed.
@return                                  FGameplayTagChangedEventWrapperSpecHandle Handle by which this binding request can be unbound.
```

<a id="sym-616248"></a>

## UAbilitySystemBlueprintLibrary::UnbindAllGameplayTagChangedEventWrappersForHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 149 · prototype

```
UE_API void UAbilitySystemBlueprintLibrary::UnbindAllGameplayTagChangedEventWrappersForHandle(FGameplayTagChangedEventWrapperSpecHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613458)

Комментарий исходника

```
Unbinds the event wrapper tag change event bound via a BindEventWrapper<to gameplay tag(s)> method that is tied to the given Handle.
(expected to unbind 1 or none)
@param Handle     FGameplayTagChangedEventWrapperSpecHandle Handle provided when binding to a delegate
```

<a id="sym-616249"></a>

## UAbilitySystemBlueprintLibrary::UnbindGameplayTagChangedEventWrapperForHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 159 · prototype

```
UE_API void UAbilitySystemBlueprintLibrary::UnbindGameplayTagChangedEventWrapperForHandle(FGameplayTag Tag,FGameplayTagChangedEventWrapperSpecHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613459)

Комментарий исходника

```
Unbinds the event wrapper tag change event bound via a BindEventWrapper<to gameplay tag(s)> method that is tied to the given Handle, for the specific tag.
 and were bound to the given Tag.
(expected to unbind 1 or none, only makes sense to call if the original binding was for listening to multiple tags.)
@param Tag        FGameplayTag to unbind from
@param Handle     int Handle provided when binding to a delegate
```

<a id="sym-616250"></a>

## UAbilitySystemBlueprintLibrary::ProcessGameplayTagChangedEventWrapper

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 164 · prototype

```
UE_API void UAbilitySystemBlueprintLibrary::ProcessGameplayTagChangedEventWrapper(const FGameplayTag GameplayTag,int32 GameplayTagCount,FOnGameplayTagChangedEventWrapperSignature GameplayTagChangedEventWrapperDelegate)
```

[Разбор связанной реализации](symbols-0614.md#sym-613460)

Комментарий исходника

```
Helper fn to process gameplay tag changed event wrappers.
```

<a id="sym-616251"></a>

## UAbilitySystemBlueprintLibrary::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 174 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::IsValid(FGameplayAttribute Attribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613461)

Комментарий исходника

```
Returns true if the attribute actually exists
```

<a id="sym-616252"></a>

## UAbilitySystemBlueprintLibrary::GetFloatAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 178 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::GetFloatAttribute(const AActor * Actor,FGameplayAttribute Attribute,bool & bSuccessfullyFoundAttribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613462)

Комментарий исходника

```
Returns the value of Attribute from the ability system component belonging to Actor.
```

<a id="sym-616253"></a>

## UAbilitySystemBlueprintLibrary::GetFloatAttributeFromAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 182 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::GetFloatAttributeFromAbilitySystemComponent(const UAbilitySystemComponent * AbilitySystem,FGameplayAttribute Attribute,bool & bSuccessfullyFoundAttribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613463)

Комментарий исходника

```
Returns the value of Attribute from the ability system component AbilitySystem.
```

<a id="sym-616254"></a>

## UAbilitySystemBlueprintLibrary::GetFloatAttributeBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 186 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::GetFloatAttributeBase(const AActor * Actor,FGameplayAttribute Attribute,bool & bSuccessfullyFoundAttribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613464)

Комментарий исходника

```
Returns the base value of Attribute from the ability system component belonging to Actor.
```

<a id="sym-616255"></a>

## UAbilitySystemBlueprintLibrary::GetFloatAttributeBaseFromAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 190 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::GetFloatAttributeBaseFromAbilitySystemComponent(const UAbilitySystemComponent * AbilitySystemComponent,FGameplayAttribute Attribute,bool & bSuccessfullyFoundAttribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613465)

Комментарий исходника

```
Returns the base value of Attribute from the ability system component AbilitySystemComponent.
```

<a id="sym-616256"></a>

## UAbilitySystemBlueprintLibrary::EvaluateAttributeValueWithTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 194 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::EvaluateAttributeValueWithTags(UAbilitySystemComponent * AbilitySystem,FGameplayAttribute Attribute,const FGameplayTagContainer & SourceTags,const FGameplayTagContainer & TargetTags,bool & bSuccess)
```

[Разбор связанной реализации](symbols-0614.md#sym-613466)

Комментарий исходника

```
Returns the value of Attribute from the ability system component AbilitySystem after evaluating it with source and target tags. bSuccess indicates the success or failure of this operation.
```

<a id="sym-616257"></a>

## UAbilitySystemBlueprintLibrary::EvaluateAttributeValueWithTagsAndBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 198 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::EvaluateAttributeValueWithTagsAndBase(UAbilitySystemComponent * AbilitySystem,FGameplayAttribute Attribute,const FGameplayTagContainer & SourceTags,const FGameplayTagContainer & TargetTags,float BaseValue,bool & bSuccess)
```

[Разбор связанной реализации](symbols-0614.md#sym-613467)

Комментарий исходника

```
Returns the value of Attribute from the ability system component AbilitySystem after evaluating it with source and target tags using the passed in base value instead of the real base value. bSuccess indicates the success or failure of this operation.
```

<a id="sym-616258"></a>

## UAbilitySystemBlueprintLibrary::EqualEqual_GameplayAttributeGameplayAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 202 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::EqualEqual_GameplayAttributeGameplayAttribute(FGameplayAttribute AttributeA,FGameplayAttribute AttributeB)
```

[Разбор связанной реализации](symbols-0614.md#sym-613468)

Комментарий исходника

```
Simple equality operator for gameplay attributes
```

<a id="sym-616259"></a>

## UAbilitySystemBlueprintLibrary::NotEqual_GameplayAttributeGameplayAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 206 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::NotEqual_GameplayAttributeGameplayAttribute(FGameplayAttribute AttributeA,FGameplayAttribute AttributeB)
```

[Разбор связанной реализации](symbols-0614.md#sym-613469)

Комментарий исходника

```
Simple inequality operator for gameplay attributes
```

<a id="sym-616260"></a>

## UAbilitySystemBlueprintLibrary::GetDebugStringFromGameplayAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 210 · prototype

```
UE_API FString UAbilitySystemBlueprintLibrary::GetDebugStringFromGameplayAttribute(const FGameplayAttribute & Attribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613470)

Комментарий исходника

```
Returns FString representation of a gameplay attribute's set class and name, in the form of AttrSetName.AttrName (or just AttrName if not part of a set).
```

<a id="sym-616261"></a>

## UAbilitySystemBlueprintLibrary::AppendTargetDataHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 218 · prototype

```
UE_API FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::AppendTargetDataHandle(FGameplayAbilityTargetDataHandle TargetHandle,const FGameplayAbilityTargetDataHandle & HandleToAdd)
```

[Разбор связанной реализации](symbols-0614.md#sym-613471)

Комментарий исходника

```
Copies targets from HandleToAdd to TargetHandle
```

<a id="sym-616262"></a>

## UAbilitySystemBlueprintLibrary::AbilityTargetDataFromLocations

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 222 · prototype

```
UE_API FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::AbilityTargetDataFromLocations(const FGameplayAbilityTargetingLocationInfo & SourceLocation,const FGameplayAbilityTargetingLocationInfo & TargetLocation)
```

[Разбор связанной реализации](symbols-0614.md#sym-613472)

Комментарий исходника

```
Creates a target data with a source and destination location
```

<a id="sym-616263"></a>

## UAbilitySystemBlueprintLibrary::AbilityTargetDataFromHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 226 · prototype

```
UE_API FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::AbilityTargetDataFromHitResult(const FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-0614.md#sym-613480)

Комментарий исходника

```
Creates a target data with a single hit result
```

<a id="sym-616264"></a>

## UAbilitySystemBlueprintLibrary::GetDataCountFromTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 230 · prototype

```
UE_API int32 UAbilitySystemBlueprintLibrary::GetDataCountFromTargetData(const FGameplayAbilityTargetDataHandle & TargetData)
```

[Разбор связанной реализации](symbols-0614.md#sym-613481)

Комментарий исходника

```
Returns number of target data objects, not necessarily number of distinct targets
```

<a id="sym-616265"></a>

## UAbilitySystemBlueprintLibrary::AbilityTargetDataFromActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 234 · prototype

```
UE_API FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::AbilityTargetDataFromActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613473)

Комментарий исходника

```
Creates single actor target data
```

<a id="sym-616266"></a>

## UAbilitySystemBlueprintLibrary::AbilityTargetDataFromActorArray

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 238 · prototype

```
UE_API FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::AbilityTargetDataFromActorArray(const TArray<AActor * > & ActorArray,bool OneTargetPerHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613474)

Комментарий исходника

```
Creates actor array target data
```

<a id="sym-616267"></a>

## UAbilitySystemBlueprintLibrary::FilterTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 242 · prototype

```
UE_API FGameplayAbilityTargetDataHandle UAbilitySystemBlueprintLibrary::FilterTargetData(const FGameplayAbilityTargetDataHandle & TargetDataHandle,FGameplayTargetDataFilterHandle ActorFilterClass)
```

[Разбор связанной реализации](symbols-0614.md#sym-613475)

Комментарий исходника

```
Create a new target data handle with filtration performed on the data
```

<a id="sym-616268"></a>

## UAbilitySystemBlueprintLibrary::MakeFilterHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 246 · prototype

```
UE_API FGameplayTargetDataFilterHandle UAbilitySystemBlueprintLibrary::MakeFilterHandle(FGameplayTargetDataFilter Filter,AActor * FilterActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613476)

Комментарий исходника

```
Create a handle for filtering target data, filling out all fields
```

<a id="sym-616269"></a>

## UAbilitySystemBlueprintLibrary::MakeSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 251 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::MakeSpecHandle(UGameplayEffect * InGameplayEffect,AActor * InInstigator,AActor * InEffectCauser,float InLevel=1.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613477)

Комментарий исходника

```
Create a spec handle, filling out all fields
```

<a id="sym-616270"></a>

## UAbilitySystemBlueprintLibrary::MakeSpecHandleByClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 255 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::MakeSpecHandleByClass(TSubclassOf<UGameplayEffect> GameplayEffect,AActor * Instigator,AActor * EffectCauser,float Level=1.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613478)

Комментарий исходника

```
Create a spec handle, filling out all fields
```

<a id="sym-616271"></a>

## UAbilitySystemBlueprintLibrary::CloneSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 259 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::CloneSpecHandle(AActor * InNewInstigator,AActor * InEffectCauser,FGameplayEffectSpecHandle GameplayEffectSpecHandle_Clone)
```

[Разбор связанной реализации](symbols-0614.md#sym-613479)

Комментарий исходника

```
Create a spec handle, cloning another
```

<a id="sym-616272"></a>

## UAbilitySystemBlueprintLibrary::GetActorsFromTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 263 · prototype

```
UE_API TArray<AActor * > UAbilitySystemBlueprintLibrary::GetActorsFromTargetData(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

[Разбор связанной реализации](symbols-0614.md#sym-613482)

Комментарий исходника

```
Returns all actors targeted, for a given index
```

<a id="sym-616273"></a>

## UAbilitySystemBlueprintLibrary::GetAllActorsFromTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 267 · prototype

```
UE_API TArray<AActor * > UAbilitySystemBlueprintLibrary::GetAllActorsFromTargetData(const FGameplayAbilityTargetDataHandle & TargetData)
```

[Разбор связанной реализации](symbols-0614.md#sym-613483)

Комментарий исходника

```
Returns all actors targeted
```

<a id="sym-616274"></a>

## UAbilitySystemBlueprintLibrary::DoesTargetDataContainActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 271 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::DoesTargetDataContainActor(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index,AActor * Actor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613484)

Комментарий исходника

```
Returns true if the given TargetData has the actor passed in targeted
```

<a id="sym-616275"></a>

## UAbilitySystemBlueprintLibrary::TargetDataHasActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 275 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::TargetDataHasActor(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

[Разбор связанной реализации](symbols-0614.md#sym-613485)

Комментарий исходника

```
Returns true if the given TargetData has at least 1 actor targeted
```

<a id="sym-616276"></a>

## UAbilitySystemBlueprintLibrary::TargetDataHasHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 279 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::TargetDataHasHitResult(const FGameplayAbilityTargetDataHandle & HitResult,int32 Index)
```

[Разбор связанной реализации](symbols-0614.md#sym-613486)

Комментарий исходника

```
Returns true if the target data has a hit result
```

<a id="sym-616277"></a>

## UAbilitySystemBlueprintLibrary::GetHitResultFromTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 283 · prototype

```
UE_API FHitResult UAbilitySystemBlueprintLibrary::GetHitResultFromTargetData(const FGameplayAbilityTargetDataHandle & HitResult,int32 Index)
```

[Разбор связанной реализации](symbols-0614.md#sym-613487)

Комментарий исходника

```
Returns the hit result for a given index if it exists
```

<a id="sym-616278"></a>

## UAbilitySystemBlueprintLibrary::TargetDataHasOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 287 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::TargetDataHasOrigin(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

[Разбор связанной реализации](symbols-0614.md#sym-613488)

Комментарий исходника

```
Returns true if the target data has an origin
```

<a id="sym-616279"></a>

## UAbilitySystemBlueprintLibrary::GetTargetDataOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 291 · prototype

```
UE_API FTransform UAbilitySystemBlueprintLibrary::GetTargetDataOrigin(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

[Разбор связанной реализации](symbols-0614.md#sym-613489)

Комментарий исходника

```
Returns the origin for a given index if it exists
```

<a id="sym-616280"></a>

## UAbilitySystemBlueprintLibrary::TargetDataHasEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 295 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::TargetDataHasEndPoint(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

[Разбор связанной реализации](symbols-0614.md#sym-613490)

Комментарий исходника

```
Returns true if the target data has an end point
```

<a id="sym-616281"></a>

## UAbilitySystemBlueprintLibrary::GetTargetDataEndPoint

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 299 · prototype

```
UE_API FVector UAbilitySystemBlueprintLibrary::GetTargetDataEndPoint(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

[Разбор связанной реализации](symbols-0614.md#sym-613491)

Комментарий исходника

```
Returns the end point for a given index if it exists
```

<a id="sym-616282"></a>

## UAbilitySystemBlueprintLibrary::GetTargetDataEndPointTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 303 · prototype

```
UE_API FTransform UAbilitySystemBlueprintLibrary::GetTargetDataEndPointTransform(const FGameplayAbilityTargetDataHandle & TargetData,int32 Index)
```

[Разбор связанной реализации](symbols-0614.md#sym-613492)

Комментарий исходника

```
Returns the end point transform for a given index if it exists
```

<a id="sym-616283"></a>

## UAbilitySystemBlueprintLibrary::EffectContextIsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 311 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::EffectContextIsValid(FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0614.md#sym-613493)

Комментарий исходника

```
Returns true if this context has ever been initialized
```

<a id="sym-616284"></a>

## UAbilitySystemBlueprintLibrary::EffectContextIsInstigatorLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 315 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::EffectContextIsInstigatorLocallyControlled(FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0614.md#sym-613494)

Комментарий исходника

```
Returns true if the ability system component that instigated this is locally controlled
```

<a id="sym-616285"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 319 · prototype

```
UE_API FHitResult UAbilitySystemBlueprintLibrary::EffectContextGetHitResult(FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0614.md#sym-613495)

Комментарий исходника

```
Extracts a hit result from the effect context if it is set
```

<a id="sym-616286"></a>

## UAbilitySystemBlueprintLibrary::EffectContextHasHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 323 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::EffectContextHasHitResult(FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0614.md#sym-613496)

Комментарий исходника

```
Returns true if there is a valid hit result inside the effect context
```

<a id="sym-616287"></a>

## UAbilitySystemBlueprintLibrary::EffectContextAddHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 327 · prototype

```
UE_API void UAbilitySystemBlueprintLibrary::EffectContextAddHitResult(FGameplayEffectContextHandle EffectContext,FHitResult HitResult,bool bReset)
```

[Разбор связанной реализации](symbols-0614.md#sym-613497)

Комментарий исходника

```
Adds a hit result to the effect context
```

<a id="sym-616288"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 331 · prototype

```
UE_API FVector UAbilitySystemBlueprintLibrary::EffectContextGetOrigin(FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0614.md#sym-613502)

Комментарий исходника

```
Gets the location the effect originated from
```

<a id="sym-616289"></a>

## UAbilitySystemBlueprintLibrary::EffectContextSetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 335 · prototype

```
UE_API void UAbilitySystemBlueprintLibrary::EffectContextSetOrigin(FGameplayEffectContextHandle EffectContext,FVector Origin)
```

[Разбор связанной реализации](symbols-0614.md#sym-613503)

Комментарий исходника

```
Sets the location the effect originated from
```

<a id="sym-616290"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetInstigatorActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 339 · prototype

```
UE_API AActor * UAbilitySystemBlueprintLibrary::EffectContextGetInstigatorActor(FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0614.md#sym-613498)

Комментарий исходника

```
Gets the instigating actor (that holds the ability system component) of the EffectContext
```

<a id="sym-616291"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetOriginalInstigatorActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 343 · prototype

```
UE_API AActor * UAbilitySystemBlueprintLibrary::EffectContextGetOriginalInstigatorActor(FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0614.md#sym-613499)

Комментарий исходника

```
Gets the original instigator actor that started the chain of events to cause this effect
```

<a id="sym-616292"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetEffectCauser

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 347 · prototype

```
UE_API AActor * UAbilitySystemBlueprintLibrary::EffectContextGetEffectCauser(FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0614.md#sym-613500)

Комментарий исходника

```
Gets the physical actor that caused the effect, possibly a projectile or weapon
```

<a id="sym-616293"></a>

## UAbilitySystemBlueprintLibrary::EffectContextGetSourceObject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 351 · prototype

```
UE_API UObject * UAbilitySystemBlueprintLibrary::EffectContextGetSourceObject(FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0614.md#sym-613501)

Комментарий исходника

```
Gets the source object of the effect.
```

<a id="sym-616294"></a>

## UAbilitySystemBlueprintLibrary::IsInstigatorLocallyControlled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 359 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::IsInstigatorLocallyControlled(FGameplayCueParameters Parameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613504)

Комментарий исходника

```
Returns true if the ability system component that spawned this cue is locally controlled
```

<a id="sym-616295"></a>

## UAbilitySystemBlueprintLibrary::IsInstigatorLocallyControlledPlayer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 363 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::IsInstigatorLocallyControlledPlayer(FGameplayCueParameters Parameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613505)

Комментарий исходника

```
Returns true if the ability system component that spawned this cue is locally controlled and a player
```

<a id="sym-616296"></a>

## UAbilitySystemBlueprintLibrary::GetActorCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 367 · prototype

```
UE_API int32 UAbilitySystemBlueprintLibrary::GetActorCount(FGameplayCueParameters Parameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613506)

Комментарий исходника

```
Returns number of actors stored in the Effect Context used by this cue
```

<a id="sym-616297"></a>

## UAbilitySystemBlueprintLibrary::GetActorByIndex

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 371 · prototype

```
UE_API AActor * UAbilitySystemBlueprintLibrary::GetActorByIndex(FGameplayCueParameters Parameters,int32 Index)
```

[Разбор связанной реализации](symbols-0614.md#sym-613507)

Комментарий исходника

```
Returns actor stored in the Effect Context used by this cue
```

<a id="sym-616298"></a>

## UAbilitySystemBlueprintLibrary::GetHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 375 · prototype

```
UE_API FHitResult UAbilitySystemBlueprintLibrary::GetHitResult(FGameplayCueParameters Parameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613508)

Комментарий исходника

```
Returns a hit result stored in the effect context if valid
```

<a id="sym-616299"></a>

## UAbilitySystemBlueprintLibrary::HasHitResult

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 379 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::HasHitResult(FGameplayCueParameters Parameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613509)

Комментарий исходника

```
Checks if the effect context has a hit reslt stored inside
```

<a id="sym-616300"></a>

## UAbilitySystemBlueprintLibrary::ForwardGameplayCueToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 383 · prototype

```
UE_API void UAbilitySystemBlueprintLibrary::ForwardGameplayCueToTarget(TScriptInterface<IGameplayCueInterface> TargetCueInterface,EGameplayCueEvent::Type EventType,FGameplayCueParameters Parameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613510)

Комментарий исходника

```
Forwards the gameplay cue to another gameplay cue interface object
```

<a id="sym-616301"></a>

## UAbilitySystemBlueprintLibrary::GetInstigatorActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 387 · prototype

```
UE_API AActor * UAbilitySystemBlueprintLibrary::GetInstigatorActor(FGameplayCueParameters Parameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613511)

Комментарий исходника

```
Gets the instigating actor (that holds the ability system component) of the GameplayCue
```

<a id="sym-616302"></a>

## UAbilitySystemBlueprintLibrary::GetInstigatorTransform

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 391 · prototype

```
UE_API FTransform UAbilitySystemBlueprintLibrary::GetInstigatorTransform(FGameplayCueParameters Parameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613512)

Комментарий исходника

```
Gets instigating world location
```

<a id="sym-616303"></a>

## UAbilitySystemBlueprintLibrary::GetOrigin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 395 · prototype

```
UE_API FVector UAbilitySystemBlueprintLibrary::GetOrigin(FGameplayCueParameters Parameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613513)

Комментарий исходника

```
Gets instigating world location
```

<a id="sym-616304"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayCueEndLocationAndNormal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 399 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::GetGameplayCueEndLocationAndNormal(AActor * TargetActor,FGameplayCueParameters Parameters,FVector & Location,FVector & Normal)
```

[Разбор связанной реализации](symbols-0614.md#sym-613514)

Комментарий исходника

```
Gets the best end location and normal for this gameplay cue. If there is hit result data, it will return this. Otherwise it will return the target actor's location/rotation. If none of this is available, it will return false.
```

<a id="sym-616305"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayCueDirection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 403 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::GetGameplayCueDirection(AActor * TargetActor,FGameplayCueParameters Parameters,FVector & Direction)
```

[Разбор связанной реализации](symbols-0614.md#sym-613515)

Комментарий исходника

```
Gets the best normalized effect direction for this gameplay cue. This is useful for effects that require the direction of an enemy attack. Returns true if a valid direction could be calculated.
```

<a id="sym-616306"></a>

## UAbilitySystemBlueprintLibrary::DoesGameplayCueMeetTagRequirements

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 407 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::DoesGameplayCueMeetTagRequirements(FGameplayCueParameters Parameters,const FGameplayTagRequirements & SourceTagReqs,const FGameplayTagRequirements & TargetTagReqs)
```

[Разбор связанной реализации](symbols-0614.md#sym-613516)

Комментарий исходника

```
Returns true if the aggregated source and target tags from the effect spec meets the tag requirements
```

<a id="sym-616307"></a>

## UAbilitySystemBlueprintLibrary::MakeGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 411 · prototype

```
UE_API FGameplayCueParameters UAbilitySystemBlueprintLibrary::MakeGameplayCueParameters(float NormalizedMagnitude,float RawMagnitude,FGameplayEffectContextHandle EffectContext,FGameplayTag MatchedTagName,FGameplayTag OriginalTag,FGameplayTagContainer AggregatedSourceTags,FGameplayTagContainer AggregatedTargetTags,FVector Location,FVector Normal,AActor * Instigator,AActor * EffectCauser,UObject * SourceObject,UPhysicalMaterial * PhysicalMaterial,int32 GameplayEffectLevel,int32 AbilityLevel,USceneComponent * TargetAttachComponent,bool bReplicateLocationWhenUsingMinimalRepProxy)
```

[Разбор связанной реализации](symbols-0614.md#sym-613517)

Комментарий исходника

```
Native make, to avoid having to deal with quantized vector types
```

<a id="sym-616308"></a>

## UAbilitySystemBlueprintLibrary::BreakGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 415 · prototype

```
UE_API void UAbilitySystemBlueprintLibrary::BreakGameplayCueParameters(const struct FGameplayCueParameters & Parameters,float & NormalizedMagnitude,float & RawMagnitude,FGameplayEffectContextHandle & EffectContext,FGameplayTag & MatchedTagName,FGameplayTag & OriginalTag,FGameplayTagContainer & AggregatedSourceTags,FGameplayTagContainer & AggregatedTargetTags,FVector & Location,FVector & Normal,AActor * & Instigator,AActor * & EffectCauser,UObject * & SourceObject,UPhysicalMaterial * & PhysicalMaterial,int32 & GameplayEffectLevel,int32 & AbilityLevel,USceneComponent * & TargetAttachComponent,bool & bReplicateLocationWhenUsingMinimalRepProxy)
```

[Разбор связанной реализации](symbols-0614.md#sym-613518)

Комментарий исходника

```
Native break, to avoid having to deal with quantized vector types
```

<a id="sym-616309"></a>

## UAbilitySystemBlueprintLibrary::AssignSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 423 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AssignSetByCallerMagnitude(FGameplayEffectSpecHandle SpecHandle,FName DataName,float Magnitude)
```

[Разбор связанной реализации](symbols-0614.md#sym-613519)

Комментарий исходника

```
Sets a raw name Set By Caller magnitude value, the tag version should normally be used
```

<a id="sym-616310"></a>

## UAbilitySystemBlueprintLibrary::AssignTagSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 427 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AssignTagSetByCallerMagnitude(FGameplayEffectSpecHandle SpecHandle,FGameplayTag DataTag,float Magnitude)
```

[Разбор связанной реализации](symbols-0614.md#sym-613520)

Комментарий исходника

```
Sets a gameplay tag Set By Caller magnitude value
```

<a id="sym-616311"></a>

## UAbilitySystemBlueprintLibrary::SetDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 431 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::SetDuration(FGameplayEffectSpecHandle SpecHandle,float Duration)
```

[Разбор связанной реализации](symbols-0614.md#sym-613521)

Комментарий исходника

```
Manually sets the duration on a specific effect
```

<a id="sym-616312"></a>

## UAbilitySystemBlueprintLibrary::AddGrantedTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 435 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddGrantedTag(FGameplayEffectSpecHandle SpecHandle,FGameplayTag NewGameplayTag)
```

[Разбор связанной реализации](symbols-0614.md#sym-613522)

Комментарий исходника

```
This instance of the effect will now grant NewGameplayTag to the object that this effect is applied to
```

<a id="sym-616313"></a>

## UAbilitySystemBlueprintLibrary::AddGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 439 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddGrantedTags(FGameplayEffectSpecHandle SpecHandle,FGameplayTagContainer NewGameplayTags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613523)

Комментарий исходника

```
This instance of the effect will now grant NewGameplayTags to the object that this effect is applied to
```

<a id="sym-616314"></a>

## UAbilitySystemBlueprintLibrary::GetGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 443 · prototype

```
UE_API FGameplayTagContainer UAbilitySystemBlueprintLibrary::GetGrantedTags(FGameplayEffectSpecHandle SpecHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613524)

Комментарий исходника

```
Return all tags granted by this GameplayEffectSpec: both from the GE asset and dynamic granted tags.
```

<a id="sym-616315"></a>

## UAbilitySystemBlueprintLibrary::AddAssetTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 447 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddAssetTag(FGameplayEffectSpecHandle SpecHandle,FGameplayTag NewGameplayTag)
```

[Разбор связанной реализации](symbols-0614.md#sym-613525)

Комментарий исходника

```
Adds NewGameplayTag to this instance of the effect
```

<a id="sym-616316"></a>

## UAbilitySystemBlueprintLibrary::AddAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 451 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddAssetTags(FGameplayEffectSpecHandle SpecHandle,FGameplayTagContainer NewGameplayTags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613526)

Комментарий исходника

```
Adds NewGameplayTags to this instance of the effect
```

<a id="sym-616317"></a>

## UAbilitySystemBlueprintLibrary::GetAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 455 · prototype

```
UE_API FGameplayTagContainer UAbilitySystemBlueprintLibrary::GetAssetTags(FGameplayEffectSpecHandle SpecHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613527)

Комментарий исходника

```
Return all asset tags of this GameplayEffectSpec: both from the GE asset and dynamic asset tags.
```

<a id="sym-616318"></a>

## UAbilitySystemBlueprintLibrary::AddLinkedGameplayEffectSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 460 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddLinkedGameplayEffectSpec(FGameplayEffectSpecHandle SpecHandle,FGameplayEffectSpecHandle LinkedGameplayEffectSpec)
```

[Разбор связанной реализации](symbols-0614.md#sym-613528)

Комментарий исходника

```
Adds LinkedGameplayEffectSpec to SpecHandles. LinkedGameplayEffectSpec will be applied when/if SpecHandle is applied successfully. LinkedGameplayEffectSpec will not be modified here. Returns the ORIGINAL SpecHandle (legacy decision)
```

<a id="sym-616319"></a>

## UAbilitySystemBlueprintLibrary::AddLinkedGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 465 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::AddLinkedGameplayEffect(FGameplayEffectSpecHandle SpecHandle,TSubclassOf<UGameplayEffect> LinkedGameplayEffect)
```

[Разбор связанной реализации](symbols-0614.md#sym-613529)

Комментарий исходника

```
Adds LinkedGameplayEffect to SpecHandles. LinkedGameplayEffectSpec will be applied when/if SpecHandle is applied successfully. This will initialize the LinkedGameplayEffect's Spec for you. Returns to NEW linked spec in case you want to add more to it.
```

<a id="sym-616320"></a>

## UAbilitySystemBlueprintLibrary::SetStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 469 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::SetStackCount(FGameplayEffectSpecHandle SpecHandle,int32 StackCount)
```

[Разбор связанной реализации](symbols-0614.md#sym-613530)

Комментарий исходника

```
Sets the GameplayEffectSpec's StackCount to the specified amount (prior to applying)
```

<a id="sym-616321"></a>

## UAbilitySystemBlueprintLibrary::SetStackCountToMax

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 473 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemBlueprintLibrary::SetStackCountToMax(FGameplayEffectSpecHandle SpecHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613531)

Комментарий исходника

```
Sets the GameplayEffectSpec's StackCount to the max stack count defined in the GameplayEffect definition
```

<a id="sym-616322"></a>

## UAbilitySystemBlueprintLibrary::GetEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 477 · prototype

```
UE_API FGameplayEffectContextHandle UAbilitySystemBlueprintLibrary::GetEffectContext(FGameplayEffectSpecHandle SpecHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613532)

Комментарий исходника

```
Gets the GameplayEffectSpec's effect context handle
```

<a id="sym-616323"></a>

## UAbilitySystemBlueprintLibrary::GetAllLinkedGameplayEffectSpecHandles

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 482 · prototype

```
UE_API TArray<FGameplayEffectSpecHandle> UAbilitySystemBlueprintLibrary::GetAllLinkedGameplayEffectSpecHandles(FGameplayEffectSpecHandle SpecHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613533)

Комментарий исходника

```
Returns handles for all Linked GE Specs that SpecHandle may apply. Useful if you want to append additional information to them.
```

<a id="sym-616324"></a>

## UAbilitySystemBlueprintLibrary::AddLooseGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 486 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::AddLooseGameplayTags(AActor * Actor,const FGameplayTagContainer & GameplayTags,bool bShouldReplicate=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613546)

Комментарий исходника

```
Manually adds a set of tags to a given actor, and optionally replicates them.
```

<a id="sym-616325"></a>

## UAbilitySystemBlueprintLibrary::RemoveLooseGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 490 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::RemoveLooseGameplayTags(AActor * Actor,const FGameplayTagContainer & GameplayTags,bool bShouldReplicate=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613547)

Комментарий исходника

```
Manually removes a set of tags from a given actor, with optional replication.
```

<a id="sym-616326"></a>

## UAbilitySystemBlueprintLibrary::AddGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 494 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::AddGameplayTags(AActor * Actor,const FGameplayTagContainer & GameplayTags,EGameplayTagReplicationState ReplicationRule=EGameplayTagReplicationState::None)
```

[Разбор связанной реализации](symbols-0614.md#sym-613548)

Комментарий исходника

```
Manually adds a set of tags to a given actor
```

<a id="sym-616327"></a>

## UAbilitySystemBlueprintLibrary::RemoveGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 498 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::RemoveGameplayTags(AActor * Actor,const FGameplayTagContainer & GameplayTags,EGameplayTagReplicationState ReplicationRule=EGameplayTagReplicationState::None)
```

[Разбор связанной реализации](symbols-0614.md#sym-613549)

Комментарий исходника

```
Manually removes a set of tags from a given actor
```

<a id="sym-616328"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayEffectFromSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 502 · prototype

```
UE_API const UGameplayEffect * UAbilitySystemBlueprintLibrary::GetGameplayEffectFromSpecHandle(FGameplayEffectSpecHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613550)

Комментарий исходника

```
Get the GameplayEffect definition from a GameplayEffectSpecHandle.
```

<a id="sym-616329"></a>

## UAbilitySystemBlueprintLibrary::IsDurationGameplayEffectSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 506 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::IsDurationGameplayEffectSpecHandle(FGameplayEffectSpecHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613551)

Комментарий исходника

```
Returns whether the GameplayEffectSpecHandle represents a non-instant GameplayEffect.
```

<a id="sym-616330"></a>

## UAbilitySystemBlueprintLibrary::GetDurationPolicyFromGameplayEffectSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 510 · prototype

```
UE_API EGameplayEffectDurationType UAbilitySystemBlueprintLibrary::GetDurationPolicyFromGameplayEffectSpecHandle(FGameplayEffectSpecHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613552)

Комментарий исходника

```
Returns the Duration Policy of a GameplayEffectSpec.
```

<a id="sym-616331"></a>

## UAbilitySystemBlueprintLibrary::GetModifiedAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 518 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::GetModifiedAttributeMagnitude(FGameplayEffectSpecHandle SpecHandle,FGameplayAttribute Attribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613544)

Комментарий исходника

```
Gets the magnitude of change for an attribute on an APPLIED GameplayEffectSpec.
```

<a id="sym-616332"></a>

## UAbilitySystemBlueprintLibrary::GetModifiedAttributeMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 521 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::GetModifiedAttributeMagnitude(const FGameplayEffectSpec & SpecHandle,FGameplayAttribute Attribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613543)

Комментарий исходника

```
Helper function that may be useful to call from native as well
```

<a id="sym-616333"></a>

## UAbilitySystemBlueprintLibrary::IsActiveGameplayEffectHandleValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 529 · prototype

```
bool UAbilitySystemBlueprintLibrary::IsActiveGameplayEffectHandleValid(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613534)

Комментарий исходника

```
Returns whether the active gameplay effect handle has a valid handle value, regardless of whether the effect expired.
```

<a id="sym-616334"></a>

## UAbilitySystemBlueprintLibrary::IsActiveGameplayEffectHandleActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 533 · prototype

```
bool UAbilitySystemBlueprintLibrary::IsActiveGameplayEffectHandleActive(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613535)

Комментарий исходника

```
Returns whether the active gameplay effect handle represents a gameplay effect that is valid and still active.
```

<a id="sym-616335"></a>

## UAbilitySystemBlueprintLibrary::GetAbilitySystemComponentFromActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 537 · prototype

```
class:UAbilitySystemComponent * UAbilitySystemBlueprintLibrary::GetAbilitySystemComponentFromActiveGameplayEffectHandle(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613536)

Комментарий исходника

```
Returns AbilitySystemComponent from an ActiveGameplayEffectHandle.
```

<a id="sym-616336"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 541 · prototype

```
UE_API int32 UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStackCount(FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613537)

Комментарий исходника

```
Returns current stack count of an active Gameplay Effect. Will return 0 if the GameplayEffect is no longer valid.
```

<a id="sym-616337"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStackLimitCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 545 · prototype

```
UE_API int32 UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStackLimitCount(FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613538)

Комментарий исходника

```
Returns stack limit count of an active Gameplay Effect. Will return 0 if the GameplayEffect is no longer valid.
```

<a id="sym-616338"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStartTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 549 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectStartTime(FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613539)

Комментарий исходника

```
Returns the start time (time which the GE was added) for a given GameplayEffect
```

<a id="sym-616339"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectExpectedEndTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 553 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectExpectedEndTime(FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613540)

Комментарий исходника

```
Returns the expected end time (when we think the GE will expire) for a given GameplayEffect (note someone could remove or change it before that happens!)
```

<a id="sym-616340"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectTotalDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 557 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectTotalDuration(FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613541)

Комментарий исходника

```
Returns the total duration for a given GameplayEffect
```

<a id="sym-616341"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectRemainingDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 561 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectRemainingDuration(UObject * WorldContextObject,FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613542)

Комментарий исходника

```
Returns the total duration for a given GameplayEffect, basically ExpectedEndTime - Current Time
```

<a id="sym-616342"></a>

## UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 565 · prototype

```
UE_API FString UAbilitySystemBlueprintLibrary::GetActiveGameplayEffectDebugString(FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613545)

Комментарий исходника

```
Returns a debug string for display
```

<a id="sym-616343"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayEffectUIData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 569 · prototype

```
UE_API const UGameplayEffectUIData * UAbilitySystemBlueprintLibrary::GetGameplayEffectUIData(TSubclassOf<UGameplayEffect> EffectClass,TSubclassOf<UGameplayEffectUIData> DataType)
```

[Разбор связанной реализации](symbols-0614.md#sym-613553)

Комментарий исходника

```
Returns the UI data for a gameplay effect class (if any)
```

<a id="sym-616344"></a>

## UAbilitySystemBlueprintLibrary::EqualEqual_ActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 573 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::EqualEqual_ActiveGameplayEffectHandle(const FActiveGameplayEffectHandle & A,const FActiveGameplayEffectHandle & B)
```

[Разбор связанной реализации](symbols-0614.md#sym-613554)

Комментарий исходника

```
Equality operator for two Active Gameplay Effect Handles
```

<a id="sym-616345"></a>

## UAbilitySystemBlueprintLibrary::NotEqual_ActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 577 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::NotEqual_ActiveGameplayEffectHandle(const FActiveGameplayEffectHandle & A,const FActiveGameplayEffectHandle & B)
```

[Разбор связанной реализации](symbols-0614.md#sym-613555)

Комментарий исходника

```
Inequality operator for two Active Gameplay Effect Handles
```

<a id="sym-616346"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayEffectFromActiveEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 585 · prototype

```
UE_API const UGameplayEffect * UAbilitySystemBlueprintLibrary::GetGameplayEffectFromActiveEffectHandle(const FActiveGameplayEffectHandle & ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613556)

Комментарий исходника

```
Returns the Gameplay Effect CDO from an active handle.
This reference should be considered read only,
but you can use it to read additional Gameplay Effect info, such as icon, description, etc.
```

<a id="sym-616347"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayEffectAssetTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 593 · prototype

```
UE_API const FGameplayTagContainer & UAbilitySystemBlueprintLibrary::GetGameplayEffectAssetTags(TSubclassOf<UGameplayEffect> EffectClass)
```

[Разбор связанной реализации](symbols-0614.md#sym-613557)

Комментарий исходника

```
Returns all tags that the Gameplay Effect *has* (that denote the GE Asset itself) and *does not* grant to any Actor.
```

<a id="sym-616348"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayEffectGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 597 · prototype

```
UE_API const FGameplayTagContainer & UAbilitySystemBlueprintLibrary::GetGameplayEffectGrantedTags(TSubclassOf<UGameplayEffect> EffectClass)
```

[Разбор связанной реализации](symbols-0614.md#sym-613558)

Комментарий исходника

```
Returns all tags that the Gameplay Effect grants to the target Actor
```

<a id="sym-616349"></a>

## UAbilitySystemBlueprintLibrary::GetGameplayAbilityFromSpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 613 · prototype

```
UE_API const UGameplayAbility * UAbilitySystemBlueprintLibrary::GetGameplayAbilityFromSpecHandle(UAbilitySystemComponent * AbilitySystem,const FGameplayAbilitySpecHandle & AbilitySpecHandle,bool & bIsInstance)
```

[Разбор связанной реализации](symbols-0614.md#sym-613559)

Комментарий исходника

```
Provides the Gameplay Ability object associated with an Ability Spec Handle
This can be either an instanced ability, or in the case of shared abilities, the Class Default Object

@param AbilitySpec The Gameplay Ability Spec you want to get the object from
@param bIsInstance Set to true if this is an instanced ability instead of a shared CDO

@return Pointer to the Gameplay Ability object
```

<a id="sym-616350"></a>

## UAbilitySystemBlueprintLibrary::IsGameplayAbilityActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 617 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::IsGameplayAbilityActive(const UGameplayAbility * GameplayAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613560)

Комментарий исходника

```
Returns true if the passed-in Gameplay Ability instance is active (activated and not yet ended).
```

<a id="sym-616351"></a>

## UAbilitySystemBlueprintLibrary::HasAnyAbilitiesByPredicate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 625 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::HasAnyAbilitiesByPredicate(const UAbilitySystemComponent * AbilitySystemComponent,const TFunctionRef<bool (const UGameplayAbility & AbilityRef)> Predicate,bool bOnlyRunPredicateOnAbilityCDOs=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613561)

Комментарий исходника

```
Returns true if the ASC has any abilities that meet a given predicate.
@param AbilitySystemComponent         The ability system component we are checking abilities on.
@param Predicate                      The predicate to run on each ability
@param bOnlyRunPredicateOnAbilityCDOs If true, we will only run the predicate on the ability specs' Ability CDO instead of on its instance(s).
@return                               Returns true if any abilities passed the predicate.
```

<a id="sym-616352"></a>

## UAbilitySystemBlueprintLibrary::HasAnyAbilitiesWithAssetTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 632 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::HasAnyAbilitiesWithAssetTag(const UAbilitySystemComponent * AbilitySystemComponent,FGameplayTag AssetTag)
```

[Разбор связанной реализации](symbols-0614.md#sym-613562)

Комментарий исходника

```
Returns true if the ASC has any abilities that have a specific asset tag.
```

<a id="sym-616353"></a>

## UAbilitySystemBlueprintLibrary::EqualEqual_GameplayAbilitySpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 636 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::EqualEqual_GameplayAbilitySpecHandle(const FGameplayAbilitySpecHandle & A,const FGameplayAbilitySpecHandle & B)
```

[Разбор связанной реализации](symbols-0614.md#sym-613564)

Комментарий исходника

```
Equality operator for two Gameplay Ability Spec Handles
```

<a id="sym-616354"></a>

## UAbilitySystemBlueprintLibrary::NotEqual_GameplayAbilitySpecHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 640 · prototype

```
UE_API bool UAbilitySystemBlueprintLibrary::NotEqual_GameplayAbilitySpecHandle(const FGameplayAbilitySpecHandle & A,const FGameplayAbilitySpecHandle & B)
```

[Разбор связанной реализации](symbols-0614.md#sym-613565)

Комментарий исходника

```
Inequality operator for two Gameplay Ability Spec Handles
```

<a id="sym-616355"></a>

## UAbilitySystemBlueprintLibrary::Conv_ScalableFloatToFloat

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 650 · prototype

```
UE_API float UAbilitySystemBlueprintLibrary::Conv_ScalableFloatToFloat(const FScalableFloat & Input,float Level=0.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613566)

Комментарий исходника

```
Converts the given Scalable float to the value at the given level.

@param Input	The scalable float to get the value from 
@param Level The Level of which to get the value at
@return The single-precision float value at the given level from the scalable float
```

<a id="sym-616356"></a>

## UAbilitySystemBlueprintLibrary::Conv_ScalableFloatToDouble

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemBlueprintLibrary.h, строка 660 · prototype

```
UE_API double UAbilitySystemBlueprintLibrary::Conv_ScalableFloatToDouble(const FScalableFloat & Input,float Level=0.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613567)

Комментарий исходника

```
Converts the given Scalable float to the value at the given level.

@param Input	The scalable float to get the value from 
@param Level The Level of which to get the value at
@return The double-precision float value at the given level from the scalable float
```

<a id="sym-616357"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 62 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FTargetingRejectedConfirmation,int32)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FTargetingRejectedConfirmation,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-616358"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 65 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FAbilityFailedDelegate,const UGameplayAbility *,const FGameplayTagContainer &)
```

Явное объявление · строки 65–65

```
Объявляет многоадресный делегат. Аргументы объявления — (FAbilityFailedDelegate,const UGameplayAbility *,const FGameplayTagContainer &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-616359"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 68 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FAbilityEnded,UGameplayAbility *)
```

Явное объявление · строки 68–68

```
Объявляет многоадресный делегат. Аргументы объявления — (FAbilityEnded,UGameplayAbility *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-616360"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 71 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FAbilitySpecDirtied,const FGameplayAbilitySpec &)
```

Явное объявление · строки 71–71

```
Объявляет многоадресный делегат. Аргументы объявления — (FAbilitySpecDirtied,const FGameplayAbilitySpec &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-616361"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 74 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FImmunityBlockGE,const FGameplayEffectSpec &,const FActiveGameplayEffect *)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FImmunityBlockGE,const FGameplayEffectSpec &,const FActiveGameplayEffect *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-616362"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 77 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FGameplayEffectApplicationQuery,const FActiveGameplayEffectsContainer &,const FGameplayEffectSpec &)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FGameplayEffectApplicationQuery,const FActiveGameplayEffectsContainer &,const FGameplayEffectSpec &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-616363"></a>

## UAbilitySystemComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 114 · prototype

```
UAbilitySystemComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FAbilityAbilityKey,int32,InputID)
```

Явное объявление · строки 114–114

```
Объявляет многоадресный делегат. Аргументы объявления — (FAbilityAbilityKey,int32,InputID). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-616364"></a>

## UAbilitySystemComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 117 · prototype

```
UAbilitySystemComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FAbilityConfirmOrCancel)
```

Явное объявление · строки 117–117

```
Объявляет многоадресный делегат. Аргументы объявления — (FAbilityConfirmOrCancel). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616365"></a>

## UAbilitySystemComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 120 · prototype

```
UAbilitySystemComponent::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnGameplayEffectAppliedDelegate,UAbilitySystemComponent *,const FGameplayEffectSpec &,FActiveGameplayEffectHandle)
```

Явное объявление · строки 120–120

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameplayEffectAppliedDelegate,UAbilitySystemComponent *,const FGameplayEffectSpec &,FActiveGameplayEffectHandle). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-616366"></a>

## UAbilitySystemComponent::GetSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 128 · function

```
const T * UAbilitySystemComponent::GetSet() const
```

AST · строки 128–131

```
130 Возвращает (T*)GetAttributeSubobject(T::StaticClass())
```

<a id="sym-616367"></a>

## UAbilitySystemComponent::GetSetChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 135 · function

```
const T * UAbilitySystemComponent::GetSetChecked() const
```

AST · строки 135–138

```
137 Возвращает (T*)GetAttributeSubobjectChecked(T::StaticClass())
```

<a id="sym-616368"></a>

## UAbilitySystemComponent::GetSetOnActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 142 · function

```
const T * UAbilitySystemComponent::GetSetOnActor(AActor * InActor)
```

AST · строки 142–150

```
144 Если (UAbilitySystemComponent* ASC = UAbilitySystemBlueprintLibrary::GetAbilitySystemComponent(InActor))
146   Возвращает ASC->GetSet<T>()
149 Возвращает nullptr
```

<a id="sym-616369"></a>

## UAbilitySystemComponent::AddSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 154 · function

```
const T * UAbilitySystemComponent::AddSet()
```

AST · строки 154–157

```
156 Возвращает (T*)GetOrCreateAttributeSubobject(T::StaticClass())
```

<a id="sym-616370"></a>

## UAbilitySystemComponent::AddAttributeSetSubobject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 164 · function

```
const T * UAbilitySystemComponent::AddAttributeSetSubobject(T * Subobject)
```

AST · строки 164–168

```
166 Вызывает AddSpawnedAttribute(Subobject)
167 Возвращает Subobject
```

<a id="sym-616371"></a>

## UAbilitySystemComponent::HasAttributeSetForAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 177 · prototype

```
UE_API bool UAbilitySystemComponent::HasAttributeSetForAttribute(FGameplayAttribute Attribute) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613606)

Комментарий исходника

```
Does this ability system component have this attribute?

@param Attribute	Handle of the gameplay effect to retrieve target tags from

@return true if Attribute is valid and this ability system component contains an attribute set that contains Attribute. Returns false otherwise.
```

<a id="sym-616372"></a>

## UAbilitySystemComponent::InitStats

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 180 · prototype

```
UE_API const UAttributeSet * UAbilitySystemComponent::InitStats(TSubclassOf<class UAttributeSet> Attributes,const UDataTable * DataTable)
```

[Разбор связанной реализации](symbols-0614.md#sym-613601)

Комментарий исходника

```
Initializes starting attributes from a data table. Not well supported, a gameplay effect with curve table references may be a better solution
```

<a id="sym-616373"></a>

## UAbilitySystemComponent::K2_InitStats

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 183 · prototype

```
UE_API void UAbilitySystemComponent::K2_InitStats(TSubclassOf<class UAttributeSet> Attributes,const UDataTable * DataTable)
```

[Разбор связанной реализации](symbols-0614.md#sym-613602)

<a id="sym-616374"></a>

## UAbilitySystemComponent::GetAllAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 187 · prototype

```
UE_API void UAbilitySystemComponent::GetAllAttributes(TArray<FGameplayAttribute> & OutAttributes)
```

[Разбор связанной реализации](symbols-0614.md#sym-613607)

Комментарий исходника

```
Returns a list of all attributes for this abilty system component
```

<a id="sym-616375"></a>

## UAbilitySystemComponent::GetAttributeSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 196 · prototype

```
UE_API const UAttributeSet * UAbilitySystemComponent::GetAttributeSet(TSubclassOf<UAttributeSet> AttributeSetClass) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613608)

Комментарий исходника

```
Returns a reference to the Attribute Set instance, if one exists in this component

@param AttributeSetClass The type of attribute set to look for
@param bFound Set to true if an instance of the Attribute Set exists
```

<a id="sym-616376"></a>

## UAbilitySystemComponent::GetGameplayAttributeValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 206 · prototype

```
UE_API float UAbilitySystemComponent::GetGameplayAttributeValue(FGameplayAttribute Attribute,bool & bFound) const
```

Комментарий исходника

```
Returns the current value of the given gameplay attribute, or zero if the attribute is not found.
NOTE: This doesn't take predicted gameplay effect modifiers into consideration, so the value may not be accurate on clients at all times.

@param Attribute The gameplay attribute to query
@param bFound Set to true if the attribute exists in this component
```

<a id="sym-616377"></a>

## UAbilitySystemComponent::SetSpawnedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 212 · prototype

```
UE_API void UAbilitySystemComponent::SetSpawnedAttributes(const TArray<UAttributeSet * > & NewAttributeSet)
```

[Разбор связанной реализации](symbols-0614.md#sym-613789)

Комментарий исходника

```
Remove all current AttributeSets and register the ones in the passed array. Note that it's better to call Add/Remove directly when possible.
```

<a id="sym-616378"></a>

## UAbilitySystemComponent::GetSpawnedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 215 · prototype

```
UE_API const TArray<UAttributeSet * > & UAbilitySystemComponent::GetSpawnedAttributes() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613795)

Комментарий исходника

```
Access the spawned attributes list when you don't intend to modify the list.
```

<a id="sym-616379"></a>

## UAbilitySystemComponent::AddSpawnedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 218 · prototype

```
UE_API void UAbilitySystemComponent::AddSpawnedAttribute(UAttributeSet * Attribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613790)

Комментарий исходника

```
Add a new attribute set
```

<a id="sym-616380"></a>

## UAbilitySystemComponent::RemoveSpawnedAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 221 · prototype

```
UE_API void UAbilitySystemComponent::RemoveSpawnedAttribute(UAttributeSet * Attribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613791)

Комментарий исходника

```
Remove an existing attribute set
```

<a id="sym-616381"></a>

## UAbilitySystemComponent::RemoveAllSpawnedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 224 · prototype

```
UE_API void UAbilitySystemComponent::RemoveAllSpawnedAttributes()
```

[Разбор связанной реализации](symbols-0614.md#sym-613792)

Комментарий исходника

```
Remove all attribute sets
```

<a id="sym-616382"></a>

## UAbilitySystemComponent::SetNumericAttributeBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 233 · prototype

```
UE_API void UAbilitySystemComponent::SetNumericAttributeBase(const FGameplayAttribute & Attribute,float NewBaseValue)
```

[Разбор связанной реализации](symbols-0614.md#sym-613626)

Комментарий исходника

```
Sets the base value of an attribute. Existing active modifiers are NOT cleared and will act upon the new base value.
```

<a id="sym-616383"></a>

## UAbilitySystemComponent::GetNumericAttributeBase

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 236 · prototype

```
UE_API float UAbilitySystemComponent::GetNumericAttributeBase(const FGameplayAttribute & Attribute) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613627)

Комментарий исходника

```
Gets the base value of an attribute. That is, the value of the attribute with no stateful modifiers
```

<a id="sym-616384"></a>

## UAbilitySystemComponent::ApplyModToAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 245 · prototype

```
UE_API void UAbilitySystemComponent::ApplyModToAttribute(const FGameplayAttribute & Attribute,TEnumAsByte<EGameplayModOp::Type> ModifierOp,float ModifierMagnitude)
```

[Разбор связанной реализации](symbols-0614.md#sym-613631)

Комментарий исходника

```
Applies an in-place mod to the given attribute. This correctly update the attribute's aggregator, updates the attribute set property,
and invokes the OnDirty callbacks.
This does not invoke Pre/PostGameplayEffectExecute calls on the attribute set. This does no tag checking, application requirements, immunity, etc.
No GameplayEffectSpec is created or is applied!
This should only be used in cases where applying a real GameplayEffectSpec is too slow or not possible.
```

<a id="sym-616385"></a>

## UAbilitySystemComponent::ApplyModToAttributeUnsafe

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 251 · prototype

```
UE_API void UAbilitySystemComponent::ApplyModToAttributeUnsafe(const FGameplayAttribute & Attribute,TEnumAsByte<EGameplayModOp::Type> ModifierOp,float ModifierMagnitude)
```

[Разбор связанной реализации](symbols-0614.md#sym-613632)

Комментарий исходника

```
Applies an inplace mod to the given attribute. Unlike ApplyModToAttribute this function will run on the client or server.
 This may result in problems related to prediction and will not roll back properly.
```

<a id="sym-616386"></a>

## UAbilitySystemComponent::GetNumericAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 254 · prototype

```
UE_API float UAbilitySystemComponent::GetNumericAttribute(const FGameplayAttribute & Attribute) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613629)

Комментарий исходника

```
Returns current (final) value of an attribute
```

<a id="sym-616387"></a>

## UAbilitySystemComponent::GetNumericAttributeChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 255 · prototype

```
UE_API float UAbilitySystemComponent::GetNumericAttributeChecked(const FGameplayAttribute & Attribute) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613630)

<a id="sym-616388"></a>

## UAbilitySystemComponent::GetFilteredAttributeValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 258 · prototype

```
UE_API float UAbilitySystemComponent::GetFilteredAttributeValue(const FGameplayAttribute & Attribute,const FGameplayTagRequirements & SourceTags,const FGameplayTagContainer & TargetTags,const TArray<FActiveGameplayEffectHandle> & HandlesToIgnore=TArray<FActiveGameplayEffectHandle> ())
```

[Разбор связанной реализации](symbols-0614.md#sym-613764)

Комментарий исходника

```
Returns an attribute value, after applying tag filters
```

<a id="sym-616389"></a>

## UAbilitySystemComponent::ForceAvatarReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 265 · prototype

```
UE_API void UAbilitySystemComponent::ForceAvatarReplication()
```

[Разбор связанной реализации](symbols-0614.md#sym-613737)

Комментарий исходника

```
Forces avatar actor to update it's replication. Useful for things like needing to replication for movement / locations reasons.
```

<a id="sym-616390"></a>

## UAbilitySystemComponent::SetReplicationMode

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 268 · prototype

```
UE_API void UAbilitySystemComponent::SetReplicationMode(EGameplayEffectReplicationMode NewReplicationMode)
```

[Разбор связанной реализации](symbols-0614.md#sym-613742)

Комментарий исходника

```
When true, we will not replicate active gameplay effects for this ability system component, so attributes and tags
```

<a id="sym-616391"></a>

## UAbilitySystemComponent::GetReplicationInterface

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 274 · prototype

```
UE_API IAbilitySystemReplicationProxyInterface * UAbilitySystemComponent::GetReplicationInterface()
```

[Разбор связанной реализации](symbols-0614.md#sym-613743)

Комментарий исходника

```
Who to route replication through if ReplicationProxyEnabled (if this returns null, when ReplicationProxyEnabled, we wont replicate)
```

<a id="sym-616392"></a>

## UAbilitySystemComponent::GetPredictionKeyForNewAction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 280 · function

```
FPredictionKey UAbilitySystemComponent::GetPredictionKeyForNewAction() const
```

AST · строки 280–283

```
282 Возвращает ScopedPredictionKey.IsValidForMorePrediction() ? ScopedPredictionKey : FPredictionKey()
```

<a id="sym-616393"></a>

## UAbilitySystemComponent::CanPredict

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 286 · function

```
bool UAbilitySystemComponent::CanPredict() const
```

Возвращает результат ScopedPredictionKey.IsValidForMorePrediction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–289

```
288 Возвращает ScopedPredictionKey.IsValidForMorePrediction()
```

<a id="sym-616394"></a>

## UAbilitySystemComponent::HasAuthorityOrPredictionKey

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 292 · prototype

```
UE_API bool UAbilitySystemComponent::HasAuthorityOrPredictionKey(const FGameplayAbilityActivationInfo * ActivationInfo) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613741)

Комментарий исходника

```
Returns true if this is running on the server or has a valid prediction key
```

<a id="sym-616395"></a>

## UAbilitySystemComponent::IsOwnerActorAuthoritative

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 295 · prototype

```
UE_API bool UAbilitySystemComponent::IsOwnerActorAuthoritative() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613748)

Комментарий исходника

```
Returns true if this component's actor has authority
```

<a id="sym-616396"></a>

## UAbilitySystemComponent::ShouldRecordMontageReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 298 · prototype

```
UE_API bool UAbilitySystemComponent::ShouldRecordMontageReplication() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613749)

Комментарий исходника

```
Returns true if this component should record montage replication info.
```

<a id="sym-616397"></a>

## UAbilitySystemComponent::ReplicateEndOrCancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 301 · prototype

```
UE_API void UAbilitySystemComponent::ReplicateEndOrCancelAbility(FGameplayAbilitySpecHandle Handle,FGameplayAbilityActivationInfo ActivationInfo,UGameplayAbility * Ability,bool bWasCanceled)
```

[Разбор связанной реализации](symbols-0614.md#sym-613887)

Комментарий исходника

```
Replicate that an ability has ended/canceled, to the client or server as appropriate
```

<a id="sym-616398"></a>

## UAbilitySystemComponent::ForceCancelAbilityDueToReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 304 · prototype

```
UE_API void UAbilitySystemComponent::ForceCancelAbilityDueToReplication(UGameplayAbility * Instance)
```

[Разбор связанной реализации](symbols-0614.md#sym-613889)

Комментарий исходника

```
Force cancels the ability and does not replicate this to the other side. This should be called when the ability is cancelled by the other side
```

<a id="sym-616399"></a>

## UAbilitySystemComponent::FPendingAbilityInfo::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 309 · function

```
bool UAbilitySystemComponent::FPendingAbilityInfo::operator ==(const FPendingAbilityInfo & Other) const
```

AST · строки 309–313

```
312 Возвращает PredictionKey == Other.PredictionKey && Handle == Other.Handle
```

<a id="sym-616400"></a>

## UAbilitySystemComponent::FPendingAbilityInfo::FPendingAbilityInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 323 · function

```
UAbilitySystemComponent::FPendingAbilityInfo::FPendingAbilityInfo()
```

AST · строки 323–325

```
324 Инициализирует — : bPartiallyActivated(false)
325 Пустое тело функции.
```

<a id="sym-616401"></a>

## UAbilitySystemComponent::BP_ApplyGameplayEffectSpecToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 337 · prototype

```
UE_API FActiveGameplayEffectHandle UAbilitySystemComponent::BP_ApplyGameplayEffectSpecToTarget(const FGameplayEffectSpecHandle & SpecHandle,UAbilitySystemComponent * Target)
```

[Разбор связанной реализации](symbols-0614.md#sym-613666)

Комментарий исходника

```
Applies a previously created gameplay effect spec to a target
```

<a id="sym-616402"></a>

## UAbilitySystemComponent::ApplyGameplayEffectSpecToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 339 · prototype

```
UE_API FActiveGameplayEffectHandle UAbilitySystemComponent::ApplyGameplayEffectSpecToTarget(const FGameplayEffectSpec & GameplayEffect,UAbilitySystemComponent * Target,FPredictionKey PredictionKey=FPredictionKey ())
```

[Разбор связанной реализации](symbols-0614.md#sym-613664)

<a id="sym-616403"></a>

## UAbilitySystemComponent::BP_ApplyGameplayEffectSpecToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 343 · prototype

```
UE_API FActiveGameplayEffectHandle UAbilitySystemComponent::BP_ApplyGameplayEffectSpecToSelf(const FGameplayEffectSpecHandle & SpecHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613667)

Комментарий исходника

```
Applies a previously created gameplay effect spec to this component
```

<a id="sym-616404"></a>

## UAbilitySystemComponent::ApplyGameplayEffectSpecToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 345 · prototype

```
UE_API FActiveGameplayEffectHandle UAbilitySystemComponent::ApplyGameplayEffectSpecToSelf(const FGameplayEffectSpec & GameplayEffect,FPredictionKey PredictionKey=FPredictionKey ())
```

[Разбор связанной реализации](symbols-0614.md#sym-613665)

<a id="sym-616405"></a>

## UAbilitySystemComponent::GetGameplayEffectDefForHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 348 · prototype

```
UE_API const UGameplayEffect * UAbilitySystemComponent::GetGameplayEffectDefForHandle(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613671)

Комментарий исходника

```
Gets the FActiveGameplayEffect based on the passed in Handle
```

<a id="sym-616406"></a>

## UAbilitySystemComponent::RemoveActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 358 · prototype

```
UE_API bool UAbilitySystemComponent::RemoveActiveGameplayEffect(FActiveGameplayEffectHandle Handle,int32 StacksToRemove=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613672)

Комментарий исходника

```
Removes the specified GameplayEffect by Handle.
@param Handle								The handle of the gameplay effect to remove
@param StacksToRemove						Number of stacks to remove, -1 means remove all

@return Whether the effect was successfully removed.
```

<a id="sym-616407"></a>

## UAbilitySystemComponent::RemoveActiveGameplayEffectBySourceEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 368 · prototype

```
UE_API void UAbilitySystemComponent::RemoveActiveGameplayEffectBySourceEffect(TSubclassOf<UGameplayEffect> GameplayEffect,UAbilitySystemComponent * InstigatorAbilitySystemComponent,int32 StacksToRemove=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613678)

Комментарий исходника

```
Remove active gameplay effects whose backing definition are the specified gameplay effect class

@param GameplayEffect					Class of gameplay effect to remove; Does nothing if left null
@param InstigatorAbilitySystemComponent	If specified, will only remove gameplay effects applied from this instigator ability system component
@param StacksToRemove					Number of stacks to remove, -1 means remove all
```

<a id="sym-616408"></a>

## UAbilitySystemComponent::MakeOutgoingSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 372 · prototype

```
UE_API FGameplayEffectSpecHandle UAbilitySystemComponent::MakeOutgoingSpec(TSubclassOf<UGameplayEffect> GameplayEffectClass,float Level,FGameplayEffectContextHandle Context) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613633)

Комментарий исходника

```
Get an outgoing GameplayEffectSpec that is ready to be applied to other things.
```

<a id="sym-616409"></a>

## UAbilitySystemComponent::MakeEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 376 · prototype

```
UE_API FGameplayEffectContextHandle UAbilitySystemComponent::MakeEffectContext() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613634)

Комментарий исходника

```
Create an EffectContext for the owner of this AbilitySystemComponent
```

<a id="sym-616410"></a>

## UAbilitySystemComponent::GetGameplayEffectCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 388 · prototype

```
UE_API int32 UAbilitySystemComponent::GetGameplayEffectCount(TSubclassOf<UGameplayEffect> SourceGameplayEffect,UAbilitySystemComponent * OptionalInstigatorFilterComponent,bool bEnforceOnGoingCheck=true) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613635)

Комментарий исходника

```
Get the count of the specified source effect on the ability system component. For non-stacking effects, this is the sum of all active instances.
For stacking effects, this is the sum of all valid stack counts. If an instigator is specified, only effects from that instigator are counted.

@param SourceGameplayEffect					Effect to get the count of
@param OptionalInstigatorFilterComponent		If specified, only count effects applied by this ability system component

@return Count of the specified source effect
```

<a id="sym-616411"></a>

## UAbilitySystemComponent::GetGameplayEffectCount_IfLoaded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 400 · prototype

```
UE_API int32 UAbilitySystemComponent::GetGameplayEffectCount_IfLoaded(TSoftClassPtr<UGameplayEffect> SoftSourceGameplayEffect,UAbilitySystemComponent * OptionalInstigatorFilterComponent,bool bEnforceOnGoingCheck=true) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613637)

Комментарий исходника

```
Get the count of the specified source effect on the ability system component. For non-stacking effects, this is the sum of all active instances.
For stacking effects, this is the sum of all valid stack counts. If an instigator is specified, only effects from that instigator are counted.

@param SoftSourceGameplayEffect				Effect to get the count of. If this is not currently loaded, the count is 0
@param OptionalInstigatorFilterComponent		If specified, only count effects applied by this ability system component

@return Count of the specified source effect
```

<a id="sym-616412"></a>

## UAbilitySystemComponent::GetAggregatedStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 403 · prototype

```
UE_API int32 UAbilitySystemComponent::GetAggregatedStackCount(const FGameplayEffectQuery & Query) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613638)

Комментарий исходника

```
Returns the sum of StackCount of all gameplay effects that pass query
```

<a id="sym-616413"></a>

## UAbilitySystemComponent::RemoveActiveGameplayEffect_NoReturn

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 407 · prototype

```
UAbilitySystemComponent::RemoveActiveGameplayEffect_NoReturn(FActiveGameplayEffectHandle Handle,int32 StacksToRemove=-1)
```

Комментарий исходника

```
This only exists so it can be hooked up to a multicast delegate
```

<a id="sym-616414"></a>

## UAbilitySystemComponent::OnPredictiveGameplayCueCatchup

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 410 · prototype

```
UE_API void UAbilitySystemComponent::OnPredictiveGameplayCueCatchup(FGameplayTag Tag)
```

[Разбор связанной реализации](symbols-0614.md#sym-613744)

Комментарий исходника

```
Called for predictively added gameplay cue. Needs to remove tag count and possible invoke OnRemove event if misprediction
```

<a id="sym-616415"></a>

## UAbilitySystemComponent::GetGameplayEffectDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 413 · prototype

```
UE_API float UAbilitySystemComponent::GetGameplayEffectDuration(FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613680)

Комментарий исходника

```
Returns the total duration of a gameplay effect
```

<a id="sym-616416"></a>

## UAbilitySystemComponent::RecomputeGameplayEffectStartTimes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 416 · prototype

```
UE_API void UAbilitySystemComponent::RecomputeGameplayEffectStartTimes(const float WorldTime,const float ServerWorldTime)
```

[Разбор связанной реализации](symbols-0614.md#sym-613681)

Комментарий исходника

```
Called whenever the server time replicates via the game state to keep our cooldown timers in sync with the server
```

<a id="sym-616417"></a>

## UAbilitySystemComponent::GetGameplayEffectStartTimeAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 419 · prototype

```
UE_API void UAbilitySystemComponent::GetGameplayEffectStartTimeAndDuration(FActiveGameplayEffectHandle Handle,float & StartEffectTime,float & Duration) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613682)

Комментарий исходника

```
Return start time and total duration of a gameplay effect
```

<a id="sym-616418"></a>

## UAbilitySystemComponent::UpdateActiveGameplayEffectSetByCallerMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 423 · prototype

```
UE_API void UAbilitySystemComponent::UpdateActiveGameplayEffectSetByCallerMagnitude(FActiveGameplayEffectHandle ActiveHandle,FGameplayTag SetByCallerTag,float NewValue)
```

[Разбор связанной реализации](symbols-0614.md#sym-613683)

Комментарий исходника

```
Dynamically update the set-by-caller magnitude for an active gameplay effect
```

<a id="sym-616419"></a>

## UAbilitySystemComponent::UpdateActiveGameplayEffectSetByCallerMagnitudes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 427 · prototype

```
UE_API void UAbilitySystemComponent::UpdateActiveGameplayEffectSetByCallerMagnitudes(FActiveGameplayEffectHandle ActiveHandle,const TMap<FGameplayTag,float> & NewSetByCallerValues)
```

[Разбор связанной реализации](symbols-0614.md#sym-613684)

Комментарий исходника

```
Dynamically update multiple set-by-caller magnitudes for an active gameplay effect
```

<a id="sym-616420"></a>

## UAbilitySystemComponent::SetActiveGameplayEffectLevel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 431 · prototype

```
UE_API void UAbilitySystemComponent::SetActiveGameplayEffectLevel(FActiveGameplayEffectHandle ActiveHandle,int32 NewLevel)
```

[Разбор связанной реализации](symbols-0614.md#sym-613686)

Комментарий исходника

```
Updates the level of an already applied gameplay effect. The intention is that this is 'seemless' and doesnt behave like removing/reapplying
```

<a id="sym-616421"></a>

## UAbilitySystemComponent::SetActiveGameplayEffectLevelUsingQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 435 · prototype

```
UE_API void UAbilitySystemComponent::SetActiveGameplayEffectLevelUsingQuery(FGameplayEffectQuery Query,int32 NewLevel)
```

[Разбор связанной реализации](symbols-0614.md#sym-613687)

Комментарий исходника

```
Updates the level of an already applied gameplay effect. The intention is that this is 'seemless' and doesnt behave like removing/reapplying
```

<a id="sym-616422"></a>

## UAbilitySystemComponent::SetActiveGameplayEffectInhibit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 442 · prototype

```
UE_API FActiveGameplayEffectHandle UAbilitySystemComponent::SetActiveGameplayEffectInhibit(FActiveGameplayEffectHandle && ActiveGEHandle,bool bInhibit,bool bInvokePredictedEffects)
```

[Разбор связанной реализации](symbols-0614.md#sym-613618)

Комментарий исходника

```
(Un-)Inhibit an Active Gameplay Effect so it may be disabled (and perform some disabling actions, such as removing tags).
An inhibited Active Gameplay Effect will lay dormant for re-enabling on some condition (usually tags).  When it's uninhibited, it will reapply some of its functionality.
NOTE:  The passed-in ActiveGEHandle is no longer valid.  Use the returned FActiveGameplayEffectHandle to determine if the Active GE Handle is still active.
```

<a id="sym-616423"></a>

## UAbilitySystemComponent::GetGameplayEffectMagnitude

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 449 · prototype

```
UE_API float UAbilitySystemComponent::GetGameplayEffectMagnitude(FActiveGameplayEffectHandle Handle,FGameplayAttribute Attribute) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613685)

Комментарий исходника

```
Raw accessor to ask the magnitude of a gameplay effect, not necessarily always correct. How should outside code (UI, etc) ask things like 'how much is this gameplay effect modifying my damage by'
(most likely we want to catch this on the backend - when damage is applied we can get a full dump/history of how the number got to where it is. But still we may need polling methods like below (how much would my damage be)
```

<a id="sym-616424"></a>

## UAbilitySystemComponent::GetCurrentStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 452 · prototype

```
UE_API int32 UAbilitySystemComponent::GetCurrentStackCount(FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613688)

Комментарий исходника

```
Returns current stack count of an already applied GE
```

<a id="sym-616425"></a>

## UAbilitySystemComponent::GetCurrentStackCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 455 · prototype

```
UE_API int32 UAbilitySystemComponent::GetCurrentStackCount(FGameplayAbilitySpecHandle Handle) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613689)

Комментарий исходника

```
Returns current stack count of an already applied GE, but given the ability spec handle that was granted by the GE
```

<a id="sym-616426"></a>

## UAbilitySystemComponent::GetActiveGEDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 458 · prototype

```
UE_API FString UAbilitySystemComponent::GetActiveGEDebugString(FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613690)

Комментарий исходника

```
Returns debug string describing active gameplay effect
```

<a id="sym-616427"></a>

## UAbilitySystemComponent::FindActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 461 · prototype

```
UE_API FActiveGameplayEffectHandle UAbilitySystemComponent::FindActiveGameplayEffectHandle(FGameplayAbilitySpecHandle Handle) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613691)

Комментарий исходника

```
Gets the GE Handle of the GE that granted the passed in Ability
```

<a id="sym-616428"></a>

## UAbilitySystemComponent::GetActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 464 · prototype

```
UE_API const FActiveGameplayEffect * UAbilitySystemComponent::GetActiveGameplayEffect(const FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613619)

Комментарий исходника

```
Returns const pointer to the actual active gameplay effect structure
```

<a id="sym-616429"></a>

## UAbilitySystemComponent::GetActiveGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 467 · prototype

```
UE_API const FActiveGameplayEffectsContainer & UAbilitySystemComponent::GetActiveGameplayEffects() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613620)

Комментарий исходника

```
Returns all active gameplay effects on this ASC
```

<a id="sym-616430"></a>

## UAbilitySystemComponent::GetGameplayEffectCDO

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 470 · prototype

```
UE_API const UGameplayEffect * UAbilitySystemComponent::GetGameplayEffectCDO(const FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613621)

Комментарий исходника

```
Returns a const pointer to the gameplay effect CDO associated with an active handle.
```

<a id="sym-616431"></a>

## UAbilitySystemComponent::GetGameplayEffectSourceTagsFromHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 479 · prototype

```
UE_API const FGameplayTagContainer * UAbilitySystemComponent::GetGameplayEffectSourceTagsFromHandle(FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613622)

Комментарий исходника

```
Get the source tags from the gameplay spec represented by the specified handle, if possible

@param Handle	Handle of the gameplay effect to retrieve source tags from

@return Source tags from the gameplay spec represented by the handle, if possible
```

<a id="sym-616432"></a>

## UAbilitySystemComponent::GetGameplayEffectTargetTagsFromHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 488 · prototype

```
UE_API const FGameplayTagContainer * UAbilitySystemComponent::GetGameplayEffectTargetTagsFromHandle(FActiveGameplayEffectHandle Handle) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613623)

Комментарий исходника

```
Get the target tags from the gameplay spec represented by the specified handle, if possible

@param Handle	Handle of the gameplay effect to retrieve target tags from

@return Target tags from the gameplay spec represented by the handle, if possible
```

<a id="sym-616433"></a>

## UAbilitySystemComponent::CaptureAttributeForGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 495 · prototype

```
UE_API void UAbilitySystemComponent::CaptureAttributeForGameplayEffect(OUT FGameplayEffectAttributeCaptureSpec & OutCaptureSpec)
```

[Разбор связанной реализации](symbols-0614.md#sym-613624)

Комментарий исходника

```
Populate the specified capture spec with the data necessary to capture an attribute from the component

@param OutCaptureSpec	[OUT] Capture spec to populate with captured data
```

<a id="sym-616434"></a>

## UAbilitySystemComponent::OnAttributeAggregatorDirty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 503 · prototype

```
UE_API void UAbilitySystemComponent::OnAttributeAggregatorDirty(FAggregator * Aggregator,FGameplayAttribute Attribute,bool FromRecursiveCall=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613750)

Комментарий исходника

```
Called when a specific attribute aggregator value changes, gameplay effects refresh their values when this happens
```

<a id="sym-616435"></a>

## UAbilitySystemComponent::OnMagnitudeDependencyChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 506 · prototype

```
UE_API void UAbilitySystemComponent::OnMagnitudeDependencyChange(FActiveGameplayEffectHandle Handle,const FAggregator * ChangedAggregator)
```

[Разбор связанной реализации](symbols-0614.md#sym-613751)

Комментарий исходника

```
Called when attribute magnitudes change, to forward information to dependent gameplay effects
```

<a id="sym-616436"></a>

## UAbilitySystemComponent::OnGameplayEffectAppliedToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 509 · prototype

```
UE_API void UAbilitySystemComponent::OnGameplayEffectAppliedToTarget(UAbilitySystemComponent * Target,const FGameplayEffectSpec & SpecApplied,FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613753)

Комментарий исходника

```
This ASC has successfully applied a GE to something (potentially itself)
```

<a id="sym-616437"></a>

## UAbilitySystemComponent::OnGameplayEffectAppliedToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 510 · prototype

```
UE_API void UAbilitySystemComponent::OnGameplayEffectAppliedToSelf(UAbilitySystemComponent * Source,const FGameplayEffectSpec & SpecApplied,FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613754)

<a id="sym-616438"></a>

## UAbilitySystemComponent::OnPeriodicGameplayEffectExecuteOnTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 511 · prototype

```
UE_API void UAbilitySystemComponent::OnPeriodicGameplayEffectExecuteOnTarget(UAbilitySystemComponent * Target,const FGameplayEffectSpec & SpecExecuted,FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613755)

<a id="sym-616439"></a>

## UAbilitySystemComponent::OnPeriodicGameplayEffectExecuteOnSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 512 · prototype

```
UE_API void UAbilitySystemComponent::OnPeriodicGameplayEffectExecuteOnSelf(UAbilitySystemComponent * Source,const FGameplayEffectSpec & SpecExecuted,FActiveGameplayEffectHandle ActiveHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613756)

<a id="sym-616440"></a>

## UAbilitySystemComponent::OnGameplayEffectDurationChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 515 · prototype

```
UE_API void UAbilitySystemComponent::OnGameplayEffectDurationChange(struct FActiveGameplayEffect & ActiveEffect)
```

[Разбор связанной реализации](symbols-0614.md#sym-613752)

Комментарий исходника

```
Called when the duration of a gameplay effect has changed
```

<a id="sym-616441"></a>

## UAbilitySystemComponent::RegisterGameplayAttributeEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 536 · prototype

```
UE_API FOnGameplayAttributeChange & UAbilitySystemComponent::RegisterGameplayAttributeEvent(FGameplayAttribute Attribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613656)

Комментарий исходника

```
Register for when an attribute value changes, should be replaced by GetGameplayAttributeValueChangeDelegate
```

<a id="sym-616442"></a>

## UAbilitySystemComponent::GetGameplayAttributeValueChangeDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 539 · prototype

```
UE_API FOnGameplayAttributeValueChange & UAbilitySystemComponent::GetGameplayAttributeValueChangeDelegate(FGameplayAttribute Attribute)
```

[Разбор связанной реализации](symbols-0614.md#sym-613657)

Комментарий исходника

```
Register for when an attribute value changes
```

<a id="sym-616443"></a>

## UAbilitySystemComponent::NotifyAbilityCommit

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 563 · prototype

```
UE_API void UAbilitySystemComponent::NotifyAbilityCommit(UGameplayAbility * Ability)
```

[Разбор связанной реализации](symbols-0614.md#sym-613904)

Комментарий исходника

```
Call notify callbacks above
```

<a id="sym-616444"></a>

## UAbilitySystemComponent::NotifyAbilityActivated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 564 · prototype

```
UE_API void UAbilitySystemComponent::NotifyAbilityActivated(const FGameplayAbilitySpecHandle Handle,UGameplayAbility * Ability)
```

[Разбор связанной реализации](symbols-0614.md#sym-613905)

<a id="sym-616445"></a>

## UAbilitySystemComponent::NotifyAbilityFailed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 565 · prototype

```
UE_API void UAbilitySystemComponent::NotifyAbilityFailed(const FGameplayAbilitySpecHandle Handle,UGameplayAbility * Ability,const FGameplayTagContainer & FailureReason)
```

[Разбор связанной реализации](symbols-0614.md#sym-613906)

<a id="sym-616446"></a>

## UAbilitySystemComponent::OnAnyGameplayEffectRemovedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 568 · prototype

```
UE_API FOnGivenActiveGameplayEffectRemoved & UAbilitySystemComponent::OnAnyGameplayEffectRemovedDelegate()
```

[Разбор связанной реализации](symbols-0614.md#sym-613648)

Комментарий исходника

```
Called when any gameplay effects are removed
```

<a id="sym-616447"></a>

## UAbilitySystemComponent::GetActiveEffectEventSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 571 · prototype

```
UE_API FActiveGameplayEffectEvents * UAbilitySystemComponent::GetActiveEffectEventSet(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613643)

Комментарий исходника

```
Returns delegate structure that allows binding to several gameplay effect changes
```

<a id="sym-616448"></a>

## UAbilitySystemComponent::OnGameplayEffectRemoved_InfoDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 572 · prototype

```
UE_API FOnActiveGameplayEffectRemoved_Info * UAbilitySystemComponent::OnGameplayEffectRemoved_InfoDelegate(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613644)

<a id="sym-616449"></a>

## UAbilitySystemComponent::OnGameplayEffectStackChangeDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 573 · prototype

```
UE_API FOnActiveGameplayEffectStackChange * UAbilitySystemComponent::OnGameplayEffectStackChangeDelegate(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613645)

<a id="sym-616450"></a>

## UAbilitySystemComponent::OnGameplayEffectTimeChangeDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 574 · prototype

```
UE_API FOnActiveGameplayEffectTimeChange * UAbilitySystemComponent::OnGameplayEffectTimeChangeDelegate(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613646)

<a id="sym-616451"></a>

## UAbilitySystemComponent::OnGameplayEffectInhibitionChangedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 575 · prototype

```
UE_API FOnActiveGameplayEffectInhibitionChanged * UAbilitySystemComponent::OnGameplayEffectInhibitionChangedDelegate(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613647)

<a id="sym-616452"></a>

## UAbilitySystemComponent::HasMatchingGameplayTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 581 · function

```
bool UAbilitySystemComponent::HasMatchingGameplayTag(FGameplayTag TagToCheck) const
```

Возвращает результат GameplayTagCountContainer.HasMatchingGameplayTag с аргументами TagToCheck. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает GameplayTagCountContainer.HasMatchingGameplayTag(TagToCheck)
```

<a id="sym-616453"></a>

## UAbilitySystemComponent::HasAllMatchingGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 586 · function

```
bool UAbilitySystemComponent::HasAllMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

Возвращает результат GameplayTagCountContainer.HasAllMatchingGameplayTags с аргументами TagContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает GameplayTagCountContainer.HasAllMatchingGameplayTags(TagContainer)
```

<a id="sym-616454"></a>

## UAbilitySystemComponent::HasAnyMatchingGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 591 · function

```
bool UAbilitySystemComponent::HasAnyMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

Возвращает результат GameplayTagCountContainer.HasAnyMatchingGameplayTags с аргументами TagContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–594

```
593 Возвращает GameplayTagCountContainer.HasAnyMatchingGameplayTags(TagContainer)
```

<a id="sym-616455"></a>

## UAbilitySystemComponent::GetOwnedGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 596 · function

```
void UAbilitySystemComponent::GetOwnedGameplayTags(FGameplayTagContainer & TagContainer) const
```

AST · строки 596–600

```
598 Вызывает TagContainer.Reset()
599 Вызывает TagContainer.AppendTags(GetOwnedGameplayTags())
```

<a id="sym-616456"></a>

## UAbilitySystemComponent::GetOwnedGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 602 · function

```
const FGameplayTagContainer & UAbilitySystemComponent::GetOwnedGameplayTags() const
```

Возвращает результат GameplayTagCountContainer.GetExplicitGameplayTags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 602–605

```
604 Возвращает GameplayTagCountContainer.GetExplicitGameplayTags()
```

<a id="sym-616457"></a>

## UAbilitySystemComponent::MatchesGameplayTagQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 608 · function

```
bool UAbilitySystemComponent::MatchesGameplayTagQuery(const FGameplayTagQuery & TagQuery) const
```

AST · строки 608–611

```
610 Возвращает TagQuery.Matches(GameplayTagCountContainer.GetExplicitGameplayTags())
```

<a id="sym-616458"></a>

## UAbilitySystemComponent::GetTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 614 · function

```
int32 UAbilitySystemComponent::GetTagCount(FGameplayTag TagToCheck) const
```

Возвращает результат GameplayTagCountContainer.GetTagCount с аргументами TagToCheck. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает GameplayTagCountContainer.GetTagCount(TagToCheck)
```

<a id="sym-616459"></a>

## UAbilitySystemComponent::SetTagMapCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 620 · function

```
void UAbilitySystemComponent::SetTagMapCount(const FGameplayTag & Tag,int32 NewCount,EGameplayTagReplicationState TagRepState=EGameplayTagReplicationState::None)
```

AST · строки 620–624

```
622 Объявляет — const int32 CurrentCount = GameplayTagCountContainer.GetExplicitTagCount(Tag);
623 Вызывает UpdateTagMapSingle_Internal(Tag, NewCount - CurrentCount, TagRepState)
```

<a id="sym-616460"></a>

## UAbilitySystemComponent::UpdateTagMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 627 · function

```
void UAbilitySystemComponent::UpdateTagMap(const FGameplayTag & BaseTag,int32 CountDelta,EGameplayTagReplicationState TagRepState)
```

Передаёт управление UpdateTagMapSingle_Internal с аргументами BaseTag, CountDelta, TagRepState. Сам вызов записан как отдельная инструкция.

AST · строки 627–630

```
629 Вызывает UpdateTagMapSingle_Internal(BaseTag, CountDelta, TagRepState)
```

<a id="sym-616461"></a>

## UAbilitySystemComponent::UpdateTagMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 633 · function

```
void UAbilitySystemComponent::UpdateTagMap(const FGameplayTagContainer & Container,int32 CountDelta,EGameplayTagReplicationState TagRepState)
```

AST · строки 633–639

```
635 Если (!Container.IsEmpty())
637   Вызывает UpdateTagMap_Internal(Container, CountDelta, TagRepState)
```

<a id="sym-616462"></a>

## UAbilitySystemComponent::GetBlockedAbilityTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 642 · function

```
void UAbilitySystemComponent::GetBlockedAbilityTags(FGameplayTagContainer & TagContainer) const
```

AST · строки 642–645

```
644 Вызывает TagContainer.AppendTags(GetBlockedAbilityTags())
```

<a id="sym-616463"></a>

## UAbilitySystemComponent::GetBlockedAbilityTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 647 · function

```
const FGameplayTagContainer UAbilitySystemComponent::GetBlockedAbilityTags() const
```

Возвращает результат BlockedAbilityTags.GetExplicitGameplayTags без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–650

```
649 Возвращает BlockedAbilityTags.GetExplicitGameplayTags()
```

<a id="sym-616464"></a>

## UAbilitySystemComponent::AddLooseGameplayTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 656 · function

```
void UAbilitySystemComponent::AddLooseGameplayTag(const FGameplayTag & GameplayTag,int32 Count=1,EGameplayTagReplicationState TagRepState=EGameplayTagReplicationState::None)
```

Передаёт управление UpdateTagMap с аргументами GameplayTag, Count, TagRepState. Сам вызов записан как отдельная инструкция.

AST · строки 656–659

```
658 Вызывает UpdateTagMap(GameplayTag, Count, TagRepState)
```

<a id="sym-616465"></a>

## UAbilitySystemComponent::AddLooseGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 661 · function

```
void UAbilitySystemComponent::AddLooseGameplayTags(const FGameplayTagContainer & GameplayTags,int32 Count=1,EGameplayTagReplicationState TagRepState=EGameplayTagReplicationState::None)
```

Передаёт управление UpdateTagMap с аргументами GameplayTags, Count, TagRepState. Сам вызов записан как отдельная инструкция.

AST · строки 661–664

```
663 Вызывает UpdateTagMap(GameplayTags, Count, TagRepState)
```

<a id="sym-616466"></a>

## UAbilitySystemComponent::RemoveLooseGameplayTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 666 · function

```
void UAbilitySystemComponent::RemoveLooseGameplayTag(const FGameplayTag & GameplayTag,int32 Count=1,EGameplayTagReplicationState TagRepState=EGameplayTagReplicationState::None)
```

Передаёт управление UpdateTagMap с аргументами GameplayTag, -Count, TagRepState. Сам вызов записан как отдельная инструкция.

AST · строки 666–669

```
668 Вызывает UpdateTagMap(GameplayTag, -Count, TagRepState)
```

<a id="sym-616467"></a>

## UAbilitySystemComponent::RemoveLooseGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 671 · function

```
void UAbilitySystemComponent::RemoveLooseGameplayTags(const FGameplayTagContainer & GameplayTags,int32 Count=1,EGameplayTagReplicationState TagRepState=EGameplayTagReplicationState::None)
```

Передаёт управление UpdateTagMap с аргументами GameplayTags, -Count, TagRepState. Сам вызов записан как отдельная инструкция.

AST · строки 671–674

```
673 Вызывает UpdateTagMap(GameplayTags, -Count, TagRepState)
```

<a id="sym-616468"></a>

## UAbilitySystemComponent::SetLooseGameplayTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 676 · function

```
void UAbilitySystemComponent::SetLooseGameplayTagCount(const FGameplayTag & GameplayTag,int32 NewCount,EGameplayTagReplicationState TagRepState=EGameplayTagReplicationState::None)
```

Передаёт управление SetTagMapCount с аргументами GameplayTag, NewCount, TagRepState. Сам вызов записан как отдельная инструкция.

AST · строки 676–679

```
678 Вызывает SetTagMapCount(GameplayTag, NewCount, TagRepState)
```

<a id="sym-616469"></a>

## UAbilitySystemComponent::GetGameplayTagCount

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 689 · prototype

```
UE_API int32 UAbilitySystemComponent::GetGameplayTagCount(FGameplayTag GameplayTag) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613651)

Комментарий исходника

```
Returns the current count of the given gameplay tag.
This includes both loose tags, and tags granted by gameplay effects and abilities.
This function can be called on the client, but it may not display the most current count on the server.

@param GameplayTag The gameplay tag to query
```

<a id="sym-616470"></a>

## UAbilitySystemComponent::AddMinimalReplicationGameplayTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 695 · function

```
void UAbilitySystemComponent::AddMinimalReplicationGameplayTag(const FGameplayTag & GameplayTag)
```

AST · строки 695–699

```
697 Вызывает UpdateTagMap(GameplayTag, 1, EGameplayTagReplicationState::TagOnly)
698 Вызывает GetMinimalReplicationTags_Mutable().AddTag(GameplayTag)
```

<a id="sym-616471"></a>

## UAbilitySystemComponent::AddMinimalReplicationGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 701 · function

```
void UAbilitySystemComponent::AddMinimalReplicationGameplayTags(const FGameplayTagContainer & GameplayTags)
```

AST · строки 701–705

```
703 Вызывает UpdateTagMap(GameplayTags, 1, EGameplayTagReplicationState::TagOnly)
704 Вызывает GetMinimalReplicationTags_Mutable().AddTags(GameplayTags)
```

<a id="sym-616472"></a>

## UAbilitySystemComponent::RemoveMinimalReplicationGameplayTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 707 · function

```
void UAbilitySystemComponent::RemoveMinimalReplicationGameplayTag(const FGameplayTag & GameplayTag)
```

AST · строки 707–711

```
709 Вызывает UpdateTagMap(GameplayTag, -1, EGameplayTagReplicationState::TagOnly)
710 Вызывает GetMinimalReplicationTags_Mutable().RemoveTag(GameplayTag)
```

<a id="sym-616473"></a>

## UAbilitySystemComponent::RemoveMinimalReplicationGameplayTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 713 · function

```
void UAbilitySystemComponent::RemoveMinimalReplicationGameplayTags(const FGameplayTagContainer & GameplayTags)
```

AST · строки 713–717

```
715 Вызывает UpdateTagMap(GameplayTags, -1, EGameplayTagReplicationState::TagOnly)
716 Вызывает GetMinimalReplicationTags_Mutable().RemoveTags(GameplayTags)
```

<a id="sym-616474"></a>

## UAbilitySystemComponent::RegisterGameplayTagEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 720 · prototype

```
UE_API FOnGameplayEffectTagCountChanged & UAbilitySystemComponent::RegisterGameplayTagEvent(FGameplayTag Tag,EGameplayTagEventType::Type EventType=EGameplayTagEventType::NewOrRemoved)
```

[Разбор связанной реализации](symbols-0614.md#sym-613652)

Комментарий исходника

```
Allow events to be registered for specific gameplay tags being added or removed
```

<a id="sym-616475"></a>

## UAbilitySystemComponent::UnregisterGameplayTagEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 723 · prototype

```
UE_API bool UAbilitySystemComponent::UnregisterGameplayTagEvent(FDelegateHandle DelegateHandle,FGameplayTag Tag,EGameplayTagEventType::Type EventType=EGameplayTagEventType::NewOrRemoved)
```

[Разбор связанной реализации](symbols-0614.md#sym-613653)

Комментарий исходника

```
Unregister previously added events
```

<a id="sym-616476"></a>

## UAbilitySystemComponent::RegisterAndCallGameplayTagEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 726 · prototype

```
UE_API FDelegateHandle UAbilitySystemComponent::RegisterAndCallGameplayTagEvent(FGameplayTag Tag,FOnGameplayEffectTagCountChanged::FDelegate Delegate,EGameplayTagEventType::Type EventType=EGameplayTagEventType::NewOrRemoved)
```

[Разбор связанной реализации](symbols-0614.md#sym-613654)

Комментарий исходника

```
Register a tag event and immediately call it
```

<a id="sym-616477"></a>

## UAbilitySystemComponent::RegisterGenericGameplayTagEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 729 · prototype

```
UE_API FOnGameplayEffectTagCountChanged & UAbilitySystemComponent::RegisterGenericGameplayTagEvent()
```

[Разбор связанной реализации](symbols-0614.md#sym-613655)

Комментарий исходника

```
Returns multicast delegate that is invoked whenever a tag is added or removed (but not if just count is increased. Only for 'new' and 'removed' events)
```

<a id="sym-616478"></a>

## UAbilitySystemComponent::HandleGameplayEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 732 · prototype

```
UE_API int32 UAbilitySystemComponent::HandleGameplayEvent(FGameplayTag EventTag,const FGameplayEventData * Payload)
```

[Разбор связанной реализации](symbols-0614.md#sym-613907)

Комментарий исходника

```
Executes a gameplay event. Returns the number of successful ability activations triggered by the event
```

<a id="sym-616479"></a>

## UAbilitySystemComponent::AddGameplayEventTagContainerDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 735 · prototype

```
UE_API FDelegateHandle UAbilitySystemComponent::AddGameplayEventTagContainerDelegate(const FGameplayTagContainer & TagFilter,const FGameplayEventTagMulticastDelegate::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0614.md#sym-613908)

Комментарий исходника

```
Adds a new delegate to call when gameplay events happen. It will only be called if it matches any tags in passed filter container
```

<a id="sym-616480"></a>

## UAbilitySystemComponent::RemoveGameplayEventTagContainerDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 738 · prototype

```
UE_API void UAbilitySystemComponent::RemoveGameplayEventTagContainerDelegate(const FGameplayTagContainer & TagFilter,FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613909)

Комментарий исходника

```
Remotes previously registered delegate
```

<a id="sym-616481"></a>

## UAbilitySystemComponent::GetOutgoingDurationProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 755 · prototype

```
UE_API FProperty * UAbilitySystemComponent::GetOutgoingDurationProperty()
```

[Разбор связанной реализации](symbols-0614.md#sym-613658)

<a id="sym-616482"></a>

## UAbilitySystemComponent::GetIncomingDurationProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 756 · prototype

```
UE_API FProperty * UAbilitySystemComponent::GetIncomingDurationProperty()
```

[Разбор связанной реализации](symbols-0614.md#sym-613659)

<a id="sym-616483"></a>

## UAbilitySystemComponent::GetOutgoingDurationCapture

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 758 · prototype

```
UE_API const FGameplayEffectAttributeCaptureDefinition & UAbilitySystemComponent::GetOutgoingDurationCapture()
```

[Разбор связанной реализации](symbols-0614.md#sym-613660)

<a id="sym-616484"></a>

## UAbilitySystemComponent::GetIncomingDurationCapture

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 759 · prototype

```
UE_API const FGameplayEffectAttributeCaptureDefinition & UAbilitySystemComponent::GetIncomingDurationCapture()
```

[Разбор связанной реализации](symbols-0614.md#sym-613661)

<a id="sym-616485"></a>

## UAbilitySystemComponent::BP_ApplyGameplayEffectToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 767 · prototype

```
UE_API FActiveGameplayEffectHandle UAbilitySystemComponent::BP_ApplyGameplayEffectToTarget(TSubclassOf<UGameplayEffect> GameplayEffectClass,UAbilitySystemComponent * Target,float Level,FGameplayEffectContextHandle Context)
```

[Разбор связанной реализации](symbols-0614.md#sym-613639)

Комментарий исходника

```
Apply a gameplay effect to passed in target
```

<a id="sym-616486"></a>

## UAbilitySystemComponent::ApplyGameplayEffectToTarget

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 768 · prototype

```
UE_API FActiveGameplayEffectHandle UAbilitySystemComponent::ApplyGameplayEffectToTarget(UGameplayEffect * GameplayEffect,UAbilitySystemComponent * Target,float Level=UGameplayEffect::INVALID_LEVEL,FGameplayEffectContextHandle Context=FGameplayEffectContextHandle (),FPredictionKey PredictionKey=FPredictionKey ())
```

[Разбор связанной реализации](symbols-0614.md#sym-613640)

<a id="sym-616487"></a>

## UAbilitySystemComponent::BP_ApplyGameplayEffectToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 772 · prototype

```
UE_API FActiveGameplayEffectHandle UAbilitySystemComponent::BP_ApplyGameplayEffectToSelf(TSubclassOf<UGameplayEffect> GameplayEffectClass,float Level,FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0614.md#sym-613641)

Комментарий исходника

```
Apply a gameplay effect to self
```

<a id="sym-616488"></a>

## UAbilitySystemComponent::ApplyGameplayEffectToSelf

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 773 · prototype

```
UE_API FActiveGameplayEffectHandle UAbilitySystemComponent::ApplyGameplayEffectToSelf(const UGameplayEffect * GameplayEffect,float Level,const FGameplayEffectContextHandle & EffectContext,FPredictionKey PredictionKey=FPredictionKey ())
```

[Разбор связанной реализации](symbols-0614.md#sym-613642)

<a id="sym-616489"></a>

## UAbilitySystemComponent::GetNumActiveGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 776 · function

```
int32 UAbilitySystemComponent::GetNumActiveGameplayEffects() const
```

Возвращает результат ActiveGameplayEffects.GetNumGameplayEffects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 776–779

```
778 Возвращает ActiveGameplayEffects.GetNumGameplayEffects()
```

<a id="sym-616490"></a>

## UAbilitySystemComponent::GetAllActiveGameplayEffectSpecs

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 782 · function

```
void UAbilitySystemComponent::GetAllActiveGameplayEffectSpecs(TArray<FGameplayEffectSpec> & OutSpecCopies) const
```

Передаёт управление ActiveGameplayEffects.GetAllActiveGameplayEffectSpecs с аргументами OutSpecCopies. Сам вызов записан как отдельная инструкция.

AST · строки 782–785

```
784 Вызывает ActiveGameplayEffects.GetAllActiveGameplayEffectSpecs(OutSpecCopies)
```

<a id="sym-616491"></a>

## UAbilitySystemComponent::SetBaseAttributeValueFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 788 · function

```
void UAbilitySystemComponent::SetBaseAttributeValueFromReplication(const FGameplayAttribute & Attribute,float NewValue,float OldValue)
```

AST · строки 788–791

```
790 Вызывает ActiveGameplayEffects.SetBaseAttributeValueFromReplication(Attribute, FGameplayAttributeData(NewValue), FGameplayAttributeData(OldValue) )
```

<a id="sym-616492"></a>

## UAbilitySystemComponent::SetBaseAttributeValueFromReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 794 · function

```
void UAbilitySystemComponent::SetBaseAttributeValueFromReplication(const FGameplayAttribute & Attribute,const FGameplayAttributeData & NewValue,const FGameplayAttributeData & OldValue)
```

Передаёт управление ActiveGameplayEffects.SetBaseAttributeValueFromReplication с аргументами Attribute, NewValue, OldValue. Сам вызов записан как отдельная инструкция.

AST · строки 794–797

```
796 Вызывает ActiveGameplayEffects.SetBaseAttributeValueFromReplication(Attribute, NewValue, OldValue)
```

<a id="sym-616493"></a>

## UAbilitySystemComponent::CanApplyAttributeModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 800 · function

```
bool UAbilitySystemComponent::CanApplyAttributeModifiers(const UGameplayEffect * GameplayEffect,float Level,const FGameplayEffectContextHandle & EffectContext)
```

Возвращает результат ActiveGameplayEffects.CanApplyAttributeModifiers с аргументами GameplayEffect, Level, EffectContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–803

```
802 Возвращает ActiveGameplayEffects.CanApplyAttributeModifiers(GameplayEffect, Level, EffectContext)
```

<a id="sym-616494"></a>

## UAbilitySystemComponent::GetActiveEffectsTimeRemaining

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 806 · prototype

```
UE_API TArray<float> UAbilitySystemComponent::GetActiveEffectsTimeRemaining(const FGameplayEffectQuery & Query) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613718)

Комментарий исходника

```
Gets time remaining for all effects that match query
```

<a id="sym-616495"></a>

## UAbilitySystemComponent::GetActiveEffectsDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 809 · prototype

```
UE_API TArray<float> UAbilitySystemComponent::GetActiveEffectsDuration(const FGameplayEffectQuery & Query) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613720)

Комментарий исходника

```
Gets total duration for all effects that match query
```

<a id="sym-616496"></a>

## UAbilitySystemComponent::GetActiveEffectsTimeRemainingAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 812 · prototype

```
UE_API TArray<TPair<float,float>> UAbilitySystemComponent::GetActiveEffectsTimeRemainingAndDuration(const FGameplayEffectQuery & Query) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613719)

Комментарий исходника

```
Gets both time remaining and total duration  for all effects that match query
```

<a id="sym-616497"></a>

## UAbilitySystemComponent::GetActiveEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 816 · prototype

```
UE_API TArray<FActiveGameplayEffectHandle> UAbilitySystemComponent::GetActiveEffects(const FGameplayEffectQuery & Query) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613721)

Комментарий исходника

```
Returns list of active effects, for a query
```

<a id="sym-616498"></a>

## UAbilitySystemComponent::GetActiveEffectsWithAllTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 820 · prototype

```
UE_API TArray<FActiveGameplayEffectHandle> UAbilitySystemComponent::GetActiveEffectsWithAllTags(FGameplayTagContainer Tags) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613722)

Комментарий исходника

```
Returns list of active effects that have all of the passed in tags
```

<a id="sym-616499"></a>

## UAbilitySystemComponent::GetActiveEffectsEndTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 823 · prototype

```
UE_API float UAbilitySystemComponent::GetActiveEffectsEndTime(const FGameplayEffectQuery & Query) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613723)

Комментарий исходника

```
This will give the world time that all effects matching this query will be finished. If multiple effects match, it returns the one that returns last
```

<a id="sym-616500"></a>

## UAbilitySystemComponent::GetActiveEffectsEndTimeWithInstigators

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 824 · prototype

```
UE_API float UAbilitySystemComponent::GetActiveEffectsEndTimeWithInstigators(const FGameplayEffectQuery & Query,TArray<AActor * > & Instigators) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613724)

<a id="sym-616501"></a>

## UAbilitySystemComponent::GetActiveEffectsEndTimeAndDuration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 827 · prototype

```
UE_API bool UAbilitySystemComponent::GetActiveEffectsEndTimeAndDuration(const FGameplayEffectQuery & Query,float & EndTime,float & Duration) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613725)

Комментарий исходника

```
Returns end time and total duration
```

<a id="sym-616502"></a>

## UAbilitySystemComponent::ModifyActiveEffectStartTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 830 · prototype

```
UE_API void UAbilitySystemComponent::ModifyActiveEffectStartTime(FActiveGameplayEffectHandle Handle,float StartTimeDiff)
```

[Разбор связанной реализации](symbols-0614.md#sym-613726)

Комментарий исходника

```
Modify the start time of a gameplay effect, to deal with timers being out of sync originally
```

<a id="sym-616503"></a>

## UAbilitySystemComponent::RemoveActiveEffectsWithTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 834 · prototype

```
UE_API int32 UAbilitySystemComponent::RemoveActiveEffectsWithTags(FGameplayTagContainer Tags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613727)

Комментарий исходника

```
Removes all active effects that contain any of the tags in Tags
```

<a id="sym-616504"></a>

## UAbilitySystemComponent::RemoveActiveEffectsWithSourceTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 838 · prototype

```
UE_API int32 UAbilitySystemComponent::RemoveActiveEffectsWithSourceTags(FGameplayTagContainer Tags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613728)

Комментарий исходника

```
Removes all active effects with captured source tags that contain any of the tags in Tags
```

<a id="sym-616505"></a>

## UAbilitySystemComponent::RemoveActiveEffectsWithAppliedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 842 · prototype

```
UE_API int32 UAbilitySystemComponent::RemoveActiveEffectsWithAppliedTags(FGameplayTagContainer Tags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613729)

Комментарий исходника

```
Removes all active effects that apply any of the tags in Tags
```

<a id="sym-616506"></a>

## UAbilitySystemComponent::RemoveActiveEffectsWithGrantedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 846 · prototype

```
UE_API int32 UAbilitySystemComponent::RemoveActiveEffectsWithGrantedTags(FGameplayTagContainer Tags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613730)

Комментарий исходника

```
Removes all active effects that grant any of the tags in Tags
```

<a id="sym-616507"></a>

## UAbilitySystemComponent::RemoveActiveEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 849 · prototype

```
UE_API int32 UAbilitySystemComponent::RemoveActiveEffects(const FGameplayEffectQuery & Query,int32 StacksToRemove=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613731)

Комментарий исходника

```
Removes all active effects that match given query. StacksToRemove=-1 will remove all stacks.
```

<a id="sym-616508"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 857 · prototype

```
UE_API void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted_FromSpec(const FGameplayEffectSpecForRPC Spec,FPredictionKey PredictionKey)
```

Явное объявление · строки 857–857

```
857 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется NetMulticast_InvokeGameplayCueExecuted_FromSpec_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613708)

<a id="sym-616509"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 860 · prototype

```
UE_API void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

Явное объявление · строки 860–860

```
860 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется NetMulticast_InvokeGameplayCueExecuted_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613709)

<a id="sym-616510"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 863 · prototype

```
UE_API void UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesExecuted(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

Явное объявление · строки 863–863

```
863 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется NetMulticast_InvokeGameplayCuesExecuted_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613710)

<a id="sym-616511"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 866 · prototype

```
UE_API void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueExecuted_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Явное объявление · строки 866–866

```
866 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется NetMulticast_InvokeGameplayCueExecuted_WithParams_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613711)

<a id="sym-616512"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesExecuted_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 869 · prototype

```
UE_API void UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesExecuted_WithParams(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Явное объявление · строки 869–869

```
869 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется NetMulticast_InvokeGameplayCuesExecuted_WithParams_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613712)

<a id="sym-616513"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 872 · prototype

```
UE_API void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAdded(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

Явное объявление · строки 872–872

```
872 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется NetMulticast_InvokeGameplayCueAdded_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613713)

<a id="sym-616514"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAdded_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 875 · prototype

```
UE_API void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAdded_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters Parameters)
```

Явное объявление · строки 875–875

```
875 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется NetMulticast_InvokeGameplayCueAdded_WithParams_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613714)

<a id="sym-616515"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAddedAndWhileActive_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 878 · prototype

```
UE_API void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAddedAndWhileActive_FromSpec(const FGameplayEffectSpecForRPC & Spec,FPredictionKey PredictionKey)
```

Явное объявление · строки 878–878

```
878 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется NetMulticast_InvokeGameplayCueAddedAndWhileActive_FromSpec_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613715)

<a id="sym-616516"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAddedAndWhileActive_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 881 · prototype

```
UE_API void UAbilitySystemComponent::NetMulticast_InvokeGameplayCueAddedAndWhileActive_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Явное объявление · строки 881–881

```
881 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется NetMulticast_InvokeGameplayCueAddedAndWhileActive_WithParams_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613716)

<a id="sym-616517"></a>

## UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesAddedAndWhileActive_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 884 · prototype

```
UE_API void UAbilitySystemComponent::NetMulticast_InvokeGameplayCuesAddedAndWhileActive_WithParams(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Явное объявление · строки 884–884

```
884 Сетевой вызов NetMulticast. Целевая сторона исполнения — локально на сервере и на соответствующих клиентах при вызове сервером. Нативный обработчик называется NetMulticast_InvokeGameplayCuesAddedAndWhileActive_WithParams_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613717)

<a id="sym-616518"></a>

## UAbilitySystemComponent::ExecuteGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 887 · prototype

```
UE_API void UAbilitySystemComponent::ExecuteGameplayCue(const FGameplayTag GameplayCueTag,FGameplayEffectContextHandle EffectContext=FGameplayEffectContextHandle ())
```

[Разбор связанной реализации](symbols-0614.md#sym-613697)

Комментарий исходника

```
GameplayCues can also come on their own. These take an optional effect context to pass through hit result, etc
```

<a id="sym-616519"></a>

## UAbilitySystemComponent::ExecuteGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 888 · prototype

```
UE_API void UAbilitySystemComponent::ExecuteGameplayCue(const FGameplayTag GameplayCueTag,const FGameplayCueParameters & GameplayCueParameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613698)

<a id="sym-616520"></a>

## UAbilitySystemComponent::AddGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 891 · prototype

```
UE_API void UAbilitySystemComponent::AddGameplayCue(const FGameplayTag GameplayCueTag,FGameplayEffectContextHandle EffectContext=FGameplayEffectContextHandle ())
```

[Разбор связанной реализации](symbols-0614.md#sym-613699)

Комментарий исходника

```
Add a persistent gameplay cue
```

<a id="sym-616521"></a>

## UAbilitySystemComponent::AddGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 892 · prototype

```
UE_API void UAbilitySystemComponent::AddGameplayCue(const FGameplayTag GameplayCueTag,const FGameplayCueParameters & GameplayCueParameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613700)

<a id="sym-616522"></a>

## UAbilitySystemComponent::AddGameplayCue_MinimalReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 895 · prototype

```
UE_API void UAbilitySystemComponent::AddGameplayCue_MinimalReplication(const FGameplayTag GameplayCueTag,FGameplayEffectContextHandle EffectContext=FGameplayEffectContextHandle ())
```

[Разбор связанной реализации](symbols-0614.md#sym-613701)

Комментарий исходника

```
Add gameplaycue for minimal replication mode. Should only be called in paths that would replicate gameplaycues in other ways (through GE for example) if not in minimal replication mode
```

<a id="sym-616523"></a>

## UAbilitySystemComponent::RemoveGameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 898 · prototype

```
UE_API void UAbilitySystemComponent::RemoveGameplayCue(const FGameplayTag GameplayCueTag)
```

[Разбор связанной реализации](symbols-0614.md#sym-613704)

Комментарий исходника

```
Remove a persistent gameplay cue
```

<a id="sym-616524"></a>

## UAbilitySystemComponent::RemoveGameplayCue_MinimalReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 901 · prototype

```
UE_API void UAbilitySystemComponent::RemoveGameplayCue_MinimalReplication(const FGameplayTag GameplayCueTag)
```

[Разбор связанной реализации](symbols-0614.md#sym-613705)

Комментарий исходника

```
Remove gameplaycue for minimal replication mode. Should only be called in paths that would replicate gameplaycues in other ways (through GE for example) if not in minimal replication mode
```

<a id="sym-616525"></a>

## UAbilitySystemComponent::RemoveAllGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 904 · prototype

```
UE_API void UAbilitySystemComponent::RemoveAllGameplayCues()
```

[Разбор связанной реализации](symbols-0614.md#sym-613707)

Комментарий исходника

```
Removes any GameplayCue added on its own, i.e. not as part of a GameplayEffect.
```

<a id="sym-616526"></a>

## UAbilitySystemComponent::InvokeGameplayCueEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 907 · prototype

```
UE_API void UAbilitySystemComponent::InvokeGameplayCueEvent(const FGameplayEffectSpecForRPC & Spec,EGameplayCueEvent::Type EventType)
```

[Разбор связанной реализации](symbols-0614.md#sym-613694)

Комментарий исходника

```
Handles gameplay cue events from external sources
```

<a id="sym-616527"></a>

## UAbilitySystemComponent::InvokeGameplayCueEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 908 · prototype

```
UE_API void UAbilitySystemComponent::InvokeGameplayCueEvent(const FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,FGameplayEffectContextHandle EffectContext=FGameplayEffectContextHandle ())
```

[Разбор связанной реализации](symbols-0614.md#sym-613695)

<a id="sym-616528"></a>

## UAbilitySystemComponent::InvokeGameplayCueEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 909 · prototype

```
UE_API void UAbilitySystemComponent::InvokeGameplayCueEvent(const FGameplayTag GameplayCueTag,EGameplayCueEvent::Type EventType,const FGameplayCueParameters & GameplayCueParameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613696)

<a id="sym-616529"></a>

## UAbilitySystemComponent::IsGameplayCueActive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 913 · function

```
bool UAbilitySystemComponent::IsGameplayCueActive(const FGameplayTag GameplayCueTag) const
```

Возвращает результат HasMatchingGameplayTag с аргументами GameplayCueTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 913–916

```
915 Возвращает HasMatchingGameplayTag(GameplayCueTag)
```

<a id="sym-616530"></a>

## UAbilitySystemComponent::InitDefaultGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 919 · prototype

```
UE_API void UAbilitySystemComponent::InitDefaultGameplayCueParameters(FGameplayCueParameters & Parameters)
```

[Разбор связанной реализации](symbols-0614.md#sym-613692)

Комментарий исходника

```
Will initialize gameplay cue parameters with this ASC's Owner (Instigator) and AvatarActor (EffectCauser)
```

<a id="sym-616531"></a>

## UAbilitySystemComponent::IsReadyForGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 922 · prototype

```
UE_API bool UAbilitySystemComponent::IsReadyForGameplayCues()
```

[Разбор связанной реализации](symbols-0614.md#sym-613693)

Комментарий исходника

```
Are we ready to invoke gameplaycues yet?
```

<a id="sym-616532"></a>

## UAbilitySystemComponent::HandleDeferredGameplayCues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 925 · prototype

```
UE_API void UAbilitySystemComponent::HandleDeferredGameplayCues(const FActiveGameplayEffectsContainer * GameplayEffectsContainer)
```

[Разбор связанной реализации](symbols-0614.md#sym-613760)

Комментарий исходника

```
Handle GameplayCues that may have been deferred while doing the NetDeltaSerialize and waiting for the avatar actor to get loaded
```

<a id="sym-616533"></a>

## UAbilitySystemComponent::GiveAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 949 · prototype

```
UE_API FGameplayAbilitySpecHandle UAbilitySystemComponent::GiveAbility(const FGameplayAbilitySpec & AbilitySpec)
```

[Разбор связанной реализации](symbols-0614.md#sym-613829)

Комментарий исходника

```
Grants an Ability.
This will be ignored if the actor is not authoritative.
Returns handle that can be used in TryActivateAbility, etc.

@param AbilitySpec FGameplayAbilitySpec containing information about the ability class, level and input ID to bind it to.
```

<a id="sym-616534"></a>

## UAbilitySystemComponent::GiveAbilityAndActivateOnce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 958 · prototype

```
UE_API FGameplayAbilitySpecHandle UAbilitySystemComponent::GiveAbilityAndActivateOnce(FGameplayAbilitySpec & AbilitySpec,const FGameplayEventData * GameplayEventData=nullptr)
```

[Разбор связанной реализации](symbols-0614.md#sym-613830)

Комментарий исходника

```
Grants an ability and attempts to activate it exactly one time, which will cause it to be removed.
Only valid on the server, and the ability's Net Execution Policy cannot be set to Local or Local Predicted

@param AbilitySpec FGameplayAbilitySpec containing information about the ability class, level and input ID to bind it to.
@param GameplayEventData Optional activation event data. If provided, Activate Ability From Event will be called instead of ActivateAbility, passing the Event Data
```

<a id="sym-616535"></a>

## UAbilitySystemComponent::K2_GiveAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 969 · prototype

```
UE_API FGameplayAbilitySpecHandle UAbilitySystemComponent::K2_GiveAbility(TSubclassOf<UGameplayAbility> AbilityClass,int32 Level=0,int32 InputID=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613831)

Комментарий исходника

```
Grants a Gameplay Ability and returns its handle.
This will be ignored if the actor is not authoritative.

@param AbilityClass Type of ability to grant
@param Level Level to grant the ability at
@param InputID Input ID value to bind ability activation to.
```

<a id="sym-616536"></a>

## UAbilitySystemComponent::K2_GiveAbilityAndActivateOnce

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 980 · prototype

```
UE_API FGameplayAbilitySpecHandle UAbilitySystemComponent::K2_GiveAbilityAndActivateOnce(TSubclassOf<UGameplayAbility> AbilityClass,int32 Level=0,int32 InputID=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613832)

Комментарий исходника

```
Grants a Gameplay Ability, activates it once, and removes it.
This will be ignored if the actor is not authoritative.

@param AbilityClass Type of ability to grant
@param Level Level to grant the ability at
@param InputID Input ID value to bind ability activation to.
```

<a id="sym-616537"></a>

## UAbilitySystemComponent::ClearAllAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 984 · prototype

```
UE_API void UAbilitySystemComponent::ClearAllAbilities()
```

[Разбор связанной реализации](symbols-0614.md#sym-613834)

Комментарий исходника

```
Wipes all 'given' abilities. This will be ignored if the actor is not authoritative.
```

<a id="sym-616538"></a>

## UAbilitySystemComponent::ClearAllAbilitiesWithInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 993 · prototype

```
UE_API void UAbilitySystemComponent::ClearAllAbilitiesWithInputID(int32 InputID=0)
```

[Разбор связанной реализации](symbols-0614.md#sym-613835)

Комментарий исходника

```
Clears all abilities bound to a given Input ID
This will be ignored if the actor is not authoritative

@param InputID The numeric Input ID of the abilities to remove
```

<a id="sym-616539"></a>

## UAbilitySystemComponent::ClearAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1002 · prototype

```
UE_API void UAbilitySystemComponent::ClearAbility(const FGameplayAbilitySpecHandle & Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613836)

Комментарий исходника

```
Removes the specified ability.
This will be ignored if the actor is not authoritative.

@param Handle Ability Spec Handle of the ability we want to remove
```

<a id="sym-616540"></a>

## UAbilitySystemComponent::SetRemoveAbilityOnEnd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1005 · prototype

```
UE_API void UAbilitySystemComponent::SetRemoveAbilityOnEnd(FGameplayAbilitySpecHandle AbilitySpecHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613833)

Комментарий исходника

```
Sets an ability spec to remove when its finished. If the spec is not currently active, it terminates it immediately. Also clears InputID of the Spec.
```

<a id="sym-616541"></a>

## UAbilitySystemComponent::GetActivatableGameplayAbilitySpecsByAllMatchingTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1016 · prototype

```
UE_API void UAbilitySystemComponent::GetActivatableGameplayAbilitySpecsByAllMatchingTags(const FGameplayTagContainer & GameplayTagContainer,TArray<struct FGameplayAbilitySpec * > & MatchingGameplayAbilities,bool bOnlyAbilitiesThatSatisfyTagRequirements=true) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613873)

Комментарий исходника

```
Gets all Activatable Gameplay Abilities that match all tags in GameplayTagContainer AND for which
DoesAbilitySatisfyTagRequirements() is true.  The latter requirement allows this function to find the correct
ability without requiring advanced knowledge.  For example, if there are two "Melee" abilities, one of which
requires a weapon and one of which requires being unarmed, then those abilities can use Blocking and Required
tags to determine when they can fire.  Using the Satisfying Tags requirements simplifies a lot of usage cases.
For example, Behavior Trees can use various decorators to test an ability fetched using this mechanism as well
as the Task to execute the ability without needing to know that there even is more than one such ability.
```

<a id="sym-616542"></a>

## UAbilitySystemComponent::TryActivateAbilitiesByTag

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1024 · prototype

```
UE_API bool UAbilitySystemComponent::TryActivateAbilitiesByTag(const FGameplayTagContainer & GameplayTagContainer,bool bAllowRemoteActivation=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613874)

Комментарий исходника

```
Attempts to activate every gameplay ability that matches the given tag and DoesAbilitySatisfyTagRequirements().
Returns true if anything attempts to activate. Can activate more than one ability and the ability may fail later.
If bAllowRemoteActivation is true, it will remotely activate local/server abilities, if false it will only try to locally activate abilities.
```

<a id="sym-616543"></a>

## UAbilitySystemComponent::TryActivateAbilityByClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1032 · prototype

```
UE_API bool UAbilitySystemComponent::TryActivateAbilityByClass(TSubclassOf<UGameplayAbility> InAbilityToActivate,bool bAllowRemoteActivation=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613876)

Комментарий исходника

```
Attempts to activate the ability that is passed in. This will check costs and requirements before doing so.
Returns true if it thinks it activated, but it may return false positives due to failure later in activation.
If bAllowRemoteActivation is true, it will remotely activate local/server abilities, if false it will only try to locally activate the ability
```

<a id="sym-616544"></a>

## UAbilitySystemComponent::TryActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1040 · prototype

```
UE_API bool UAbilitySystemComponent::TryActivateAbility(FGameplayAbilitySpecHandle AbilityToActivate,bool bAllowRemoteActivation=true)
```

[Разбор связанной реализации](symbols-0614.md#sym-613877)

Комментарий исходника

```
Attempts to activate the given ability, will check costs and requirements before doing so.
Returns true if it thinks it activated, but it may return false positives due to failure later in activation.
If bAllowRemoteActivation is true, it will remotely activate local/server abilities, if false it will only try to locally activate the ability
```

<a id="sym-616545"></a>

## UAbilitySystemComponent::HasActivatableTriggeredAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1042 · prototype

```
UE_API bool UAbilitySystemComponent::HasActivatableTriggeredAbility(FGameplayTag Tag)
```

[Разбор связанной реализации](symbols-0614.md#sym-613900)

<a id="sym-616546"></a>

## UAbilitySystemComponent::TriggerAbilityFromGameplayEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1045 · prototype

```
UE_API bool UAbilitySystemComponent::TriggerAbilityFromGameplayEvent(FGameplayAbilitySpecHandle AbilityToTrigger,FGameplayAbilityActorInfo * ActorInfo,FGameplayTag Tag,const FGameplayEventData * Payload,UAbilitySystemComponent & Component)
```

[Разбор связанной реализации](symbols-0614.md#sym-613901)

Комментарий исходника

```
Triggers an ability from a gameplay event, will only trigger on local/server depending on execution flags
```

<a id="sym-616547"></a>

## UAbilitySystemComponent::CancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1052 · prototype

```
UE_API void UAbilitySystemComponent::CancelAbility(UGameplayAbility * Ability)
```

[Разбор связанной реализации](symbols-0614.md#sym-613860)

Комментарий исходника

```
Cancels the specified ability CDO.
```

<a id="sym-616548"></a>

## UAbilitySystemComponent::CancelAbilityHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1055 · prototype

```
UE_API void UAbilitySystemComponent::CancelAbilityHandle(const FGameplayAbilitySpecHandle & AbilityHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613861)

Комментарий исходника

```
Cancels the ability indicated by passed in spec handle. If handle is not found among reactivated abilities nothing happens.
```

<a id="sym-616549"></a>

## UAbilitySystemComponent::CancelAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1058 · prototype

```
UE_API void UAbilitySystemComponent::CancelAbilities(const FGameplayTagContainer * WithTags=nullptr,const FGameplayTagContainer * WithoutTags=nullptr,UGameplayAbility * Ignore=nullptr)
```

[Разбор связанной реализации](symbols-0614.md#sym-613862)

Комментарий исходника

```
Cancel all abilities with the specified tags. Will not cancel the Ignore instance
```

<a id="sym-616550"></a>

## UAbilitySystemComponent::CancelAllAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1061 · prototype

```
UE_API void UAbilitySystemComponent::CancelAllAbilities(UGameplayAbility * Ignore=nullptr)
```

[Разбор связанной реализации](symbols-0614.md#sym-613864)

Комментарий исходника

```
Cancels all abilities regardless of tags. Will not cancel the ignore instance
```

<a id="sym-616551"></a>

## UAbilitySystemComponent::DestroyActiveState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1064 · prototype

```
UE_API void UAbilitySystemComponent::DestroyActiveState()
```

[Разбор связанной реализации](symbols-0614.md#sym-613865)

Комментарий исходника

```
Cancels all abilities and kills any remaining instanced abilities
```

<a id="sym-616552"></a>

## UAbilitySystemComponent::ApplyAbilityBlockAndCancelTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1076 · prototype

```
UE_API void UAbilitySystemComponent::ApplyAbilityBlockAndCancelTags(const FGameplayTagContainer & AbilityTags,UGameplayAbility * RequestingAbility,bool bEnableBlockTags,const FGameplayTagContainer & BlockTags,bool bExecuteCancelTags,const FGameplayTagContainer & CancelTags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613866)

Комментарий исходника

```
Called from ability activation or native code, will apply the correct ability blocking tags and cancel existing abilities. Subclasses can override the behavior 

@param AbilityTags The tags of the ability that has block and cancel flags
@param RequestingAbility The gameplay ability requesting the change, can be NULL for native events
@param bEnableBlockTags If true will enable the block tags, if false will disable the block tags
@param BlockTags What tags to block
@param bExecuteCancelTags If true will cancel abilities matching tags
@param CancelTags what tags to cancel
```

<a id="sym-616553"></a>

## UAbilitySystemComponent::HandleChangeAbilityCanBeCanceled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1079 · function

```
void UAbilitySystemComponent::HandleChangeAbilityCanBeCanceled(const FGameplayTagContainer & AbilityTags,UGameplayAbility * RequestingAbility,bool bCanBeCanceled)
```

AST · строки 1079–1079

```
1079 Пустое тело функции.
```

<a id="sym-616554"></a>

## UAbilitySystemComponent::AreAbilityTagsBlocked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1083 · prototype

```
UE_API bool UAbilitySystemComponent::AreAbilityTagsBlocked(const FGameplayTagContainer & Tags) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613867)

Комментарий исходника

```
Returns true if any passed in tags are blocked
```

<a id="sym-616555"></a>

## UAbilitySystemComponent::BlockAbilitiesWithTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1086 · prototype

```
UE_API void UAbilitySystemComponent::BlockAbilitiesWithTags(const FGameplayTagContainer & Tags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613868)

Комментарий исходника

```
Block or cancel blocking for specific ability tags
```

<a id="sym-616556"></a>

## UAbilitySystemComponent::UnBlockAbilitiesWithTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1087 · prototype

```
UE_API void UAbilitySystemComponent::UnBlockAbilitiesWithTags(const FGameplayTagContainer & Tags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613869)

<a id="sym-616557"></a>

## UAbilitySystemComponent::IsAbilityInputBlocked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1090 · prototype

```
UE_API bool UAbilitySystemComponent::IsAbilityInputBlocked(int32 InputID) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613878)

Комментарий исходника

```
Checks if the ability system is currently blocking InputID. Returns true if InputID is blocked, false otherwise.
```

<a id="sym-616558"></a>

## UAbilitySystemComponent::BlockAbilityByInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1093 · prototype

```
UE_API void UAbilitySystemComponent::BlockAbilityByInputID(int32 InputID)
```

[Разбор связанной реализации](symbols-0614.md#sym-613870)

Комментарий исходника

```
Block or cancel blocking for specific input IDs
```

<a id="sym-616559"></a>

## UAbilitySystemComponent::UnBlockAbilityByInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1094 · prototype

```
UE_API void UAbilitySystemComponent::UnBlockAbilityByInputID(int32 InputID)
```

[Разбор связанной реализации](symbols-0614.md#sym-613871)

<a id="sym-616560"></a>

## UAbilitySystemComponent::GetActivatableAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1101 · function

```
const TArray<FGameplayAbilitySpec> & UAbilitySystemComponent::GetActivatableAbilities() const
```

Границы Ctags · строки 1101–1104

```
1103 Возвращает ActivatableAbilities.Items
```

<a id="sym-616561"></a>

## UAbilitySystemComponent::GetActivatableAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1107 · function

```
TArray<FGameplayAbilitySpec> & UAbilitySystemComponent::GetActivatableAbilities()
```

Границы Ctags · строки 1107–1110

```
1109 Возвращает ActivatableAbilities.Items
```

<a id="sym-616562"></a>

## UAbilitySystemComponent::GetAbilityLastActivatedTime

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1113 · function

```
float UAbilitySystemComponent::GetAbilityLastActivatedTime() const
```

AST · строки 1113–1113

```
1113 Возвращает AbilityLastActivatedTime
```

<a id="sym-616563"></a>

## UAbilitySystemComponent::FindAbilitySpecFromHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1116 · prototype

```
UE_API FGameplayAbilitySpec * UAbilitySystemComponent::FindAbilitySpecFromHandle(FGameplayAbilitySpecHandle Handle,EConsiderPending ConsiderPending=EConsiderPending::PendingRemove) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613844)

Комментарий исходника

```
Returns an ability spec from a handle. If modifying call MarkAbilitySpecDirty. Treat the return value as ephemeral as the pointer will potentially be invalidated on any subsequent call into AbilitySystemComponent.
```

<a id="sym-616564"></a>

## UAbilitySystemComponent::FindAbilitySpecsFromGEHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1124 · prototype

```
UE_API TArray<const FGameplayAbilitySpec * > UAbilitySystemComponent::FindAbilitySpecsFromGEHandle(const FScopedAbilityListLock & ScopeLock,FActiveGameplayEffectHandle Handle,EConsiderPending ConsiderPending=EConsiderPending::PendingRemove) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613845)

Комментарий исходника

```
Returns all ability spec handles granted from a GE handle. Only the server may call this function.
@param ScopeLock - The lock to communicate to the caller that the return value is only valid for as long as this lock is in scope
@param Handle - The handle of the Active Gameplay Effect which granted the abilities we are looking for
@param ConsiderPending - Are we returning AbilitySpecs that are pending for addition/removal?
```

<a id="sym-616565"></a>

## UAbilitySystemComponent::FindAbilitySpecFromClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1127 · prototype

```
UE_API FGameplayAbilitySpec * UAbilitySystemComponent::FindAbilitySpecFromClass(TSubclassOf<UGameplayAbility> InAbilityClass) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613847)

Комментарий исходника

```
Returns an ability spec corresponding to given ability class. If modifying call MarkAbilitySpecDirty
```

<a id="sym-616566"></a>

## UAbilitySystemComponent::FindAbilitySpecFromInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1130 · prototype

```
UE_API FGameplayAbilitySpec * UAbilitySystemComponent::FindAbilitySpecFromInputID(int32 InputID) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613849)

Комментарий исходника

```
Returns an ability spec from a handle. If modifying call MarkAbilitySpecDirty
```

<a id="sym-616567"></a>

## UAbilitySystemComponent::FindAllAbilitySpecsFromInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1138 · prototype

```
UE_API void UAbilitySystemComponent::FindAllAbilitySpecsFromInputID(int32 InputID,TArray<const FGameplayAbilitySpec * > & OutAbilitySpecs) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613850)

Комментарий исходника

```
Returns all abilities with the given InputID

@param InputID The Input ID to match
@param OutAbilitySpecs Array of pointers to matching specs
```

<a id="sym-616568"></a>

## UAbilitySystemComponent::BuildAbilitySpecFromClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1143 · prototype

```
UE_API FGameplayAbilitySpec UAbilitySystemComponent::BuildAbilitySpecFromClass(TSubclassOf<UGameplayAbility> AbilityClass,int32 Level=0,int32 InputID=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613851)

Комментарий исходника

```
Build a simple FGameplayAbilitySpec from class, level and optional Input ID
```

<a id="sym-616569"></a>

## UAbilitySystemComponent::GetAllAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1152 · prototype

```
UE_API void UAbilitySystemComponent::GetAllAbilities(TArray<FGameplayAbilitySpecHandle> & OutAbilityHandles) const
```

Комментарий исходника

```
Returns an array with all granted ability handles
NOTE: currently this doesn't include abilities that are mid-activation

@param OutAbilityHandles This array will be filled with the granted Ability Spec Handles
```

<a id="sym-616570"></a>

## UAbilitySystemComponent::FindAllAbilitiesWithTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1162 · prototype

```
UE_API void UAbilitySystemComponent::FindAllAbilitiesWithTags(TArray<FGameplayAbilitySpecHandle> & OutAbilityHandles,FGameplayTagContainer Tags,bool bExactMatch=true) const
```

Комментарий исходника

```
Returns an array with all abilities that match the provided tags

@param OutAbilityHandles This array will be filled with matching Ability Spec Handles
@param Tags Gameplay Tags to match
@param bExactMatch If true, tags must be matched exactly. Otherwise, abilities matching any of the tags will be returned
```

<a id="sym-616571"></a>

## UAbilitySystemComponent::FindAllAbilitiesMatchingQuery

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1171 · prototype

```
UE_API void UAbilitySystemComponent::FindAllAbilitiesMatchingQuery(TArray<FGameplayAbilitySpecHandle> & OutAbilityHandles,FGameplayTagQuery Query) const
```

Комментарий исходника

```
Returns an array with all abilities that match the provided Gameplay Tag Query

@param OutAbilityHandles This array will be filled with matching Ability Spec Handles
@param Query Gameplay Tag Query to match
```

<a id="sym-616572"></a>

## UAbilitySystemComponent::FindAllAbilitiesWithInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1180 · prototype

```
UE_API void UAbilitySystemComponent::FindAllAbilitiesWithInputID(TArray<FGameplayAbilitySpecHandle> & OutAbilityHandles,int32 InputID=0) const
```

Комментарий исходника

```
Returns an array with all abilities bound to an Input ID value

@param OutAbilityHandles This array will be filled with matching Ability Spec Handles
@param InputID The Input ID to match
```

<a id="sym-616573"></a>

## UAbilitySystemComponent::GetEffectContextFromActiveGEHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1183 · prototype

```
UE_API FGameplayEffectContextHandle UAbilitySystemComponent::GetEffectContextFromActiveGEHandle(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613856)

Комментарий исходника

```
Retrieves the EffectContext of the GameplayEffect of the active GameplayEffect.
```

<a id="sym-616574"></a>

## UAbilitySystemComponent::MarkAbilitySpecDirty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1186 · prototype

```
UE_API void UAbilitySystemComponent::MarkAbilitySpecDirty(FGameplayAbilitySpec & Spec,bool WasAddOrRemove=false)
```

[Разбор связанной реализации](symbols-0614.md#sym-613848)

Комментарий исходника

```
Call to mark that an ability spec has been modified
```

<a id="sym-616575"></a>

## UAbilitySystemComponent::InternalTryActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1189 · prototype

```
UE_API bool UAbilitySystemComponent::InternalTryActivateAbility(FGameplayAbilitySpecHandle AbilityToActivate,FPredictionKey InPredictionKey=FPredictionKey (),UGameplayAbility ** OutInstancedAbility=nullptr,FOnGameplayAbilityEnded::FDelegate * OnGameplayAbilityEndedDelegate=nullptr,const FGameplayEventData * TriggerEventData=nullptr)
```

[Разбор связанной реализации](symbols-0614.md#sym-613879)

Комментарий исходника

```
Attempts to activate the given ability, will only work if called from the correct client/server context
```

<a id="sym-616576"></a>

## UAbilitySystemComponent::NotifyAbilityEnded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1195 · prototype

```
UE_API void UAbilitySystemComponent::NotifyAbilityEnded(FGameplayAbilitySpecHandle Handle,UGameplayAbility * Ability,bool bWasCancelled)
```

[Разбор связанной реализации](symbols-0614.md#sym-613858)

Комментарий исходника

```
Called from the ability to let the component know it is ended
```

<a id="sym-616577"></a>

## UAbilitySystemComponent::ClearAbilityReplicatedDataCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1197 · prototype

```
UE_API void UAbilitySystemComponent::ClearAbilityReplicatedDataCache(FGameplayAbilitySpecHandle Handle,const FGameplayAbilityActivationInfo & ActivationInfo)
```

[Разбор связанной реализации](symbols-0614.md#sym-613859)

<a id="sym-616578"></a>

## UAbilitySystemComponent::IncrementAbilityListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1200 · prototype

```
UE_API void UAbilitySystemComponent::IncrementAbilityListLock()
```

[Разбор связанной реализации](symbols-0614.md#sym-613842)

Комментарий исходника

```
Called from FScopedAbilityListLock
```

<a id="sym-616579"></a>

## UAbilitySystemComponent::DecrementAbilityListLock

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1201 · prototype

```
UE_API void UAbilitySystemComponent::DecrementAbilityListLock()
```

[Разбор связанной реализации](symbols-0614.md#sym-613843)

<a id="sym-616580"></a>

## UAbilitySystemComponent::FAbilitySystemComponentDebugInfo::FAbilitySystemComponentDebugInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1209 · function

```
UAbilitySystemComponent::FAbilitySystemComponentDebugInfo::FAbilitySystemComponentDebugInfo()
```

Передаёт управление FMemory::Memzero с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 1209–1212

```
1211 Вызывает FMemory::Memzero(*this)
```

<a id="sym-616581"></a>

## UAbilitySystemComponent::OnShowDebugInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1236 · prototype

```
UE_API void UAbilitySystemComponent::OnShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0614.md#sym-613780)

<a id="sym-616582"></a>

## UAbilitySystemComponent::DisplayDebug

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1238 · prototype

```
UE_API void UAbilitySystemComponent::DisplayDebug(class UCanvas * Canvas,const class FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0614.md#sym-613781)

<a id="sym-616583"></a>

## UAbilitySystemComponent::PrintDebug

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1239 · prototype

```
UE_API void UAbilitySystemComponent::PrintDebug()
```

[Разбор связанной реализации](symbols-0614.md#sym-613783)

<a id="sym-616584"></a>

## UAbilitySystemComponent::AccumulateScreenPos

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1241 · prototype

```
UE_API void UAbilitySystemComponent::AccumulateScreenPos(FAbilitySystemComponentDebugInfo & Info)
```

[Разбор связанной реализации](symbols-0614.md#sym-613773)

<a id="sym-616585"></a>

## UAbilitySystemComponent::Debug_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1242 · prototype

```
UE_API void UAbilitySystemComponent::Debug_Internal(struct FAbilitySystemComponentDebugInfo & Info)
```

[Разбор связанной реализации](symbols-0614.md#sym-613784)

<a id="sym-616586"></a>

## UAbilitySystemComponent::DebugLine

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1243 · prototype

```
UE_API void UAbilitySystemComponent::DebugLine(struct FAbilitySystemComponentDebugInfo & Info,FString Str,float XOffset,float YOffset,int32 MinTextRowsToAdvance=0)
```

[Разбор связанной реализации](symbols-0614.md#sym-613774)

<a id="sym-616587"></a>

## UAbilitySystemComponent::CleanupName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1244 · prototype

```
UE_API FString UAbilitySystemComponent::CleanupName(FString Str)
```

[Разбор связанной реализации](symbols-0614.md#sym-613772)

<a id="sym-616588"></a>

## UAbilitySystemComponent::PrintAllGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1247 · prototype

```
UE_API void UAbilitySystemComponent::PrintAllGameplayEffects() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613745)

Комментарий исходника

```
Print a debug list of all gameplay effects
```

<a id="sym-616589"></a>

## UAbilitySystemComponent::ServerPrintDebug_Request

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1251 · prototype

```
UE_API void UAbilitySystemComponent::ServerPrintDebug_Request()
```

Явное объявление · строки 1251–1251

```
1251 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerPrintDebug_Request_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613768)

<a id="sym-616590"></a>

## UAbilitySystemComponent::ServerPrintDebug_RequestWithStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1255 · prototype

```
UE_API void UAbilitySystemComponent::ServerPrintDebug_RequestWithStrings(const TArray<FString> & Strings)
```

Явное объявление · строки 1255–1255

```
1255 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerPrintDebug_RequestWithStrings_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613766)

<a id="sym-616591"></a>

## UAbilitySystemComponent::OnServerPrintDebug_Request

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1258 · prototype

```
UE_API void UAbilitySystemComponent::OnServerPrintDebug_Request()
```

[Разбор связанной реализации](symbols-0614.md#sym-613769)

Комментарий исходника

```
Virtual function games can override to do their own stuff when either ServerPrintDebug function runs on the server
```

<a id="sym-616592"></a>

## UAbilitySystemComponent::ShouldSendClientDebugStringsToServer

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1261 · prototype

```
UE_API bool UAbilitySystemComponent::ShouldSendClientDebugStringsToServer() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613782)

Комментарий исходника

```
Determines whether to call ServerPrintDebug_Request or ServerPrintDebug_RequestWithStrings.
```

<a id="sym-616593"></a>

## UAbilitySystemComponent::ClientPrintDebug_Response

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1264 · prototype

```
UE_API void UAbilitySystemComponent::ClientPrintDebug_Response(const TArray<FString> & Strings,int32 GameFlags)
```

Явное объявление · строки 1264–1264

```
1264 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientPrintDebug_Response_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613770)

<a id="sym-616594"></a>

## UAbilitySystemComponent::OnClientPrintDebug_Response

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1265 · prototype

```
UE_API void UAbilitySystemComponent::OnClientPrintDebug_Response(const TArray<FString> & Strings,int32 GameFlags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613771)

<a id="sym-616595"></a>

## UAbilitySystemComponent::ClearDebugInstantEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1268 · prototype

```
UE_API void UAbilitySystemComponent::ClearDebugInstantEffects()
```

[Разбор связанной реализации](symbols-0614.md#sym-613931)

<a id="sym-616596"></a>

## UAbilitySystemComponent::GrabDebugSnapshot

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1270 · prototype

```
UE_API void UAbilitySystemComponent::GrabDebugSnapshot(FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613747)

<a id="sym-616597"></a>

## UAbilitySystemComponent::SetClientDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1281 · prototype

```
UE_API void UAbilitySystemComponent::SetClientDebugStrings(TArray<FString> && NewClientDebugStrings)
```

[Разбор связанной реализации](symbols-0614.md#sym-613801)

<a id="sym-616598"></a>

## UAbilitySystemComponent::GetClientDebugStrings_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1282 · prototype

```
UE_API TArray<FString> & UAbilitySystemComponent::GetClientDebugStrings_Mutable()
```

[Разбор связанной реализации](symbols-0614.md#sym-613802)

<a id="sym-616599"></a>

## UAbilitySystemComponent::GetClientDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1283 · prototype

```
UE_API const TArray<FString> & UAbilitySystemComponent::GetClientDebugStrings() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613803)

<a id="sym-616600"></a>

## UAbilitySystemComponent::SetServerDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1285 · prototype

```
UE_API void UAbilitySystemComponent::SetServerDebugStrings(TArray<FString> && NewServerDebugStrings)
```

[Разбор связанной реализации](symbols-0614.md#sym-613804)

<a id="sym-616601"></a>

## UAbilitySystemComponent::GetServerDebugStrings_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1286 · prototype

```
UE_API TArray<FString> & UAbilitySystemComponent::GetServerDebugStrings_Mutable()
```

[Разбор связанной реализации](symbols-0614.md#sym-613805)

<a id="sym-616602"></a>

## UAbilitySystemComponent::GetServerDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1287 · prototype

```
UE_API const TArray<FString> & UAbilitySystemComponent::GetServerDebugStrings() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613806)

<a id="sym-616603"></a>

## UAbilitySystemComponent::OnRep_ClientDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1290 · prototype

```
UE_API void UAbilitySystemComponent::OnRep_ClientDebugString()
```

[Разбор связанной реализации](symbols-0614.md#sym-613762)

<a id="sym-616604"></a>

## UAbilitySystemComponent::OnRep_ServerDebugString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1293 · prototype

```
UE_API void UAbilitySystemComponent::OnRep_ServerDebugString()
```

[Разбор связанной реализации](symbols-0614.md#sym-613763)

<a id="sym-616605"></a>

## UAbilitySystemComponent::CallServerTryActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1300 · prototype

```
UE_API void UAbilitySystemComponent::CallServerTryActivateAbility(FGameplayAbilitySpecHandle AbilityToActivate,bool InputPressed,FPredictionKey PredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613999)

<a id="sym-616606"></a>

## UAbilitySystemComponent::CallServerSetReplicatedTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1301 · prototype

```
UE_API void UAbilitySystemComponent::CallServerSetReplicatedTargetData(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,const FGameplayAbilityTargetDataHandle & ReplicatedTargetDataHandle,FGameplayTag ApplicationTag,FPredictionKey CurrentPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-614000)

<a id="sym-616607"></a>

## UAbilitySystemComponent::CallServerEndAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1302 · prototype

```
UE_API void UAbilitySystemComponent::CallServerEndAbility(FGameplayAbilitySpecHandle AbilityToEnd,FGameplayAbilityActivationInfo ActivationInfo,FPredictionKey PredictionKey)
```

[Разбор связанной реализации](symbols-0615.md#sym-614001)

<a id="sym-616608"></a>

## UAbilitySystemComponent::ShouldDoServerAbilityRPCBatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1304 · function

```
bool UAbilitySystemComponent::ShouldDoServerAbilityRPCBatch() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1304–1304

```
1304 Возвращает false
```

<a id="sym-616609"></a>

## UAbilitySystemComponent::BeginServerAbilityRPCBatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1305 · prototype

```
UE_API void UAbilitySystemComponent::BeginServerAbilityRPCBatch(FGameplayAbilitySpecHandle AbilityHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613997)

<a id="sym-616610"></a>

## UAbilitySystemComponent::EndServerAbilityRPCBatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1306 · prototype

```
UE_API void UAbilitySystemComponent::EndServerAbilityRPCBatch(FGameplayAbilitySpecHandle AbilityHandle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613998)

<a id="sym-616611"></a>

## UAbilitySystemComponent::ServerAbilityRPCBatch

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1312 · prototype

```
UE_API void UAbilitySystemComponent::ServerAbilityRPCBatch(FServerAbilityRPCBatch BatchInfo)
```

Явное объявление · строки 1312–1312

```
1312 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerAbilityRPCBatch_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613995)

<a id="sym-616612"></a>

## UAbilitySystemComponent::ServerAbilityRPCBatch_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1315 · prototype

```
UE_API void UAbilitySystemComponent::ServerAbilityRPCBatch_Internal(FServerAbilityRPCBatch & BatchInfo)
```

[Разбор связанной реализации](symbols-0614.md#sym-613996)

Комментарий исходника

```
Overridable function for sub classes
```

<a id="sym-616613"></a>

## UAbilitySystemComponent::GetUserAbilityActivationInhibited

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1327 · prototype

```
UE_API bool UAbilitySystemComponent::GetUserAbilityActivationInhibited() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613902)

Комментарий исходника

```
This is meant to be used to inhibit activating an ability from an input perspective. (E.g., the menu is pulled up, another game mechanism is consuming all input, etc)
This should only be called on locally owned players.
This should not be used to game mechanics like silences or disables. Those should be done through gameplay effects.
```

<a id="sym-616614"></a>

## UAbilitySystemComponent::SetUserAbilityActivationInhibited

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1331 · prototype

```
UE_API void UAbilitySystemComponent::SetUserAbilityActivationInhibited(bool NewInhibit)
```

[Разбор связанной реализации](symbols-0614.md#sym-613903)

Комментарий исходника

```
Disable or Enable a local user from being able to activate abilities. This should only be used for input/UI etc related inhibition. Do not use for game mechanics.
```

<a id="sym-616615"></a>

## UAbilitySystemComponent::BindToInputComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1354 · prototype

```
UE_API void UAbilitySystemComponent::BindToInputComponent(UInputComponent * InputComponent)
```

[Разбор связанной реализации](symbols-0614.md#sym-613912)

Комментарий исходника

```
Bind to an input component with some default action names
```

<a id="sym-616616"></a>

## UAbilitySystemComponent::BindAbilityActivationToInputComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1357 · prototype

```
UE_API void UAbilitySystemComponent::BindAbilityActivationToInputComponent(UInputComponent * InputComponent,FGameplayAbilityInputBinds BindInfo)
```

[Разбор связанной реализации](symbols-0614.md#sym-613913)

Комментарий исходника

```
Bind to an input component with customized bindings
```

<a id="sym-616617"></a>

## UAbilitySystemComponent::SetBlockAbilityBindingsArray

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1360 · prototype

```
UE_API void UAbilitySystemComponent::SetBlockAbilityBindingsArray(FGameplayAbilityInputBinds BindInfo)
```

[Разбор связанной реализации](symbols-0614.md#sym-613914)

Комментарий исходника

```
Initializes BlockedAbilityBindings variable
```

<a id="sym-616618"></a>

## UAbilitySystemComponent::AbilityLocalInputPressed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1363 · prototype

```
UE_API void UAbilitySystemComponent::AbilityLocalInputPressed(int32 InputID)
```

[Разбор связанной реализации](symbols-0614.md#sym-613915)

Комментарий исходника

```
Called to handle ability bind input
```

<a id="sym-616619"></a>

## UAbilitySystemComponent::AbilityLocalInputReleased

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1364 · prototype

```
UE_API void UAbilitySystemComponent::AbilityLocalInputReleased(int32 InputID)
```

[Разбор связанной реализации](symbols-0614.md#sym-613916)

<a id="sym-616620"></a>

## UAbilitySystemComponent::PressInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1372 · prototype

```
UE_API void UAbilitySystemComponent::PressInputID(int32 InputID)
```

[Разбор связанной реализации](symbols-0614.md#sym-613917)

Комментарий исходника

```
Sends a local player Input Pressed event with the provided Input ID, notifying any bound abilities

@param InputID The Input ID to match
```

<a id="sym-616621"></a>

## UAbilitySystemComponent::ReleaseInputID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1379 · prototype

```
UE_API void UAbilitySystemComponent::ReleaseInputID(int32 InputID)
```

[Разбор связанной реализации](symbols-0614.md#sym-613918)

Комментарий исходника

```
Sends a local player Input Released event with the provided Input ID, notifying any bound abilities
@param InputID The Input ID to match
```

<a id="sym-616622"></a>

## UAbilitySystemComponent::LocalInputConfirm

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1382 · prototype

```
UE_API void UAbilitySystemComponent::LocalInputConfirm()
```

[Разбор связанной реализации](symbols-0614.md#sym-613925)

Комментарий исходника

```
Handle confirm/cancel for target actors
```

<a id="sym-616623"></a>

## UAbilitySystemComponent::LocalInputCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1383 · prototype

```
UE_API void UAbilitySystemComponent::LocalInputCancel()
```

[Разбор связанной реализации](symbols-0614.md#sym-613926)

<a id="sym-616624"></a>

## UAbilitySystemComponent::InputConfirm

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1389 · prototype

```
UE_API void UAbilitySystemComponent::InputConfirm()
```

[Разбор связанной реализации](symbols-0614.md#sym-613927)

Комментарий исходника

```
Sends a local player Input Confirm event, notifying abilities
```

<a id="sym-616625"></a>

## UAbilitySystemComponent::InputCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1395 · prototype

```
UE_API void UAbilitySystemComponent::InputCancel()
```

[Разбор связанной реализации](symbols-0614.md#sym-613928)

Комментарий исходника

```
Sends a local player Input Cancel event, notifying abilities
```

<a id="sym-616626"></a>

## UAbilitySystemComponent::IsGenericConfirmInputBound

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1401 · function

```
bool UAbilitySystemComponent::IsGenericConfirmInputBound(int32 InputID) const
```

AST · строки 1401–1401

```
1401 Возвращает ((InputID == GenericConfirmInputID) && GenericLocalConfirmCallbacks.IsBound())
```

<a id="sym-616627"></a>

## UAbilitySystemComponent::IsGenericCancelInputBound

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1402 · function

```
bool UAbilitySystemComponent::IsGenericCancelInputBound(int32 InputID) const
```

AST · строки 1402–1402

```
1402 Возвращает ((InputID == GenericCancelInputID) && GenericLocalCancelCallbacks.IsBound())
```

<a id="sym-616628"></a>

## UAbilitySystemComponent::TargetConfirm

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1412 · prototype

```
UE_API void UAbilitySystemComponent::TargetConfirm()
```

[Разбор связанной реализации](symbols-0614.md#sym-613929)

Комментарий исходника

```
Any active targeting actors will be told to stop and return current targeting data
```

<a id="sym-616629"></a>

## UAbilitySystemComponent::TargetCancel

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1416 · prototype

```
UE_API void UAbilitySystemComponent::TargetCancel()
```

[Разбор связанной реализации](symbols-0614.md#sym-613930)

Комментарий исходника

```
Any active targeting actors will be stopped and canceled, not returning any targeting data
```

<a id="sym-616630"></a>

## UAbilitySystemComponent::PlayMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1423 · prototype

```
UE_API float UAbilitySystemComponent::PlayMontage(UGameplayAbility * AnimatingAbility,FGameplayAbilityActivationInfo ActivationInfo,UAnimMontage * Montage,float InPlayRate,FName StartSectionName=NAME_None,float StartTimeSeconds=0.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613932)

Комментарий исходника

```
Plays a montage and handles replication and prediction based on passed in ability/activation info
```

<a id="sym-616631"></a>

## UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1425 · prototype

```
UE_API UAnimMontage * UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage(UGameplayAbility * AnimatingAbility,FGameplayAbilityActivationInfo ActivationInfo,UAnimSequenceBase * AnimAsset,FName SlotName,float BlendInTime,float BlendOutTime,float InPlayRate=1.f,float StartTimeSeconds=0.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613955)

<a id="sym-616632"></a>

## UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage_WithFractionalLoops

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1427 · prototype

```
UE_API UAnimMontage * UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage_WithFractionalLoops(UGameplayAbility * AnimatingAbility,FGameplayAbilityActivationInfo ActivationInfo,UAnimSequenceBase * AnimAsset,FName SlotName,float BlendInTime,float BlendOutTime,float InPlayRate=1.f,float StartTimeSeconds=0.0f,float PlayCount=1.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613958)

<a id="sym-616633"></a>

## UAbilitySystemComponent::PlayMontageSimulated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1430 · prototype

```
UE_API float UAbilitySystemComponent::PlayMontageSimulated(UAnimMontage * Montage,float InPlayRate,FName StartSectionName=NAME_None)
```

[Разбор связанной реализации](symbols-0614.md#sym-613935)

Комментарий исходника

```
Plays a montage without updating replication/prediction structures. Used by simulated proxies when replication tells them to play a montage.
```

<a id="sym-616634"></a>

## UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontageSimulated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1432 · prototype

```
UE_API UAnimMontage * UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontageSimulated(UAnimSequenceBase * AnimAsset,FName SlotName,float BlendInTime,float BlendOutTime,float InPlayRate=1.f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613956)

<a id="sym-616635"></a>

## UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage_WithFractionalLoopsSimulated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1434 · prototype

```
UE_API UAnimMontage * UAbilitySystemComponent::PlaySlotAnimationAsDynamicMontage_WithFractionalLoopsSimulated(UAnimSequenceBase * AnimAsset,FName SlotName,float BlendInTime,float BlendOutTime,float InPlayRate=1.f,float PlayCount=1.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613957)

<a id="sym-616636"></a>

## UAbilitySystemComponent::CurrentMontageStop

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1437 · prototype

```
UE_API void UAbilitySystemComponent::CurrentMontageStop(float OverrideBlendOutTime=-1.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613942)

Комментарий исходника

```
Stops whatever montage is currently playing. Expectation is caller should only be stopping it if they are the current animating ability (or have good reason not to check)
```

<a id="sym-616637"></a>

## UAbilitySystemComponent::StopMontageIfCurrent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1440 · prototype

```
UE_API void UAbilitySystemComponent::StopMontageIfCurrent(const UAnimMontage & Montage,float OverrideBlendOutTime=-1.0f)
```

[Разбор связанной реализации](symbols-0614.md#sym-613943)

Комментарий исходника

```
Stops current montage if it's the one given as the Montage param
```

<a id="sym-616638"></a>

## UAbilitySystemComponent::ClearAnimatingAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1443 · prototype

```
UE_API void UAbilitySystemComponent::ClearAnimatingAbility(UGameplayAbility * Ability)
```

[Разбор связанной реализации](symbols-0614.md#sym-613944)

Комментарий исходника

```
Clear the animating ability that is passed in, if it's still currently animating
```

<a id="sym-616639"></a>

## UAbilitySystemComponent::CurrentMontageJumpToSection

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1446 · prototype

```
UE_API void UAbilitySystemComponent::CurrentMontageJumpToSection(FName SectionName)
```

[Разбор связанной реализации](symbols-0614.md#sym-613945)

Комментарий исходника

```
Jumps current montage to given section. Expectation is caller should only be stopping it if they are the current animating ability (or have good reason not to check)
```

<a id="sym-616640"></a>

## UAbilitySystemComponent::CurrentMontageSetNextSectionName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1449 · prototype

```
UE_API void UAbilitySystemComponent::CurrentMontageSetNextSectionName(FName FromSectionName,FName ToSectionName)
```

[Разбор связанной реализации](symbols-0614.md#sym-613946)

Комментарий исходника

```
Sets current montages next section name. Expectation is caller should only be stopping it if they are the current animating ability (or have good reason not to check)
```

<a id="sym-616641"></a>

## UAbilitySystemComponent::CurrentMontageGetNextSectionName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1452 · prototype

```
UE_API FName UAbilitySystemComponent::CurrentMontageGetNextSectionName() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613947)

Комментарий исходника

```
Returns the next section name for the current montage.
```

<a id="sym-616642"></a>

## UAbilitySystemComponent::CurrentMontageSetPlayRate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1455 · prototype

```
UE_API void UAbilitySystemComponent::CurrentMontageSetPlayRate(float InPlayRate)
```

[Разбор связанной реализации](symbols-0614.md#sym-613948)

Комментарий исходника

```
Sets current montage's play rate
```

<a id="sym-616643"></a>

## UAbilitySystemComponent::IsAnimatingAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1458 · prototype

```
UE_API bool UAbilitySystemComponent::IsAnimatingAbility(UGameplayAbility * Ability) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613966)

Комментарий исходника

```
Returns true if the passed in ability is the current animating ability
```

<a id="sym-616644"></a>

## UAbilitySystemComponent::GetAnimatingAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1461 · prototype

```
UE_API UGameplayAbility * UAbilitySystemComponent::GetAnimatingAbility() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613967)

Комментарий исходника

```
Returns the current animating ability
```

<a id="sym-616645"></a>

## UAbilitySystemComponent::GetCurrentMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1464 · prototype

```
UE_API UAnimMontage * UAbilitySystemComponent::GetCurrentMontage() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613960)

Комментарий исходника

```
Returns montage that is currently playing
```

<a id="sym-616646"></a>

## UAbilitySystemComponent::GetCurrentMontageSectionID

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1467 · prototype

```
UE_API int32 UAbilitySystemComponent::GetCurrentMontageSectionID() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613961)

Комментарий исходника

```
Get SectionID of currently playing AnimMontage
```

<a id="sym-616647"></a>

## UAbilitySystemComponent::GetCurrentMontageSectionName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1470 · prototype

```
UE_API FName UAbilitySystemComponent::GetCurrentMontageSectionName() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613962)

Комментарий исходника

```
Get SectionName of currently playing AnimMontage
```

<a id="sym-616648"></a>

## UAbilitySystemComponent::GetCurrentMontageSectionLength

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1473 · prototype

```
UE_API float UAbilitySystemComponent::GetCurrentMontageSectionLength() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613963)

Комментарий исходника

```
Get length in time of current section
```

<a id="sym-616649"></a>

## UAbilitySystemComponent::GetCurrentMontageSectionTimeLeft

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1476 · prototype

```
UE_API float UAbilitySystemComponent::GetCurrentMontageSectionTimeLeft() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613964)

Комментарий исходника

```
Returns amount of time left in current section
```

<a id="sym-616650"></a>

## UAbilitySystemComponent::SetMontageRepAnimPositionMethod

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1479 · prototype

```
UE_API void UAbilitySystemComponent::SetMontageRepAnimPositionMethod(ERepAnimPositionMethod InMethod)
```

[Разбор связанной реализации](symbols-0614.md#sym-613965)

Комментарий исходника

```
Method to set the replication method for the position in the montage
```

<a id="sym-616651"></a>

## UAbilitySystemComponent::SetOwnerActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1497 · prototype

```
UE_API void UAbilitySystemComponent::SetOwnerActor(AActor * NewOwnerActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613785)

<a id="sym-616652"></a>

## UAbilitySystemComponent::GetOwnerActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1498 · function

```
AActor * UAbilitySystemComponent::GetOwnerActor() const
```

AST · строки 1498–1498

```
1498 Возвращает OwnerActor
```

<a id="sym-616653"></a>

## UAbilitySystemComponent::SetAvatarActor_Direct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1500 · prototype

```
UE_API void UAbilitySystemComponent::SetAvatarActor_Direct(AActor * NewAvatarActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613786)

<a id="sym-616654"></a>

## UAbilitySystemComponent::GetAvatarActor_Direct

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1501 · function

```
AActor * UAbilitySystemComponent::GetAvatarActor_Direct() const
```

AST · строки 1501–1501

```
1501 Возвращает AvatarActor
```

<a id="sym-616655"></a>

## UAbilitySystemComponent::OnRep_OwningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1504 · prototype

```
UE_API void UAbilitySystemComponent::OnRep_OwningActor()
```

[Разбор связанной реализации](symbols-0614.md#sym-613827)

<a id="sym-616656"></a>

## UAbilitySystemComponent::OnAvatarActorDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1507 · prototype

```
UE_API void UAbilitySystemComponent::OnAvatarActorDestroyed(AActor * InActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613787)

<a id="sym-616657"></a>

## UAbilitySystemComponent::OnOwnerActorDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1510 · prototype

```
UE_API void UAbilitySystemComponent::OnOwnerActorDestroyed(AActor * InActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613788)

<a id="sym-616658"></a>

## UAbilitySystemComponent::OnSpawnedAttributesEndPlayed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1513 · prototype

```
UE_API void UAbilitySystemComponent::OnSpawnedAttributesEndPlayed(AActor * InActor,EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0614.md#sym-613800)

<a id="sym-616659"></a>

## UAbilitySystemComponent::InitAbilityActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1523 · prototype

```
UE_API void UAbilitySystemComponent::InitAbilityActorInfo(AActor * InOwnerActor,AActor * InAvatarActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613823)

Комментарий исходника

```
Initialized the Abilities' ActorInfo - the structure that holds information about who we are acting on and who controls us.
     OwnerActor is the actor that logically owns this component.
	AvatarActor is what physical actor in the world we are acting on. Usually a Pawn but it could be a Tower, Building, Turret, etc, may be the same as Owner
```

<a id="sym-616660"></a>

## UAbilitySystemComponent::GetGameplayTaskAvatar

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1526 · prototype

```
UE_API AActor * UAbilitySystemComponent::GetGameplayTaskAvatar(const UGameplayTask * Task) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613758)

Комментарий исходника

```
Returns avatar actor to be used for a specific task, normally GetAvatarActor
```

<a id="sym-616661"></a>

## UAbilitySystemComponent::GetAvatarActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1529 · prototype

```
UE_API AActor * UAbilitySystemComponent::GetAvatarActor() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613759)

Комментарий исходника

```
Returns the avatar actor for this component
```

<a id="sym-616662"></a>

## UAbilitySystemComponent::SetAvatarActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1532 · prototype

```
UE_API void UAbilitySystemComponent::SetAvatarActor(AActor * InAvatarActor)
```

[Разбор связанной реализации](symbols-0614.md#sym-613825)

Комментарий исходника

```
Changes the avatar actor, leaves the owner actor the same
```

<a id="sym-616663"></a>

## UAbilitySystemComponent::OnPlayerControllerSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1535 · function

```
void UAbilitySystemComponent::OnPlayerControllerSet()
```

AST · строки 1535–1535

```
1535 Пустое тело функции.
```

<a id="sym-616664"></a>

## UAbilitySystemComponent::ClearActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1540 · prototype

```
UE_API void UAbilitySystemComponent::ClearActorInfo()
```

[Разбор связанной реализации](symbols-0614.md#sym-613826)

Комментарий исходника

```
This is called when the actor that is initialized to this system dies, this will clear that actor from this system and FGameplayAbilityActorInfo
```

<a id="sym-616665"></a>

## UAbilitySystemComponent::RefreshAbilityActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1546 · prototype

```
UE_API void UAbilitySystemComponent::RefreshAbilityActorInfo()
```

[Разбор связанной реализации](symbols-0614.md#sym-613828)

Комментарий исходника

```
This will refresh the Ability's ActorInfo structure based on the current ActorInfo. That is, AvatarActor will be the same but we will look for new
AnimInstance, MovementComponent, PlayerController, etc.
```

<a id="sym-616666"></a>

## UAbilitySystemComponent::ServerSetReplicatedEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1555 · prototype

```
UE_API void UAbilitySystemComponent::ServerSetReplicatedEvent(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey)
```

Явное объявление · строки 1555–1555

```
1555 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetReplicatedEvent_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613974)

<a id="sym-616667"></a>

## UAbilitySystemComponent::ServerSetReplicatedEventWithPayload

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1559 · prototype

```
UE_API void UAbilitySystemComponent::ServerSetReplicatedEventWithPayload(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey,FVector_NetQuantize100 VectorPayload)
```

Явное объявление · строки 1559–1559

```
1559 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetReplicatedEventWithPayload_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613975)

<a id="sym-616668"></a>

## UAbilitySystemComponent::ClientSetReplicatedEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1563 · prototype

```
UE_API void UAbilitySystemComponent::ClientSetReplicatedEvent(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

Явное объявление · строки 1563–1563

```
1563 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientSetReplicatedEvent_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613980)

<a id="sym-616669"></a>

## UAbilitySystemComponent::InvokeReplicatedEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1566 · prototype

```
UE_API bool UAbilitySystemComponent::InvokeReplicatedEvent(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey=FPredictionKey ())
```

[Разбор связанной реализации](symbols-0614.md#sym-613976)

Комментарий исходника

```
Calls local callbacks that are registered with the given Generic Replicated Event
```

<a id="sym-616670"></a>

## UAbilitySystemComponent::InvokeReplicatedEventWithPayload

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1569 · prototype

```
UE_API bool UAbilitySystemComponent::InvokeReplicatedEventWithPayload(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey,FVector_NetQuantize100 VectorPayload)
```

[Разбор связанной реализации](symbols-0614.md#sym-613977)

Комментарий исходника

```
Calls local callbacks that are registered with the given Generic Replicated Event
```

<a id="sym-616671"></a>

## UAbilitySystemComponent::ServerSetReplicatedTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1573 · prototype

```
UE_API void UAbilitySystemComponent::ServerSetReplicatedTargetData(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,const FGameplayAbilityTargetDataHandle & ReplicatedTargetDataHandle,FGameplayTag ApplicationTag,FPredictionKey CurrentPredictionKey)
```

Явное объявление · строки 1573–1573

```
1573 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetReplicatedTargetData_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613981)

<a id="sym-616672"></a>

## UAbilitySystemComponent::ServerSetReplicatedTargetDataCancelled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1577 · prototype

```
UE_API void UAbilitySystemComponent::ServerSetReplicatedTargetDataCancelled(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FPredictionKey CurrentPredictionKey)
```

Явное объявление · строки 1577–1577

```
1577 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetReplicatedTargetDataCancelled_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613983)

<a id="sym-616673"></a>

## UAbilitySystemComponent::ConfirmAbilityTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1580 · prototype

```
UE_API void UAbilitySystemComponent::ConfirmAbilityTargetData(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,const FGameplayAbilityTargetDataHandle & TargetData,const FGameplayTag & ApplicationTag)
```

[Разбор связанной реализации](symbols-0614.md#sym-613968)

Комментарий исходника

```
Sets the current target data and calls applicable callbacks
```

<a id="sym-616674"></a>

## UAbilitySystemComponent::CancelAbilityTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1583 · prototype

```
UE_API void UAbilitySystemComponent::CancelAbilityTargetData(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613969)

Комментарий исходника

```
Cancels the ability target data and calls callbacks
```

<a id="sym-616675"></a>

## UAbilitySystemComponent::ConsumeAllReplicatedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1586 · prototype

```
UE_API void UAbilitySystemComponent::ConsumeAllReplicatedData(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613970)

Комментарий исходника

```
Deletes all cached ability client data (Was: ConsumeAbilityTargetData)
```

<a id="sym-616676"></a>

## UAbilitySystemComponent::ConsumeClientReplicatedTargetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1588 · prototype

```
UE_API void UAbilitySystemComponent::ConsumeClientReplicatedTargetData(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613971)

Комментарий исходника

```
Consumes cached TargetData from client (only TargetData)
```

<a id="sym-616677"></a>

## UAbilitySystemComponent::ConsumeGenericReplicatedEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1591 · prototype

```
UE_API void UAbilitySystemComponent::ConsumeGenericReplicatedEvent(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613972)

Комментарий исходника

```
Consumes the given Generic Replicated Event (unsets it).
```

<a id="sym-616678"></a>

## UAbilitySystemComponent::GetReplicatedDataOfGenericReplicatedEvent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1594 · prototype

```
UE_API FAbilityReplicatedData UAbilitySystemComponent::GetReplicatedDataOfGenericReplicatedEvent(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613973)

Комментарий исходника

```
Gets replicated data of the given Generic Replicated Event.
```

<a id="sym-616679"></a>

## UAbilitySystemComponent::CallAllReplicatedDelegatesIfSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1597 · prototype

```
UE_API void UAbilitySystemComponent::CallAllReplicatedDelegatesIfSet(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613985)

Комментарий исходника

```
Calls any Replicated delegates that have been sent (TargetData or Generic Replicated Events). Note this can be dangerous if multiple places in an ability register events and then call this function.
```

<a id="sym-616680"></a>

## UAbilitySystemComponent::CallReplicatedTargetDataDelegatesIfSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1600 · prototype

```
UE_API bool UAbilitySystemComponent::CallReplicatedTargetDataDelegatesIfSet(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613986)

Комментарий исходника

```
Calls the TargetData Confirm/Cancel events if they have been sent.
```

<a id="sym-616681"></a>

## UAbilitySystemComponent::CallReplicatedEventDelegateIfSet

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1603 · prototype

```
UE_API bool UAbilitySystemComponent::CallReplicatedEventDelegateIfSet(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613987)

Комментарий исходника

```
Calls a given Generic Replicated Event delegate if the event has already been sent
```

<a id="sym-616682"></a>

## UAbilitySystemComponent::CallOrAddReplicatedDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1606 · prototype

```
UE_API bool UAbilitySystemComponent::CallOrAddReplicatedDelegate(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey,FSimpleMulticastDelegate::FDelegate Delegate)
```

[Разбор связанной реализации](symbols-0614.md#sym-613988)

Комментарий исходника

```
Calls passed in delegate if the Client Event has already been sent. If not, it adds the delegate to our multicast callback that will fire when it does.
```

<a id="sym-616683"></a>

## UAbilitySystemComponent::AbilityTargetDataSetDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1609 · prototype

```
UE_API FAbilityTargetDataSetDelegate & UAbilitySystemComponent::AbilityTargetDataSetDelegate(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613989)

Комментарий исходника

```
Returns TargetDataSet delegate for a given Ability/PredictionKey pair
```

<a id="sym-616684"></a>

## UAbilitySystemComponent::AbilityTargetDataCancelledDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1612 · prototype

```
UE_API FSimpleMulticastDelegate & UAbilitySystemComponent::AbilityTargetDataCancelledDelegate(FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613990)

Комментарий исходника

```
Returns TargetData Cancelled delegate for a given Ability/PredictionKey pair
```

<a id="sym-616685"></a>

## UAbilitySystemComponent::AbilityReplicatedEventDelegate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1615 · prototype

```
UE_API FSimpleMulticastDelegate & UAbilitySystemComponent::AbilityReplicatedEventDelegate(EAbilityGenericReplicatedEvent::Type EventType,FGameplayAbilitySpecHandle AbilityHandle,FPredictionKey AbilityOriginalPredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613991)

Комментарий исходника

```
Returns Generic Replicated Event for a given Ability/PredictionKey pair
```

<a id="sym-616686"></a>

## UAbilitySystemComponent::ServerSetInputPressed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1619 · prototype

```
UE_API void UAbilitySystemComponent::ServerSetInputPressed(FGameplayAbilitySpecHandle AbilityHandle)
```

Явное объявление · строки 1619–1619

```
1619 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetInputPressed_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613919)

<a id="sym-616687"></a>

## UAbilitySystemComponent::ServerSetInputReleased

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1622 · prototype

```
UE_API void UAbilitySystemComponent::ServerSetInputReleased(FGameplayAbilitySpecHandle AbilityHandle)
```

Явное объявление · строки 1622–1622

```
1622 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetInputReleased_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613920)

<a id="sym-616688"></a>

## UAbilitySystemComponent::AbilitySpecInputPressed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1625 · prototype

```
UE_API void UAbilitySystemComponent::AbilitySpecInputPressed(FGameplayAbilitySpec & Spec)
```

[Разбор связанной реализации](symbols-0614.md#sym-613923)

Комментарий исходника

```
Called on local player always. Called on server only if bReplicateInputDirectly is set on the GameplayAbility.
```

<a id="sym-616689"></a>

## UAbilitySystemComponent::AbilitySpecInputReleased

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1628 · prototype

```
UE_API void UAbilitySystemComponent::AbilitySpecInputReleased(FGameplayAbilitySpec & Spec)
```

[Разбор связанной реализации](symbols-0614.md#sym-613924)

Комментарий исходника

```
Called on local player always. Called on server only if bReplicateInputDirectly is set on the GameplayAbility.
```

<a id="sym-616690"></a>

## UAbilitySystemComponent::InitializeComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1634 · prototype

```
UE_API void UAbilitySystemComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0614.md#sym-613819)

<a id="sym-616691"></a>

## UAbilitySystemComponent::UninitializeComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1635 · prototype

```
UE_API void UAbilitySystemComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0614.md#sym-613820)

<a id="sym-616692"></a>

## UAbilitySystemComponent::OnComponentDestroyed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1636 · prototype

```
UE_API void UAbilitySystemComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0614.md#sym-613821)

<a id="sym-616693"></a>

## UAbilitySystemComponent::GetShouldTick

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1637 · prototype

```
UE_API bool UAbilitySystemComponent::GetShouldTick() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613824)

<a id="sym-616694"></a>

## UAbilitySystemComponent::TickComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1638 · prototype

```
UE_API void UAbilitySystemComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0614.md#sym-613822)

<a id="sym-616695"></a>

## UAbilitySystemComponent::ReplicateSubobjects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1639 · prototype

```
UE_API bool UAbilitySystemComponent::ReplicateSubobjects(class UActorChannel * Channel,class FOutBunch * Bunch,FReplicationFlags * RepFlags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613738)

<a id="sym-616696"></a>

## UAbilitySystemComponent::ForceReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1641 · prototype

```
UE_API void UAbilitySystemComponent::ForceReplication()
```

[Разбор связанной реализации](symbols-0614.md#sym-613736)

Комментарий исходника

```
Force owning actor to update it's replication, to make sure that gameplay cues get sent down quickly. Override to change how aggressive this is
```

<a id="sym-616697"></a>

## UAbilitySystemComponent::PreNetReceive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1642 · prototype

```
UE_API void UAbilitySystemComponent::PreNetReceive()
```

[Разбор связанной реализации](symbols-0614.md#sym-613739)

<a id="sym-616698"></a>

## UAbilitySystemComponent::PostNetReceive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1643 · prototype

```
UE_API void UAbilitySystemComponent::PostNetReceive()
```

[Разбор связанной реализации](symbols-0614.md#sym-613740)

<a id="sym-616699"></a>

## UAbilitySystemComponent::OnRegister

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1644 · prototype

```
UE_API void UAbilitySystemComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0614.md#sym-613610)

<a id="sym-616700"></a>

## UAbilitySystemComponent::OnUnregister

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1645 · prototype

```
UE_API void UAbilitySystemComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0614.md#sym-613611)

<a id="sym-616701"></a>

## UAbilitySystemComponent::ReadyForReplication

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1646 · prototype

```
UE_API void UAbilitySystemComponent::ReadyForReplication()
```

[Разбор связанной реализации](symbols-0614.md#sym-613616)

<a id="sym-616702"></a>

## UAbilitySystemComponent::BeginPlay

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1647 · prototype

```
UE_API void UAbilitySystemComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0614.md#sym-613612)

<a id="sym-616703"></a>

## UAbilitySystemComponent::Serialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1648 · prototype

```
UE_API void UAbilitySystemComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0614.md#sym-613613)

<a id="sym-616704"></a>

## UAbilitySystemComponent::GetLifetimeReplicatedProps

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1651 · prototype

```
UE_API void UAbilitySystemComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613732)

<a id="sym-616705"></a>

## UAbilitySystemComponent::GetReplicatedCustomConditionState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1652 · prototype

```
UE_API void UAbilitySystemComponent::GetReplicatedCustomConditionState(FCustomPropertyConditionState & OutActiveState) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613733)

<a id="sym-616706"></a>

## UAbilitySystemComponent::UpdateActiveGameplayEffectsReplicationCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1654 · prototype

```
UE_API void UAbilitySystemComponent::UpdateActiveGameplayEffectsReplicationCondition()
```

[Разбор связанной реализации](symbols-0614.md#sym-613734)

<a id="sym-616707"></a>

## UAbilitySystemComponent::UpdateMinimalReplicationGameplayCuesCondition

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1655 · prototype

```
UE_API void UAbilitySystemComponent::UpdateMinimalReplicationGameplayCuesCondition()
```

[Разбор связанной реализации](symbols-0614.md#sym-613735)

<a id="sym-616708"></a>

## UAbilitySystemComponent::GetReplicatedInstancedAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1683 · function

```
const TArray<UGameplayAbility * > & UAbilitySystemComponent::GetReplicatedInstancedAbilities() const
```

Границы Ctags · строки 1683–1683

```
1683 Возвращает AllReplicatedInstancedAbilities
```

<a id="sym-616709"></a>

## UAbilitySystemComponent::AddReplicatedInstancedAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1686 · prototype

```
void UAbilitySystemComponent::AddReplicatedInstancedAbility(UGameplayAbility * GameplayAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613797)

Комментарий исходника

```
Add a gameplay ability associated to this component
```

<a id="sym-616710"></a>

## UAbilitySystemComponent::RemoveReplicatedInstancedAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1689 · prototype

```
UE_API void UAbilitySystemComponent::RemoveReplicatedInstancedAbility(UGameplayAbility * GameplayAbility)
```

[Разбор связанной реализации](symbols-0614.md#sym-613798)

Комментарий исходника

```
Remove a gameplay ability associated to this component
```

<a id="sym-616711"></a>

## UAbilitySystemComponent::RemoveAllReplicatedInstancedAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1692 · prototype

```
UE_API void UAbilitySystemComponent::RemoveAllReplicatedInstancedAbilities()
```

[Разбор связанной реализации](symbols-0614.md#sym-613799)

Комментарий исходника

```
Unregister all the gameplay abilities of this component
```

<a id="sym-616712"></a>

## UAbilitySystemComponent::OnGiveAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1695 · prototype

```
UE_API void UAbilitySystemComponent::OnGiveAbility(FGameplayAbilitySpec & AbilitySpec)
```

[Разбор связанной реализации](symbols-0614.md#sym-613837)

Комментарий исходника

```
Will be called from GiveAbility or from OnRep. Initializes events (triggers and inputs) with the given ability
```

<a id="sym-616713"></a>

## UAbilitySystemComponent::OnRemoveAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1698 · prototype

```
UE_API void UAbilitySystemComponent::OnRemoveAbility(FGameplayAbilitySpec & AbilitySpec)
```

[Разбор связанной реализации](symbols-0614.md#sym-613839)

Комментарий исходника

```
Will be called from RemoveAbility or from OnRep. Unbinds inputs with the given ability
```

<a id="sym-616714"></a>

## UAbilitySystemComponent::CheckForClearedAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1701 · prototype

```
UE_API void UAbilitySystemComponent::CheckForClearedAbilities()
```

[Разбор связанной реализации](symbols-0614.md#sym-613841)

Комментарий исходника

```
Called from ClearAbility, ClearAllAbilities or OnRep. Clears any triggers that should no longer exist.
```

<a id="sym-616715"></a>

## UAbilitySystemComponent::CancelAbilitySpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1704 · prototype

```
UE_API void UAbilitySystemComponent::CancelAbilitySpec(FGameplayAbilitySpec & Spec,UGameplayAbility * Ignore)
```

[Разбор связанной реализации](symbols-0614.md#sym-613863)

Комментарий исходника

```
Cancel a specific ability spec
```

<a id="sym-616716"></a>

## UAbilitySystemComponent::CreateNewInstanceOfAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1707 · prototype

```
UE_API UGameplayAbility * UAbilitySystemComponent::CreateNewInstanceOfAbility(FGameplayAbilitySpec & Spec,const UGameplayAbility * Ability)
```

[Разбор связанной реализации](symbols-0614.md#sym-613857)

Комментарий исходника

```
Creates a new instance of an ability, storing it in the spec
```

<a id="sym-616717"></a>

## UAbilitySystemComponent::OnRep_ActivateAbilities

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1722 · prototype

```
UE_API void UAbilitySystemComponent::OnRep_ActivateAbilities()
```

[Разбор связанной реализации](symbols-0614.md#sym-613872)

<a id="sym-616718"></a>

## UAbilitySystemComponent::ServerTryActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1725 · prototype

```
UE_API void UAbilitySystemComponent::ServerTryActivateAbility(FGameplayAbilitySpecHandle AbilityToActivate,bool InputPressed,FPredictionKey PredictionKey)
```

Явное объявление · строки 1725–1725

```
1725 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerTryActivateAbility_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613881)

<a id="sym-616719"></a>

## UAbilitySystemComponent::ServerTryActivateAbilityWithEventData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1728 · prototype

```
UE_API void UAbilitySystemComponent::ServerTryActivateAbilityWithEventData(FGameplayAbilitySpecHandle AbilityToActivate,bool InputPressed,FPredictionKey PredictionKey,FGameplayEventData TriggerEventData)
```

Явное объявление · строки 1728–1728

```
1728 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerTryActivateAbilityWithEventData_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613883)

<a id="sym-616720"></a>

## UAbilitySystemComponent::ClientTryActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1731 · prototype

```
UE_API void UAbilitySystemComponent::ClientTryActivateAbility(FGameplayAbilitySpecHandle AbilityToActivate)
```

Явное объявление · строки 1731–1731

```
1731 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientTryActivateAbility_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613885)

<a id="sym-616721"></a>

## UAbilitySystemComponent::RemoteEndOrCancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1734 · prototype

```
UE_API void UAbilitySystemComponent::RemoteEndOrCancelAbility(FGameplayAbilitySpecHandle AbilityToEnd,FGameplayAbilityActivationInfo ActivationInfo,bool bWasCanceled)
```

[Разбор связанной реализации](symbols-0614.md#sym-613888)

Комментарий исходника

```
Called by ServerEndAbility and ClientEndAbility; avoids code duplication.
```

<a id="sym-616722"></a>

## UAbilitySystemComponent::ServerEndAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1737 · prototype

```
UE_API void UAbilitySystemComponent::ServerEndAbility(FGameplayAbilitySpecHandle AbilityToEnd,FGameplayAbilityActivationInfo ActivationInfo,FPredictionKey PredictionKey)
```

Явное объявление · строки 1737–1737

```
1737 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerEndAbility_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613890)

<a id="sym-616723"></a>

## UAbilitySystemComponent::ClientEndAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1740 · prototype

```
UE_API void UAbilitySystemComponent::ClientEndAbility(FGameplayAbilitySpecHandle AbilityToEnd,FGameplayAbilityActivationInfo ActivationInfo)
```

Явное объявление · строки 1740–1740

```
1740 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientEndAbility_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613892)

<a id="sym-616724"></a>

## UAbilitySystemComponent::ServerCancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1743 · prototype

```
UE_API void UAbilitySystemComponent::ServerCancelAbility(FGameplayAbilitySpecHandle AbilityToCancel,FGameplayAbilityActivationInfo ActivationInfo)
```

Явное объявление · строки 1743–1743

```
1743 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerCancelAbility_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613893)

<a id="sym-616725"></a>

## UAbilitySystemComponent::ClientCancelAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1746 · prototype

```
UE_API void UAbilitySystemComponent::ClientCancelAbility(FGameplayAbilitySpecHandle AbilityToCancel,FGameplayAbilityActivationInfo ActivationInfo)
```

Явное объявление · строки 1746–1746

```
1746 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientCancelAbility_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613895)

<a id="sym-616726"></a>

## UAbilitySystemComponent::ClientActivateAbilityFailed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1749 · prototype

```
UE_API void UAbilitySystemComponent::ClientActivateAbilityFailed(FGameplayAbilitySpecHandle AbilityToActivate,int16 PredictionKey)
```

Явное объявление · строки 1749–1749

```
1749 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientActivateAbilityFailed_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613896)

<a id="sym-616727"></a>

## UAbilitySystemComponent::OnClientActivateAbilityCaughtUp

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1754 · prototype

```
UE_API void UAbilitySystemComponent::OnClientActivateAbilityCaughtUp(FGameplayAbilitySpecHandle AbilityToActivate,FPredictionKey::KeyType PredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613897)

<a id="sym-616728"></a>

## UAbilitySystemComponent::ClientActivateAbilitySucceed

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1757 · prototype

```
UE_API void UAbilitySystemComponent::ClientActivateAbilitySucceed(FGameplayAbilitySpecHandle AbilityToActivate,FPredictionKey PredictionKey)
```

Явное объявление · строки 1757–1757

```
1757 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientActivateAbilitySucceed_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613898)

<a id="sym-616729"></a>

## UAbilitySystemComponent::ClientActivateAbilitySucceedWithEventData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1760 · prototype

```
UE_API void UAbilitySystemComponent::ClientActivateAbilitySucceedWithEventData(FGameplayAbilitySpecHandle AbilityToActivate,FPredictionKey PredictionKey,FGameplayEventData TriggerEventData)
```

Явное объявление · строки 1760–1760

```
1760 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientActivateAbilitySucceedWithEventData_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0614.md#sym-613899)

<a id="sym-616730"></a>

## UAbilitySystemComponent::InternalServerTryActivateAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1763 · prototype

```
UE_API void UAbilitySystemComponent::InternalServerTryActivateAbility(FGameplayAbilitySpecHandle AbilityToActivate,bool InputPressed,const FPredictionKey & PredictionKey,const FGameplayEventData * TriggerEventData)
```

[Разбор связанной реализации](symbols-0614.md#sym-613886)

Комментарий исходника

```
Implementation of ServerTryActivateAbility
```

<a id="sym-616731"></a>

## UAbilitySystemComponent::OnPredictiveMontageRejected

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1766 · prototype

```
UE_API void UAbilitySystemComponent::OnPredictiveMontageRejected(UAnimMontage * PredictiveMontage)
```

[Разбор связанной реализации](symbols-0614.md#sym-613939)

Комментарий исходника

```
Called when a prediction key that played a montage is rejected
```

<a id="sym-616732"></a>

## UAbilitySystemComponent::AnimMontage_UpdateReplicatedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1769 · prototype

```
UE_API void UAbilitySystemComponent::AnimMontage_UpdateReplicatedData()
```

[Разбор связанной реализации](symbols-0614.md#sym-613936)

Комментарий исходника

```
Copy LocalAnimMontageInfo into RepAnimMontageInfo
```

<a id="sym-616733"></a>

## UAbilitySystemComponent::AnimMontage_UpdateReplicatedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1770 · prototype

```
UE_API void UAbilitySystemComponent::AnimMontage_UpdateReplicatedData(FGameplayAbilityRepAnimMontage & OutRepAnimMontageInfo)
```

[Разбор связанной реализации](symbols-0614.md#sym-613937)

<a id="sym-616734"></a>

## UAbilitySystemComponent::AnimMontage_UpdateForcedPlayFlags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1773 · prototype

```
UE_API void UAbilitySystemComponent::AnimMontage_UpdateForcedPlayFlags(FGameplayAbilityRepAnimMontage & OutRepAnimMontageInfo)
```

[Разбор связанной реализации](symbols-0614.md#sym-613938)

Комментарий исходника

```
Copy over playing flags for duplicate animation data
```

<a id="sym-616735"></a>

## UAbilitySystemComponent::SetRepAnimMontageInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1780 · prototype

```
UE_API void UAbilitySystemComponent::SetRepAnimMontageInfo(const FGameplayAbilityRepAnimMontage & NewRepAnimMontageInfo)
```

[Разбор связанной реализации](symbols-0614.md#sym-613807)

<a id="sym-616736"></a>

## UAbilitySystemComponent::GetRepAnimMontageInfo_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1781 · prototype

```
UE_API FGameplayAbilityRepAnimMontage & UAbilitySystemComponent::GetRepAnimMontageInfo_Mutable()
```

[Разбор связанной реализации](symbols-0614.md#sym-613808)

<a id="sym-616737"></a>

## UAbilitySystemComponent::GetRepAnimMontageInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1782 · prototype

```
UE_API const FGameplayAbilityRepAnimMontage & UAbilitySystemComponent::GetRepAnimMontageInfo() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613809)

<a id="sym-616738"></a>

## UAbilitySystemComponent::OnRep_ReplicatedAnimMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1797 · prototype

```
UE_API void UAbilitySystemComponent::OnRep_ReplicatedAnimMontage()
```

[Разбор связанной реализации](symbols-0614.md#sym-613941)

<a id="sym-616739"></a>

## UAbilitySystemComponent::IsReadyForReplicatedMontage

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1800 · prototype

```
UE_API bool UAbilitySystemComponent::IsReadyForReplicatedMontage()
```

[Разбор связанной реализации](symbols-0614.md#sym-613940)

Комментарий исходника

```
Returns true if we are ready to handle replicated montage information
```

<a id="sym-616740"></a>

## UAbilitySystemComponent::ServerCurrentMontageSetNextSectionName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1804 · prototype

```
UE_API void UAbilitySystemComponent::ServerCurrentMontageSetNextSectionName(UAnimSequenceBase * ClientAnimation,float ClientPosition,FName SectionName,FName NextSectionName)
```

Комментарий исходника

```
RPC function called from CurrentMontageSetNextSectionName, replicates to other clients
```

<a id="sym-616741"></a>

## UAbilitySystemComponent::ServerCurrentMontageJumpToSectionName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1808 · prototype

```
UE_API void UAbilitySystemComponent::ServerCurrentMontageJumpToSectionName(UAnimSequenceBase * ClientAnimation,FName SectionName)
```

Комментарий исходника

```
RPC function called from CurrentMontageJumpToSection, replicates to other clients
```

<a id="sym-616742"></a>

## UAbilitySystemComponent::ServerCurrentMontageSetPlayRate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1812 · prototype

```
UE_API void UAbilitySystemComponent::ServerCurrentMontageSetPlayRate(UAnimSequenceBase * ClientAnimation,float InPlayRate)
```

Комментарий исходника

```
RPC function called from CurrentMontageSetPlayRate, replicates to other clients
```

<a id="sym-616743"></a>

## UAbilitySystemComponent::MonitoredTagChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1821 · prototype

```
UE_API void UAbilitySystemComponent::MonitoredTagChanged(const FGameplayTag Tag,int32 NewCount)
```

[Разбор связанной реализации](symbols-0614.md#sym-613910)

Комментарий исходника

```
Callback that is called when an owned tag bound to an ability changes
```

<a id="sym-616744"></a>

## UAbilitySystemComponent::HasNetworkAuthorityToActivateTriggeredAbility

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1824 · prototype

```
UE_API bool UAbilitySystemComponent::HasNetworkAuthorityToActivateTriggeredAbility(const FGameplayAbilitySpec & Spec) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613911)

Комментарий исходника

```
Returns true if the specified ability should be activated from an event in this network mode
```

<a id="sym-616745"></a>

## UAbilitySystemComponent::AddGameplayCue_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1827 · prototype

```
UE_API void UAbilitySystemComponent::AddGameplayCue_Internal(const FGameplayTag GameplayCueTag,FGameplayEffectContextHandle & EffectContext,FActiveGameplayCueContainer & GameplayCueContainer)
```

[Разбор связанной реализации](symbols-0614.md#sym-613702)

Комментарий исходника

```
Internal gameplay cue functions
```

<a id="sym-616746"></a>

## UAbilitySystemComponent::AddGameplayCue_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1828 · prototype

```
UE_API void UAbilitySystemComponent::AddGameplayCue_Internal(const FGameplayTag GameplayCueTag,const FGameplayCueParameters & GameplayCueParameters,FActiveGameplayCueContainer & GameplayCueContainer)
```

[Разбор связанной реализации](symbols-0614.md#sym-613703)

<a id="sym-616747"></a>

## UAbilitySystemComponent::RemoveGameplayCue_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1829 · prototype

```
UE_API void UAbilitySystemComponent::RemoveGameplayCue_Internal(const FGameplayTag GameplayCueTag,FActiveGameplayCueContainer & GameplayCueContainer)
```

[Разбор связанной реализации](symbols-0614.md#sym-613706)

<a id="sym-616748"></a>

## UAbilitySystemComponent::SetNumericAttribute_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1832 · prototype

```
UE_API void UAbilitySystemComponent::SetNumericAttribute_Internal(const FGameplayAttribute & Attribute,float & NewFloatValue)
```

[Разбор связанной реализации](symbols-0614.md#sym-613628)

Комментарий исходника

```
Actually pushes the final attribute value to the attribute set's property. Should not be called by outside code since this does not go through the attribute aggregator system.
```

<a id="sym-616749"></a>

## UAbilitySystemComponent::HasNetworkAuthorityToApplyGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1834 · prototype

```
UE_API bool UAbilitySystemComponent::HasNetworkAuthorityToApplyGameplayEffect(FPredictionKey PredictionKey) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613625)

<a id="sym-616750"></a>

## UAbilitySystemComponent::ExecutePeriodicEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1836 · prototype

```
UE_API void UAbilitySystemComponent::ExecutePeriodicEffect(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613668)

<a id="sym-616751"></a>

## UAbilitySystemComponent::ExecuteGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1838 · prototype

```
UE_API void UAbilitySystemComponent::ExecuteGameplayEffect(FGameplayEffectSpec & Spec,FPredictionKey PredictionKey)
```

[Разбор связанной реализации](symbols-0614.md#sym-613669)

<a id="sym-616752"></a>

## UAbilitySystemComponent::CheckDurationExpired

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1840 · prototype

```
UE_API void UAbilitySystemComponent::CheckDurationExpired(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613670)

<a id="sym-616753"></a>

## UAbilitySystemComponent::GetAbilityActiveTasks

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1842 · prototype

```
UE_API TArray<TObjectPtr<UGameplayTask>> & UAbilitySystemComponent::GetAbilityActiveTasks(UGameplayAbility * Ability)
```

[Разбор связанной реализации](symbols-0614.md#sym-613757)

<a id="sym-616754"></a>

## UAbilitySystemComponent::RemoveActiveGameplayEffect_AllowClientRemoval

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1845 · prototype

```
UE_API void UAbilitySystemComponent::RemoveActiveGameplayEffect_AllowClientRemoval(FActiveGameplayEffectHandle Handle,int32 StacksToRemove=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613674)

Комментарий исходника

```
A version of RemoveActiveGameplayEffect that allows us to remove it even when we don't have authority
```

<a id="sym-616755"></a>

## UAbilitySystemComponent::OnCaughtUpActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1847 · prototype

```
UE_API void UAbilitySystemComponent::OnCaughtUpActiveGameplayEffect(FActiveGameplayEffectHandle Handle,int32 StacksToRemove=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613676)

<a id="sym-616756"></a>

## UAbilitySystemComponent::OnRejectedActiveGameplayEffect

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1849 · prototype

```
UE_API void UAbilitySystemComponent::OnRejectedActiveGameplayEffect(FActiveGameplayEffectHandle Handle,int32 StacksToRemove=-1)
```

[Разбор связанной реализации](symbols-0614.md#sym-613675)

<a id="sym-616757"></a>

## UAbilitySystemComponent::OnPredictiveGameplayEffectStackCaughtUp

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1851 · prototype

```
UE_API void UAbilitySystemComponent::OnPredictiveGameplayEffectStackCaughtUp(FActiveGameplayEffectHandle Handle)
```

[Разбор связанной реализации](symbols-0614.md#sym-613677)

<a id="sym-616758"></a>

## UAbilitySystemComponent::SetBlockedAbilityBindings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1868 · prototype

```
UE_API void UAbilitySystemComponent::SetBlockedAbilityBindings(const TArray<uint8> & NewBlockedAbilityBindings)
```

[Разбор связанной реализации](symbols-0614.md#sym-613810)

<a id="sym-616759"></a>

## UAbilitySystemComponent::GetBlockedAbilityBindings_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1869 · prototype

```
UE_API TArray<uint8> & UAbilitySystemComponent::GetBlockedAbilityBindings_Mutable()
```

[Разбор связанной реализации](symbols-0614.md#sym-613811)

<a id="sym-616760"></a>

## UAbilitySystemComponent::GetBlockedAbilityBindings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1870 · prototype

```
UE_API const TArray<uint8> & UAbilitySystemComponent::GetBlockedAbilityBindings() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613812)

<a id="sym-616761"></a>

## UAbilitySystemComponent::DebugCyclicAggregatorBroadcasts

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1872 · prototype

```
UE_API void UAbilitySystemComponent::DebugCyclicAggregatorBroadcasts(struct FAggregator * Aggregator)
```

[Разбор связанной реализации](symbols-0614.md#sym-613761)

<a id="sym-616762"></a>

## UAbilitySystemComponent::SetMinimalReplicationTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1878 · prototype

```
UE_API void UAbilitySystemComponent::SetMinimalReplicationTags(const FMinimalReplicationTagCountMap & NewMinimalReplicationTags)
```

[Разбор связанной реализации](symbols-0614.md#sym-613813)

<a id="sym-616763"></a>

## UAbilitySystemComponent::GetMinimalReplicationTags_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1879 · prototype

```
UE_API FMinimalReplicationTagCountMap & UAbilitySystemComponent::GetMinimalReplicationTags_Mutable()
```

[Разбор связанной реализации](symbols-0614.md#sym-613814)

<a id="sym-616764"></a>

## UAbilitySystemComponent::GetMinimalReplicationTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1880 · prototype

```
UE_API const FMinimalReplicationTagCountMap & UAbilitySystemComponent::GetMinimalReplicationTags() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613815)

<a id="sym-616765"></a>

## UAbilitySystemComponent::GetReplicatedLooseTags_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1882 · prototype

```
UE_API FMinimalReplicationTagCountMap & UAbilitySystemComponent::GetReplicatedLooseTags_Mutable()
```

[Разбор связанной реализации](symbols-0614.md#sym-613816)

<a id="sym-616766"></a>

## UAbilitySystemComponent::GetReplicatedLooseTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1883 · prototype

```
UE_API const FMinimalReplicationTagCountMap & UAbilitySystemComponent::GetReplicatedLooseTags() const
```

[Разбор связанной реализации](symbols-0614.md#sym-613817)

<a id="sym-616767"></a>

## UAbilitySystemComponent::ResetTagMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1885 · prototype

```
UE_API void UAbilitySystemComponent::ResetTagMap()
```

[Разбор связанной реализации](symbols-0614.md#sym-613662)

<a id="sym-616768"></a>

## UAbilitySystemComponent::NotifyTagMap_StackCountChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1887 · prototype

```
UE_API void UAbilitySystemComponent::NotifyTagMap_StackCountChange(const FGameplayTagContainer & Container)
```

[Разбор связанной реализации](symbols-0614.md#sym-613663)

<a id="sym-616769"></a>

## UAbilitySystemComponent::OnTagUpdated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1889 · function

```
void UAbilitySystemComponent::OnTagUpdated(const FGameplayTag & Tag,bool TagExists)
```

Границы Ctags · строки 1889–1889

```
1889 Пустое тело функции.
```

<a id="sym-616770"></a>

## UAbilitySystemComponent::GetAttributeSubobject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1891 · prototype

```
UE_API const UAttributeSet * UAbilitySystemComponent::GetAttributeSubobject(const TSubclassOf<UAttributeSet> AttributeClass) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613605)

<a id="sym-616771"></a>

## UAbilitySystemComponent::GetAttributeSubobjectChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1892 · prototype

```
UE_API const UAttributeSet * UAbilitySystemComponent::GetAttributeSubobjectChecked(const TSubclassOf<UAttributeSet> AttributeClass) const
```

[Разбор связанной реализации](symbols-0614.md#sym-613604)

<a id="sym-616772"></a>

## UAbilitySystemComponent::GetOrCreateAttributeSubobject

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1893 · prototype

```
UE_API const UAttributeSet * UAbilitySystemComponent::GetOrCreateAttributeSubobject(TSubclassOf<UAttributeSet> AttributeClass)
```

[Разбор связанной реализации](symbols-0614.md#sym-613603)

<a id="sym-616773"></a>

## UAbilitySystemComponent::UpdateTagMapSingle_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1895 · prototype

```
UE_API void UAbilitySystemComponent::UpdateTagMapSingle_Internal(const FGameplayTag & Tag,int32 CountDelta,EGameplayTagReplicationState TagRepState)
```

[Разбор связанной реализации](symbols-0614.md#sym-613649)

<a id="sym-616774"></a>

## UAbilitySystemComponent::UpdateTagMap_Internal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1896 · prototype

```
UE_API void UAbilitySystemComponent::UpdateTagMap_Internal(const FGameplayTagContainer & Container,int32 CountDelta,EGameplayTagReplicationState TagRepState)
```

[Разбор связанной реализации](symbols-0614.md#sym-613650)

<a id="sym-616775"></a>

## UAbilitySystemComponent::GetSpawnedAttributes_Mutable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1912 · prototype

```
UE_API TArray<TObjectPtr<UAttributeSet>> & UAbilitySystemComponent::GetSpawnedAttributes_Mutable()
```

[Разбор связанной реализации](symbols-0614.md#sym-613794)

<a id="sym-616776"></a>

## UAbilitySystemComponent::SetSpawnedAttributesListDirty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1915 · prototype

```
UE_API void UAbilitySystemComponent::SetSpawnedAttributesListDirty()
```

[Разбор связанной реализации](symbols-0614.md#sym-613793)

Комментарий исходника

```
Needs to be called when modifying the SpawnedAttributes array for changes to be replicated
```

<a id="sym-616777"></a>

## UAbilitySystemComponent::RegisterAbilityTriggers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1925 · prototype

```
void UAbilitySystemComponent::RegisterAbilityTriggers(const FGameplayAbilitySpec & Spec,TConstArrayView<FAbilityTriggerData> AbilityTriggers)
```

[Разбор связанной реализации](symbols-0614.md#sym-613838)

<a id="sym-616778"></a>

## UAbilitySystemComponent::UnregisterAbilityTriggers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1926 · prototype

```
void UAbilitySystemComponent::UnregisterAbilityTriggers(const FGameplayAbilitySpec & Spec,TConstArrayView<FAbilityTriggerData> AbilityTriggers)
```

[Разбор связанной реализации](symbols-0614.md#sym-613840)

<a id="sym-616779"></a>

## UAbilitySystemComponent::OnRep_SpawnedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1935 · prototype

```
UE_API void UAbilitySystemComponent::OnRep_SpawnedAttributes(const TArray<UAttributeSet * > & PreviousSpawnedAttributes)
```

[Разбор связанной реализации](symbols-0614.md#sym-613796)

<a id="sym-616780"></a>

## UAbilitySystemComponent::CacheIsNetSimulated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1949 · prototype

```
UE_API void UAbilitySystemComponent::CacheIsNetSimulated()
```

[Разбор связанной реализации](symbols-0614.md#sym-613617)

Комментарий исходника

```
Caches the flags that indicate whether this component has network authority.
```

<a id="sym-616781"></a>

## UAbilitySystemComponent::FAbilityListLockActiveChange::FAbilityListLockActiveChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1959 · function

```
UAbilitySystemComponent::FAbilityListLockActiveChange::FAbilityListLockActiveChange(UAbilitySystemComponent & InAbilitySystemComp,TArray<FGameplayAbilitySpec,TInlineAllocator<2>> & PendingAdds,TArray<FGameplayAbilitySpecHandle,TInlineAllocator<2>> & PendingRemoves)
```

AST · строки 1959–1967

```
1961 Инициализирует — : AbilitySystemComp(InAbilitySystemComp), Adds(MoveTemp(PendingAdds)), Removes(MoveTemp(PendingRemoves))
1966 Вызывает AbilitySystemComp.AbilityListLockActiveChanges.Add(this)
```

<a id="sym-616782"></a>

## UAbilitySystemComponent::FAbilityListLockActiveChange::~FAbilityListLockActiveChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1969 · function

```
UAbilitySystemComponent::FAbilityListLockActiveChange::~FAbilityListLockActiveChange()
```

Передаёт управление AbilitySystemComp.AbilityListLockActiveChanges.Remove с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 1969–1972

```
1971 Вызывает AbilitySystemComp.AbilityListLockActiveChanges.Remove(this)
```

<a id="sym-616783"></a>

## UAbilitySystemComponent::PlayMontageInternal

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1982 · prototype

```
UE_API float UAbilitySystemComponent::PlayMontageInternal(UGameplayAbility * AnimatingAbility,FGameplayAbilityActivationInfo ActivationInfo,UAnimMontage * Montage,float InPlayRate,FName StartSectionName,float StartTimeSeconds,TFunctionRef<void (FGameplayAbilityRepAnimMontage &)> MutateRepAnimMontageFunction)
```

[Разбор связанной реализации](symbols-0614.md#sym-613934)

<a id="sym-616784"></a>

## UAbilitySystemComponent::PrePredictionActivation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemComponent.h, строка 1987 · prototype

```
UE_API void UAbilitySystemComponent::PrePredictionActivation(const UGameplayAbility * Ability)
```

[Разбор связанной реализации](symbols-0614.md#sym-613880)

Комментарий исходника

```
Called before activation for LocalPredicted Ability to execute CharacterMovementComponent->FlushServerMoves 
When overriding make sure to include Super::PrePredictionActivation(Ability)
```

<a id="sym-616785"></a>

## UAbilitySystemDebugHUDExtension::IsEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 50 · function

```
bool UAbilitySystemDebugHUDExtension::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-616786"></a>

## UAbilitySystemDebugHUDExtension::GetDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 59 · function

```
void UAbilitySystemDebugHUDExtension::GetDebugStrings(const AActor * Actor,const UAbilitySystemComponent * Comp,OUT TArray<FString> & OutDebugStrings) const
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-616787"></a>

## UAbilitySystemDebugHUDExtension_Tags::ToggleExtension

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 76 · prototype

```
void UAbilitySystemDebugHUDExtension_Tags::ToggleExtension(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0615.md#sym-614002)

<a id="sym-616788"></a>

## UAbilitySystemDebugHUDExtension_Tags::IsEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 79 · prototype

```
bool UAbilitySystemDebugHUDExtension_Tags::IsEnabled() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614003)

Комментарий исходника

```
~ Begin UAbilitySystemDebugHUDExtension interface
```

<a id="sym-616789"></a>

## UAbilitySystemDebugHUDExtension_Tags::GetDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 80 · prototype

```
void UAbilitySystemDebugHUDExtension_Tags::GetDebugStrings(const AActor * Actor,const UAbilitySystemComponent * Comp,OUT TArray<FString> & OutDebugStrings) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614004)

<a id="sym-616790"></a>

## UAbilitySystemDebugHUDExtension_Attributes::ToggleExtension

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 97 · prototype

```
void UAbilitySystemDebugHUDExtension_Attributes::ToggleExtension(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0615.md#sym-614005)

<a id="sym-616791"></a>

## UAbilitySystemDebugHUDExtension_Attributes::ToggleIncludeModifiers

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 99 · prototype

```
void UAbilitySystemDebugHUDExtension_Attributes::ToggleIncludeModifiers()
```

[Разбор связанной реализации](symbols-0615.md#sym-614006)

<a id="sym-616792"></a>

## UAbilitySystemDebugHUDExtension_Attributes::ClearDisplayedAttributes

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 101 · prototype

```
void UAbilitySystemDebugHUDExtension_Attributes::ClearDisplayedAttributes(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0615.md#sym-614007)

<a id="sym-616793"></a>

## UAbilitySystemDebugHUDExtension_Attributes::IsEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 104 · prototype

```
bool UAbilitySystemDebugHUDExtension_Attributes::IsEnabled() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614008)

Комментарий исходника

```
~ Begin UAbilitySystemDebugHUDExtension interface
```

<a id="sym-616794"></a>

## UAbilitySystemDebugHUDExtension_Attributes::GetDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 105 · prototype

```
void UAbilitySystemDebugHUDExtension_Attributes::GetDebugStrings(const AActor * Actor,const UAbilitySystemComponent * Comp,OUT TArray<FString> & OutDebugStrings) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614009)

<a id="sym-616795"></a>

## UAbilitySystemDebugHUDExtension_BlockedAbilityTags::ToggleExtension

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 124 · prototype

```
void UAbilitySystemDebugHUDExtension_BlockedAbilityTags::ToggleExtension(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0615.md#sym-614010)

<a id="sym-616796"></a>

## UAbilitySystemDebugHUDExtension_BlockedAbilityTags::IsEnabled

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 127 · prototype

```
bool UAbilitySystemDebugHUDExtension_BlockedAbilityTags::IsEnabled() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614011)

Комментарий исходника

```
~ Begin UAbilitySystemDebugHUDExtension interface
```

<a id="sym-616797"></a>

## UAbilitySystemDebugHUDExtension_BlockedAbilityTags::GetDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 128 · prototype

```
void UAbilitySystemDebugHUDExtension_BlockedAbilityTags::GetDebugStrings(const AActor * Actor,const UAbilitySystemComponent * Comp,OUT TArray<FString> & OutDebugStrings) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614012)

<a id="sym-616798"></a>

## AAbilitySystemDebugHUD::ToggleBasicHUD

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 140 · prototype

```
void AAbilitySystemDebugHUD::ToggleBasicHUD(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0615.md#sym-614014)

<a id="sym-616799"></a>

## AAbilitySystemDebugHUD::NotifyExtensionEnableChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 148 · prototype

```
void AAbilitySystemDebugHUD::NotifyExtensionEnableChanged(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0615.md#sym-614015)

Комментарий исходника

```
Notifies the AbilitySystemDebugHUD that an extension has been enabled/disabled
This will create the HUD if it did not exist and there are any extensions enabled
or destroy the HUD if it did exist and there are no extensions enabled
```

<a id="sym-616800"></a>

## AAbilitySystemDebugHUD::RegisterHUDClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 154 · prototype

```
void AAbilitySystemDebugHUD::RegisterHUDClass(TSubclassOf<AAbilitySystemDebugHUD> InHUDClass)
```

Комментарий исходника

```
Replaces the AbilitySystemDebugHUD with a user class
NOTE: Only one AbilitySystemDebugHUD class can be active at a time.
```

<a id="sym-616801"></a>

## AAbilitySystemDebugHUD::DrawDebugHUD

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 156 · prototype

```
void AAbilitySystemDebugHUD::DrawDebugHUD(UCanvas * Canvas,APlayerController * PC)
```

[Разбор связанной реализации](symbols-0615.md#sym-614019)

Комментарий исходника

```
main HUD update loop
```

<a id="sym-616802"></a>

## AAbilitySystemDebugHUD::ShouldDisplayDebugForActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 161 · prototype

```
bool AAbilitySystemDebugHUD::ShouldDisplayDebugForActor(UCanvas * InCanvas,const AActor * Actor,const FVector & CameraPosition,const FVector & CameraDir) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614020)

Комментарий исходника

```
Returns whether debug information should be drawn for a given actor
```

<a id="sym-616803"></a>

## AAbilitySystemDebugHUD::CreateHUD

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 164 · prototype

```
void AAbilitySystemDebugHUD::CreateHUD(UWorld * World)
```

[Разбор связанной реализации](symbols-0615.md#sym-614017)

<a id="sym-616804"></a>

## AAbilitySystemDebugHUD::DrawWithBackground

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 166 · prototype

```
void AAbilitySystemDebugHUD::DrawWithBackground(UFont * InFont,const FString & Text,const FColor & TextColor,EAlignHorizontal::Type HAlign,float & OffsetX,EAlignVertical::Type VAlign,float & OffsetY,float Alpha=1.f)
```

[Разбор связанной реализации](symbols-0615.md#sym-614018)

<a id="sym-616805"></a>

## AAbilitySystemDebugHUD::DisplayDebugStrings

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 168 · prototype

```
void AAbilitySystemDebugHUD::DisplayDebugStrings(UCanvas * InCanvas,const AActor * Actor,const TArray<FString> & DebugStrings,const FVector & CameraPosition,const FVector & CameraDir,float & VerticalOffset) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614021)

<a id="sym-616806"></a>

## AAbilitySystemDebugHUD::DrawDebugAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 170 · prototype

```
void AAbilitySystemDebugHUD::DrawDebugAbilitySystemComponent(UAbilitySystemComponent * Component)
```

[Разбор связанной реализации](symbols-0615.md#sym-614023)

<a id="sym-616807"></a>

## AAbilitySystemDebugHUD::DrawAbilityDebugInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemDebugHUD.h, строка 172 · prototype

```
void AAbilitySystemDebugHUD::DrawAbilityDebugInfo(UCanvas * Canvas,APlayerController * PC) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614024)

<a id="sym-616808"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 24 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAbilitySystemAssetOpenedDelegate,FString,int)
```

Явное объявление · строки 24–24

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAbilitySystemAssetOpenedDelegate,FString,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-616809"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 25 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAbilitySystemAssetFoundDelegate,FString,int)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAbilitySystemAssetFoundDelegate,FString,int). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-616810"></a>

## FNetSerializeScriptStructCache::InitForType

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 33 · prototype

```
void FNetSerializeScriptStructCache::InitForType(UScriptStruct * InScriptStruct)
```

[Разбор связанной реализации](symbols-0615.md#sym-614078)

<a id="sym-616811"></a>

## FNetSerializeScriptStructCache::SetInitDirty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 35 · function

```
void FNetSerializeScriptStructCache::SetInitDirty()
```

Выполняет присваивание bIsInitDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–38

```
37 Записывает в bIsInitDirty значение true
```

<a id="sym-616812"></a>

## FNetSerializeScriptStructCache::RemoveInPackages

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 40 · prototype

```
void FNetSerializeScriptStructCache::RemoveInPackages(TConstArrayView<UPackage * >)
```

[Разбор связанной реализации](symbols-0615.md#sym-614080)

<a id="sym-616813"></a>

## FNetSerializeScriptStructCache::NetSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 43 · prototype

```
bool FNetSerializeScriptStructCache::NetSerialize(FArchive & Ar,UScriptStruct * & Struct)
```

[Разбор связанной реализации](symbols-0615.md#sym-614081)

Комментарий исходника

```
Serializes reference to given script struct (must be in the cache)
```

<a id="sym-616814"></a>

## UAbilitySystemGlobals::Get

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 64 · function

```
UAbilitySystemGlobals & UAbilitySystemGlobals::Get()
```

Границы Ctags · строки 64–67

```
66 Возвращает *IGameplayAbilitiesModule::Get().GetAbilitySystemGlobals()
```

<a id="sym-616815"></a>

## UAbilitySystemGlobals::InitGlobalData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 69 · prototype

```
UE_API void UAbilitySystemGlobals::InitGlobalData()
```

[Разбор связанной реализации](symbols-0615.md#sym-614028)

Комментарий исходника

```
Will be called once on first use to load global data tables and tags (see FGameplayAbilitiesModule::GetAbilitySystemGlobals)
```

<a id="sym-616816"></a>

## UAbilitySystemGlobals::IsAbilitySystemGlobalsInitialized

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 72 · prototype

```
UE_API bool UAbilitySystemGlobals::IsAbilitySystemGlobalsInitialized() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614026)

Комментарий исходника

```
Returns true if InitGlobalData has been called
```

<a id="sym-616817"></a>

## UAbilitySystemGlobals::ShouldUseDebugTargetFromHud

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 75 · prototype

```
UE_API bool UAbilitySystemGlobals::ShouldUseDebugTargetFromHud()
```

[Разбор связанной реализации](symbols-0615.md#sym-614027)

Комментарий исходника

```
Returns true if we should use debug target from the HUD
```

<a id="sym-616818"></a>

## UAbilitySystemGlobals::GetGlobalCurveTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 78 · prototype

```
UE_API UCurveTable * UAbilitySystemGlobals::GetGlobalCurveTable()
```

[Разбор связанной реализации](symbols-0615.md#sym-614029)

Комментарий исходника

```
Returns the globally registered curve table
```

<a id="sym-616819"></a>

## UAbilitySystemGlobals::GetGlobalAttributeMetaDataTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 81 · prototype

```
UE_API UDataTable * UAbilitySystemGlobals::GetGlobalAttributeMetaDataTable()
```

[Разбор связанной реализации](symbols-0615.md#sym-614030)

Комментарий исходника

```
Returns the data table defining attribute metadata (NOTE: Currently not in use)
```

<a id="sym-616820"></a>

## UAbilitySystemGlobals::GetAttributeSetInitter

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 84 · prototype

```
UE_API FAttributeSetInitter * UAbilitySystemGlobals::GetAttributeSetInitter() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614058)

Комментарий исходника

```
Returns data used to initialize attributes to their default values
```

<a id="sym-616821"></a>

## UAbilitySystemGlobals::GetAbilitySystemComponentFromActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 87 · prototype

```
UE_API UAbilitySystemComponent * UAbilitySystemGlobals::GetAbilitySystemComponentFromActor(const AActor * Actor,bool LookForComponent=true)
```

[Разбор связанной реализации](symbols-0615.md#sym-614042)

Комментарий исходника

```
Searches the passed in actor for an ability system component, will use IAbilitySystemInterface or fall back to a component search
```

<a id="sym-616822"></a>

## UAbilitySystemGlobals::AllocAbilityActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 90 · prototype

```
UE_API FGameplayAbilityActorInfo * UAbilitySystemGlobals::AllocAbilityActorInfo() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614040)

Комментарий исходника

```
Should allocate a project specific AbilityActorInfo struct. Caller is responsible for deallocation
```

<a id="sym-616823"></a>

## UAbilitySystemGlobals::AllocGameplayEffectContext

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 93 · prototype

```
UE_API FGameplayEffectContext * UAbilitySystemGlobals::AllocGameplayEffectContext() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614041)

Комментарий исходника

```
Should allocate a project specific GameplayEffectContext struct. Caller is responsible for deallocation
```

<a id="sym-616824"></a>

## UAbilitySystemGlobals::GlobalPreGameplayEffectSpecApply

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 96 · prototype

```
UE_API void UAbilitySystemGlobals::GlobalPreGameplayEffectSpecApply(FGameplayEffectSpec & Spec,UAbilitySystemComponent * AbilitySystemComponent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614067)

Комментарий исходника

```
Global callback that can handle game-specific code that needs to run before applying a gameplay effect spec
```

<a id="sym-616825"></a>

## UAbilitySystemGlobals::PushCurrentAppliedGE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 99 · function

```
void UAbilitySystemGlobals::PushCurrentAppliedGE(const FGameplayEffectSpec * Spec,UAbilitySystemComponent * AbilitySystemComponent)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-616826"></a>

## UAbilitySystemGlobals::SetCurrentAppliedGE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 100 · function

```
void UAbilitySystemGlobals::SetCurrentAppliedGE(const FGameplayEffectSpec * Spec)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-616827"></a>

## UAbilitySystemGlobals::PopCurrentAppliedGE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 101 · function

```
void UAbilitySystemGlobals::PopCurrentAppliedGE()
```

AST · строки 101–101

```
101 Пустое тело функции.
```

<a id="sym-616828"></a>

## UAbilitySystemGlobals::ShouldPredictTargetGameplayEffects

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 104 · prototype

```
UE_API bool UAbilitySystemGlobals::ShouldPredictTargetGameplayEffects() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614043)

Комментарий исходника

```
Returns true if the ability system should try to predict gameplay effects applied to non local targets
```

<a id="sym-616829"></a>

## UAbilitySystemGlobals::ShouldReplicateActivationOwnedTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 107 · prototype

```
UE_API bool UAbilitySystemGlobals::ShouldReplicateActivationOwnedTags() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614044)

Комментарий исходника

```
Returns true if tags granted to owners from ability activations should be replicated
```

<a id="sym-616830"></a>

## UAbilitySystemGlobals::GetGameplayCueFunction

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 110 · prototype

```
UE_API UFunction * UAbilitySystemGlobals::GetGameplayCueFunction(const FGameplayTag & Tag,UClass * Class,FName & MatchedTag)
```

[Разбор связанной реализации](symbols-0615.md#sym-614045)

Комментарий исходника

```
Searches the passed in class to look for a UFunction implementing the gameplay cue tag, sets MatchedTag to the exact tag found
```

<a id="sym-616831"></a>

## UAbilitySystemGlobals::GetGameplayCueManager

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 113 · prototype

```
UE_API UGameplayCueManager * UAbilitySystemGlobals::GetGameplayCueManager()
```

[Разбор связанной реализации](symbols-0615.md#sym-614065)

Комментарий исходника

```
Returns the gameplay cue manager singleton object, creating if necessary
```

<a id="sym-616832"></a>

## UAbilitySystemGlobals::GetGameplayTagResponseTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 116 · prototype

```
UE_API UGameplayTagReponseTable * UAbilitySystemGlobals::GetGameplayTagResponseTable()
```

[Разбор связанной реализации](symbols-0615.md#sym-614066)

Комментарий исходника

```
Returns the gameplay tag response object, creating if necessary
```

<a id="sym-616833"></a>

## UAbilitySystemGlobals::DeriveGameplayCueTagFromAssetName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 119 · prototype

```
UE_API bool UAbilitySystemGlobals::DeriveGameplayCueTagFromAssetName(FString AssetName,FGameplayTag & GameplayCueTag,FName & GameplayCueName)
```

[Разбор связанной реализации](symbols-0615.md#sym-614031)

Комментарий исходника

```
Sets a default gameplay cue tag using the asset's name. Returns true if it changed the tag.
```

<a id="sym-616834"></a>

## UAbilitySystemGlobals::DeriveGameplayCueTagFromClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 123 · function

```
void UAbilitySystemGlobals::DeriveGameplayCueTagFromClass(T * CDO)
```

AST · строки 123–145

```
125 Ветка препроцессора — #if WITH_EDITOR
126   Объявляет — UClass* ParentClass = CDO->GetClass()->GetSuperClass();
127   Если (T* ParentCDO = Cast<T>(ParentClass->GetDefaultObject()))
129     Если (ParentCDO->GameplayCueTag.IsValid() && (ParentCDO->GameplayCueTag == CDO->GameplayCueTag))
133       Объявляет — FGameplayTag ParentTag = ParentCDO->GameplayCueTag;
134       Записывает в CDO->GameplayCueTag значение FGameplayTag()
135       Если (UAbilitySystemGlobals::DeriveGameplayCueTagFromAssetName(CDO->GetName(), CDO->GameplayCueTag, CDO->GameplayCueName) == false)
138         Записывает в CDO->GameplayCueTag значение ParentTag
140       Завершает вызов без значения
143   Вызывает UAbilitySystemGlobals::DeriveGameplayCueTagFromAssetName(CDO->GetName(), CDO->GameplayCueTag, CDO->GameplayCueName)
```

<a id="sym-616835"></a>

## UAbilitySystemGlobals::GameplayEffectPostEditChangeProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 149 · function

```
void UAbilitySystemGlobals::GameplayEffectPostEditChangeProperty(class UGameplayEffect * GE,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-616836"></a>

## UAbilitySystemGlobals::AutomationTestOnly_SetGlobalAttributeDataTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 157 · function

```
void UAbilitySystemGlobals::AutomationTestOnly_SetGlobalAttributeDataTable(UDataTable * InTable)
```

Выполняет присваивание GlobalAttributeMetaDataTable из InTable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в GlobalAttributeMetaDataTable значение InTable
```

<a id="sym-616837"></a>

## UAbilitySystemGlobals::ShouldIgnoreCooldowns

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 165 · prototype

```
UE_API bool UAbilitySystemGlobals::ShouldIgnoreCooldowns() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614068)

Комментарий исходника

```
Returns true if ability cooldowns are ignored, returns false otherwise. Always returns false in shipping builds.
```

<a id="sym-616838"></a>

## UAbilitySystemGlobals::ShouldIgnoreCosts

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 168 · prototype

```
UE_API bool UAbilitySystemGlobals::ShouldIgnoreCosts() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614069)

Комментарий исходника

```
Returns true if ability costs are ignored, returns false otherwise. Always returns false in shipping builds.
```

<a id="sym-616839"></a>

## UAbilitySystemGlobals::DECLARE_MULTICAST_DELEGATE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 171 · prototype

```
UAbilitySystemGlobals::DECLARE_MULTICAST_DELEGATE(FOnClientServerDebugAvailable)
```

Явное объявление · строки 171–171

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClientServerDebugAvailable). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-616840"></a>

## UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Rate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 182 · prototype

```
UE_API void UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Rate(float & Rate)
```

[Разбор связанной реализации](symbols-0615.md#sym-614076)

Комментарий исходника

```
Helper functions for applying global scaling to various ability system tasks. This isn't meant to be a shipping feature, but to help with debugging and interation via cvar AbilitySystem.GlobalAbilityScale
```

<a id="sym-616841"></a>

## UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Duration

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 183 · prototype

```
UE_API void UAbilitySystemGlobals::NonShipping_ApplyGlobalAbilityScaler_Duration(float & Duration)
```

[Разбор связанной реализации](symbols-0615.md#sym-614077)

<a id="sym-616842"></a>

## UAbilitySystemGlobals::InitGlobalTags

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 242 · prototype

```
UE_API void UAbilitySystemGlobals::InitGlobalTags()
```

[Разбор связанной реализации](symbols-0615.md#sym-614046)

Комментарий исходника

```
Initialize global tags by reading from config using the names and creating tags for use at runtime
```

<a id="sym-616843"></a>

## UAbilitySystemGlobals::InitTargetDataScriptStructCache

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 244 · prototype

```
UE_API void UAbilitySystemGlobals::InitTargetDataScriptStructCache()
```

[Разбор связанной реализации](symbols-0615.md#sym-614050)

<a id="sym-616844"></a>

## UAbilitySystemGlobals::InitGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 247 · prototype

```
UE_API void UAbilitySystemGlobals::InitGameplayCueParameters(FGameplayCueParameters & CueParameters,const FGameplayEffectSpecForRPC & Spec)
```

[Разбор связанной реализации](symbols-0615.md#sym-614053)

Комментарий исходника

```
Initialize GameplayCue Parameters
```

<a id="sym-616845"></a>

## UAbilitySystemGlobals::InitGameplayCueParameters_GESpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 248 · prototype

```
UE_API void UAbilitySystemGlobals::InitGameplayCueParameters_GESpec(FGameplayCueParameters & CueParameters,const FGameplayEffectSpec & Spec)
```

[Разбор связанной реализации](symbols-0615.md#sym-614054)

<a id="sym-616846"></a>

## UAbilitySystemGlobals::InitGameplayCueParameters

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 249 · prototype

```
UE_API void UAbilitySystemGlobals::InitGameplayCueParameters(FGameplayCueParameters & CueParameters,const FGameplayEffectContextHandle & EffectContext)
```

[Разбор связанной реализации](symbols-0615.md#sym-614055)

<a id="sym-616847"></a>

## UAbilitySystemGlobals::StartAsyncLoadingObjectLibraries

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 256 · prototype

```
UE_API void UAbilitySystemGlobals::StartAsyncLoadingObjectLibraries()
```

[Разбор связанной реализации](symbols-0615.md#sym-614056)

Комментарий исходника

```
Trigger async loading of the gameplay cue object libraries. By default, the manager will do this on creation,
but that behavior can be changed by a derived class overriding ShouldAsyncLoadObjectLibrariesAtStart and returning false.
In that case, this function must be called to begin the load
```

<a id="sym-616848"></a>

## UAbilitySystemGlobals::ShouldAllowGameplayModEvaluationChannels

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 259 · prototype

```
UE_API bool UAbilitySystemGlobals::ShouldAllowGameplayModEvaluationChannels() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614032)

Комментарий исходника

```
Simple accessor to whether gameplay modifier evaluation channels should be allowed or not
```

<a id="sym-616849"></a>

## UAbilitySystemGlobals::IsGameplayModEvaluationChannelValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 265 · prototype

```
UE_API bool UAbilitySystemGlobals::IsGameplayModEvaluationChannelValid(EGameplayModEvaluationChannel Channel) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614033)

Комментарий исходника

```
Returns whether the specified gameplay mod evaluation channel is valid for use or not.
Considers whether channel usage is allowed at all, as well as if the specified channel has a valid alias for the game.
```

<a id="sym-616850"></a>

## UAbilitySystemGlobals::GetGameplayModEvaluationChannelAlias

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 268 · prototype

```
UE_API const FName & UAbilitySystemGlobals::GetGameplayModEvaluationChannelAlias(EGameplayModEvaluationChannel Channel) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614034)

Комментарий исходника

```
Simple channel-based accessor to the alias name for the specified gameplay mod evaluation channel, if any
```

<a id="sym-616851"></a>

## UAbilitySystemGlobals::GetGameplayModEvaluationChannelAlias

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 271 · prototype

```
UE_API const FName & UAbilitySystemGlobals::GetGameplayModEvaluationChannelAlias(int32 Index) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614035)

Комментарий исходника

```
Simple index-based accessor to the alias name for the specified gameplay mod evaluation channel, if any
```

<a id="sym-616852"></a>

## UAbilitySystemGlobals::GetGameplayCueNotifyPaths

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 274 · prototype

```
UE_API TArray<FString> UAbilitySystemGlobals::GetGameplayCueNotifyPaths()
```

[Разбор связанной реализации](symbols-0615.md#sym-614036)

Комментарий исходника

```
Path where the engine will load gameplay cue notifies from
```

<a id="sym-616853"></a>

## UAbilitySystemGlobals::AddGameplayCueNotifyPath

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 277 · prototype

```
UE_API void UAbilitySystemGlobals::AddGameplayCueNotifyPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0615.md#sym-614037)

Комментарий исходника

```
Add a path to the GameplayCueNotifyPaths array.
```

<a id="sym-616854"></a>

## UAbilitySystemGlobals::RemoveGameplayCueNotifyPath

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 284 · prototype

```
UE_API int32 UAbilitySystemGlobals::RemoveGameplayCueNotifyPath(const FString & InPath)
```

[Разбор связанной реализации](symbols-0615.md#sym-614038)

Комментарий исходника

```
Remove the given gameplay cue notify path from the GameplayCueNotifyPaths array.

@return Number of paths removed.
```

<a id="sym-616855"></a>

## UAbilitySystemGlobals::AddAttributeDefaultTables

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 292 · prototype

```
UE_API void UAbilitySystemGlobals::AddAttributeDefaultTables(const FName OwnerName,const TArray<FSoftObjectPath> & AttribDefaultTableNames)
```

[Разбор связанной реализации](symbols-0615.md#sym-614059)

<a id="sym-616856"></a>

## UAbilitySystemGlobals::RemoveAttributeDefaultTables

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 293 · prototype

```
UE_API void UAbilitySystemGlobals::RemoveAttributeDefaultTables(const FName OwnerName,const TArray<FSoftObjectPath> & AttribDefaultTableNames)
```

[Разбор связанной реализации](symbols-0615.md#sym-614060)

<a id="sym-616857"></a>

## UAbilitySystemGlobals::GetGlobalAttributeSetDefaultsTablePaths

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 297 · prototype

```
UE_API TArray<FSoftObjectPath> UAbilitySystemGlobals::GetGlobalAttributeSetDefaultsTablePaths() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614062)

Комментарий исходника

```
Get the SoftObjectPaths for all tables that should be loaded for default Attribute values
```

<a id="sym-616858"></a>

## UAbilitySystemGlobals::InitAttributeDefaults

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 299 · prototype

```
UE_API void UAbilitySystemGlobals::InitAttributeDefaults()
```

[Разбор связанной реализации](symbols-0615.md#sym-614063)

<a id="sym-616859"></a>

## UAbilitySystemGlobals::ReloadAttributeDefaults

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 300 · prototype

```
UE_API void UAbilitySystemGlobals::ReloadAttributeDefaults()
```

[Разбор связанной реализации](symbols-0615.md#sym-614064)

<a id="sym-616860"></a>

## UAbilitySystemGlobals::AllocAttributeSetInitter

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 301 · prototype

```
UE_API void UAbilitySystemGlobals::AllocAttributeSetInitter()
```

[Разбор связанной реализации](symbols-0615.md#sym-614057)

<a id="sym-616861"></a>

## UAbilitySystemGlobals::InternalGetLoadTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 400 · prototype

```
T * UAbilitySystemGlobals::InternalGetLoadTable(T * & Table,FString TableName)
```

Реализация для этой записи пока не установлена.

<a id="sym-616862"></a>

## UAbilitySystemGlobals::OnAttributeDefaultTableChanged

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 402 · prototype

```
void UAbilitySystemGlobals::OnAttributeDefaultTableChanged()
```

[Разбор связанной реализации](symbols-0615.md#sym-614061)

<a id="sym-616863"></a>

## UAbilitySystemGlobals::OnTableReimported

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 405 · prototype

```
UE_API void UAbilitySystemGlobals::OnTableReimported(UObject * InObject)
```

[Разбор связанной реализации](symbols-0615.md#sym-614039)

<a id="sym-616864"></a>

## UAbilitySystemGlobals::OnPreBeginPIE

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 406 · prototype

```
UE_API void UAbilitySystemGlobals::OnPreBeginPIE(const bool bIsSimulatingInEditor)
```

[Разбор связанной реализации](symbols-0615.md#sym-614070)

<a id="sym-616865"></a>

## UAbilitySystemGlobals::ResetCachedData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 409 · prototype

```
UE_API void UAbilitySystemGlobals::ResetCachedData()
```

[Разбор связанной реализации](symbols-0615.md#sym-614071)

<a id="sym-616866"></a>

## UAbilitySystemGlobals::HandlePreLoadMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 410 · prototype

```
UE_API void UAbilitySystemGlobals::HandlePreLoadMap(const FWorldContext & WorldContext,const FString & MapName)
```

[Разбор связанной реализации](symbols-0615.md#sym-614072)

<a id="sym-616867"></a>

## UAbilitySystemGlobals::PerformDeveloperSettingsUpgrade

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 417 · prototype

```
UE_API void UAbilitySystemGlobals::PerformDeveloperSettingsUpgrade()
```

[Разбор связанной реализации](symbols-0615.md#sym-614048)

<a id="sym-616868"></a>

## UAbilitySystemGlobals::Notify_OpenAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 424 · prototype

```
UE_API void UAbilitySystemGlobals::Notify_OpenAssetInEditor(FString AssetName,int AssetType)
```

[Разбор связанной реализации](symbols-0615.md#sym-614074)

Комментарий исходника

```
To add functionality for opening assets directly from the game.
```

<a id="sym-616869"></a>

## UAbilitySystemGlobals::Notify_FindAssetInEditor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 428 · prototype

```
UE_API void UAbilitySystemGlobals::Notify_FindAssetInEditor(FString AssetName,int AssetType)
```

[Разбор связанной реализации](symbols-0615.md#sym-614075)

Комментарий исходника

```
...for finding assets directly from the game.
```

<a id="sym-616870"></a>

## FScopeCurrentGameplayEffectBeingApplied::FScopeCurrentGameplayEffectBeingApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 435 · function

```
FScopeCurrentGameplayEffectBeingApplied::FScopeCurrentGameplayEffectBeingApplied(const FGameplayEffectSpec * Spec,UAbilitySystemComponent * AbilitySystemComponent)
```

AST · строки 435–438

```
437 Вызывает UAbilitySystemGlobals::Get().PushCurrentAppliedGE(Spec, AbilitySystemComponent)
```

<a id="sym-616871"></a>

## FScopeCurrentGameplayEffectBeingApplied::~FScopeCurrentGameplayEffectBeingApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemGlobals.h, строка 439 · function

```
FScopeCurrentGameplayEffectBeingApplied::~FScopeCurrentGameplayEffectBeingApplied()
```

AST · строки 439–442

```
441 Вызывает UAbilitySystemGlobals::Get().PopCurrentAppliedGE()
```

<a id="sym-616872"></a>

## IAbilitySystemInterface::GENERATED_IINTERFACE_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemInterface.h, строка 27 · prototype

```
IAbilitySystemInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-616873"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemLog.h, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAbilitySystem,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-616874"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemLog.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(VLogAbilitySystem,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-616875"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemLog.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameplayEffects,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-616876"></a>

## IAbilitySystemReplicationProxyInterface::GENERATED_IINTERFACE_BODY

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 30 · prototype

```
IAbilitySystemReplicationProxyInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-616877"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 39 · prototype

```
UE_API void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted_FromSpec(const FGameplayEffectSpecForRPC Spec,FPredictionKey PredictionKey)
```

[Разбор связанной реализации](symbols-0615.md#sym-614088)

<a id="sym-616878"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 40 · prototype

```
UE_API void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0615.md#sym-614089)

<a id="sym-616879"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 41 · prototype

```
UE_API void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesExecuted(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0615.md#sym-614090)

<a id="sym-616880"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 42 · prototype

```
UE_API void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueExecuted_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614091)

<a id="sym-616881"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesExecuted_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 43 · prototype

```
UE_API void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesExecuted_WithParams(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614092)

<a id="sym-616882"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 44 · prototype

```
UE_API void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAdded(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

[Разбор связанной реализации](symbols-0615.md#sym-614093)

<a id="sym-616883"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAdded_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 45 · prototype

```
UE_API void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAdded_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters Parameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614094)

<a id="sym-616884"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAddedAndWhileActive_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 46 · prototype

```
UE_API void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAddedAndWhileActive_FromSpec(const FGameplayEffectSpecForRPC & Spec,FPredictionKey PredictionKey)
```

[Разбор связанной реализации](symbols-0615.md#sym-614095)

<a id="sym-616885"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAddedAndWhileActive_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 47 · prototype

```
UE_API void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCueAddedAndWhileActive_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614096)

<a id="sym-616886"></a>

## IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesAddedAndWhileActive_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 48 · prototype

```
UE_API void IAbilitySystemReplicationProxyInterface::Call_InvokeGameplayCuesAddedAndWhileActive_WithParams(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

[Разбор связанной реализации](symbols-0615.md#sym-614097)

<a id="sym-616887"></a>

## IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueExecuted_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 54 · prototype

```
void IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueExecuted_FromSpec(const FGameplayEffectSpecForRPC Spec,FPredictionKey PredictionKey)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616888"></a>

## IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 56 · prototype

```
void IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueExecuted(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616889"></a>

## IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCuesExecuted

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 58 · prototype

```
void IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCuesExecuted(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616890"></a>

## IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueExecuted_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 60 · prototype

```
void IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueExecuted_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616891"></a>

## IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCuesExecuted_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 62 · prototype

```
void IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCuesExecuted_WithParams(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616892"></a>

## IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueAdded

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 64 · prototype

```
void IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueAdded(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayEffectContextHandle EffectContext)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616893"></a>

## IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueAdded_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 66 · prototype

```
void IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueAdded_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters Parameters)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616894"></a>

## IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueAddedAndWhileActive_FromSpec

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 68 · prototype

```
void IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueAddedAndWhileActive_FromSpec(const FGameplayEffectSpecForRPC & Spec,FPredictionKey PredictionKey)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616895"></a>

## IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueAddedAndWhileActive_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 70 · prototype

```
void IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCueAddedAndWhileActive_WithParams(const FGameplayTag GameplayCueTag,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616896"></a>

## IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCuesAddedAndWhileActive_WithParams

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemReplicationProxyInterface.h, строка 72 · prototype

```
void IAbilitySystemReplicationProxyInterface::NetMulticast_InvokeGameplayCuesAddedAndWhileActive_WithParams(const FGameplayTagContainer GameplayCueTags,FPredictionKey PredictionKey,FGameplayCueParameters GameplayCueParameters)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616897"></a>

## UAbilitySystemTestAttributeSet::PreGameplayEffectExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemTestAttributeSet.h, строка 75 · prototype

```
UE_API bool UAbilitySystemTestAttributeSet::PreGameplayEffectExecute(struct FGameplayEffectModCallbackData & Data)
```

[Разбор связанной реализации](symbols-0615.md#sym-614133)

<a id="sym-616898"></a>

## UAbilitySystemTestAttributeSet::PostGameplayEffectExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemTestAttributeSet.h, строка 76 · prototype

```
UE_API void UAbilitySystemTestAttributeSet::PostGameplayEffectExecute(const struct FGameplayEffectModCallbackData & Data)
```

[Разбор связанной реализации](symbols-0615.md#sym-614134)

<a id="sym-616899"></a>

## AAbilitySystemTestPawn::PostInitializeComponents

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemTestPawn.h, строка 21 · prototype

```
UE_API void AAbilitySystemTestPawn::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0615.md#sym-614137)

<a id="sym-616900"></a>

## AAbilitySystemTestPawn::GetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemTestPawn.h, строка 23 · prototype

```
UE_API UAbilitySystemComponent * AAbilitySystemTestPawn::GetAbilitySystemComponent() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614138)

<a id="sym-616901"></a>

## AAbilitySystemTestPawn::GetAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AbilitySystemTestPawn.h, строка 37 · function

```
class:UAbilitySystemComponent * AAbilitySystemTestPawn::GetAbilitySystemComponent()
```

AST · строки 37–37

```
37 Возвращает AbilitySystemComponent
```

<a id="sym-616902"></a>

## FActiveGameplayEffectHandle::FActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 22 · prototype

```
FActiveGameplayEffectHandle::FActiveGameplayEffectHandle()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-616903"></a>

## FActiveGameplayEffectHandle::FActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 31 · function

```
FActiveGameplayEffectHandle::FActiveGameplayEffectHandle(int32 InHandle)
```

AST · строки 31–35

```
32 Инициализирует — : Handle(InHandle), bPassedFiltersAndWasExecuted(true)
34 Пустое тело функции.
```

<a id="sym-616904"></a>

## FActiveGameplayEffectHandle::GenerateNewHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 38 · prototype

```
UE_API FActiveGameplayEffectHandle FActiveGameplayEffectHandle::GenerateNewHandle(UAbilitySystemComponent * OwningComponent)
```

[Разбор связанной реализации](symbols-0615.md#sym-614142)

Комментарий исходника

```
Generates a new handle, it will be set to successfully applied. It is up to the caller to associate it with an FActiveGameplayEffect.
```

<a id="sym-616905"></a>

## FActiveGameplayEffectHandle::GetInstantExecutedHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 48 · prototype

```
UE_API FActiveGameplayEffectHandle FActiveGameplayEffectHandle::GetInstantExecutedHandle()
```

[Разбор связанной реализации](symbols-0615.md#sym-614141)

Комментарий исходника

```
Get a handle that represents an Instant (non-duration) Gameplay Effect. We use this as a sentinel value for FActiveGameplayEffectHandle
returned from functions where the underlying GE has already completed execution (instantly) and thus cannot be queried further.

Such a handle has the following rules:
IsValid() unintuitively returns false, as it does not represent an Active Gameplay Effect.
WasSuccessfullyApplied() returns true, as it is assumed this represents the execution of the Instant GE.
GetOwningAbilitySystemComponent() returns an undefined value and should not be relied upon.
```

<a id="sym-616906"></a>

## FActiveGameplayEffectHandle::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 51 · function

```
bool FActiveGameplayEffectHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда INDEX_NONE.

AST · строки 51–54

```
53 Возвращает Handle != INDEX_NONE
```

<a id="sym-616907"></a>

## FActiveGameplayEffectHandle::WasSuccessfullyApplied

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 57 · function

```
bool FActiveGameplayEffectHandle::WasSuccessfullyApplied() const
```

AST · строки 57–60

```
59 Возвращает bPassedFiltersAndWasExecuted
```

<a id="sym-616908"></a>

## FActiveGameplayEffectHandle::GetOwningAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 64 · prototype

```
UE_API UAbilitySystemComponent * FActiveGameplayEffectHandle::GetOwningAbilitySystemComponent() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614143)

Комментарий исходника

```
Returns the ability system component that currently has the ActiveGameplayEffect this handle represents.
Note: If the GameplayEffect has been removed, this will return nullptr regardless of where the ActiveGE was applied.
```

<a id="sym-616909"></a>

## FActiveGameplayEffectHandle::ResetGlobalHandleMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 67 · function

```
void FActiveGameplayEffectHandle::ResetGlobalHandleMap()
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-616910"></a>

## FActiveGameplayEffectHandle::RemoveFromGlobalMap

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 70 · function

```
void FActiveGameplayEffectHandle::RemoveFromGlobalMap()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-616911"></a>

## FActiveGameplayEffectHandle::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 72 · function

```
bool FActiveGameplayEffectHandle::operator ==(const FActiveGameplayEffectHandle & Other) const
```

Результат определяет оператор == для левого операнда Handle и правого операнда Other.Handle.

AST · строки 72–75

```
74 Возвращает Handle == Other.Handle
```

<a id="sym-616912"></a>

## FActiveGameplayEffectHandle::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 77 · function

```
bool FActiveGameplayEffectHandle::operator !=(const FActiveGameplayEffectHandle & Other) const
```

Результат определяет оператор != для левого операнда Handle и правого операнда Other.Handle.

AST · строки 77–80

```
79 Возвращает Handle != Other.Handle
```

<a id="sym-616913"></a>

## GetTypeHash

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 82 · function

```
uint32 GetTypeHash(const FActiveGameplayEffectHandle & InHandle)
```

AST · строки 82–85

```
84 Возвращает InHandle.Handle
```

<a id="sym-616914"></a>

## FActiveGameplayEffectHandle::ToString

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 87 · function

```
FString FActiveGameplayEffectHandle::ToString() const
```

AST · строки 87–90

```
89 Возвращает FString::Printf(TEXT("%d"), Handle)
```

<a id="sym-616915"></a>

## FActiveGameplayEffectHandle::Invalidate

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 93 · function

```
void FActiveGameplayEffectHandle::Invalidate()
```

AST · строки 93–96

```
95 Записывает в *this значение FActiveGameplayEffectHandle{}
```

<a id="sym-616916"></a>

## FActiveGameplayEffectHandle::FActiveGameplayEffectHandle

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectHandle.h, строка 99 · prototype

```
UE_API FActiveGameplayEffectHandle::FActiveGameplayEffectHandle(UAbilitySystemComponent * InOwningASC)
```

[Разбор связанной реализации](symbols-0615.md#sym-614140)

<a id="sym-616917"></a>

## FActiveGameplayEffectIterator::FActiveGameplayEffectIterator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectIterator.h, строка 26 · function

```
FActiveGameplayEffectIterator::FActiveGameplayEffectIterator(const ContainerType & InContainer,int32 StartIdx=0)
```

AST · строки 26–38

```
27 Инициализирует — : index(StartIdx) , Current(nullptr) , Pending(nullptr) , Container(const_cast<ContainerType&>(InContainer))
32 Вызывает Container.IncrementLock()
34 Если (index >= 0)
36   Вызывает UpdateCurrent()
```

<a id="sym-616918"></a>

## FActiveGameplayEffectIterator::~FActiveGameplayEffectIterator

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectIterator.h, строка 40 · function

```
FActiveGameplayEffectIterator::~FActiveGameplayEffectIterator()
```

Передаёт управление Container.DecrementLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Container.DecrementLock()
```

<a id="sym-616919"></a>

## FActiveGameplayEffectIterator::operator ++

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectIterator.h, строка 46 · function

```
void FActiveGameplayEffectIterator::operator ++()
```

Передаёт управление Next без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Next()
```

<a id="sym-616920"></a>

## FActiveGameplayEffectIterator::operator *

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectIterator.h, строка 51 · function

```
ElementType & FActiveGameplayEffectIterator::operator *() const
```

Границы Ctags · строки 51–55

```
53 Вызывает check(Current)
54 Возвращает *Current
```

<a id="sym-616921"></a>

## FActiveGameplayEffectIterator::operator ->

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectIterator.h, строка 57 · function

```
ElementType * FActiveGameplayEffectIterator::operator ->() const
```

AST · строки 57–61

```
59 Вызывает check(Current)
60 Возвращает Current
```

<a id="sym-616922"></a>

## FActiveGameplayEffectIterator::operator bool

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectIterator.h, строка 63 · function

```
FActiveGameplayEffectIterator::operator bool() const
```

Границы Ctags · строки 63–66

```
65 Возвращает (Current != nullptr)
```

<a id="sym-616923"></a>

## operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectIterator.h, строка 68 · function

```
bool operator ==(const FActiveGameplayEffectIterator & Lhs,const FActiveGameplayEffectIterator & Rhs)
```

Результат определяет оператор == для левого операнда Lhs.Current и правого операнда Rhs.Current.

AST · строки 68–71

```
70 Возвращает Lhs.Current == Rhs.Current
```

<a id="sym-616924"></a>

## operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectIterator.h, строка 73 · function

```
bool operator !=(const FActiveGameplayEffectIterator & Lhs,const FActiveGameplayEffectIterator & Rhs)
```

Результат определяет оператор != для левого операнда Lhs.Current и правого операнда Rhs.Current.

AST · строки 73–76

```
75 Возвращает Lhs.Current != Rhs.Current
```

<a id="sym-616925"></a>

## FActiveGameplayEffectIterator::AdvancePending

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectIterator.h, строка 80 · function

```
ElementType * FActiveGameplayEffectIterator::AdvancePending(ElementType ** Next)
```

AST · строки 80–84

```
83 Возвращает (Next != const_cast<ElementType**>(Container.PendingGameplayEffectNext)) ? *Next : nullptr
```

<a id="sym-616926"></a>

## FActiveGameplayEffectIterator::Next

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectIterator.h, строка 86 · function

```
void FActiveGameplayEffectIterator::Next()
```

AST · строки 86–101

```
88 Если (index >= 0 )
91   Операция — ++index
94 Иначе
94   Если (Pending)
97     Записывает в Pending значение AdvancePending(const_cast<ElementType**>(&Pending->PendingNext))
100 Вызывает UpdateCurrent()
```

<a id="sym-616927"></a>

## FActiveGameplayEffectIterator::UpdateCurrent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/ActiveGameplayEffectIterator.h, строка 103 · function

```
void FActiveGameplayEffectIterator::UpdateCurrent()
```

AST · строки 103–130

```
105 Если (index < 0 )
108   Записывает в Current значение Pending
111 Иначе
111   Если (index >= Container.GameplayEffects_Internal.Num())
114     Записывает в Pending значение AdvancePending(const_cast<ElementType**>(&Container.PendingGameplayEffectHead))
115     Записывает в Current значение Pending
116     Записывает в index значение INDEX_NONE
119   Иначе
122     Записывает в Current значение &Container.GameplayEffects_Internal[index]
126 Если (Current && Current->IsPendingRemove)
128   Вызывает Next()
```

<a id="sym-616928"></a>

## UAnimNotify_GameplayCue::UAnimNotify_GameplayCue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AnimNotify_GameplayCue.h, строка 25 · prototype

```
UAnimNotify_GameplayCue::UAnimNotify_GameplayCue()
```

[Разбор связанной реализации](symbols-0615.md#sym-614145)

<a id="sym-616929"></a>

## UAnimNotify_GameplayCue::Notify

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AnimNotify_GameplayCue.h, строка 27 · prototype

```
void UAnimNotify_GameplayCue::Notify(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0615.md#sym-614146)

<a id="sym-616930"></a>

## UAnimNotify_GameplayCue::GetNotifyName_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AnimNotify_GameplayCue.h, строка 29 · prototype

```
FString UAnimNotify_GameplayCue::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614147)

<a id="sym-616931"></a>

## UAnimNotify_GameplayCue::CanBePlaced

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AnimNotify_GameplayCue.h, строка 32 · prototype

```
bool UAnimNotify_GameplayCue::CanBePlaced(UAnimSequenceBase * Animation) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614148)

<a id="sym-616932"></a>

## UAnimNotify_GameplayCueState::UAnimNotify_GameplayCueState

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AnimNotify_GameplayCue.h, строка 55 · prototype

```
UAnimNotify_GameplayCueState::UAnimNotify_GameplayCueState()
```

[Разбор связанной реализации](symbols-0615.md#sym-614149)

<a id="sym-616933"></a>

## UAnimNotify_GameplayCueState::NotifyBegin

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AnimNotify_GameplayCue.h, строка 57 · prototype

```
void UAnimNotify_GameplayCueState::NotifyBegin(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float TotalDuration,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0615.md#sym-614150)

<a id="sym-616934"></a>

## UAnimNotify_GameplayCueState::NotifyTick

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AnimNotify_GameplayCue.h, строка 58 · prototype

```
void UAnimNotify_GameplayCueState::NotifyTick(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,float FrameDeltaTime,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0615.md#sym-614151)

<a id="sym-616935"></a>

## UAnimNotify_GameplayCueState::NotifyEnd

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AnimNotify_GameplayCue.h, строка 59 · prototype

```
void UAnimNotify_GameplayCueState::NotifyEnd(USkeletalMeshComponent * MeshComp,UAnimSequenceBase * Animation,const FAnimNotifyEventReference & EventReference)
```

[Разбор связанной реализации](symbols-0615.md#sym-614153)

<a id="sym-616936"></a>

## UAnimNotify_GameplayCueState::GetNotifyName_Implementation

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AnimNotify_GameplayCue.h, строка 61 · prototype

```
FString UAnimNotify_GameplayCueState::GetNotifyName_Implementation() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614152)

<a id="sym-616937"></a>

## UAnimNotify_GameplayCueState::CanBePlaced

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AnimNotify_GameplayCue.h, строка 64 · prototype

```
bool UAnimNotify_GameplayCueState::CanBePlaced(UAnimSequenceBase * Animation) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614154)

<a id="sym-616938"></a>

## FGameplayAttributeData::FGameplayAttributeData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 24 · function

```
FGameplayAttributeData::FGameplayAttributeData()
```

AST · строки 24–27

```
25 Инициализирует — : BaseValue(0.f) , CurrentValue(0.f)
27 Пустое тело функции.
```

<a id="sym-616939"></a>

## FGameplayAttributeData::FGameplayAttributeData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 29 · function

```
FGameplayAttributeData::FGameplayAttributeData(float DefaultValue)
```

AST · строки 29–32

```
30 Инициализирует — : BaseValue(DefaultValue) , CurrentValue(DefaultValue)
32 Пустое тело функции.
```

<a id="sym-616940"></a>

## FGameplayAttributeData::~FGameplayAttributeData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 34 · prototype

```
FGameplayAttributeData::~FGameplayAttributeData()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-616941"></a>

## FGameplayAttributeData::GetCurrentValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 37 · prototype

```
UE_API float FGameplayAttributeData::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614155)

Комментарий исходника

```
Returns the current value, which includes temporary buffs
```

<a id="sym-616942"></a>

## FGameplayAttributeData::SetCurrentValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 40 · prototype

```
UE_API void FGameplayAttributeData::SetCurrentValue(float NewValue)
```

[Разбор связанной реализации](symbols-0615.md#sym-614156)

Комментарий исходника

```
Modifies current value, normally only called by ability system or during initialization
```

<a id="sym-616943"></a>

## FGameplayAttributeData::GetBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 43 · prototype

```
UE_API float FGameplayAttributeData::GetBaseValue() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614157)

Комментарий исходника

```
Returns the base value which only includes permanent changes
```

<a id="sym-616944"></a>

## FGameplayAttributeData::SetBaseValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 46 · prototype

```
UE_API void FGameplayAttributeData::SetBaseValue(float NewValue)
```

[Разбор связанной реализации](symbols-0615.md#sym-614158)

Комментарий исходника

```
Modifies the permanent base value, normally only called by ability system or during initialization
```

<a id="sym-616945"></a>

## FGameplayAttribute::FGameplayAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 62 · function

```
GENERATED_USTRUCT_BODY () FGameplayAttribute::FGameplayAttribute()
```

AST · строки 62–66

```
63 Инициализирует — : Attribute(nullptr) , AttributeOwner(nullptr)
65 Пустое тело функции.
```

<a id="sym-616946"></a>

## FGameplayAttribute::FGameplayAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 68 · prototype

```
UE_API FGameplayAttribute::FGameplayAttribute(FProperty * NewProperty)
```

[Разбор связанной реализации](symbols-0615.md#sym-614159)

<a id="sym-616947"></a>

## FGameplayAttribute::IsValid

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 71 · function

```
bool FGameplayAttribute::IsValid() const
```

AST · строки 71–74

```
73 Возвращает Attribute.Get() != nullptr
```

<a id="sym-616948"></a>

## FGameplayAttribute::SetUProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 77 · function

```
void FGameplayAttribute::SetUProperty(FProperty * NewProperty)
```

AST · строки 77–90

```
79 Записывает в Attribute значение NewProperty
80 Если (NewProperty)
82   Записывает в AttributeOwner значение Attribute->GetOwnerStruct()
83   Вызывает Attribute->GetName(AttributeName)
85 Иначе
87   Записывает в AttributeOwner значение nullptr
88   Вызывает AttributeName.Empty()
```

<a id="sym-616949"></a>

## FGameplayAttribute::GetUProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 93 · function

```
FProperty * FGameplayAttribute::GetUProperty() const
```

Возвращает результат Attribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает Attribute.Get()
```

<a id="sym-616950"></a>

## FGameplayAttribute::GetAttributeSetClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 99 · function

```
UClass * FGameplayAttribute::GetAttributeSetClass() const
```

AST · строки 99–103

```
101 Вызывает check(Attribute.Get())
102 Возвращает CastChecked<UClass>(Attribute->GetOwner<UObject>())
```

<a id="sym-616951"></a>

## FGameplayAttribute::IsSystemAttribute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 106 · prototype

```
UE_API bool FGameplayAttribute::IsSystemAttribute() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614167)

Комментарий исходника

```
Returns true if this is one of the special attributes defined on the AbilitySystemComponent itself
```

<a id="sym-616952"></a>

## FGameplayAttribute::IsSupportedProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 109 · prototype

```
UE_API bool FGameplayAttribute::IsSupportedProperty(const FProperty * Prop)
```

[Разбор связанной реализации](symbols-0615.md#sym-614168)

Комментарий исходника

```
Returns whether a property is able to represent a Gameplay Attribute. Does not check whether the property is owned by an attribute set. *
```

<a id="sym-616953"></a>

## FGameplayAttribute::IsGameplayAttributeDataProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 112 · prototype

```
UE_API bool FGameplayAttribute::IsGameplayAttributeDataProperty(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0615.md#sym-614169)

Комментарий исходника

```
Returns true if the variable associated with Property is of type FGameplayAttributeData or one of its subclasses
```

<a id="sym-616954"></a>

## FGameplayAttribute::SetNumericValueChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 115 · prototype

```
UE_API void FGameplayAttribute::SetNumericValueChecked(float & NewValue,class UAttributeSet * Dest) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614160)

Комментарий исходника

```
Modifies the current value of an attribute, will not modify base value if that is supported
```

<a id="sym-616955"></a>

## FGameplayAttribute::GetNumericValue

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 118 · prototype

```
UE_API float FGameplayAttribute::GetNumericValue(const UAttributeSet * Src) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614161)

Комментарий исходника

```
Returns the current value of an attribute
```

<a id="sym-616956"></a>

## FGameplayAttribute::GetNumericValueChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 119 · prototype

```
UE_API float FGameplayAttribute::GetNumericValueChecked(const UAttributeSet * Src) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614162)

<a id="sym-616957"></a>

## FGameplayAttribute::GetGameplayAttributeData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 122 · prototype

```
UE_API const FGameplayAttributeData * FGameplayAttribute::GetGameplayAttributeData(const UAttributeSet * Src) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614163)

Комментарий исходника

```
Returns the AttributeData, will fail if this is a float attribute
```

<a id="sym-616958"></a>

## FGameplayAttribute::GetGameplayAttributeDataChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 123 · prototype

```
UE_API const FGameplayAttributeData * FGameplayAttribute::GetGameplayAttributeDataChecked(const UAttributeSet * Src) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614164)

<a id="sym-616959"></a>

## FGameplayAttribute::GetGameplayAttributeData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 124 · prototype

```
UE_API FGameplayAttributeData * FGameplayAttribute::GetGameplayAttributeData(UAttributeSet * Src) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614165)

<a id="sym-616960"></a>

## FGameplayAttribute::GetGameplayAttributeDataChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 125 · prototype

```
UE_API FGameplayAttributeData * FGameplayAttribute::GetGameplayAttributeDataChecked(UAttributeSet * Src) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614166)

<a id="sym-616961"></a>

## FGameplayAttribute::operator ==

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 128 · prototype

```
UE_API bool FGameplayAttribute::operator ==(const FGameplayAttribute & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614187)

Комментарий исходника

```
Equality/Inequality operators
```

<a id="sym-616962"></a>

## FGameplayAttribute::operator !=

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 129 · prototype

```
UE_API bool FGameplayAttribute::operator !=(const FGameplayAttribute & Other) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614188)

<a id="sym-616963"></a>

## GetTypeHash

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 131 · function

```
uint32 GetTypeHash(const FGameplayAttribute & InAttribute)
```

AST · строки 131–135

```
134 Возвращает PointerHash(InAttribute.Attribute.Get())
```

<a id="sym-616964"></a>

## FGameplayAttribute::GetName

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 138 · function

```
FString FGameplayAttribute::GetName() const
```

AST · строки 138–141

```
140 Возвращает AttributeName.IsEmpty() ? *GetNameSafe(Attribute.Get()) : AttributeName
```

<a id="sym-616965"></a>

## FGameplayAttribute::PostSerialize

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 145 · prototype

```
UE_API void FGameplayAttribute::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0615.md#sym-614170)

Комментарий исходника

```
Custom serialization
```

<a id="sym-616966"></a>

## FGameplayAttribute::GetAllAttributeProperties

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 153 · prototype

```
UE_API void FGameplayAttribute::GetAllAttributeProperties(TArray<FProperty * > & OutProperties,FString FilterMetaStr=FString (),bool UseEditorOnlyData=true)
```

[Разбор связанной реализации](symbols-0615.md#sym-614171)

Комментарий исходника

```
In editor, this will filter out properties with meta tag "HideInDetailsView" or equal to FilterMetaStr. In non editor, it returns all properties
```

<a id="sym-616967"></a>

## UAttributeSet::GetAttributesFromSetClass

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 191 · prototype

```
UE_API void UAttributeSet::GetAttributesFromSetClass(const TSubclassOf<UAttributeSet> & AttributeSetClass,TArray<FGameplayAttribute> & Attributes)
```

[Разбор связанной реализации](symbols-0615.md#sym-614175)

Комментарий исходника

```
Populates (without emptying) a TArray with all FGameplayAttributes from an attribute set class.
```

<a id="sym-616968"></a>

## UAttributeSet::ShouldInitProperty

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 194 · function

```
bool UAttributeSet::ShouldInitProperty(bool FirstInit,FProperty * PropertyToInit) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 194–194

```
194 Возвращает true
```

<a id="sym-616969"></a>

## UAttributeSet::PreGameplayEffectExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 200 · function

```
bool UAttributeSet::PreGameplayEffectExecute(struct FGameplayEffectModCallbackData & Data)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–200

```
200 Возвращает true
```

<a id="sym-616970"></a>

## UAttributeSet::PostGameplayEffectExecute

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 206 · function

```
void UAttributeSet::PostGameplayEffectExecute(const struct FGameplayEffectModCallbackData & Data)
```

AST · строки 206–206

```
206 Пустое тело функции.
```

<a id="sym-616971"></a>

## UAttributeSet::PreAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 220 · function

```
void UAttributeSet::PreAttributeChange(const FGameplayAttribute & Attribute,float & NewValue)
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-616972"></a>

## UAttributeSet::PostAttributeChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 223 · function

```
void UAttributeSet::PostAttributeChange(const FGameplayAttribute & Attribute,float OldValue,float NewValue)
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-616973"></a>

## UAttributeSet::PreAttributeBaseChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 231 · function

```
void UAttributeSet::PreAttributeBaseChange(const FGameplayAttribute & Attribute,float & NewValue) const
```

AST · строки 231–231

```
231 Пустое тело функции.
```

<a id="sym-616974"></a>

## UAttributeSet::PostAttributeBaseChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 234 · function

```
void UAttributeSet::PostAttributeBaseChange(const FGameplayAttribute & Attribute,float OldValue,float NewValue) const
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-616975"></a>

## UAttributeSet::OnAttributeAggregatorCreated

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 237 · function

```
void UAttributeSet::OnAttributeAggregatorCreated(const FGameplayAttribute & Attribute,FAggregator * NewAggregator) const
```

AST · строки 237–237

```
237 Пустое тело функции.
```

<a id="sym-616976"></a>

## UAttributeSet::SetNetAddressable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 240 · prototype

```
UE_API void UAttributeSet::SetNetAddressable()
```

[Разбор связанной реализации](symbols-0615.md#sym-614176)

Комментарий исходника

```
This signifies the attribute set can be ID'd by name over the network.
```

<a id="sym-616977"></a>

## UAttributeSet::InitFromMetaDataTable

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 243 · prototype

```
UE_API void UAttributeSet::InitFromMetaDataTable(const UDataTable * DataTable)
```

[Разбор связанной реализации](symbols-0615.md#sym-614178)

Комментарий исходника

```
Initializes attribute data from a meta DataTable
```

<a id="sym-616978"></a>

## UAttributeSet::GetOwningActor

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 246 · prototype

```
UE_API AActor * UAttributeSet::GetOwningActor() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614179)

Комментарий исходника

```
Gets information about owning actor
```

<a id="sym-616979"></a>

## UAttributeSet::GetOwningAbilitySystemComponent

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 247 · prototype

```
UE_API UAbilitySystemComponent * UAttributeSet::GetOwningAbilitySystemComponent() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614180)

<a id="sym-616980"></a>

## UAttributeSet::GetOwningAbilitySystemComponentChecked

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 248 · prototype

```
UE_API UAbilitySystemComponent * UAttributeSet::GetOwningAbilitySystemComponentChecked() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614181)

<a id="sym-616981"></a>

## UAttributeSet::GetActorInfo

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 249 · prototype

```
UE_API FGameplayAbilityActorInfo * UAttributeSet::GetActorInfo() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614182)

<a id="sym-616982"></a>

## UAttributeSet::PrintDebug

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 252 · prototype

```
UE_API void UAttributeSet::PrintDebug()
```

[Разбор связанной реализации](symbols-0615.md#sym-614183)

Комментарий исходника

```
Print debug information to the log
```

<a id="sym-616983"></a>

## UAttributeSet::IsNameStableForNetworking

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 255 · prototype

```
UE_API bool UAttributeSet::IsNameStableForNetworking() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614173)

Комментарий исходника

```
Overrides
```

<a id="sym-616984"></a>

## UAttributeSet::IsSupportedForNetworking

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 256 · prototype

```
UE_API bool UAttributeSet::IsSupportedForNetworking() const
```

[Разбор связанной реализации](symbols-0615.md#sym-614174)

<a id="sym-616985"></a>

## UAttributeSet::PreNetReceive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 257 · prototype

```
UE_API void UAttributeSet::PreNetReceive()
```

[Разбор связанной реализации](symbols-0615.md#sym-614184)

<a id="sym-616986"></a>

## UAttributeSet::PostNetReceive

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 258 · prototype

```
UE_API void UAttributeSet::PostNetReceive()
```

[Разбор связанной реализации](symbols-0615.md#sym-614185)

<a id="sym-616987"></a>

## UAttributeSet::RegisterReplicationFragments

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 261 · prototype

```
UE_API void UAttributeSet::RegisterReplicationFragments(UE::Net::FFragmentRegistrationContext & Context,UE::Net::EFragmentRegistrationFlags RegistrationFlags)
```

[Разбор связанной реализации](symbols-0615.md#sym-614177)

Комментарий исходника

```
Register all replication fragments
```

<a id="sym-616988"></a>

## FAttributeMetaData::FAttributeMetaData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 277 · prototype

```
UE_API FAttributeMetaData::FAttributeMetaData()
```

[Разбор связанной реализации](symbols-0615.md#sym-614186)

<a id="sym-616989"></a>

## FAttributeSetInitter::~FAttributeSetInitter

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 342 · prototype

```
FAttributeSetInitter::~FAttributeSetInitter()
```

Явное объявление · строки 342–342

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-616990"></a>

## FAttributeSetInitter::PreloadAttributeSetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 344 · prototype

```
void FAttributeSetInitter::PreloadAttributeSetData(const TArray<UCurveTable * > & CurveData)
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616991"></a>

## FAttributeSetInitter::InitAttributeSetDefaults

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 345 · prototype

```
void FAttributeSetInitter::InitAttributeSetDefaults(UAbilitySystemComponent * AbilitySystemComponent,FName GroupName,int32 Level,bool bInitialInit) const
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616992"></a>

## FAttributeSetInitter::ApplyAttributeDefault

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 346 · prototype

```
void FAttributeSetInitter::ApplyAttributeDefault(UAbilitySystemComponent * AbilitySystemComponent,FGameplayAttribute & InAttribute,FName GroupName,int32 Level) const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-616993"></a>

## FAttributeSetInitter::GetAttributeSetValues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 347 · function

```
TArray<float> FAttributeSetInitter::GetAttributeSetValues(UClass * AttributeSetClass,FProperty * AttributeProperty,FName GroupName) const
```

AST · строки 347–347

```
347 Возвращает TArray<float>()
```

<a id="sym-616994"></a>

## FAttributeSetInitterDiscreteLevels::PreloadAttributeSetData

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 353 · prototype

```
UE_API void FAttributeSetInitterDiscreteLevels::PreloadAttributeSetData(const TArray<UCurveTable * > & CurveData)
```

[Разбор связанной реализации](symbols-0615.md#sym-614190)

<a id="sym-616995"></a>

## FAttributeSetInitterDiscreteLevels::InitAttributeSetDefaults

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 355 · prototype

```
UE_API void FAttributeSetInitterDiscreteLevels::InitAttributeSetDefaults(UAbilitySystemComponent * AbilitySystemComponent,FName GroupName,int32 Level,bool bInitialInit) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614191)

<a id="sym-616996"></a>

## FAttributeSetInitterDiscreteLevels::ApplyAttributeDefault

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 356 · prototype

```
UE_API void FAttributeSetInitterDiscreteLevels::ApplyAttributeDefault(UAbilitySystemComponent * AbilitySystemComponent,FGameplayAttribute & InAttribute,FName GroupName,int32 Level) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614192)

<a id="sym-616997"></a>

## FAttributeSetInitterDiscreteLevels::GetAttributeSetValues

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 358 · prototype

```
UE_API TArray<float> FAttributeSetInitterDiscreteLevels::GetAttributeSetValues(UClass * AttributeSetClass,FProperty * AttributeProperty,FName GroupName) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614193)

<a id="sym-616998"></a>

## FAttributeSetInitterDiscreteLevels::FAttributeDefaultValueList::AddPair

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 363 · function

```
void FAttributeSetInitterDiscreteLevels::FAttributeDefaultValueList::AddPair(FProperty * InProperty,float InValue)
```

AST · строки 363–366

```
365 Вызывает List.Add(FOffsetValuePair(InProperty, InValue))
```

<a id="sym-616999"></a>

## FAttributeSetInitterDiscreteLevels::FAttributeDefaultValueList::FOffsetValuePair::FOffsetValuePair

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/AttributeSet.h, строка 370 · function

```
FAttributeSetInitterDiscreteLevels::FAttributeDefaultValueList::FOffsetValuePair::FOffsetValuePair(FProperty * InProperty,float InValue)
```

AST · строки 370–371

```
371 Инициализирует — : Property(InProperty), Value(InValue)
371 Пустое тело функции.
```

<a id="sym-617000"></a>

## UGameplayAbilitiesDeveloperSettings::CanEditChange

Plugins/Runtime/GameplayAbilities/Source/GameplayAbilities/Public/GameplayAbilitiesDeveloperSettings.h, строка 123 · prototype

```
bool UGameplayAbilitiesDeveloperSettings::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0615.md#sym-614194)

