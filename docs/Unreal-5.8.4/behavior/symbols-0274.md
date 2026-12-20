# Записи 273001–274000

[По модулям](README.md) · [Предыдущий том](symbols-0273.md) · [Следующий том](symbols-0275.md)

<a id="sym-273001"></a>

## UBaseMovementMode::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 95 · prototype

```
UE_API bool UBaseMovementMode::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271669)

Комментарий исходника

```
Check Movement Mode for a gameplay tag.

@param TagToFind			Tag to check on the Mover systems
@param bExactMatch		If true, the tag has to be exactly present, if false then TagToFind will include it's parent tags while matching

@return True if the TagToFind was found
```

<a id="sym-273002"></a>

## UBaseMovementMode::GetGameplayTags

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 98 · prototype

```
UE_API void UBaseMovementMode::GetGameplayTags(FGameplayTagContainer & InOutTags) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271670)

Комментарий исходника

```
Adds all gameplay tags currently active on this movement mode to InOutTags.
```

<a id="sym-273003"></a>

## UBaseMovementMode::IsDataValid

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 101 · prototype

```
UE_API EDataValidationResult UBaseMovementMode::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271668)

<a id="sym-273004"></a>

## UBaseMovementMode::K2_OnActivated

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 125 · prototype

```
UE_API void UBaseMovementMode::K2_OnActivated()
```

Явное объявление · строки 125–125

```
125 Объявляет событие UBaseMovementMode::K2_OnActivated для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-273005"></a>

## UBaseMovementMode::K2_OnDeactivated

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 128 · prototype

```
UE_API void UBaseMovementMode::K2_OnDeactivated()
```

Явное объявление · строки 128–128

```
128 Объявляет событие UBaseMovementMode::K2_OnDeactivated для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-273006"></a>

## UBaseMovementMode::K2_OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 131 · prototype

```
UE_API void UBaseMovementMode::K2_OnRegistered(const FName ModeName)
```

Явное объявление · строки 131–131

```
131 Объявляет событие UBaseMovementMode::K2_OnRegistered для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-273007"></a>

## UBaseMovementMode::K2_OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 134 · prototype

```
UE_API void UBaseMovementMode::K2_OnUnregistered()
```

Явное объявление · строки 134–134

```
134 Объявляет событие UBaseMovementMode::K2_OnUnregistered для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-273008"></a>

## UBaseMovementMode::OnActivate

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 137 · function

```
void UBaseMovementMode::OnActivate()
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-273009"></a>

## UBaseMovementMode::OnDeactivate

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 139 · function

```
void UBaseMovementMode::OnDeactivate()
```

AST · строки 139–139

```
139 Пустое тело функции.
```

<a id="sym-273010"></a>

## UBaseMovementMode::OnGenerateMove

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 141 · function

```
void UBaseMovementMode::OnGenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-273011"></a>

## UBaseMovementMode::OnSimulationTick

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 143 · function

```
void UBaseMovementMode::OnSimulationTick(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-273012"></a>

## UNullMovementMode::SimulationTick_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/MovementMode.h, строка 155 · prototype

```
UE_API void UNullMovementMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271672)

<a id="sym-273013"></a>

## UMovementModeStateMachine::BeginDestroy

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 32 · prototype

```
UE_API void UMovementModeStateMachine::BeginDestroy()
```

[Разбор связанной реализации](symbols-0272.md#sym-271674)

<a id="sym-273014"></a>

## UMovementModeStateMachine::RegisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 34 · prototype

```
UE_API void UMovementModeStateMachine::RegisterMovementMode(FName ModeName,TObjectPtr<UBaseMovementMode> Mode,bool bIsDefaultMode)
```

[Разбор связанной реализации](symbols-0272.md#sym-271675)

<a id="sym-273015"></a>

## UMovementModeStateMachine::RegisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 35 · prototype

```
UE_API void UMovementModeStateMachine::RegisterMovementMode(FName ModeName,TSubclassOf<UBaseMovementMode> ModeType,bool bIsDefaultMode)
```

[Разбор связанной реализации](symbols-0272.md#sym-271676)

<a id="sym-273016"></a>

## UMovementModeStateMachine::UnregisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 37 · prototype

```
UE_API void UMovementModeStateMachine::UnregisterMovementMode(FName ModeName)
```

[Разбор связанной реализации](symbols-0272.md#sym-271677)

<a id="sym-273017"></a>

## UMovementModeStateMachine::ClearAllMovementModes

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 38 · prototype

```
UE_API void UMovementModeStateMachine::ClearAllMovementModes()
```

[Разбор связанной реализации](symbols-0272.md#sym-271678)

<a id="sym-273018"></a>

## UMovementModeStateMachine::RegisterGlobalTransition

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 40 · prototype

```
UE_API void UMovementModeStateMachine::RegisterGlobalTransition(TObjectPtr<UBaseMovementModeTransition> Transition)
```

[Разбор связанной реализации](symbols-0272.md#sym-271680)

<a id="sym-273019"></a>

## UMovementModeStateMachine::UnregisterGlobalTransition

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 41 · prototype

```
UE_API void UMovementModeStateMachine::UnregisterGlobalTransition(TObjectPtr<UBaseMovementModeTransition> Transition)
```

[Разбор связанной реализации](symbols-0272.md#sym-271681)

<a id="sym-273020"></a>

## UMovementModeStateMachine::ClearAllGlobalTransitions

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 42 · prototype

```
UE_API void UMovementModeStateMachine::ClearAllGlobalTransitions()
```

[Разбор связанной реализации](symbols-0272.md#sym-271682)

<a id="sym-273021"></a>

## UMovementModeStateMachine::SetSimulation

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 45 · prototype

```
UE_API void UMovementModeStateMachine::SetSimulation(UMoverSimulation & InSimulation)
```

[Разбор связанной реализации](symbols-0272.md#sym-271683)

Комментарий исходника

```
TODO: Warning: this function will be removed once the full simulation context (including blackboard) comes in as part of the Simulation**** function params
```

<a id="sym-273022"></a>

## UMovementModeStateMachine::SetDefaultMode

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 47 · prototype

```
UE_API void UMovementModeStateMachine::SetDefaultMode(FName NewDefaultModeName)
```

[Разбор связанной реализации](symbols-0272.md#sym-271679)

<a id="sym-273023"></a>

## UMovementModeStateMachine::QueueNextMode

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 49 · prototype

```
UE_API void UMovementModeStateMachine::QueueNextMode(FName DesiredNextModeName,bool bShouldReenter=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271684)

<a id="sym-273024"></a>

## UMovementModeStateMachine::SetModeImmediately

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 50 · prototype

```
UE_API void UMovementModeStateMachine::SetModeImmediately(FName DesiredModeName,bool bShouldReenter=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271686)

<a id="sym-273025"></a>

## UMovementModeStateMachine::ClearQueuedMode

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 51 · prototype

```
UE_API void UMovementModeStateMachine::ClearQueuedMode()
```

[Разбор связанной реализации](symbols-0272.md#sym-271688)

<a id="sym-273026"></a>

## UMovementModeStateMachine::OnSimulationTick

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 53 · prototype

```
UE_API void UMovementModeStateMachine::OnSimulationTick(USceneComponent * UpdatedComponent,UPrimitiveComponent * UpdatedPrimitive,UMoverBlackboard * SimBlackboard,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271689)

<a id="sym-273027"></a>

## UMovementModeStateMachine::OnSimulationPreRollback

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 54 · prototype

```
UE_API void UMovementModeStateMachine::OnSimulationPreRollback(const FMoverSyncState * InvalidSyncState,const FMoverSyncState * SyncState,const FMoverAuxStateContext * InvalidAuxState,const FMoverAuxStateContext * AuxState,const FMoverTimeStep & NewBaseTimeStep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271690)

<a id="sym-273028"></a>

## UMovementModeStateMachine::OnSimulationRollback

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 55 · prototype

```
UE_API void UMovementModeStateMachine::OnSimulationRollback(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState,const FMoverTimeStep & NewBaseTimeStep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271691)

<a id="sym-273029"></a>

## UMovementModeStateMachine::GetCurrentModeName

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 57 · function

```
FName UMovementModeStateMachine::GetCurrentModeName() const
```

AST · строки 57–57

```
57 Возвращает CurrentModeName
```

<a id="sym-273030"></a>

## UMovementModeStateMachine::GetQueuedModeName

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 58 · prototype

```
FName UMovementModeStateMachine::GetQueuedModeName() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271695)

<a id="sym-273031"></a>

## UMovementModeStateMachine::GetCurrentMode

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 60 · prototype

```
UE_API const UBaseMovementMode * UMovementModeStateMachine::GetCurrentMode() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271694)

<a id="sym-273032"></a>

## UMovementModeStateMachine::FindMovementMode

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 62 · prototype

```
UE_API const UBaseMovementMode * UMovementModeStateMachine::FindMovementMode(FName ModeName) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271696)

<a id="sym-273033"></a>

## UMovementModeStateMachine::QueueActiveLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 64 · prototype

```
UE_API void UMovementModeStateMachine::QueueActiveLayeredMove(const TSharedPtr<FLayeredMoveInstance> & LayeredMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271703)

<a id="sym-273034"></a>

## UMovementModeStateMachine::QueueMovementModifier

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 66 · prototype

```
UE_API FMovementModifierHandle UMovementModeStateMachine::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

[Разбор связанной реализации](symbols-0272.md#sym-271704)

<a id="sym-273035"></a>

## UMovementModeStateMachine::CancelModifierFromHandle

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 68 · prototype

```
UE_API void UMovementModeStateMachine::CancelModifierFromHandle(FMovementModifierHandle ModifierHandle)
```

[Разбор связанной реализации](symbols-0272.md#sym-271705)

<a id="sym-273036"></a>

## UMovementModeStateMachine::FindQueuedModifier

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 70 · prototype

```
UE_API const FMovementModifierBase * UMovementModeStateMachine::FindQueuedModifier(FMovementModifierHandle ModifierHandle) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271707)

<a id="sym-273037"></a>

## UMovementModeStateMachine::FindQueuedModifierByType

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 71 · prototype

```
UE_API const FMovementModifierBase * UMovementModeStateMachine::FindQueuedModifierByType(const UScriptStruct * ModifierType) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271708)

<a id="sym-273038"></a>

## UMovementModeStateMachine::CancelFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 73 · prototype

```
UE_API void UMovementModeStateMachine::CancelFeaturesWithTag(FGameplayTag TagToCancel,bool bRequireExactMatch=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271709)

<a id="sym-273039"></a>

## UMovementModeStateMachine::HasFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 74 · prototype

```
UE_API bool UMovementModeStateMachine::HasFeaturesWithTag(FGameplayTag TagToMatch,bool bRequireExactMatch=false) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271713)

<a id="sym-273040"></a>

## UMovementModeStateMachine::QueueInstantMovementEffect_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 77 · prototype

```
void UMovementModeStateMachine::QueueInstantMovementEffect_Internal(const FScheduledInstantMovementEffect & ScheduledInstantMovementEffect)
```

[Разбор связанной реализации](symbols-0272.md#sym-271699)

Комментарий исходника

```
This function is meant to be used only in async mode on a worker thread, not on the game thread
```

<a id="sym-273041"></a>

## UMovementModeStateMachine::QueueLayeredMove_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 80 · prototype

```
void UMovementModeStateMachine::QueueLayeredMove_Internal(const FScheduledLayeredMove & ScheduledLayeredMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271702)

Комментарий исходника

```
This function is meant to be used only in async mode on a worker thread, not on the game thread
```

<a id="sym-273042"></a>

## UMovementModeStateMachine::QueueInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 83 · prototype

```
UE_API void UMovementModeStateMachine::QueueInstantMovementEffect(const FScheduledInstantMovementEffect & ScheduledInstantMovementEffect)
```

[Разбор связанной реализации](symbols-0272.md#sym-271697)

<a id="sym-273043"></a>

## UMovementModeStateMachine::QueueInstantMovementEffects

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 84 · prototype

```
UE_API void UMovementModeStateMachine::QueueInstantMovementEffects(const TArray<FScheduledInstantMovementEffect> & ScheduledInstantMovementEffects)
```

[Разбор связанной реализации](symbols-0272.md#sym-271698)

<a id="sym-273044"></a>

## UMovementModeStateMachine::QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 86 · prototype

```
UE_API void UMovementModeStateMachine::QueueLayeredMove(const FScheduledLayeredMove & ScheduledLayeredMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271700)

<a id="sym-273045"></a>

## UMovementModeStateMachine::QueueLayeredMoves

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 87 · prototype

```
UE_API void UMovementModeStateMachine::QueueLayeredMoves(const TArray<FScheduledLayeredMove> & ScheduledLayeredMoves)
```

[Разбор связанной реализации](symbols-0272.md#sym-271701)

<a id="sym-273046"></a>

## UMovementModeStateMachine::ProcessEvents

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 89 · prototype

```
void UMovementModeStateMachine::ProcessEvents(const TArray<TSharedPtr<FMoverSimulationEventData>> & InEvents)
```

[Разбор связанной реализации](symbols-0272.md#sym-271728)

<a id="sym-273047"></a>

## UMovementModeStateMachine::ProcessSimulationEvent

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 90 · prototype

```
UE_API void UMovementModeStateMachine::ProcessSimulationEvent(const FMoverSimulationEventData & EventData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271729)

<a id="sym-273048"></a>

## UMovementModeStateMachine::QueueNextModeInternal

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 92 · prototype

```
UE_API void UMovementModeStateMachine::QueueNextModeInternal(FName DesiredNextModeName,bool bShouldReenter=false,bool bIsFromRollback=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271685)

<a id="sym-273049"></a>

## UMovementModeStateMachine::SetModeImmediatelyInternal

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 93 · prototype

```
UE_API void UMovementModeStateMachine::SetModeImmediatelyInternal(FName DesiredModeName,bool bShouldReenter=false,bool bIsFromRollback=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271687)

<a id="sym-273050"></a>

## UMovementModeStateMachine::PostInitProperties

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 95 · prototype

```
UE_API void UMovementModeStateMachine::PostInitProperties()
```

[Разбор связанной реализации](symbols-0272.md#sym-271731)

<a id="sym-273051"></a>

## UMovementModeStateMachine::ConstructDefaultModes

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 144 · prototype

```
UE_API void UMovementModeStateMachine::ConstructDefaultModes()
```

[Разбор связанной реализации](symbols-0272.md#sym-271717)

<a id="sym-273052"></a>

## UMovementModeStateMachine::AdvanceToNextMode

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 145 · prototype

```
UE_API void UMovementModeStateMachine::AdvanceToNextMode()
```

[Разбор связанной реализации](symbols-0272.md#sym-271718)

<a id="sym-273053"></a>

## UMovementModeStateMachine::FlushQueuedMovesToGroup

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 146 · prototype

```
UE_API void UMovementModeStateMachine::FlushQueuedMovesToGroup(const FMoverTimeStep & TimeStep,FLayeredMoveGroup & Group)
```

[Разбор связанной реализации](symbols-0272.md#sym-271719)

<a id="sym-273054"></a>

## UMovementModeStateMachine::ActivateQueuedMoves

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 148 · prototype

```
UE_API void UMovementModeStateMachine::ActivateQueuedMoves(FLayeredMoveInstanceGroup & Group)
```

[Разбор связанной реализации](symbols-0272.md#sym-271720)

Комментарий исходника

```
Flushes queued ActiveLayeredMoves to FLayeredMoveInstanceGroup for this frame
```

<a id="sym-273055"></a>

## UMovementModeStateMachine::FlushQueuedModifiersToGroup

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 149 · prototype

```
UE_API void UMovementModeStateMachine::FlushQueuedModifiersToGroup(FMovementModifierGroup & ModifierGroup)
```

[Разбор связанной реализации](symbols-0272.md#sym-271721)

<a id="sym-273056"></a>

## UMovementModeStateMachine::FlushModifierCancellationsToGroup

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 150 · prototype

```
UE_API void UMovementModeStateMachine::FlushModifierCancellationsToGroup(FMovementModifierGroup & ActiveModifierGroup)
```

[Разбор связанной реализации](symbols-0272.md#sym-271722)

<a id="sym-273057"></a>

## UMovementModeStateMachine::FlushTagCancellationsToSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 151 · prototype

```
UE_API void UMovementModeStateMachine::FlushTagCancellationsToSyncState(FMoverSyncState & SyncState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271723)

<a id="sym-273058"></a>

## UMovementModeStateMachine::RollbackModifiers

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 152 · prototype

```
UE_API void UMovementModeStateMachine::RollbackModifiers(const FMoverSyncState * InvalidSyncState,const FMoverSyncState * SyncState,const FMoverAuxStateContext * InvalidAuxState,const FMoverAuxStateContext * AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271724)

<a id="sym-273059"></a>

## UMovementModeStateMachine::RollBackQueuedInstantMovementEffects

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 153 · prototype

```
UE_API void UMovementModeStateMachine::RollBackQueuedInstantMovementEffects(const FMoverTimeStep & NewBaseTimeStep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271692)

<a id="sym-273060"></a>

## UMovementModeStateMachine::RollBackQueuedLayeredMoves

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 154 · prototype

```
UE_API void UMovementModeStateMachine::RollBackQueuedLayeredMoves(const FMoverTimeStep & NewBaseTimeStep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271693)

<a id="sym-273061"></a>

## UMovementModeStateMachine::HasAnyInstantEffectsQueued

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 155 · prototype

```
UE_API bool UMovementModeStateMachine::HasAnyInstantEffectsQueued() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271725)

<a id="sym-273062"></a>

## UMovementModeStateMachine::ApplyInstantEffects

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 156 · prototype

```
UE_API bool UMovementModeStateMachine::ApplyInstantEffects(FApplyMovementEffectParams & ApplyEffectParams,FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271726)

<a id="sym-273063"></a>

## UMovementModeStateMachine::UpdateWorkingStateFromSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 157 · prototype

```
UE_API bool UMovementModeStateMachine::UpdateWorkingStateFromSyncState(FMoverSyncState & OutputState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271727)

<a id="sym-273064"></a>

## UMovementModeStateMachine::GetSimContext

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeStateMachine.h, строка 158 · prototype

```
UE_API FMoverSimContext UMovementModeStateMachine::GetSimContext() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271730)

<a id="sym-273065"></a>

## FTransitionEvalResult::FTransitionEvalResult

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 22 · function

```
FTransitionEvalResult::FTransitionEvalResult()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-273066"></a>

## FTransitionEvalResult::FTransitionEvalResult

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 23 · function

```
FTransitionEvalResult::FTransitionEvalResult(FName InNextMode)
```

Выполняет присваивание NextMode из InNextMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в NextMode значение InNextMode
```

<a id="sym-273067"></a>

## UBaseMovementModeTransition::GetWorld

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 43 · prototype

```
UE_API UWorld * UBaseMovementModeTransition::GetWorld() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271732)

<a id="sym-273068"></a>

## UBaseMovementModeTransition::OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 45 · prototype

```
UE_API void UBaseMovementModeTransition::OnRegistered()
```

[Разбор связанной реализации](symbols-0272.md#sym-271733)

<a id="sym-273069"></a>

## UBaseMovementModeTransition::OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 46 · prototype

```
UE_API void UBaseMovementModeTransition::OnUnregistered()
```

[Разбор связанной реализации](symbols-0272.md#sym-271734)

<a id="sym-273070"></a>

## UBaseMovementModeTransition::K2_GetMoverComponent

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 50 · prototype

```
UE_API UMoverComponent * UBaseMovementModeTransition::K2_GetMoverComponent() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271735)

Комментарий исходника

```
Gets the MoverComponent that ultimately owns this transition
```

<a id="sym-273071"></a>

## UBaseMovementModeTransition::GetMoverComponent

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 53 · function

```
MoverT * UBaseMovementModeTransition::GetMoverComponent() const
```

AST · строки 53–56

```
55 Возвращает Cast<MoverT>(K2_GetMoverComponent())
```

<a id="sym-273072"></a>

## UBaseMovementModeTransition::GetMoverComponentChecked

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 59 · function

```
MoverT & UBaseMovementModeTransition::GetMoverComponentChecked() const
```

Границы Ctags · строки 59–62

```
61 Возвращает *CastChecked<MoverT>(K2_GetMoverComponent())
```

<a id="sym-273073"></a>

## UBaseMovementModeTransition::Evaluate

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 65 · prototype

```
UE_API FTransitionEvalResult UBaseMovementModeTransition::Evaluate(const FSimulationTickParams & Params) const
```

Явное объявление · строки 65–65

```
65 Событие UBaseMovementModeTransition::Evaluate допускает переопределение в Blueprint. Нативная точка реализации — Evaluate_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0272.md#sym-271736)

<a id="sym-273074"></a>

## UBaseMovementModeTransition::Trigger

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 68 · prototype

```
UE_API void UBaseMovementModeTransition::Trigger(const FSimulationTickParams & Params)
```

Явное объявление · строки 68–68

```
68 Событие UBaseMovementModeTransition::Trigger допускает переопределение в Blueprint. Нативная точка реализации — Trigger_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0272.md#sym-271737)

<a id="sym-273075"></a>

## UBaseMovementModeTransition::IsDataValid

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 71 · prototype

```
UE_API EDataValidationResult UBaseMovementModeTransition::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271738)

<a id="sym-273076"></a>

## UBaseMovementModeTransition::K2_OnRegistered

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 97 · prototype

```
UE_API void UBaseMovementModeTransition::K2_OnRegistered()
```

Явное объявление · строки 97–97

```
97 Объявляет событие UBaseMovementModeTransition::K2_OnRegistered для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-273077"></a>

## UBaseMovementModeTransition::K2_OnUnregistered

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 100 · prototype

```
UE_API void UBaseMovementModeTransition::K2_OnUnregistered()
```

Явное объявление · строки 100–100

```
100 Объявляет событие UBaseMovementModeTransition::K2_OnUnregistered для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-273078"></a>

## UBaseMovementModeTransition::OnEvaluate

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 103 · function

```
FTransitionEvalResult UBaseMovementModeTransition::OnEvaluate(const FSimulationTickParams & Params) const
```

AST · строки 103–103

```
103 Возвращает FTransitionEvalResult::NoTransition
```

<a id="sym-273079"></a>

## UBaseMovementModeTransition::OnTrigger

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 105 · function

```
void UBaseMovementModeTransition::OnTrigger(const FSimulationTickParams & Params)
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-273080"></a>

## UImmediateMovementModeTransition::Evaluate_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 117 · prototype

```
UE_API FTransitionEvalResult UImmediateMovementModeTransition::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271740)

<a id="sym-273081"></a>

## UImmediateMovementModeTransition::Trigger_Implementation

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 118 · prototype

```
UE_API void UImmediateMovementModeTransition::Trigger_Implementation(const FSimulationTickParams & Params)
```

[Разбор связанной реализации](symbols-0272.md#sym-271741)

<a id="sym-273082"></a>

## UImmediateMovementModeTransition::IsSet

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 120 · function

```
bool UImmediateMovementModeTransition::IsSet() const
```

AST · строки 120–120

```
120 Возвращает !NextMode.IsNone()
```

<a id="sym-273083"></a>

## UImmediateMovementModeTransition::SetNextMode

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 121 · prototype

```
UE_API void UImmediateMovementModeTransition::SetNextMode(FName DesiredModeName,bool bShouldReenter=false,bool bIsFromRollback=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271742)

<a id="sym-273084"></a>

## UImmediateMovementModeTransition::Clear

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 122 · prototype

```
UE_API void UImmediateMovementModeTransition::Clear()
```

[Разбор связанной реализации](symbols-0272.md#sym-271743)

<a id="sym-273085"></a>

## UImmediateMovementModeTransition::GetNextModeName

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 124 · function

```
FName UImmediateMovementModeTransition::GetNextModeName() const
```

AST · строки 124–124

```
124 Возвращает NextMode
```

<a id="sym-273086"></a>

## UImmediateMovementModeTransition::ShouldReenter

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 125 · function

```
bool UImmediateMovementModeTransition::ShouldReenter() const
```

AST · строки 125–125

```
125 Возвращает bAllowModeReentry
```

<a id="sym-273087"></a>

## UImmediateMovementModeTransition::IsCausedByRollback

Plugins/Experimental/Mover/Source/Mover/Public/MovementModeTransition.h, строка 126 · function

```
bool UImmediateMovementModeTransition::IsCausedByRollback() const
```

AST · строки 126–126

```
126 Возвращает bIsCausedByRollback
```

<a id="sym-273088"></a>

## FMovementModifierHandle::FMovementModifierHandle

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 30 · function

```
FMovementModifierHandle::FMovementModifierHandle()
```

AST · строки 30–33

```
31 Инициализирует — : Handle(0)
32 Пустое тело функции.
```

<a id="sym-273089"></a>

## FMovementModifierHandle::FMovementModifierHandle

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 35 · function

```
FMovementModifierHandle::FMovementModifierHandle(MODIFIER_HANDLE_TYPE InHandle)
```

AST · строки 35–38

```
36 Инициализирует — : Handle(InHandle)
37 Пустое тело функции.
```

<a id="sym-273090"></a>

## FMovementModifierHandle::GenerateHandle

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 41 · prototype

```
UE_API void FMovementModifierHandle::GenerateHandle()
```

[Разбор связанной реализации](symbols-0272.md#sym-271744)

Комментарий исходника

```
Creates a new handle
```

<a id="sym-273091"></a>

## FMovementModifierHandle::operator ==

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 43 · function

```
bool FMovementModifierHandle::operator ==(const FMovementModifierHandle & Other) const
```

Результат определяет оператор == для левого операнда Handle и правого операнда Other.Handle.

AST · строки 43–46

```
45 Возвращает Handle == Other.Handle
```

<a id="sym-273092"></a>

## FMovementModifierHandle::operator !=

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 48 · function

```
bool FMovementModifierHandle::operator !=(const FMovementModifierHandle & Other) const
```

Результат определяет оператор != для левого операнда Handle и правого операнда Other.Handle.

AST · строки 48–51

```
50 Возвращает Handle != Other.Handle
```

<a id="sym-273093"></a>

## FMovementModifierHandle::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 53 · function

```
FString FMovementModifierHandle::ToString() const
```

AST · строки 53–56

```
55 Возвращает FString::Printf(TEXT("%d"), Handle)
```

<a id="sym-273094"></a>

## FMovementModifierHandle::IsValid

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 58 · function

```
bool FMovementModifierHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда MODIFIER_INVALID_HANDLE.

AST · строки 58–61

```
60 Возвращает Handle != MODIFIER_INVALID_HANDLE
```

<a id="sym-273095"></a>

## FMovementModifierHandle::Invalidate

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 63 · function

```
void FMovementModifierHandle::Invalidate()
```

Выполняет присваивание Handle из MODIFIER_INVALID_HANDLE. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–66

```
65 Записывает в Handle значение MODIFIER_INVALID_HANDLE
```

<a id="sym-273096"></a>

## FMovementModifierParams_Async::FMovementModifierParams_Async

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 74 · function

```
FMovementModifierParams_Async::FMovementModifierParams_Async(UMoverSimulation * InSimulation,const FMoverSyncState * InSyncState,const FMoverTimeStep * InTimeStep)
```

AST · строки 74–80

```
75 Инициализирует — : Simulation(InSimulation) , SyncState(InSyncState) , TimeStep(InTimeStep)
79 Вызывает ensureMsgf(IsValid(), TEXT("Invalid initialization data for FMovementModifierParams_Async"))
```

<a id="sym-273097"></a>

## FMovementModifierParams_Async::FMovementModifierParams_Async

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 81 · prototype

```
FMovementModifierParams_Async::FMovementModifierParams_Async()
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-273098"></a>

## FMovementModifierParams_Async::IsValid

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 83 · function

```
bool FMovementModifierParams_Async::IsValid() const
```

AST · строки 83–86

```
85 Возвращает Simulation && SyncState && TimeStep
```

<a id="sym-273099"></a>

## FMovementModifierBase::FMovementModifierBase

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 107 · prototype

```
UE_API FMovementModifierBase::FMovementModifierBase()
```

[Разбор связанной реализации](symbols-0272.md#sym-271745)

<a id="sym-273100"></a>

## FMovementModifierBase::~FMovementModifierBase

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 108 · prototype

```
FMovementModifierBase::~FMovementModifierBase()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-273101"></a>

## FMovementModifierBase::OnStart

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 119 · function

```
void FMovementModifierBase::OnStart(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-273102"></a>

## FMovementModifierBase::OnEnd

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 122 · function

```
void FMovementModifierBase::OnEnd(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-273103"></a>

## FMovementModifierBase::OnPreMovement

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 127 · function

```
void FMovementModifierBase::OnPreMovement(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep)
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-273104"></a>

## FMovementModifierBase::OnPostMovement

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 130 · function

```
void FMovementModifierBase::OnPostMovement(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-273105"></a>

## FMovementModifierBase::StartModifier

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 133 · prototype

```
UE_API void FMovementModifierBase::StartModifier(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271746)

Комментарий исходника

```
Kicks off this modifier, allowing any initialization to occur.
```

<a id="sym-273106"></a>

## FMovementModifierBase::EndModifier

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 136 · prototype

```
UE_API void FMovementModifierBase::EndModifier(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271747)

Комментарий исходника

```
Ends this move, allowing any cleanup to occur.
```

<a id="sym-273107"></a>

## FMovementModifierBase::IsFinished

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 139 · prototype

```
UE_API bool FMovementModifierBase::IsFinished(double CurrentSimTimeMs) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271750)

Комментарий исходника

```
Runtime query whether this modifier is finished and can be destroyed. The default implementation is based on DurationMs.
```

<a id="sym-273108"></a>

## FMovementModifierBase::OnStart_Async

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 147 · function

```
void FMovementModifierBase::OnStart_Async(const FMovementModifierParams_Async & Params)
```

AST · строки 147–147

```
147 Пустое тело функции.
```

<a id="sym-273109"></a>

## FMovementModifierBase::OnEnd_Async

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 148 · function

```
void FMovementModifierBase::OnEnd_Async(const FMovementModifierParams_Async & Params)
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-273110"></a>

## FMovementModifierBase::OnPreMovement_Async

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 149 · function

```
void FMovementModifierBase::OnPreMovement_Async(const FMovementModifierParams_Async & Params)
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-273111"></a>

## FMovementModifierBase::OnPostMovement_Async

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 150 · function

```
void FMovementModifierBase::OnPostMovement_Async(const FMovementModifierParams_Async & Params)
```

AST · строки 150–150

```
150 Пустое тело функции.
```

<a id="sym-273112"></a>

## FMovementModifierBase::StartModifier_Async

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 152 · prototype

```
UE_API void FMovementModifierBase::StartModifier_Async(const FMovementModifierParams_Async & Params)
```

[Разбор связанной реализации](symbols-0272.md#sym-271748)

<a id="sym-273113"></a>

## FMovementModifierBase::EndModifier_Async

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 153 · prototype

```
UE_API void FMovementModifierBase::EndModifier_Async(const FMovementModifierParams_Async & Params)
```

[Разбор связанной реализации](symbols-0272.md#sym-271749)

<a id="sym-273114"></a>

## FMovementModifierBase::Clone

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 159 · prototype

```
UE_API FMovementModifierBase * FMovementModifierBase::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271751)

Комментарий исходника

```
@return newly allocated copy of this FMovementModifier. Must be overridden by child classes
```

<a id="sym-273115"></a>

## FMovementModifierBase::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 161 · prototype

```
UE_API void FMovementModifierBase::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0272.md#sym-271752)

<a id="sym-273116"></a>

## FMovementModifierBase::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 163 · prototype

```
UE_API UScriptStruct * FMovementModifierBase::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271753)

<a id="sym-273117"></a>

## FMovementModifierBase::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 165 · prototype

```
UE_API FString FMovementModifierBase::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271754)

<a id="sym-273118"></a>

## FMovementModifierBase::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 167 · function

```
void FMovementModifierBase::AddReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-273119"></a>

## FMovementModifierBase::Matches

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 174 · prototype

```
UE_API bool FMovementModifierBase::Matches(const FMovementModifierBase * Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271755)

Комментарий исходника

```
Used to compare modifiers and check if they are the same instance of modifiers.
Doesn't need to be overridden but more specific data to match is best
Note: Current default implementation only checks type and nothing else.
```

<a id="sym-273120"></a>

## FMovementModifierBase::GetHandle

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 176 · prototype

```
UE_API FMovementModifierHandle FMovementModifierBase::GetHandle() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271756)

<a id="sym-273121"></a>

## FMovementModifierBase::GenerateHandle

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 178 · prototype

```
UE_API void FMovementModifierBase::GenerateHandle()
```

[Разбор связанной реализации](symbols-0272.md#sym-271757)

<a id="sym-273122"></a>

## FMovementModifierBase::OverwriteHandleIfInvalid

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 185 · prototype

```
UE_API void FMovementModifierBase::OverwriteHandleIfInvalid(const FMovementModifierHandle & ValidModifierHandle)
```

[Разбор связанной реализации](symbols-0272.md#sym-271758)

Комментарий исходника

```
Used to write to a valid handle to a invalid handle
Currently used to write a local handle to modifiers that were added from a rollback so they don't have a handle yet
This is done to avoid queueing a modifier again as a local client applies potential input
```

<a id="sym-273123"></a>

## FMovementModifierBase::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 195 · function

```
bool FMovementModifierBase::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 195–198

```
197 Возвращает false
```

<a id="sym-273124"></a>

## FMovementModifierBase::GetGameplayTags

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 201 · function

```
void FMovementModifierBase::GetGameplayTags(FGameplayTagContainer & InOutTags) const
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-273125"></a>

## FMovementModifierGroup::FMovementModifierGroup

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 228 · function

```
FMovementModifierGroup::FMovementModifierGroup()
```

AST · строки 228–228

```
228 Пустое тело функции.
```

<a id="sym-273126"></a>

## FMovementModifierGroup::HasAnyMoves

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 230 · function

```
bool FMovementModifierGroup::HasAnyMoves() const
```

AST · строки 230–230

```
230 Возвращает (!ActiveModifiers.IsEmpty() || !QueuedModifiers.IsEmpty())
```

<a id="sym-273127"></a>

## FMovementModifierGroup::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 233 · prototype

```
UE_API void FMovementModifierGroup::NetSerialize(FArchive & Ar,uint8 MaxNumModifiersToSerialize=MAX_uint8)
```

[Разбор связанной реализации](symbols-0272.md#sym-271759)

Комментарий исходника

```
Serialize all modifiers and their states for this group
```

<a id="sym-273128"></a>

## FMovementModifierGroup::QueueMovementModifier

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 235 · prototype

```
UE_API void FMovementModifierGroup::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

[Разбор связанной реализации](symbols-0272.md#sym-271760)

<a id="sym-273129"></a>

## FMovementModifierGroup::CancelModifierFromHandle

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 237 · prototype

```
UE_API void FMovementModifierGroup::CancelModifierFromHandle(const FMovementModifierHandle & HandleToCancel)
```

[Разбор связанной реализации](symbols-0272.md#sym-271761)

<a id="sym-273130"></a>

## FMovementModifierGroup::CancelModifiersByTag

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 238 · prototype

```
UE_API void FMovementModifierGroup::CancelModifiersByTag(FGameplayTag Tag,bool bRequiresExactMatch=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271763)

<a id="sym-273131"></a>

## FMovementModifierGroup::GenerateActiveModifiers

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 241 · prototype

```
UE_API TArray<TSharedPtr<FMovementModifierBase>> FMovementModifierGroup::GenerateActiveModifiers(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271765)

Комментарий исходника

```
Generates active modifier list (by calling FlushModifierArrays) and returns the an array of all currently active modifiers
```

<a id="sym-273132"></a>

## FMovementModifierGroup::GenerateActiveModifiers_Async

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 243 · prototype

```
UE_API TArray<TSharedPtr<FMovementModifierBase>> FMovementModifierGroup::GenerateActiveModifiers_Async(const FMovementModifierParams_Async & Params)
```

[Разбор связанной реализации](symbols-0272.md#sym-271766)

<a id="sym-273133"></a>

## FMovementModifierGroup::operator =

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 246 · prototype

```
UE_API FMovementModifierGroup & FMovementModifierGroup::operator =(const FMovementModifierGroup & Other)
```

[Разбор связанной реализации](symbols-0272.md#sym-271768)

Комментарий исходника

```
Copy operator - deep copy so it can be used for archiving/saving off moves
```

<a id="sym-273134"></a>

## FMovementModifierGroup::operator ==

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 249 · prototype

```
UE_API bool FMovementModifierGroup::operator ==(const FMovementModifierGroup & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271769)

Комментарий исходника

```
Comparison operator - needs matching modifier along with identical states in those structs
```

<a id="sym-273135"></a>

## FMovementModifierGroup::operator !=

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 252 · prototype

```
UE_API bool FMovementModifierGroup::operator !=(const FMovementModifierGroup & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271770)

Комментарий исходника

```
Comparison operator
```

<a id="sym-273136"></a>

## FMovementModifierGroup::HasSameContents

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 255 · prototype

```
UE_API bool FMovementModifierGroup::HasSameContents(const FMovementModifierGroup & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271771)

Комментарий исходника

```
Checks only whether there are matching modifiers, but NOT necessarily identical states of each one
```

<a id="sym-273137"></a>

## FMovementModifierGroup::AddStructReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 258 · prototype

```
UE_API void FMovementModifierGroup::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271772)

Комментарий исходника

```
Exposes references to GC system
```

<a id="sym-273138"></a>

## FMovementModifierGroup::ToSimpleString

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 261 · prototype

```
UE_API FString FMovementModifierGroup::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271773)

Комментарий исходника

```
Get a simplified string representation of this group. Typically for debugging.
```

<a id="sym-273139"></a>

## FMovementModifierGroup::GetActiveModifiersIterator

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 264 · prototype

```
UE_API TArray<TSharedPtr<FMovementModifierBase>>::TConstIterator FMovementModifierGroup::GetActiveModifiersIterator() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271774)

Комментарий исходника

```
Const access to active moves
```

<a id="sym-273140"></a>

## FMovementModifierGroup::GetQueuedModifiersIterator

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 267 · prototype

```
UE_API TArray<TSharedPtr<FMovementModifierBase>>::TConstIterator FMovementModifierGroup::GetQueuedModifiersIterator() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271775)

Комментарий исходника

```
Const access to queued moves
```

<a id="sym-273141"></a>

## FMovementModifierGroup::Reset

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 270 · prototype

```
UE_API void FMovementModifierGroup::Reset()
```

[Разбор связанной реализации](symbols-0272.md#sym-271782)

Комментарий исходника

```
Clears active and queued modifiers
```

<a id="sym-273142"></a>

## FMovementModifierGroup::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 273 · prototype

```
UE_API bool FMovementModifierGroup::ShouldReconcile(const FMovementModifierGroup & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271783)

Комментарий исходника

```
Whether this modifier should reconcile with the authority state
```

<a id="sym-273143"></a>

## FMovementModifierGroup::FlushModifierArrays

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 283 · prototype

```
UE_API void FMovementModifierGroup::FlushModifierArrays(UMoverComponent * MoverComp,const FMoverTimeStep & TimeStep,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271776)

Комментарий исходника

```
Clears out any finished or invalid modifiers and adds any queued modifiers to the active modifiers
```

<a id="sym-273144"></a>

## FMovementModifierGroup::FlushModifierArrays_Async

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 285 · prototype

```
UE_API void FMovementModifierGroup::FlushModifierArrays_Async(const FMovementModifierParams_Async & Params)
```

[Разбор связанной реализации](symbols-0272.md#sym-271778)

<a id="sym-273145"></a>

## FMovementModifierGroup::NetSerializeMovementModifierArray

Plugins/Experimental/Mover/Source/Mover/Public/MovementModifier.h, строка 288 · prototype

```
UE_API void FMovementModifierGroup::NetSerializeMovementModifierArray(FArchive & Ar,TArray<TSharedPtr<FMovementModifierBase>> & ModifierArray,uint8 MaxNumModifiersToSerialize=MAX_uint8)
```

[Разбор связанной реализации](symbols-0272.md#sym-271781)

Комментарий исходника

```
Helper function for serializing array of movement modifiers
```

<a id="sym-273146"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 40 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FMover_OnPreSimTick,const FMoverTimeStep &,TimeStep,const FMoverInputCmdContext &,InputCmd)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnPreSimTick,const FMoverTimeStep &,TimeStep,const FMoverInputCmdContext &,InputCmd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-273147"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 43 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams(FMover_OnPreMovement,const FMoverTimeStep &,TimeStep,const FMoverInputCmdContext &,InputCmd,const FMoverSyncState &,SyncState,const FMoverAuxStateContext &,AuxState)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnPreMovement,const FMoverTimeStep &,TimeStep,const FMoverInputCmdContext &,InputCmd,const FMoverSyncState &,SyncState,const FMoverAuxStateContext &,AuxState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:80  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-273148"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 46 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FMover_OnPostMovement,const FMoverTimeStep &,TimeStep,FMoverSyncState &,SyncState,FMoverAuxStateContext &,AuxState)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnPostMovement,const FMoverTimeStep &,TimeStep,FMoverSyncState &,SyncState,FMoverAuxStateContext &,AuxState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-273149"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 49 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMover_OnPostSimTick,const FMoverTimeStep &,TimeStep)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnPostSimTick,const FMoverTimeStep &,TimeStep). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-273150"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 53 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FMover_OnPostSimRollback,const FMoverTimeStep &,CurrentTimeStep,const FMoverTimeStep &,ExpungedTimeStep)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnPostSimRollback,const FMoverTimeStep &,CurrentTimeStep,const FMoverTimeStep &,ExpungedTimeStep). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-273151"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 56 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FMover_OnMovementModeChanged,const FName &,PreviousMovementModeName,const FName &,NewMovementModeName)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnMovementModeChanged,const FName &,PreviousMovementModeName,const FName &,NewMovementModeName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-273152"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 59 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FourParams(FMover_OnTeleportSucceeded,const FVector &,FromLocation,const FQuat &,FromRotation,const FVector &,ToLocation,const FQuat &,ToRotation)
```

Явное объявление · строки 59–59

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnTeleportSucceeded,const FVector &,FromLocation,const FQuat &,FromRotation,const FVector &,ToLocation,const FQuat &,ToRotation). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:80  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-273153"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 62 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_FiveParams(FMover_OnTeleportFailed,const FVector &,FromLocation,const FQuat &,FromRotation,const FVector &,ToLocation,const FQuat &,ToRotation,ETeleportFailureReason,TeleportFailureReason)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnTeleportFailed,const FVector &,FromLocation,const FQuat &,FromRotation,const FVector &,ToLocation,const FQuat &,ToRotation,ETeleportFailureReason,TeleportFailureReason). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:89  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name, Param5Type Param5Name))
```

<a id="sym-273154"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 66 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FMover_OnGameplayTagAdded,const FGameplayTag &,Tag,const FMoverEventContext &,EventContext,bool,bIsExternalTag)
```

Явное объявление · строки 66–66

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnGameplayTagAdded,const FGameplayTag &,Tag,const FMoverEventContext &,EventContext,bool,bIsExternalTag). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-273155"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 70 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FMover_OnGameplayTagRemoved,const FGameplayTag &,Tag,const FMoverEventContext &,EventContext,bool,bIsExternalTag)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnGameplayTagRemoved,const FGameplayTag &,Tag,const FMoverEventContext &,EventContext,bool,bIsExternalTag). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-273156"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 73 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMover_OnTransitionTriggered,const UBaseMovementModeTransition *,ModeTransition)
```

Явное объявление · строки 73–73

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnTransitionTriggered,const UBaseMovementModeTransition *,ModeTransition). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-273157"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 76 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FMover_OnPostFinalize,const FMoverSyncState &,SyncState,const FMoverAuxStateContext &,AuxState)
```

Явное объявление · строки 76–76

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnPostFinalize,const FMoverSyncState &,SyncState,const FMoverAuxStateContext &,AuxState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-273158"></a>

## DECLARE_DYNAMIC_DELEGATE_ThreeParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 79 · prototype

```
DECLARE_DYNAMIC_DELEGATE_ThreeParams(FMover_ProcessGeneratedMovement,const FMoverTickStartData &,StartState,const FMoverTimeStep &,TimeStep,FProposedMove &,OutProposedMove)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (FMover_ProcessGeneratedMovement,const FMoverTickStartData &,StartState,const FMoverTimeStep &,TimeStep,FProposedMove &,OutProposedMove). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:70  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-273159"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 83 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FMover_OnPostSimEventReceived,const FMoverSimulationEventData &)
```

Явное объявление · строки 83–83

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnPostSimEventReceived,const FMoverSimulationEventData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-273160"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 86 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FMover_OnBasedMovementApplied,const FTransform &,TransformDelta,const FMoverTimeStep &,TimeStep)
```

Явное объявление · строки 86–86

```
Объявляет многоадресный делегат. Аргументы объявления — (FMover_OnBasedMovementApplied,const FTransform &,TransformDelta,const FMoverTimeStep &,TimeStep). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-273161"></a>

## UMoverComponent::UMoverComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 99 · prototype

```
UMoverComponent::UMoverComponent()
```

[Разбор связанной реализации](symbols-0272.md#sym-271784)

<a id="sym-273162"></a>

## UMoverComponent::InitializeComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 101 · prototype

```
void UMoverComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0272.md#sym-271785)

<a id="sym-273163"></a>

## UMoverComponent::UninitializeComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 102 · prototype

```
void UMoverComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0272.md#sym-271786)

<a id="sym-273164"></a>

## UMoverComponent::OnRegister

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 103 · prototype

```
void UMoverComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0272.md#sym-271787)

<a id="sym-273165"></a>

## UMoverComponent::RegisterComponentTickFunctions

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 104 · prototype

```
void UMoverComponent::RegisterComponentTickFunctions(bool bRegister)
```

[Разбор связанной реализации](symbols-0272.md#sym-271788)

<a id="sym-273166"></a>

## UMoverComponent::PostLoad

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 105 · prototype

```
void UMoverComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0272.md#sym-271789)

<a id="sym-273167"></a>

## UMoverComponent::BeginPlay

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 106 · prototype

```
void UMoverComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0272.md#sym-271790)

<a id="sym-273168"></a>

## UMoverComponent::EndPlay

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 107 · prototype

```
void UMoverComponent::EndPlay(const EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-0272.md#sym-271791)

<a id="sym-273169"></a>

## UMoverComponent::BindProcessGeneratedMovement

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 172 · prototype

```
void UMoverComponent::BindProcessGeneratedMovement(FMover_ProcessGeneratedMovement ProcessGeneratedMovementEvent)
```

[Разбор связанной реализации](symbols-0272.md#sym-271792)

Комментарий исходника

```
Binds event for processing movement after it has been generated. Allows for final modifications to proposed movement before it's executed.
```

<a id="sym-273170"></a>

## UMoverComponent::UnbindProcessGeneratedMovement

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 175 · prototype

```
void UMoverComponent::UnbindProcessGeneratedMovement()
```

[Разбор связанной реализации](symbols-0272.md#sym-271793)

Комментарий исходника

```
Clears current bound event for processing movement after it has been generated.
```

<a id="sym-273171"></a>

## UMoverComponent::OnBeginOverlap

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 179 · function

```
void UMoverComponent::OnBeginOverlap(UPrimitiveComponent * OverlappedComp,AActor * Other,UPrimitiveComponent * OtherComp,int32 OtherBodyIndex,bool bFromSweep,const FHitResult & SweepResult)
```

AST · строки 179–179

```
179 Пустое тело функции.
```

<a id="sym-273172"></a>

## UMoverComponent::ProduceInput

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 186 · prototype

```
void UMoverComponent::ProduceInput(const int32 DeltaTimeMS,FMoverInputCmdContext * Cmd)
```

[Разбор связанной реализации](symbols-0272.md#sym-271794)

Комментарий исходника

```
Get latest local input prior to simulation step. Called by backend system on owner's instance (autonomous or authority).
```

<a id="sym-273173"></a>

## UMoverComponent::FinalizeFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 189 · prototype

```
void UMoverComponent::FinalizeFrame(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271795)

Комментарий исходника

```
Take output for simulation. Called by backend system.
```

<a id="sym-273174"></a>

## UMoverComponent::FinalizeUnchangedFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 192 · prototype

```
void UMoverComponent::FinalizeUnchangedFrame()
```

[Разбор связанной реализации](symbols-0272.md#sym-271796)

Комментарий исходника

```
Take output for simulation when no simulation state changes have occurred. Called by backend system.
```

<a id="sym-273175"></a>

## UMoverComponent::FinalizeSmoothingFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 195 · prototype

```
void UMoverComponent::FinalizeSmoothingFrame(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271797)

Комментарий исходника

```
Take smoothed simulation state. Called by backend system, if supported.
```

<a id="sym-273176"></a>

## UMoverComponent::TickInterpolatedSimProxy

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 198 · prototype

```
void UMoverComponent::TickInterpolatedSimProxy(const FMoverTimeStep & TimeStep,const FMoverInputCmdContext & InputCmd,UMoverComponent * MoverComp,const FMoverSyncState & CachedSyncState,const FMoverSyncState & SyncState,const FMoverAuxStateContext & AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271798)

Комментарий исходника

```
This is an opportunity to run code on the code on the simproxy in interpolated mode - currently used to help activate and deactivate modifiers on the simproxy in interpolated mode
```

<a id="sym-273177"></a>

## UMoverComponent::OnSimulationStateInitialized

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 201 · prototype

```
void UMoverComponent::OnSimulationStateInitialized(const FMoverSyncState & InitialSyncState,const FMoverAuxStateContext & InitialAuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271799)

Комментарий исходника

```
Seed initial values based on component's state. Called by backend system.
```

<a id="sym-273178"></a>

## UMoverComponent::GetRegisteredMoves

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 248 · prototype

```
const TArray<TObjectPtr<ULayeredMoveLogic>> * UMoverComponent::GetRegisteredMoves() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271841)

<a id="sym-273179"></a>

## UMoverComponent::FlushPendingMoveRegistrations

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 253 · prototype

```
void UMoverComponent::FlushPendingMoveRegistrations()
```

[Разбор связанной реализации](symbols-0272.md#sym-271817)

Комментарий исходника

```
Flushes MovesPendingRegistration and MovesPendingUnregistration into RegisteredMoves.
Extracted so async backends (e.g. ChaosMover) can drive registration without calling
the full PreSimulationTick, which is intended for the synchronous path only.
```

<a id="sym-273180"></a>

## UMoverComponent::RegisterMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 257 · function

```
void UMoverComponent::RegisterMove(TSubclassOf<MoveT> MoveClass=MoveT::StaticClass ())
```

Передаёт управление K2_RegisterMove с аргументами MoveClass. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает K2_RegisterMove(MoveClass)
```

<a id="sym-273181"></a>

## UMoverComponent::K2_RegisterMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 264 · prototype

```
void UMoverComponent::K2_RegisterMove(TSubclassOf<ULayeredMoveLogic> MoveClass)
```

[Разбор связанной реализации](symbols-0272.md#sym-271842)

Комментарий исходника

```
Registers layered move logic
```

<a id="sym-273182"></a>

## UMoverComponent::K2_RegisterMoves

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 268 · prototype

```
void UMoverComponent::K2_RegisterMoves(TArray<TSubclassOf<ULayeredMoveLogic>> MoveClasses)
```

[Разбор связанной реализации](symbols-0272.md#sym-271844)

Комментарий исходника

```
Registers an array of layered move logic classes
```

<a id="sym-273183"></a>

## UMoverComponent::UnregisterMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 272 · function

```
void UMoverComponent::UnregisterMove(TSubclassOf<MoveT> MoveClass=MoveT::StaticClass ())
```

Передаёт управление K2_UnregisterMove с аргументами MoveClass. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает K2_UnregisterMove(MoveClass)
```

<a id="sym-273184"></a>

## UMoverComponent::K2_UnregisterMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 279 · prototype

```
void UMoverComponent::K2_UnregisterMove(TSubclassOf<ULayeredMoveLogic> MoveClass)
```

[Разбор связанной реализации](symbols-0272.md#sym-271845)

Комментарий исходника

```
Unregisters layered move logic
```

<a id="sym-273185"></a>

## UMoverComponent::QueueLayeredMoveActivationWithContext

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 282 · function

```
bool UMoverComponent::QueueLayeredMoveActivationWithContext(const ActivationParamsT & ActivationParams,TSubclassOf<MoveT> MoveClass=MoveT::StaticClass ())
```

Возвращает результат MakeAndQueueLayeredMove с аргументами MoveClass, &ActivationParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает MakeAndQueueLayeredMove(MoveClass, &ActivationParams)
```

<a id="sym-273186"></a>

## UMoverComponent::K2_QueueLayeredMoveActivationWithContext

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 293 · prototype

```
bool UMoverComponent::K2_QueueLayeredMoveActivationWithContext(TSubclassOf<ULayeredMoveLogic> MoveLogicClass,const int32 & MoveAsRawData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271847)

Комментарий исходника

```
Queues a layered move for activation.
Takes a Activation Context which provides context to set Layered Move Data.
Make sure Activation Context type matches layered Move Data
```

<a id="sym-273187"></a>

## UMoverComponent::DECLARE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 294 · prototype

```
UMoverComponent::DECLARE_FUNCTION(execK2_QueueLayeredMoveActivationWithContext)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-273188"></a>

## UMoverComponent::QueueLayeredMoveActivation

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 303 · prototype

```
bool UMoverComponent::QueueLayeredMoveActivation(TSubclassOf<ULayeredMoveLogic> MoveLogicClass)
```

[Разбор связанной реализации](symbols-0272.md#sym-271849)

Комментарий исходника

```
Queues a layered move for activation.
Takes NO Activation Context meaning the layered move will be activated using default Move Data.
Note: Changing Move Data is still possible in the layered move logic itself
See QueueLayeredMoveActivationWithContext for activating a layered move with context
```

<a id="sym-273189"></a>

## UMoverComponent::K2_QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 310 · prototype

```
void UMoverComponent::K2_QueueLayeredMove(const int32 & MoveAsRawData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271850)

Комментарий исходника

```
Queue a layered move to start during the next simulation frame. This will clone whatever move you pass in, so you'll need to fully set it up before queuing.
@param LayeredMove			The move to queue, which must be a LayeredMoveBase sub-type.
```

<a id="sym-273190"></a>

## UMoverComponent::DECLARE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 311 · prototype

```
UMoverComponent::DECLARE_FUNCTION(execK2_QueueLayeredMove)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-273191"></a>

## UMoverComponent::QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 314 · prototype

```
void UMoverComponent::QueueLayeredMove(TSharedPtr<FLayeredMoveBase> Move)
```

[Разбор связанной реализации](symbols-0272.md#sym-271853)

Комментарий исходника

```
Queue a layered move to start during the next simulation frame
```

<a id="sym-273192"></a>

## UMoverComponent::ScheduleLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 334 · prototype

```
void UMoverComponent::ScheduleLayeredMove(TSharedPtr<FLayeredMoveBase> Move)
```

[Разбор связанной реализации](symbols-0272.md#sym-271852)

Комментарий исходника

```
Advance Usage. This will only become relevant to Mover in general when Layered Moves are automatically networked (pending, only Chaos Mover networks them by default)
Queue a scheduled move to take place after delay (tunable in the NetworkPhysicsSettingsComponent)
ensuring it gets executed on the same frame on all networked end points. @see UNetworkPhysicsSettingsComponent, @see FNetworkPhysicsSettings
Examples:
1. For an Autonomous Proxy Actor: An autonomous proxy might want to schedule a move that can be dodged by other players, for instance and air stomp, so that it starts executing on the same frame for sim proxies
   giving them a fair chance to dodge it. The server might also need to schedule 
2. For an actor moved on the Server authoritatively. Since the server runs behind clients, if it wants to avoid corrections it needs to schedule execution of moves in the future so they get
   executed on the same frame on all end points. For instance, a platform changing direction as a result of some unpredictable event (such as colliding with a player character) 
   should be scheduled if we want to guarantee correction-free physical interactions with that platform

Pros: Everybody executes on the same frame (or at roughly the same time in variable dt), less correction, no surprises.
Cons: Delay in execution, needs to be masked with anticipation anim. Significant lag (several frames).

Default to using QueueLayeredMove instead, except for advanced use cases where it is important the move get executed on the same frame on all end points.

@param Move			The layered move to queue, which must be a FLayeredMoveBase sub - type.
```

<a id="sym-273193"></a>

## UMoverComponent::QueueScheduledLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 338 · prototype

```
void UMoverComponent::QueueScheduledLayeredMove(const FScheduledLayeredMove & ScheduledLayeredMove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271854)

Комментарий исходника

```
Queue a scheduled layered move. Thread safe, can be used outside the game thread.
```

<a id="sym-273194"></a>

## UMoverComponent::K2_QueueMovementModifier

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 348 · prototype

```
FMovementModifierHandle UMoverComponent::K2_QueueMovementModifier(const int32 & MoveAsRawData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271855)

Комментарий исходника

```
Queue a Movement Modifier to start during the next simulation frame. This will clone whatever move you pass in, so you'll need to fully set it up before queuing.
@param MovementModifier The modifier to queue, which must be a LayeredMoveBase sub-type.
@return Returns a Modifier handle that can be used to query or cancel the movement modifier
```

<a id="sym-273195"></a>

## UMoverComponent::DECLARE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 349 · prototype

```
UMoverComponent::DECLARE_FUNCTION(execK2_QueueMovementModifier)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-273196"></a>

## UMoverComponent::QueueMovementModifier

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 352 · prototype

```
FMovementModifierHandle UMoverComponent::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

[Разбор связанной реализации](symbols-0272.md#sym-271857)

Комментарий исходника

```
Queue a Movement Modifier to start during the next simulation frame.
```

<a id="sym-273197"></a>

## UMoverComponent::CancelModifierFromHandle

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 358 · prototype

```
void UMoverComponent::CancelModifierFromHandle(FMovementModifierHandle ModifierHandle)
```

[Разбор связанной реализации](symbols-0272.md#sym-271858)

Комментарий исходника

```
Cancel any active or queued Modifiers with the handle passed in.
```

<a id="sym-273198"></a>

## UMoverComponent::CancelFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 364 · prototype

```
void UMoverComponent::CancelFeaturesWithTag(FGameplayTag TagToCancel,bool bRequireExactMatch=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271859)

Комментарий исходника

```
Cancel any active or queued movement features (layered moves, modifiers, etc.) that have a matching gameplay tag. Does not affect the active movement mode.
```

<a id="sym-273199"></a>

## UMoverComponent::HasFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 370 · prototype

```
bool UMoverComponent::HasFeaturesWithTag(FGameplayTag TagToCancel,bool bRequireExactMatch=false) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271860)

Комментарий исходника

```
Check any active or queued movement features (layered moves, modifiers, etc.) for a matching gameplay tag.
```

<a id="sym-273200"></a>

## UMoverComponent::K2_QueueInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 377 · prototype

```
void UMoverComponent::K2_QueueInstantMovementEffect(const int32 & EffectAsRawData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271861)

Комментарий исходника

```
Queue an Instant Movement Effect to start at the end of this frame or start of the next subtick - whichever happens first. This will clone whatever move you pass in, so you'll need to fully set it up before queuing.
@param InstantMovementEffect			The effect to queue, which must be a FInstantMovementEffect sub-type.
```

<a id="sym-273201"></a>

## UMoverComponent::DECLARE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 378 · prototype

```
UMoverComponent::DECLARE_FUNCTION(execK2_QueueInstantMovementEffect)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-273202"></a>

## UMoverComponent::K2_ScheduleInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 387 · prototype

```
void UMoverComponent::K2_ScheduleInstantMovementEffect(const int32 & EffectAsRawData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271863)

Комментарий исходника

```
Schedule an Instant Movement Effect to be applied as early as possible while ensuring it gets executed on the same frame on all networked end points.
This adds a delay to the application of the effect, tunable in the NetworkPhysicsSettingsComponent. @see UNetworkPhysicsSettingsComponent, @see FNetworkPhysicsSettings, @see EventSchedulingMinDelaySeconds
This will clone whatever move you pass in, so you'll need to fully set it up before queuing.
@param InstantMovementEffect			The effect to queue, which must be a FInstantMovementEffect sub-type.
```

<a id="sym-273203"></a>

## UMoverComponent::DECLARE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 388 · prototype

```
UMoverComponent::DECLARE_FUNCTION(execK2_ScheduleInstantMovementEffect)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-273204"></a>

## UMoverComponent::QueueInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 394 · prototype

```
void UMoverComponent::QueueInstantMovementEffect(TSharedPtr<FInstantMovementEffect> InstantMovementEffect)
```

[Разбор связанной реализации](symbols-0272.md#sym-271867)

Комментарий исходника

```
Queue a Instant Movement Effect to take place at the end of this frame or start of the next subtick - whichever happens first
 @param InstantMovementEffect			The effect to queue, which must be a FInstantMovementEffect sub - type.
```

<a id="sym-273205"></a>

## UMoverComponent::ScheduleInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 402 · prototype

```
void UMoverComponent::ScheduleInstantMovementEffect(TSharedPtr<FInstantMovementEffect> InstantMovementEffect)
```

[Разбор связанной реализации](symbols-0272.md#sym-271865)

Комментарий исходника

```
Advance Usage. This will only become relevant to Mover in general when Instant Movement Effects are automatically networked (pending, only Chaos Mover networks them by default)
Queue a scheduled Instant Movement Effect to take place after delay (tunable in the NetworkPhysicsSettingsComponent)
ensuring it gets executed on the same frame on all networked end points. @see UNetworkPhysicsSettingsComponent, @see FNetworkPhysicsSettings
Default to using QueueInstantMovementEffect instead, except for advanced use cases where it is important the effect get executed on the same frame on all end points.
@param InstantMovementEffect			The effect to queue, which must be a FInstantMovementEffect sub - type.
```

<a id="sym-273206"></a>

## UMoverComponent::QueueInstantMovementEffect_Internal

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 405 · prototype

```
void UMoverComponent::QueueInstantMovementEffect_Internal(const FMoverTimeStep & TimeStep,TSharedPtr<FInstantMovementEffect> InstantMovementEffect)
```

[Разбор связанной реализации](symbols-0272.md#sym-271866)

Комментарий исходника

```
Queue an instant movement effect in async mode. Do not use on the game thread.
```

<a id="sym-273207"></a>

## UMoverComponent::QueueScheduledInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 409 · prototype

```
void UMoverComponent::QueueScheduledInstantMovementEffect(const FScheduledInstantMovementEffect & ScheduledInstantMovementEffect)
```

[Разбор связанной реализации](symbols-0272.md#sym-271868)

Комментарий исходника

```
Queue a scheduled instant movement effect. Thread safe, can be used outside the game thread.
```

<a id="sym-273208"></a>

## UMoverComponent::QueueNextMode

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 414 · prototype

```
void UMoverComponent::QueueNextMode(FName DesiredModeName,bool bShouldReenter=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271873)

Комментарий исходника

```
Queue a movement mode change to occur during the next simulation frame. If bShouldReenter is true, then a mode change will occur even if already in that mode.
```

<a id="sym-273209"></a>

## UMoverComponent::AddMovementModeFromClass

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 418 · prototype

```
UBaseMovementMode * UMoverComponent::AddMovementModeFromClass(FName ModeName,TSubclassOf<UBaseMovementMode> MovementMode)
```

[Разбор связанной реализации](symbols-0272.md#sym-271875)

Комментарий исходника

```
Add a movement mode to available movement modes. Returns true if the movement mode was added successfully. Returns the mode that was made.
```

<a id="sym-273210"></a>

## UMoverComponent::AddMovementModeFromObject

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 422 · prototype

```
bool UMoverComponent::AddMovementModeFromObject(FName ModeName,UBaseMovementMode * MovementMode)
```

[Разбор связанной реализации](symbols-0272.md#sym-271876)

Комментарий исходника

```
Add a movement mode to available movement modes. Returns true if the movement mode was added successfully
```

<a id="sym-273211"></a>

## UMoverComponent::RemoveMovementMode

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 426 · prototype

```
bool UMoverComponent::RemoveMovementMode(FName ModeName)
```

[Разбор связанной реализации](symbols-0272.md#sym-271877)

Комментарий исходника

```
Removes a movement mode from available movement modes. Returns number of modes removed from the available movement modes.
```

<a id="sym-273212"></a>

## UMoverComponent::SetGravityOverride

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 431 · prototype

```
void UMoverComponent::SetGravityOverride(bool bOverrideGravity,FVector GravityAcceleration=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271888)

Комментарий исходника

```
Set gravity override, as a directional acceleration in worldspace.  Gravity on Earth would be {x=0,y=0,z=-980}
```

<a id="sym-273213"></a>

## UMoverComponent::GetGravityAcceleration

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 435 · prototype

```
FVector UMoverComponent::GetGravityAcceleration() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271889)

Комментарий исходника

```
Get the current acceleration due to gravity (cm/s^2) in worldspace
```

<a id="sym-273214"></a>

## UMoverComponent::GetWorldToGravityTransform

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 438 · function

```
FQuat UMoverComponent::GetWorldToGravityTransform() const
```

AST · строки 438–438

```
438 Возвращает WorldToGravityTransform
```

<a id="sym-273215"></a>

## UMoverComponent::GetGravityToWorldTransform

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 441 · function

```
FQuat UMoverComponent::GetGravityToWorldTransform() const
```

AST · строки 441–441

```
441 Возвращает GravityToWorldTransform
```

<a id="sym-273216"></a>

## UMoverComponent::SetUpDirectionOverride

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 445 · prototype

```
void UMoverComponent::SetUpDirectionOverride(bool bOverrideUpDirection,FVector UpDirection=FVector::UpVector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271890)

Комментарий исходника

```
Set UpDirection override. This is a fixed direction that overrides the gravity-derived up direction.
```

<a id="sym-273217"></a>

## UMoverComponent::GetUpDirection

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 449 · prototype

```
FVector UMoverComponent::GetUpDirection() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271891)

Комментарий исходника

```
Get the normalized direction considered "up" in worldspace. Typically aligned with gravity, and typically determines the plane an actor tries to move along.
```

<a id="sym-273218"></a>

## UMoverComponent::GetPlanarConstraint

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 453 · prototype

```
const FPlanarConstraint & UMoverComponent::GetPlanarConstraint() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271892)

Комментарий исходника

```
Access the planar constraint that may be limiting movement direction
```

<a id="sym-273219"></a>

## UMoverComponent::SetPlanarConstraint

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 457 · prototype

```
void UMoverComponent::SetPlanarConstraint(const FPlanarConstraint & InConstraint)
```

[Разбор связанной реализации](symbols-0272.md#sym-271893)

Комментарий исходника

```
Sets planar constraint that can limit movement direction
```

<a id="sym-273220"></a>

## UMoverComponent::SetBaseVisualComponentTransform

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 461 · prototype

```
void UMoverComponent::SetBaseVisualComponentTransform(const FTransform & ComponentTransform)
```

[Разбор связанной реализации](symbols-0272.md#sym-271894)

Комментарий исходника

```
Sets BaseVisualComponentTransform used for cases where we want to move the visual component away from the root component. See @BaseVisualComponentTransform
```

<a id="sym-273221"></a>

## UMoverComponent::GetBaseVisualComponentTransform

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 465 · prototype

```
FTransform UMoverComponent::GetBaseVisualComponentTransform() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271895)

Комментарий исходника

```
Gets BaseVisualComponentTransform used for cases where we want to move the visual component away from the root component. See @BaseVisualComponentTransform
```

<a id="sym-273222"></a>

## UMoverComponent::SetUseDeferredGroupMovement

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 469 · prototype

```
void UMoverComponent::SetUseDeferredGroupMovement(bool bEnable)
```

[Разбор связанной реализации](symbols-0272.md#sym-271896)

Комментарий исходника

```
Sets whether this mover component can use grouped movement updates, which improve performance but can cause attachments to update later than expected
```

<a id="sym-273223"></a>

## UMoverComponent::IsUsingDeferredGroupMovement

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 473 · prototype

```
bool UMoverComponent::IsUsingDeferredGroupMovement() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271897)

Комментарий исходника

```
Returns true if this component is actually using grouped movement updates, which checks the flag and any global settings
```

<a id="sym-273224"></a>

## UMoverComponent::ConvertLocalRootMotionToWorld

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 482 · prototype

```
FTransform UMoverComponent::ConvertLocalRootMotionToWorld(const FTransform & LocalRootMotionTransform,float DeltaSeconds,const FTransform * AlternateActorToWorld=nullptr,const FMotionWarpingUpdateContext * OptionalWarpingContext=nullptr) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271879)

Комментарий исходника

```
Converts a local root motion transform to worldspace. 
@param AlternateActorToWorld   allows specification of a different actor root transform, for cases when root motion isn't directly being applied to this actor (async simulations)
@param OptionalWarpingContext   allows specification of a warping context, for use with root motion that is asynchronous from the actor (async simulations)
```

<a id="sym-273225"></a>

## UMoverComponent::GetUpdatedComponentTransform

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 491 · prototype

```
FTransform UMoverComponent::GetUpdatedComponentTransform() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271880)

Комментарий исходника

```
Get the transform of the root component that our Mover simulation is moving
```

<a id="sym-273226"></a>

## UMoverComponent::SetUpdatedComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 495 · prototype

```
void UMoverComponent::SetUpdatedComponent(USceneComponent * NewUpdatedComponent)
```

[Разбор связанной реализации](symbols-0272.md#sym-271881)

Комментарий исходника

```
Sets which component we're using as the root of our movement
```

<a id="sym-273227"></a>

## UMoverComponent::GetUpdatedComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 499 · prototype

```
USceneComponent * UMoverComponent::GetUpdatedComponent() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271882)

Комментарий исходника

```
Access the root component of the actor that our Mover simulation is moving
```

<a id="sym-273228"></a>

## UMoverComponent::GetUpdatedComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 503 · function

```
T * UMoverComponent::GetUpdatedComponent() const
```

AST · строки 503–507

```
505 Операция — static_assert(TPointerIsConvertibleFromTo<T, const USceneComponent>::Value, "'T' template parameter to GetUpdatedComponent must be derived from USceneComponent");
506 Возвращает Cast<T>(GetUpdatedComponent())
```

<a id="sym-273229"></a>

## UMoverComponent::GetPrimaryVisualComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 511 · prototype

```
USceneComponent * UMoverComponent::GetPrimaryVisualComponent() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271883)

Комментарий исходника

```
Access the primary visual component of the actor
```

<a id="sym-273230"></a>

## UMoverComponent::GetPrimaryVisualComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 515 · function

```
T * UMoverComponent::GetPrimaryVisualComponent() const
```

AST · строки 515–518

```
517 Возвращает Cast<T>(GetPrimaryVisualComponent())
```

<a id="sym-273231"></a>

## UMoverComponent::SetPrimaryVisualComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 522 · prototype

```
void UMoverComponent::SetPrimaryVisualComponent(USceneComponent * SceneComponent)
```

[Разбор связанной реализации](symbols-0272.md#sym-271884)

Комментарий исходника

```
Sets this Mover actor's primary visual component. Must be a descendant of the updated component that acts as our movement root.
```

<a id="sym-273232"></a>

## UMoverComponent::GetVelocity

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 526 · prototype

```
FVector UMoverComponent::GetVelocity() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271885)

Комментарий исходника

```
Get the current velocity (units per second, worldspace)
```

<a id="sym-273233"></a>

## UMoverComponent::GetMovementIntent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 530 · prototype

```
FVector UMoverComponent::GetMovementIntent() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271886)

Комментарий исходника

```
Get the intended movement direction in worldspace with magnitude (range 0-1)
```

<a id="sym-273234"></a>

## UMoverComponent::GetTargetOrientation

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 534 · prototype

```
FRotator UMoverComponent::GetTargetOrientation() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271887)

Комментарий исходника

```
Get the orientation that the actor is moving towards
```

<a id="sym-273235"></a>

## UMoverComponent::GetFutureTrajectory

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 539 · prototype

```
TArray<FTrajectorySampleInfo> UMoverComponent::GetFutureTrajectory(float FutureSeconds,float SamplesPerSecond)
```

[Разбор связанной реализации](symbols-0272.md#sym-271898)

Комментарий исходника

```
Get a sampling of where the actor is projected to be in the future, based on a current state. Note that this is projecting ideal movement without doing full simulation and collision.
```

<a id="sym-273236"></a>

## UMoverComponent::GetPredictedTrajectory

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 544 · prototype

```
TArray<FTrajectorySampleInfo> UMoverComponent::GetPredictedTrajectory(FMoverPredictTrajectoryParams PredictionParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271899)

Комментарий исходника

```
Get a sampling of where the actor is projected to be in the future, based on a current state. Note that this is projecting ideal movement without doing full simulation and collision.
The first sample info of the returned array corresponds to the current state of the mover.
```

<a id="sym-273237"></a>

## UMoverComponent::GetMovementModeName

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 548 · prototype

```
FName UMoverComponent::GetMovementModeName() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271900)

Комментарий исходника

```
Get the current movement mode name
```

<a id="sym-273238"></a>

## UMoverComponent::GetNextMovementModeName

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 552 · prototype

```
FName UMoverComponent::GetNextMovementModeName() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271901)

Комментарий исходника

```
Gets the name of the next movement mode, if a change is queued. Returns the current mode name otherwise.
```

<a id="sym-273239"></a>

## UMoverComponent::GetMovementMode

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 556 · prototype

```
const UBaseMovementMode * UMoverComponent::GetMovementMode() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271902)

Комментарий исходника

```
Get the current movement mode
```

<a id="sym-273240"></a>

## UMoverComponent::GetMovementBase

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 560 · prototype

```
UPrimitiveComponent * UMoverComponent::GetMovementBase() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271903)

Комментарий исходника

```
Get the current movement base. Null if there isn't one.
```

<a id="sym-273241"></a>

## UMoverComponent::GetMovementBaseBoneName

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 564 · prototype

```
FName UMoverComponent::GetMovementBaseBoneName() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271904)

Комментарий исходника

```
Get the current movement base bone, NAME_None if there isn't one.
```

<a id="sym-273242"></a>

## UMoverComponent::HasValidCachedState

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 569 · prototype

```
bool UMoverComponent::HasValidCachedState() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271905)

Комментарий исходника

```
Signals whether we have a sync state saved yet. If not, most queries will not be meaningful.
```

<a id="sym-273243"></a>

## UMoverComponent::GetSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 573 · prototype

```
const FMoverSyncState & UMoverComponent::GetSyncState() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271906)

Комментарий исходника

```
Access the most recent captured sync state.
```

<a id="sym-273244"></a>

## UMoverComponent::HasValidCachedInputCmd

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 578 · prototype

```
bool UMoverComponent::HasValidCachedInputCmd() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271910)

Комментарий исходника

```
Signals whether we have input data saved yet. If not, input queries will not be meaningful.
```

<a id="sym-273245"></a>

## UMoverComponent::GetLastInputCmd

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 582 · prototype

```
const FMoverInputCmdContext & UMoverComponent::GetLastInputCmd() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271911)

Комментарий исходника

```
Access the most recently-used inputs.
```

<a id="sym-273246"></a>

## UMoverComponent::GetLastTimeStep

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 586 · prototype

```
const FMoverTimeStep & UMoverComponent::GetLastTimeStep() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271912)

Комментарий исходника

```
Get the most recent TimeStep
```

<a id="sym-273247"></a>

## UMoverComponent::TryGetFloorCheckHitResult

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 590 · prototype

```
bool UMoverComponent::TryGetFloorCheckHitResult(FHitResult & OutHitResult) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271907)

Комментарий исходника

```
Access the most recent floor check hit result.
```

<a id="sym-273248"></a>

## UMoverComponent::GetSimBlackboard

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 594 · prototype

```
const UMoverBlackboard * UMoverComponent::GetSimBlackboard() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271908)

Комментарий исходника

```
Access the read-only version of the Mover's Blackboard
```

<a id="sym-273249"></a>

## UMoverComponent::GetSimBlackboard_Mutable

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 596 · prototype

```
UMoverBlackboard * UMoverComponent::GetSimBlackboard_Mutable() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271909)

<a id="sym-273250"></a>

## UMoverComponent::GetRollbackBlackboardExternal

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 599 · function

```
FRollbackBlackboardExternalWrapper UMoverComponent::GetRollbackBlackboardExternal() const
```

AST · строки 599–599

```
599 Возвращает RollbackBlackboardExternalWrapper
```

<a id="sym-273251"></a>

## UMoverComponent::FindSharedSettings

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 602 · function

```
const IMovementSettingsInterface * UMoverComponent::FindSharedSettings(const UClass * ByType) const
```

Возвращает результат FindSharedSettings_Mutable с аргументами ByType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–602

```
602 Возвращает FindSharedSettings_Mutable(ByType)
```

<a id="sym-273252"></a>

## UMoverComponent::FindSharedSettings

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 604 · function

```
const SettingsT * UMoverComponent::FindSharedSettings() const
```

AST · строки 604–604

```
604 Возвращает Cast<const SettingsT>(FindSharedSettings(SettingsT::StaticClass()))
```

<a id="sym-273253"></a>

## UMoverComponent::FindSharedSettings_Mutable

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 607 · prototype

```
IMovementSettingsInterface * UMoverComponent::FindSharedSettings_Mutable(const UClass * ByType) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271913)

Комментарий исходника

```
Find mutable settings object by type. Returns null if there is none of that type
```

<a id="sym-273254"></a>

## UMoverComponent::FindSharedSettings_Mutable

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 609 · function

```
SettingsT * UMoverComponent::FindSharedSettings_Mutable() const
```

AST · строки 609–609

```
609 Возвращает Cast<SettingsT>(FindSharedSettings_Mutable(SettingsT::StaticClass()))
```

<a id="sym-273255"></a>

## UMoverComponent::FindSharedSettings_Mutable_BP

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 613 · prototype

```
UObject * UMoverComponent::FindSharedSettings_Mutable_BP(TSubclassOf<UObject> SharedSetting) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271914)

Комментарий исходника

```
Find mutable settings object by type. Returns null if there is none of that type
```

<a id="sym-273256"></a>

## UMoverComponent::FindSharedSettings_BP

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 617 · prototype

```
const UObject * UMoverComponent::FindSharedSettings_BP(TSubclassOf<UObject> SharedSetting) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271915)

Комментарий исходника

```
Find settings object by type. Returns null if there is none of that type
```

<a id="sym-273257"></a>

## UMoverComponent::GetActiveMode

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 621 · function

```
const ModeT * UMoverComponent::GetActiveMode(bool bRequireExactClass=false) const
```

AST · строки 621–621

```
621 Возвращает Cast<ModeT>(GetActiveModeInternal(ModeT::StaticClass(), bRequireExactClass))
```

<a id="sym-273258"></a>

## UMoverComponent::GetActiveMode_Mutable

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 625 · function

```
ModeT * UMoverComponent::GetActiveMode_Mutable(bool bRequireExactClass=false) const
```

AST · строки 625–625

```
625 Возвращает Cast<ModeT>(GetActiveModeInternal(ModeT::StaticClass(), bRequireExactClass))
```

<a id="sym-273259"></a>

## UMoverComponent::FindMode_Mutable

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 629 · function

```
ModeT * UMoverComponent::FindMode_Mutable(bool bRequireExactClass=false) const
```

AST · строки 629–629

```
629 Возвращает Cast<ModeT>(FindMode_Mutable(ModeT::StaticClass(), bRequireExactClass))
```

<a id="sym-273260"></a>

## UMoverComponent::FindMode_Mutable

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 630 · prototype

```
UBaseMovementMode * UMoverComponent::FindMode_Mutable(TSubclassOf<UBaseMovementMode> ModeType,bool bRequireExactClass=false) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271916)

<a id="sym-273261"></a>

## UMoverComponent::FindMode_Mutable

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 634 · function

```
ModeT * UMoverComponent::FindMode_Mutable(FName MovementModeName,bool bRequireExactClass=false) const
```

AST · строки 634–634

```
634 Возвращает Cast<ModeT>(FindMode_Mutable(ModeT::StaticClass(), MovementModeName, bRequireExactClass))
```

<a id="sym-273262"></a>

## UMoverComponent::FindMode_Mutable

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 635 · prototype

```
UBaseMovementMode * UMoverComponent::FindMode_Mutable(TSubclassOf<UBaseMovementMode> ModeType,FName ModeName,bool bRequireExactClass=false) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271917)

<a id="sym-273263"></a>

## UMoverComponent::FindMovementMode

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 638 · prototype

```
UBaseMovementMode * UMoverComponent::FindMovementMode(TSubclassOf<UBaseMovementMode> MovementMode) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271800)

<a id="sym-273264"></a>

## UMoverComponent::FindMovementModeByName

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 641 · prototype

```
UBaseMovementMode * UMoverComponent::FindMovementModeByName(FName MovementModeName) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271869)

<a id="sym-273265"></a>

## UMoverComponent::K2_FindActiveLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 649 · prototype

```
void UMoverComponent::K2_FindActiveLayeredMove(bool & DidSucceed,int32 & TargetAsRawBytes) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271870)

Комментарий исходника

```
Retrieves an active layered move, by writing to a target instance if it is the matching type. Note: Writing to the struct returned will not modify the active struct.
@param DidSucceed			Flag indicating whether data was actually written to target struct instance
@param TargetAsRawBytes		The data struct instance to write to, which must be a FLayeredMoveBase sub-type
```

<a id="sym-273266"></a>

## UMoverComponent::DECLARE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 650 · prototype

```
UMoverComponent::DECLARE_FUNCTION(execK2_FindActiveLayeredMove)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-273267"></a>

## UMoverComponent::FindActiveLayeredMoveByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 653 · prototype

```
const FLayeredMoveBase * UMoverComponent::FindActiveLayeredMoveByType(const UScriptStruct * DataStructType) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271872)

Комментарий исходника

```
Find an active layered move by type. Returns null if one wasn't found
```

<a id="sym-273268"></a>

## UMoverComponent::FindActiveLayeredMoveByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 657 · function

```
const MoveT * UMoverComponent::FindActiveLayeredMoveByType() const
```

AST · строки 657–657

```
657 Возвращает static_cast<const MoveT*>(FindActiveLayeredMoveByType(MoveT::StaticStruct()))
```

<a id="sym-273269"></a>

## UMoverComponent::K2_FindMovementModifier

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 666 · prototype

```
void UMoverComponent::K2_FindMovementModifier(FMovementModifierHandle ModifierHandle,bool & bFoundModifier,int32 & TargetAsRawBytes) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271801)

Комментарий исходника

```
Retrieves Movement modifier by writing to a target instance if it is the matching type. Note: Writing to the struct returned will not modify the active struct.
@param ModifierHandle		Handle of the modifier we're trying to cancel
@param bFoundModifier		Flag indicating whether modifier was found and data was actually written to target struct instance
@param TargetAsRawBytes		The data struct instance to write to, which must be a FMovementModifierBase sub-type
```

<a id="sym-273270"></a>

## UMoverComponent::DECLARE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 667 · prototype

```
UMoverComponent::DECLARE_FUNCTION(execK2_FindMovementModifier)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-273271"></a>

## UMoverComponent::IsModifierActiveOrQueued

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 671 · prototype

```
bool UMoverComponent::IsModifierActiveOrQueued(const FMovementModifierHandle & ModifierHandle) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271803)

Комментарий исходника

```
Checks if the modifier handle passed in is active or queued on this mover component
```

<a id="sym-273272"></a>

## UMoverComponent::FindMovementModifier

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 674 · prototype

```
const FMovementModifierBase * UMoverComponent::FindMovementModifier(const FMovementModifierHandle & ModifierHandle) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271804)

Комментарий исходника

```
Find movement modifier by it's handle. Returns nullptr if the modifier couldn't be found
```

<a id="sym-273273"></a>

## UMoverComponent::FindMovementModifierByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 677 · prototype

```
const FMovementModifierBase * UMoverComponent::FindMovementModifierByType(const UScriptStruct * DataStructType) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271805)

Комментарий исходника

```
Find movement modifier by type (returns the first modifier it finds). Returns nullptr if the modifier couldn't be found
```

<a id="sym-273274"></a>

## UMoverComponent::FindMovementModifierByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 681 · function

```
const ModifierT * UMoverComponent::FindMovementModifierByType() const
```

AST · строки 681–681

```
681 Возвращает static_cast<const ModifierT*>(FindMovementModifierByType(ModifierT::StaticStruct()))
```

<a id="sym-273275"></a>

## UMoverComponent::IsBackendAsync

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 687 · function

```
bool UMoverComponent::IsBackendAsync() const
```

AST · строки 687–687

```
687 Возвращает BackendLiaisonComp && BackendLiaisonComp->IsAsync()
```

<a id="sym-273276"></a>

## UMoverComponent::GetGameplayTags

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 693 · prototype

```
FGameplayTagContainer UMoverComponent::GetGameplayTags() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271931)

Комментарий исходника

```
Get the gameplay tags currently active, combining simulation-reported tags and externally-added tags.
In the async backend (ChaosMover), or when mover.UseSnapshotGameplayTagsForSyncBackend is set,
returns the cached AllGameplayTags snapshot. Otherwise performs a live walk of the current sync state.
```

<a id="sym-273277"></a>

## UMoverComponent::HasGameplayTag

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 704 · prototype

```
bool UMoverComponent::HasGameplayTag(FGameplayTag TagToFind,bool bExactMatch) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271806)

Комментарий исходника

```
Check Mover systems for a gameplay tag.

@param TagToFind			Tag to check on the Mover systems
@param bExactMatch		If true, the tag has to be exactly present, if false then TagToFind will include it's parent tags while matching

@return True if the TagToFind was found
```

<a id="sym-273278"></a>

## UMoverComponent::HasGameplayTagInState

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 715 · prototype

```
bool UMoverComponent::HasGameplayTagInState(const FMoverSyncState & SyncState,FGameplayTag TagToFind,bool bExactMatch) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271807)

Комментарий исходника

```
Check Mover systems for a gameplay tag. Use the given state, as well as any loose tags on the MoverComponent.

@param TagToFind			Tag to check on the MoverComponent or state
@param bExactMatch		If true, the tag has to be exactly present, if false then TagToFind will include it's parent tags while matching

@return True if the TagToFind was found
```

<a id="sym-273279"></a>

## UMoverComponent::AddGameplayTag

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 723 · prototype

```
void UMoverComponent::AddGameplayTag(FGameplayTag TagToAdd)
```

[Разбор связанной реализации](symbols-0272.md#sym-271808)

Комментарий исходника

```
Adds a gameplay tag to this Mover Component.
Note: Duplicate tags will not be added
@param TagToAdd			Tag to add to the Mover Component
```

<a id="sym-273280"></a>

## UMoverComponent::AddGameplayTags

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 731 · prototype

```
void UMoverComponent::AddGameplayTags(const FGameplayTagContainer & TagsToAdd)
```

[Разбор связанной реализации](symbols-0272.md#sym-271809)

Комментарий исходника

```
Adds a series of gameplay tags to this Mover Component
Note: Duplicate tags will not be added
@param TagsToAdd			Tags to add/append to the Mover Component
```

<a id="sym-273281"></a>

## UMoverComponent::RemoveGameplayTag

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 738 · prototype

```
void UMoverComponent::RemoveGameplayTag(FGameplayTag TagToRemove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271810)

Комментарий исходника

```
Removes a gameplay tag from this Mover Component
@param TagToRemove			Tag to remove from the Mover Component
```

<a id="sym-273282"></a>

## UMoverComponent::RemoveGameplayTags

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 745 · prototype

```
void UMoverComponent::RemoveGameplayTags(const FGameplayTagContainer & TagsToRemove)
```

[Разбор связанной реализации](symbols-0272.md#sym-271811)

Комментарий исходника

```
Removes gameplay tags from this Mover Component
@param TagsToRemove			Tags to remove from the Mover Component
```

<a id="sym-273283"></a>

## UMoverComponent::GetMovementOwner

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 748 · prototype

```
UObject * UMoverComponent::GetMovementOwner() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271812)

Комментарий исходника

```
IMovementInterface
```

<a id="sym-273284"></a>

## UMoverComponent::GetUpdatedObject

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 749 · prototype

```
UObject * UMoverComponent::GetUpdatedObject() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271813)

<a id="sym-273285"></a>

## UMoverComponent::GetTransform

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 750 · prototype

```
FTransform UMoverComponent::GetTransform() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271814)

<a id="sym-273286"></a>

## UMoverComponent::RequestStopMovement

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 751 · prototype

```
void UMoverComponent::RequestStopMovement()
```

[Разбор связанной реализации](symbols-0272.md#sym-271815)

<a id="sym-273287"></a>

## UMoverComponent::OnPreSimulate

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 757 · prototype

```
void UMoverComponent::OnPreSimulate(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartingData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271816)

Комментарий исходника

```
Called before each simulation tick. Broadcasts OnPreSimulationTick delegate.
```

<a id="sym-273288"></a>

## UMoverComponent::OnPostSimulate

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 760 · prototype

```
void UMoverComponent::OnPostSimulate(const FMoverTimeStep & TimeStep,const FMoverTickStartData & StartingData,OUT FMoverTickEndData & EndingData)
```

Комментарий исходника

```
Called after each simulation tick. Broadcasts OnPostMovement and OnPostSimulationTick delegates.
```

<a id="sym-273289"></a>

## UMoverComponent::OnSimulationRollback

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 763 · prototype

```
void UMoverComponent::OnSimulationRollback(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState,const FMoverTimeStep & NewBaseTimeStep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271830)

Комментарий исходника

```
Called when a rollback occurs, with the simulation state that is being restored. NewBaseTimeStep represents the new time and frame we'll be resimulating next.
```

<a id="sym-273290"></a>

## UMoverComponent::SetFrameStateFromContext

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 769 · prototype

```
void UMoverComponent::SetFrameStateFromContext(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState,bool bDueToRollback)
```

[Разбор связанной реализации](symbols-0272.md#sym-271821)

Комментарий исходника

```
Makes this component and owner actor reflect the state of a particular frame snapshot. This occurs after simulation ticking, as well as during a rollback before we resimulate forward.
@param bDueToRollback	Signifies if this is a forward-advancing frame or rollback. Affects how transform changes are applied.
```

<a id="sym-273291"></a>

## UMoverComponent::UpdateCachedFrameState

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 772 · prototype

```
void UMoverComponent::UpdateCachedFrameState(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271820)

Комментарий исходника

```
Update cached frame state if it has changed
```

<a id="sym-273292"></a>

## UMoverComponent::GetDefaultInputAndState

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 776 · prototype

```
void UMoverComponent::GetDefaultInputAndState(FMoverInputCmdContext & OutInputCmd,FMoverSyncState & OutSyncState,FMoverAuxStateContext & OutAuxState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271822)

Комментарий исходника

```
Author input and state based on the current location of the actor. Typically used at initialization time.
```

<a id="sym-273293"></a>

## UMoverComponent::SetSimulation

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 778 · prototype

```
void UMoverComponent::SetSimulation(UMoverSimulation & Simulation)
```

[Разбор связанной реализации](symbols-0272.md#sym-271823)

<a id="sym-273294"></a>

## UMoverComponent::HandleImpact

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 782 · prototype

```
void UMoverComponent::HandleImpact(FMoverOnImpactParams & ImpactParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271824)

Комментарий исходника

```
Handle a blocking impact.
```

<a id="sym-273295"></a>

## UMoverComponent::FindDefaultUpdatedComponent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 785 · prototype

```
void UMoverComponent::FindDefaultUpdatedComponent()
```

[Разбор связанной реализации](symbols-0272.md#sym-271827)

<a id="sym-273296"></a>

## UMoverComponent::FindAndRegisterDefaults

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 786 · prototype

```
void UMoverComponent::FindAndRegisterDefaults()
```

[Разбор связанной реализации](symbols-0272.md#sym-271828)

<a id="sym-273297"></a>

## UMoverComponent::UpdateTickRegistration

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 787 · prototype

```
void UMoverComponent::UpdateTickRegistration()
```

[Разбор связанной реализации](symbols-0272.md#sym-271829)

<a id="sym-273298"></a>

## UMoverComponent::DoQueueNextMode

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 789 · prototype

```
void UMoverComponent::DoQueueNextMode(FName DesiredModeName,bool bShouldReenter=false)
```

[Разбор связанной реализации](symbols-0272.md#sym-271874)

<a id="sym-273299"></a>

## UMoverComponent::PreSave

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 792 · prototype

```
void UMoverComponent::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0272.md#sym-271831)

<a id="sym-273300"></a>

## UMoverComponent::PostCDOCompiled

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 793 · prototype

```
void UMoverComponent::PostCDOCompiled(const FPostCDOCompiledContext & Context)
```

[Разбор связанной реализации](symbols-0272.md#sym-271832)

<a id="sym-273301"></a>

## UMoverComponent::PostEditChangeProperty

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 794 · prototype

```
void UMoverComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0272.md#sym-271833)

<a id="sym-273302"></a>

## UMoverComponent::PostTransacted

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 795 · prototype

```
void UMoverComponent::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0272.md#sym-271834)

<a id="sym-273303"></a>

## UMoverComponent::ValidateSetup

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 796 · prototype

```
bool UMoverComponent::ValidateSetup(class FDataValidationContext & ValidationErrors) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271836)

<a id="sym-273304"></a>

## UMoverComponent::IsDataValid

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 797 · prototype

```
EDataValidationResult UMoverComponent::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271835)

<a id="sym-273305"></a>

## UMoverComponent::GetStartingMovementModeNames

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 800 · prototype

```
TArray<FString> UMoverComponent::GetStartingMovementModeNames()
```

[Разбор связанной реализации](symbols-0272.md#sym-271837)

<a id="sym-273306"></a>

## UMoverComponent::PhysicsVolumeChanged

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 804 · prototype

```
void UMoverComponent::PhysicsVolumeChanged(class APhysicsVolume * NewVolume)
```

[Разбор связанной реализации](symbols-0272.md#sym-271838)

<a id="sym-273307"></a>

## UMoverComponent::OnHandleImpact

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 806 · prototype

```
void UMoverComponent::OnHandleImpact(const FMoverOnImpactParams & ImpactParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271825)

<a id="sym-273308"></a>

## UMoverComponent::UpdateBasedMovementScheduling

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 809 · prototype

```
void UMoverComponent::UpdateBasedMovementScheduling(const FMoverTickEndData & SimOutput)
```

[Разбор связанной реализации](symbols-0272.md#sym-271826)

Комментарий исходника

```
internal function to perform post-sim scheduling to optionally support simple based movement
```

<a id="sym-273309"></a>

## UMoverComponent::GetActiveModeInternal

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 811 · prototype

```
UBaseMovementMode * UMoverComponent::GetActiveModeInternal(TSubclassOf<UBaseMovementMode> ModeType,bool bRequireExactClass=false) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271918)

<a id="sym-273310"></a>

## UMoverComponent::RefreshSharedSettings

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 816 · prototype

```
void UMoverComponent::RefreshSharedSettings()
```

[Разбор связанной реализации](symbols-0272.md#sym-271839)

Комментарий исходника

```
internal function to ensure SharedSettings array matches what's needed by the list of Movement Modes
```

<a id="sym-273311"></a>

## UMoverComponent::RebuildAllGameplayTags

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 845 · prototype

```
void UMoverComponent::RebuildAllGameplayTags()
```

[Разбор связанной реализации](symbols-0272.md#sym-271932)

Комментарий исходника

```
Rebuilds AllGameplayTags from InternalGameplayTags and ExternalGameplayTags. Must be called after either source changes.
```

<a id="sym-273312"></a>

## UMoverComponent::CollectGameplayTagsFromSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 848 · prototype

```
void UMoverComponent::CollectGameplayTagsFromSyncState(const FMoverSyncState & SyncState,FGameplayTagContainer & OutTags) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271933)

Комментарий исходника

```
Collects all gameplay tags currently active on the given sync state (movement mode, modifiers, layered moves) into OutTags.
```

<a id="sym-273313"></a>

## UMoverComponent::MakeAndQueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 894 · prototype

```
bool UMoverComponent::MakeAndQueueLayeredMove(const TSubclassOf<ULayeredMoveLogic> & MoveLogicClass,const FLayeredMoveActivationParams * ActivationParams)
```

[Разбор связанной реализации](symbols-0272.md#sym-271919)

Комментарий исходника

```
Helper function for making Queueing and making Layered Moves
```

<a id="sym-273314"></a>

## UMoverComponent::DispatchGameplayTagTransitionEvents

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 902 · prototype

```
void UMoverComponent::DispatchGameplayTagTransitionEvents(const FGameplayTagContainer & PreviousTags,const FGameplayTagContainer & NewTags,const TArray<TSharedPtr<FMoverSimulationEventData>> & EventsToSkip,const FMoverTimeStep & TimeStep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271923)

Комментарий исходника

```
Fires OnGameplayTagAdded/OnGameplayTagRemoved for every tag that is in NewTags but not PreviousTags (added),
or in PreviousTags but not NewTags (removed). Tags already covered by an entry in EventsToSkip are suppressed
to avoid double-firing alongside explicit simulation events. Tags also present in ExternalGameplayTags are
suppressed with a log, as concurrent simulation and external ownership of the same tag is unexpected.
```

<a id="sym-273315"></a>

## UMoverComponent::DispatchUnexpectedTagDriftEvents

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 910 · prototype

```
void UMoverComponent::DispatchUnexpectedTagDriftEvents(const FGameplayTagContainer & PreviousTags,const FGameplayTagContainer & NewTags,const TArray<TSharedPtr<FMoverSimulationEventData>> & Events,const FMoverTimeStep & TimeStep)
```

[Разбор связанной реализации](symbols-0272.md#sym-271926)

Комментарий исходника

```
Called after applying a new tag snapshot from simulation output. In principle, every queued simulation tag event
should account for every change between PreviousTags and NewTags. If that invariant is violated (i.e. a tag
changed state without a corresponding event), this is a bug - we recover by emitting the missing events and
logging a warning for each discrepancy. Delegates to DispatchGameplayTagTransitionEvents for the actual dispatch.
```

<a id="sym-273316"></a>

## UMoverComponent::SetSimulationOutput

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 943 · prototype

```
void UMoverComponent::SetSimulationOutput(const FMoverTimeStep & TimeStep,const UE::Mover::FSimulationOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271921)

<a id="sym-273317"></a>

## UMoverComponent::DispatchSimulationEvent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 946 · prototype

```
void UMoverComponent::DispatchSimulationEvent(const FMoverSimulationEventData & EventData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271929)

Комментарий исходника

```
Dispatch a simulation event. It will be processed immediately.
```

<a id="sym-273318"></a>

## UMoverComponent::DispatchSimulationEvents

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 949 · prototype

```
void UMoverComponent::DispatchSimulationEvents(const UE::Mover::FSimulationOutputData & OutputData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271922)

<a id="sym-273319"></a>

## UMoverComponent::ProcessSimulationEvent

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 950 · prototype

```
void UMoverComponent::ProcessSimulationEvent(const FMoverSimulationEventData & EventData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271930)

<a id="sym-273320"></a>

## UMoverComponent::SetAdditionalSimulationOutput

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 951 · prototype

```
void UMoverComponent::SetAdditionalSimulationOutput(const FMoverDataCollection & Data)
```

[Разбор связанной реализации](symbols-0272.md#sym-271934)

<a id="sym-273321"></a>

## UMoverComponent::FlushMontageStates

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 955 · prototype

```
void UMoverComponent::FlushMontageStates(const FMoverSimDrivenMontageData & MontageData)
```

[Разбор связанной реализации](symbols-0272.md#sym-271935)

Комментарий исходника

```
Flush the simulation-authoritative montage state accumulated during SetAdditionalSimulationOutput
calls for this frame. Drives GT montage lifecycle (position, blend-out, finish) from sim output.
```

<a id="sym-273322"></a>

## UMoverComponent::ApplyMontageEntry

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 958 · prototype

```
void UMoverComponent::ApplyMontageEntry(const FMoverSimDrivenMontageEntry & Entry,UAnimInstance * AnimInstance)
```

[Разбор связанной реализации](symbols-0272.md#sym-271936)

Комментарий исходника

```
Apply a single montage entry: start, position, blend-out, or finish the GT montage instance.
```

<a id="sym-273323"></a>

## UMoverComponent::StopDrivenMontage

Plugins/Experimental/Mover/Source/Mover/Public/MoverComponent.h, строка 961 · prototype

```
void UMoverComponent::StopDrivenMontage(const FMoverSimDrivenMontageEntry & LastEntry,UAnimInstance * AnimInstance)
```

[Разбор связанной реализации](symbols-0272.md#sym-271937)

Комментарий исходника

```
Stop a GT montage instance that disappeared from simulation output without a normal finish signal.
```

<a id="sym-273324"></a>

## FCharacterDefaultInputs::SetMoveInput

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 39 · prototype

```
UE_API void FCharacterDefaultInputs::SetMoveInput(EMoveInputType InMoveInputType,const FVector & InMoveInput)
```

[Разбор связанной реализации](symbols-0272.md#sym-271938)

Комментарий исходника

```
Sets the directional move inputs for a simulation frame
```

<a id="sym-273325"></a>

## FCharacterDefaultInputs::GetMoveInput

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 41 · function

```
const FVector & FCharacterDefaultInputs::GetMoveInput() const
```

Границы Ctags · строки 41–41

```
41 Возвращает MoveInput
```

<a id="sym-273326"></a>

## FCharacterDefaultInputs::GetMoveInputType

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 42 · function

```
EMoveInputType FCharacterDefaultInputs::GetMoveInputType() const
```

AST · строки 42–42

```
42 Возвращает MoveInputType
```

<a id="sym-273327"></a>

## FCharacterDefaultInputs::GetMoveInput_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 85 · prototype

```
UE_API FVector FCharacterDefaultInputs::GetMoveInput_WorldSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271939)

<a id="sym-273328"></a>

## FCharacterDefaultInputs::GetOrientationIntentDir_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 86 · prototype

```
UE_API FVector FCharacterDefaultInputs::GetOrientationIntentDir_WorldSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271940)

<a id="sym-273329"></a>

## FCharacterDefaultInputs::FCharacterDefaultInputs

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 89 · function

```
FCharacterDefaultInputs::FCharacterDefaultInputs()
```

AST · строки 89–101

```
90 Инициализирует — : MoveInputType(EMoveInputType::None) , MoveInput(ForceInitToZero) , OrientationIntent(ForceInitToZero) , ControlRotation(ForceInitToZero) , SuggestedMovementMode(NAME_None) , bUsingMovementBase(false) , MovementBase(nullptr) , MovementBaseBoneName(NAME_None) , bIsJumpJustPressed(false) , bIsJumpPressed(false)
100 Пустое тело функции.
```

<a id="sym-273330"></a>

## FCharacterDefaultInputs::~FCharacterDefaultInputs

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 103 · prototype

```
FCharacterDefaultInputs::~FCharacterDefaultInputs()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-273331"></a>

## FCharacterDefaultInputs::operator ==

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 105 · function

```
bool FCharacterDefaultInputs::operator ==(const FCharacterDefaultInputs & Other) const
```

AST · строки 105–117

```
107 Возвращает MoveInputType == Other.MoveInputType && MoveInput == Other.MoveInput && OrientationIntent == Other.OrientationIntent && ControlRotation == Other.ControlRotation && SuggestedMovementMode == Other.SuggestedMovementMode && bUsingMovementBase == Other.bUsingMovementBase && MovementBase == Other.MovementBase && MovementBaseBoneName == Other.MovementBaseBoneName && bIsJumpJustPressed == Other.bIsJumpJustPressed && bIsJumpPressed == Other.bIsJumpPressed
```

<a id="sym-273332"></a>

## FCharacterDefaultInputs::operator !=

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 119 · function

```
bool FCharacterDefaultInputs::operator !=(const FCharacterDefaultInputs & Other) const
```

AST · строки 119–119

```
119 Возвращает !operator==(Other)
```

<a id="sym-273333"></a>

## FCharacterDefaultInputs::Clone

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 122 · prototype

```
UE_API FMoverDataStructBase * FCharacterDefaultInputs::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271941)

Комментарий исходника

```
@return newly allocated copy of this FCharacterDefaultInputs. Must be overridden by child classes
```

<a id="sym-273334"></a>

## FCharacterDefaultInputs::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 123 · prototype

```
UE_API bool FCharacterDefaultInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0272.md#sym-271942)

<a id="sym-273335"></a>

## FCharacterDefaultInputs::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 124 · function

```
UScriptStruct * FCharacterDefaultInputs::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает StaticStruct()
```

<a id="sym-273336"></a>

## FCharacterDefaultInputs::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 125 · prototype

```
UE_API void FCharacterDefaultInputs::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271943)

<a id="sym-273337"></a>

## FCharacterDefaultInputs::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 126 · function

```
void FCharacterDefaultInputs::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 126–126

```
126 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-273338"></a>

## FCharacterDefaultInputs::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 127 · prototype

```
UE_API bool FCharacterDefaultInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271944)

<a id="sym-273339"></a>

## FCharacterDefaultInputs::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 128 · prototype

```
UE_API void FCharacterDefaultInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0272.md#sym-271945)

<a id="sym-273340"></a>

## FCharacterDefaultInputs::Merge

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 129 · prototype

```
UE_API void FCharacterDefaultInputs::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0272.md#sym-271946)

<a id="sym-273341"></a>

## FCharacterDefaultInputs::Decay

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 130 · prototype

```
UE_API void FCharacterDefaultInputs::Decay(float DecayAmount)
```

[Разбор связанной реализации](symbols-0272.md#sym-271947)

<a id="sym-273342"></a>

## FMoverDefaultSyncState::FMoverDefaultSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 190 · function

```
FMoverDefaultSyncState::FMoverDefaultSyncState()
```

AST · строки 190–201

```
191 Инициализирует — : Location(ForceInitToZero) , Orientation(ForceInitToZero) , Velocity(ForceInitToZero) , AngularVelocityDegrees(ForceInitToZero) , MoveDirectionIntent(ForceInitToZero) , MovementBase(nullptr) , MovementBaseBoneName(NAME_None) , MovementBasePos(ForceInitToZero) , MovementBaseQuat(FQuat::Identity)
200 Пустое тело функции.
```

<a id="sym-273343"></a>

## FMoverDefaultSyncState::~FMoverDefaultSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 203 · prototype

```
FMoverDefaultSyncState::~FMoverDefaultSyncState()
```

Явное объявление · строки 203–203

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-273344"></a>

## FMoverDefaultSyncState::Clone

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 206 · prototype

```
UE_API FMoverDataStructBase * FMoverDefaultSyncState::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271948)

Комментарий исходника

```
@return newly allocated copy of this FMoverDefaultSyncState. Must be overridden by child classes
```

<a id="sym-273345"></a>

## FMoverDefaultSyncState::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 208 · prototype

```
UE_API bool FMoverDefaultSyncState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0272.md#sym-271949)

<a id="sym-273346"></a>

## FMoverDefaultSyncState::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 210 · function

```
UScriptStruct * FMoverDefaultSyncState::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает StaticStruct()
```

<a id="sym-273347"></a>

## FMoverDefaultSyncState::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 212 · prototype

```
UE_API void FMoverDefaultSyncState::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271950)

<a id="sym-273348"></a>

## FMoverDefaultSyncState::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 214 · prototype

```
UE_API bool FMoverDefaultSyncState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271951)

<a id="sym-273349"></a>

## FMoverDefaultSyncState::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 216 · prototype

```
UE_API void FMoverDefaultSyncState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0272.md#sym-271952)

<a id="sym-273350"></a>

## FMoverDefaultSyncState::SetTransforms_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 219 · prototype

```
UE_API void FMoverDefaultSyncState::SetTransforms_WorldSpace(FVector WorldLocation,FRotator WorldOrient,FVector WorldVelocity,UPrimitiveComponent * Base=nullptr,FName BaseBone=NAME_None)
```

[Разбор связанной реализации](symbols-0272.md#sym-271953)

<a id="sym-273351"></a>

## FMoverDefaultSyncState::SetTransforms_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 221 · prototype

```
UE_API void FMoverDefaultSyncState::SetTransforms_WorldSpace(FVector WorldLocation,FRotator WorldOrient,FVector WorldVelocity,FVector WorldAngularVelocityDegrees,UPrimitiveComponent * Base=nullptr,FName BaseBone=NAME_None)
```

[Разбор связанной реализации](symbols-0272.md#sym-271954)

<a id="sym-273352"></a>

## FMoverDefaultSyncState::SetMovementBase

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 224 · prototype

```
UE_API bool FMoverDefaultSyncState::SetMovementBase(UPrimitiveComponent * Base,FName BaseBone=NAME_None)
```

[Разбор связанной реализации](symbols-0272.md#sym-271955)

Комментарий исходника

```
Returns whether the base setting succeeded
```

<a id="sym-273353"></a>

## FMoverDefaultSyncState::UpdateCurrentMovementBase

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 227 · prototype

```
UE_API bool FMoverDefaultSyncState::UpdateCurrentMovementBase()
```

[Разбор связанной реализации](symbols-0272.md#sym-271956)

Комментарий исходника

```
Refreshes captured movement base transform based on its current state, while maintaining the same base-relative transforms
```

<a id="sym-273354"></a>

## FMoverDefaultSyncState::IsNearlyEqual

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 230 · prototype

```
bool FMoverDefaultSyncState::IsNearlyEqual(const FMoverDefaultSyncState & Other) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271957)

Комментарий исходника

```
Queries
```

<a id="sym-273355"></a>

## FMoverDefaultSyncState::GetMovementBase

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 232 · function

```
UPrimitiveComponent * FMoverDefaultSyncState::GetMovementBase() const
```

Возвращает результат MovementBase.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–232

```
232 Возвращает MovementBase.Get()
```

<a id="sym-273356"></a>

## FMoverDefaultSyncState::GetMovementBaseBoneName

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 233 · function

```
FName FMoverDefaultSyncState::GetMovementBaseBoneName() const
```

AST · строки 233–233

```
233 Возвращает MovementBaseBoneName
```

<a id="sym-273357"></a>

## FMoverDefaultSyncState::GetCapturedMovementBasePos

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 234 · function

```
FVector FMoverDefaultSyncState::GetCapturedMovementBasePos() const
```

AST · строки 234–234

```
234 Возвращает MovementBasePos
```

<a id="sym-273358"></a>

## FMoverDefaultSyncState::GetCapturedMovementBaseQuat

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 235 · function

```
FQuat FMoverDefaultSyncState::GetCapturedMovementBaseQuat() const
```

AST · строки 235–235

```
235 Возвращает MovementBaseQuat
```

<a id="sym-273359"></a>

## FMoverDefaultSyncState::GetLocation_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 237 · prototype

```
UE_API FVector FMoverDefaultSyncState::GetLocation_WorldSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271958)

<a id="sym-273360"></a>

## FMoverDefaultSyncState::GetLocation_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 238 · prototype

```
UE_API FVector FMoverDefaultSyncState::GetLocation_BaseSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271959)

<a id="sym-273361"></a>

## FMoverDefaultSyncState::GetIntent_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 240 · prototype

```
UE_API FVector FMoverDefaultSyncState::GetIntent_WorldSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271960)

<a id="sym-273362"></a>

## FMoverDefaultSyncState::GetIntent_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 241 · prototype

```
UE_API FVector FMoverDefaultSyncState::GetIntent_BaseSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271961)

<a id="sym-273363"></a>

## FMoverDefaultSyncState::GetVelocity_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 243 · prototype

```
UE_API FVector FMoverDefaultSyncState::GetVelocity_WorldSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271962)

<a id="sym-273364"></a>

## FMoverDefaultSyncState::GetVelocity_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 244 · prototype

```
UE_API FVector FMoverDefaultSyncState::GetVelocity_BaseSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271963)

<a id="sym-273365"></a>

## FMoverDefaultSyncState::GetOrientation_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 246 · prototype

```
UE_API FRotator FMoverDefaultSyncState::GetOrientation_WorldSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271964)

<a id="sym-273366"></a>

## FMoverDefaultSyncState::GetOrientation_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 247 · prototype

```
UE_API FRotator FMoverDefaultSyncState::GetOrientation_BaseSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271965)

<a id="sym-273367"></a>

## FMoverDefaultSyncState::GetTransform_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 249 · prototype

```
UE_API FTransform FMoverDefaultSyncState::GetTransform_WorldSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271966)

<a id="sym-273368"></a>

## FMoverDefaultSyncState::GetTransform_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 250 · prototype

```
UE_API FTransform FMoverDefaultSyncState::GetTransform_BaseSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271967)

<a id="sym-273369"></a>

## FMoverDefaultSyncState::GetAngularVelocityDegrees_WorldSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 252 · prototype

```
UE_API FVector FMoverDefaultSyncState::GetAngularVelocityDegrees_WorldSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271968)

<a id="sym-273370"></a>

## FMoverDefaultSyncState::GetAngularVelocityDegrees_BaseSpace

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 253 · prototype

```
UE_API FVector FMoverDefaultSyncState::GetAngularVelocityDegrees_BaseSpace() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271969)

<a id="sym-273371"></a>

## UMoverDataModelBlueprintLibrary::SetDirectionalInput

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 279 · prototype

```
UE_API void UMoverDataModelBlueprintLibrary::SetDirectionalInput(FCharacterDefaultInputs & Inputs,const FVector & DirectionInput)
```

[Разбор связанной реализации](symbols-0272.md#sym-271970)

Комментарий исходника

```
Sets move input from a unit length vector representing directional intent
```

<a id="sym-273372"></a>

## UMoverDataModelBlueprintLibrary::SetVelocityInput

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 283 · prototype

```
UE_API void UMoverDataModelBlueprintLibrary::SetVelocityInput(FCharacterDefaultInputs & Inputs,const FVector & VelocityInput=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0272.md#sym-271971)

Комментарий исходника

```
Sets move input from a vector representing desired velocity c/m^2
```

<a id="sym-273373"></a>

## UMoverDataModelBlueprintLibrary::GetMoveDirectionIntentFromInputs

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 287 · prototype

```
UE_API FVector UMoverDataModelBlueprintLibrary::GetMoveDirectionIntentFromInputs(const FCharacterDefaultInputs & Inputs)
```

[Разбор связанной реализации](symbols-0272.md#sym-271972)

Комментарий исходника

```
Returns the move direction intent, if any, in world space
```

<a id="sym-273374"></a>

## UMoverDataModelBlueprintLibrary::GetLocationFromSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 294 · prototype

```
UE_API FVector UMoverDataModelBlueprintLibrary::GetLocationFromSyncState(const FMoverDefaultSyncState & SyncState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271973)

Комментарий исходника

```
Returns the location in world space
```

<a id="sym-273375"></a>

## UMoverDataModelBlueprintLibrary::GetMoveDirectionIntentFromSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 298 · prototype

```
UE_API FVector UMoverDataModelBlueprintLibrary::GetMoveDirectionIntentFromSyncState(const FMoverDefaultSyncState & SyncState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271974)

Комментарий исходника

```
Returns the move direction intent, if any, in world space
```

<a id="sym-273376"></a>

## UMoverDataModelBlueprintLibrary::GetVelocityFromSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 302 · prototype

```
UE_API FVector UMoverDataModelBlueprintLibrary::GetVelocityFromSyncState(const FMoverDefaultSyncState & SyncState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271975)

Комментарий исходника

```
Returns the velocity in world space
```

<a id="sym-273377"></a>

## UMoverDataModelBlueprintLibrary::GetAngularVelocityDegreesFromSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 306 · prototype

```
UE_API FVector UMoverDataModelBlueprintLibrary::GetAngularVelocityDegreesFromSyncState(const FMoverDefaultSyncState & SyncState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271976)

Комментарий исходника

```
Returns the angular velocity in world space, in degrees per second
```

<a id="sym-273378"></a>

## UMoverDataModelBlueprintLibrary::GetOrientationFromSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 310 · prototype

```
UE_API FRotator UMoverDataModelBlueprintLibrary::GetOrientationFromSyncState(const FMoverDefaultSyncState & SyncState)
```

[Разбор связанной реализации](symbols-0272.md#sym-271977)

Комментарий исходника

```
Returns the orientation in world space
```

<a id="sym-273379"></a>

## FMoverAIInputs::FMoverAIInputs

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 325 · function

```
FMoverAIInputs::FMoverAIInputs()
```

AST · строки 325–328

```
326 Инициализирует — : RVOVelocityDelta(ForceInitToZero)
327 Пустое тело функции.
```

<a id="sym-273380"></a>

## FMoverAIInputs::~FMoverAIInputs

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 330 · prototype

```
FMoverAIInputs::~FMoverAIInputs()
```

Явное объявление · строки 330–330

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-273381"></a>

## FMoverAIInputs::Clone

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 332 · prototype

```
UE_API FMoverDataStructBase * FMoverAIInputs::Clone() const
```

[Разбор связанной реализации](symbols-0272.md#sym-271978)

<a id="sym-273382"></a>

## FMoverAIInputs::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 333 · prototype

```
UE_API bool FMoverAIInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0272.md#sym-271979)

<a id="sym-273383"></a>

## FMoverAIInputs::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 334 · function

```
UScriptStruct * FMoverAIInputs::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает StaticStruct()
```

<a id="sym-273384"></a>

## FMoverAIInputs::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 335 · prototype

```
UE_API void FMoverAIInputs::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271980)

<a id="sym-273385"></a>

## FMoverAIInputs::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 336 · function

```
void FMoverAIInputs::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 336–336

```
336 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-273386"></a>

## FMoverAIInputs::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 337 · prototype

```
UE_API bool FMoverAIInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0272.md#sym-271981)

<a id="sym-273387"></a>

## FMoverAIInputs::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 338 · prototype

```
UE_API void FMoverAIInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0272.md#sym-271982)

<a id="sym-273388"></a>

## FMoverAIInputs::Merge

Plugins/Experimental/Mover/Source/Mover/Public/MoverDataModelTypes.h, строка 339 · prototype

```
UE_API void FMoverAIInputs::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0272.md#sym-271983)

<a id="sym-273389"></a>

## UMoverDeveloperSettings::UMoverDeveloperSettings

Plugins/Experimental/Mover/Source/Mover/Public/MoverDeveloperSettings.h, строка 17 · prototype

```
UE_API UMoverDeveloperSettings::UMoverDeveloperSettings()
```

[Разбор связанной реализации](symbols-0272.md#sym-271984)

<a id="sym-273390"></a>

## LogGameplayTagDriftDetect

Plugins/Experimental/Mover/Source/Mover/Public/MoverGameplayTagLog.h, строка 16 · prototype

```
void LogGameplayTagDriftDetect(const FString & ActorName,const TCHAR * RoleStr,const FMoverTimeStep & TimeStep,const FGameplayTag & Tag,bool bWasAdded,const TArray<TSharedPtr<FMoverSimulationEventData>> & Events,const FGameplayTagContainer & PreviousTags,const FGameplayTagContainer & NewTags)
```

[Разбор связанной реализации](symbols-0272.md#sym-271985)

Комментарий исходника

```
Logs the [GT:DriftDetect] header line and a [GT:DriftDetect:Event] line per queued event.
The CVar check is included; safe to call unconditionally.
```

<a id="sym-273391"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMover,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-273392"></a>

## FMoverModule::StartupModule

Plugins/Experimental/Mover/Source/Mover/Public/MoverModule.h, строка 21 · prototype

```
void FMoverModule::StartupModule()
```

[Разбор связанной реализации](symbols-0272.md#sym-271987)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-273393"></a>

## FMoverModule::ShutdownModule

Plugins/Experimental/Mover/Source/Mover/Public/MoverModule.h, строка 22 · prototype

```
void FMoverModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0272.md#sym-271988)

<a id="sym-273394"></a>

## FMoverModule::ShowTrajectory

Plugins/Experimental/Mover/Source/Mover/Public/MoverModule.h, строка 23 · prototype

```
void FMoverModule::ShowTrajectory(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0272.md#sym-271989)

<a id="sym-273395"></a>

## FMoverModule::ShowTrail

Plugins/Experimental/Mover/Source/Mover/Public/MoverModule.h, строка 24 · prototype

```
void FMoverModule::ShowTrail(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0272.md#sym-271990)

<a id="sym-273396"></a>

## FMoverModule::ShowCorrections

Plugins/Experimental/Mover/Source/Mover/Public/MoverModule.h, строка 25 · prototype

```
void FMoverModule::ShowCorrections(const TArray<FString> & Args,UWorld * World)
```

[Разбор связанной реализации](symbols-0272.md#sym-271991)

<a id="sym-273397"></a>

## UMoverTrajectoryPredictor::Setup

Plugins/Experimental/Mover/Source/Mover/Public/MoverPoseSearchTrajectoryPredictor.h, строка 26 · function

```
void UMoverTrajectoryPredictor::Setup(UMoverComponent * InMoverComponent)
```

Выполняет присваивание MoverComponent из InMoverComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в MoverComponent значение InMoverComponent
```

<a id="sym-273398"></a>

## UMoverTrajectoryPredictor::Predict

Plugins/Experimental/Mover/Source/Mover/Public/MoverPoseSearchTrajectoryPredictor.h, строка 28 · prototype

```
UE_API void UMoverTrajectoryPredictor::Predict(FTransformTrajectory & InOutTrajectory,int32 NumPredictionSamples,float SecondsPerPredictionSample,int32 NumHistorySamples)
```

Реализация для этой записи пока не установлена.

<a id="sym-273399"></a>

## UMoverTrajectoryPredictor::GetGravity

Plugins/Experimental/Mover/Source/Mover/Public/MoverPoseSearchTrajectoryPredictor.h, строка 30 · prototype

```
UE_API void UMoverTrajectoryPredictor::GetGravity(FVector & OutGravityAccel)
```

[Разбор связанной реализации](symbols-0272.md#sym-271995)

<a id="sym-273400"></a>

## UMoverTrajectoryPredictor::GetCurrentState

Plugins/Experimental/Mover/Source/Mover/Public/MoverPoseSearchTrajectoryPredictor.h, строка 32 · prototype

```
UE_API void UMoverTrajectoryPredictor::GetCurrentState(FVector & OutPosition,FQuat & OutFacing,FVector & OutVelocity)
```

[Разбор связанной реализации](symbols-0272.md#sym-271996)

<a id="sym-273401"></a>

## UMoverTrajectoryPredictor::GetVelocity

Plugins/Experimental/Mover/Source/Mover/Public/MoverPoseSearchTrajectoryPredictor.h, строка 34 · prototype

```
UE_API void UMoverTrajectoryPredictor::GetVelocity(FVector & OutVelocity)
```

[Разбор связанной реализации](symbols-0272.md#sym-271998)

<a id="sym-273402"></a>

## UMoverTrajectoryPredictor::GetAngularVelocity

Plugins/Experimental/Mover/Source/Mover/Public/MoverPoseSearchTrajectoryPredictor.h, строка 36 · prototype

```
UE_API void UMoverTrajectoryPredictor::GetAngularVelocity(FVector & OutAngularVelocityDegrees)
```

[Разбор связанной реализации](symbols-0272.md#sym-271999)

<a id="sym-273403"></a>

## UMoverTrajectoryPredictor::Predict

Plugins/Experimental/Mover/Source/Mover/Public/MoverPoseSearchTrajectoryPredictor.h, строка 39 · prototype

```
UE_API void UMoverTrajectoryPredictor::Predict(UMoverComponent & Mover,FTransformTrajectory & InOutTrajectory,int32 NumPredictionSamples,float SecondsPerPredictionSample,int32 NumHistorySamples,float MoverSamplingInterval,bool bDisableGravity=true)
```

[Разбор связанной реализации](symbols-0272.md#sym-271993)

Комментарий исходника

```
Share code in static helper functions so we can call it from AnimNext, which doesn't support interfaces
```

<a id="sym-273404"></a>

## UMoverTrajectoryPredictor::GetCurrentState

Plugins/Experimental/Mover/Source/Mover/Public/MoverPoseSearchTrajectoryPredictor.h, строка 40 · prototype

```
UE_API void UMoverTrajectoryPredictor::GetCurrentState(UMoverComponent & Mover,FVector & OutPosition,FQuat & OutFacing,FVector & OutVelocity)
```

[Разбор связанной реализации](symbols-0272.md#sym-271997)

<a id="sym-273405"></a>

## UE::Mover::MakeScheduledEffect

Plugins/Experimental/Mover/Source/Mover/Public/MoverSchedulingUtils.h, строка 18 · prototype

```
FScheduledInstantMovementEffect UE::Mover::MakeScheduledEffect(const TScriptInterface<IMoverBackendLiaisonInterface> & Backend,const FMoverTimeStep & TimeStep,TSharedPtr<FInstantMovementEffect> InstantMovementEffect)
```

[Разбор связанной реализации](symbols-0273.md#sym-272002)

Комментарий исходника

```
Turns a FInstantMovementEffect into a scheduled one (FScheduledInstantMovementEffect)
The effect can be scheduled to apply immediately, or scheduled to apply with a delay
  @param Backend the simulation backend which implements the details of whether the simulation advances in fixed dt and how long to schedule in the future for networked events
  @param TimeStep the time step of the current or upcoming tick
  @param InstantMovementEffect the effect to schedule
```

<a id="sym-273406"></a>

## UE::Mover::MakeScheduledEffectForNextFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoverSchedulingUtils.h, строка 21 · prototype

```
FScheduledInstantMovementEffect UE::Mover::MakeScheduledEffectForNextFrame(const TScriptInterface<IMoverBackendLiaisonInterface> & Backend,const FMoverTimeStep & TimeStep,TSharedPtr<FInstantMovementEffect> InstantMovementEffect)
```

[Разбор связанной реализации](symbols-0273.md#sym-272003)

Комментарий исходника

```
Same as above but schedules the effect to run on the next frame. This is best used for fixed tick mode, it will add a small SchedulingDelaySeconds in the variable tick case
```

<a id="sym-273407"></a>

## UE::Mover::MakeScheduledMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverSchedulingUtils.h, строка 29 · prototype

```
FScheduledLayeredMove UE::Mover::MakeScheduledMove(const TScriptInterface<IMoverBackendLiaisonInterface> & Backend,const FMoverTimeStep & TimeStep,TSharedPtr<FLayeredMoveBase> LayeredMove)
```

[Разбор связанной реализации](symbols-0273.md#sym-272004)

Комментарий исходника

```
Turns a FLayeredMove into a scheduled one (FScheduledLayeredMove)
The move can be scheduled to apply immediately, or scheduled to apply with a delay
  @param Backend the simulation backend which implements the details of whether the simulation advances in fixed dt and how long to schedule in the future for networked events
  @param TimeStep the time step of the current or upcoming tick
  @param LayeredMove the move to schedule
```

<a id="sym-273408"></a>

## UE::Mover::MakeScheduledMoveForNextFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoverSchedulingUtils.h, строка 31 · prototype

```
FScheduledLayeredMove UE::Mover::MakeScheduledMoveForNextFrame(const TScriptInterface<IMoverBackendLiaisonInterface> & Backend,const FMoverTimeStep & TimeStep,TSharedPtr<FLayeredMoveBase> LayeredMove)
```

[Разбор связанной реализации](symbols-0273.md#sym-272005)

Комментарий исходника

```
Same as above but schedules the effect to run on the next frame. This is best used for fixed tick mode, it will add a small SchedulingDelaySeconds in the variable tick case
```

<a id="sym-273409"></a>

## UMoverSimulation::UMoverSimulation

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 29 · prototype

```
UE_API UMoverSimulation::UMoverSimulation()
```

[Разбор связанной реализации](symbols-0273.md#sym-272006)

<a id="sym-273410"></a>

## UMoverSimulation::GetBlackboard

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 33 · prototype

```
UE_API const UMoverBlackboard * UMoverSimulation::GetBlackboard() const
```

[Разбор связанной реализации](symbols-0273.md#sym-272007)

Комментарий исходника

```
Warning: the regular blackboard will be fully replaced by the rollback blackboard in the future
```

<a id="sym-273411"></a>

## UMoverSimulation::GetBlackboard_Mutable

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 37 · prototype

```
UE_API UMoverBlackboard * UMoverSimulation::GetBlackboard_Mutable()
```

[Разбор связанной реализации](symbols-0273.md#sym-272008)

Комментарий исходника

```
Warning: the regular blackboard will be fully replaced by the rollback blackboard in the future
```

<a id="sym-273412"></a>

## UMoverSimulation::GetRollbackBlackboardSimWrapper

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 40 · prototype

```
UE_API FRollbackBlackboardSimWrapper UMoverSimulation::GetRollbackBlackboardSimWrapper() const
```

[Разбор связанной реализации](symbols-0273.md#sym-272009)

<a id="sym-273413"></a>

## UMoverSimulation::GetRollbackBlackboardPredictionWrapper

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 44 · prototype

```
UE_API FRollbackBlackboardSimWrapper UMoverSimulation::GetRollbackBlackboardPredictionWrapper() const
```

[Разбор связанной реализации](symbols-0273.md#sym-272010)

Комментарий исходника

```
Get accessor for the blackboard to be used predictively. You can read from it, but any writes will be temporary and thrown away once prediction is finished.
```

<a id="sym-273414"></a>

## UMoverSimulation::QueueNextMode

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 48 · function

```
void UMoverSimulation::QueueNextMode(FModeChangeParams ModeChangeParams)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-273415"></a>

## UMoverSimulation::GetNextModeName

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 52 · function

```
FName UMoverSimulation::GetNextModeName() const
```

AST · строки 52–52

```
52 Возвращает NAME_None
```

<a id="sym-273416"></a>

## UMoverSimulation::HasFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 54 · function

```
bool UMoverSimulation::HasFeaturesWithTag(FGameplayTag TagToMatch,bool bRequireExactMatch) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-273417"></a>

## UMoverSimulation::CancelFeaturesWithTag

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 55 · function

```
void UMoverSimulation::CancelFeaturesWithTag(FGameplayTag TagToCancel,bool bRequireExactMatch=false)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-273418"></a>

## UMoverSimulation::RegisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 59 · function

```
void UMoverSimulation::RegisterMovementMode(FModeRegistrationParams ModeRegisterParams)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-273419"></a>

## UMoverSimulation::UnregisterMovementMode

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 63 · function

```
void UMoverSimulation::UnregisterMovementMode(FModeRegistrationParams ModeRegisterParams)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-273420"></a>

## UMoverSimulation::FindQueuedModifier

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 66 · function

```
const FMovementModifierBase * UMoverSimulation::FindQueuedModifier(FMovementModifierHandle ModifierHandle) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 66–66

```
66 Возвращает nullptr
```

<a id="sym-273421"></a>

## UMoverSimulation::FindQueuedModifierByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 67 · function

```
const FMovementModifierBase * UMoverSimulation::FindQueuedModifierByType(const UScriptStruct * ModifierType) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 67–67

```
67 Возвращает nullptr
```

<a id="sym-273422"></a>

## UMoverSimulation::QueueMovementModifier

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 68 · function

```
FMovementModifierHandle UMoverSimulation::QueueMovementModifier(TSharedPtr<FMovementModifierBase> Modifier)
```

Возвращает результат FMovementModifierHandle с аргументами MODIFIER_INVALID_HANDLE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает FMovementModifierHandle(MODIFIER_INVALID_HANDLE)
```

<a id="sym-273423"></a>

## UMoverSimulation::CancelModifierFromHandle

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 69 · function

```
void UMoverSimulation::CancelModifierFromHandle(FMovementModifierHandle ModifierHandle)
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-273424"></a>

## UMoverSimulation::QueueLayeredMove

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 77 · prototype

```
UE_API void UMoverSimulation::QueueLayeredMove(const FScheduledLayeredMove & Move)
```

[Разбор связанной реализации](symbols-0273.md#sym-272011)

Комментарий исходника

```
Queue a struct-based layered move (GT staging, write-locked).
```

<a id="sym-273425"></a>

## UMoverSimulation::QueueInstantMovementEffect

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 80 · prototype

```
UE_API void UMoverSimulation::QueueInstantMovementEffect(const FScheduledInstantMovementEffect & Effect)
```

[Разбор связанной реализации](symbols-0273.md#sym-272012)

Комментарий исходника

```
Queue a scheduled instant movement effect (GT staging, write-locked).
```

<a id="sym-273426"></a>

## UMoverSimulation::QueueLayeredMoveInstance

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 83 · prototype

```
UE_API void UMoverSimulation::QueueLayeredMoveInstance(TSharedPtr<FLayeredMoveInstance> MoveInstance)
```

[Разбор связанной реализации](symbols-0273.md#sym-272013)

Комментарий исходника

```
Queue an instanced layered move (GT staging, write-locked).
```

<a id="sym-273427"></a>

## UMoverSimulation::ConsumeQueuedLayeredMoves

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 86 · prototype

```
UE_API TArray<FScheduledLayeredMove> UMoverSimulation::ConsumeQueuedLayeredMoves()
```

[Разбор связанной реализации](symbols-0273.md#sym-272014)

Комментарий исходника

```
Consume all queued struct-based layered moves. Empties the queue under a write lock.
```

<a id="sym-273428"></a>

## UMoverSimulation::ConsumeQueuedInstantMovementEffects

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 89 · prototype

```
UE_API TArray<FScheduledInstantMovementEffect> UMoverSimulation::ConsumeQueuedInstantMovementEffects()
```

[Разбор связанной реализации](symbols-0273.md#sym-272015)

Комментарий исходника

```
Consume all queued instant movement effects. Empties the queue under a write lock.
```

<a id="sym-273429"></a>

## UMoverSimulation::ConsumeQueuedLayeredMoveInstances

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 92 · prototype

```
UE_API TArray<TSharedPtr<FLayeredMoveInstance>> UMoverSimulation::ConsumeQueuedLayeredMoveInstances()
```

[Разбор связанной реализации](symbols-0273.md#sym-272016)

Комментарий исходника

```
Consume all queued instanced layered moves. Empties the queue under a write lock.
```

<a id="sym-273430"></a>

## UMoverSimulation::AttemptTeleport

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulation.h, строка 103 · function

```
void UMoverSimulation::AttemptTeleport(const FMoverTimeStep & TimeStep,const FTransform & TargetTransform,bool bUseActorRotation,FMoverSyncState & OutputState)
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-273431"></a>

## FMovementModeTickEndState::FMovementModeTickEndState

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 56 · function

```
FMovementModeTickEndState::FMovementModeTickEndState()
```

Передаёт управление ResetToDefaults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает ResetToDefaults()
```

<a id="sym-273432"></a>

## FMovementModeTickEndState::ResetToDefaults

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 61 · function

```
void FMovementModeTickEndState::ResetToDefaults()
```

AST · строки 61–66

```
63 Записывает в RemainingMs значение 0.f
64 Записывает в NextModeName значение NAME_None
65 Записывает в bEndedWithNoChanges значение false
```

<a id="sym-273433"></a>

## FMoverSchedulingInfo::ShouldExecuteAtTimeStep

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 85 · function

```
bool FMoverSchedulingInfo::ShouldExecuteAtTimeStep(const FMoverTimeStep & TimeStep) const
```

AST · строки 85–88

```
87 Возвращает bIsFixedDt ? ShouldExecuteAtFrame(TimeStep.ServerFrame) : ShouldExecuteAtTimeMs(TimeStep.BaseSimTimeMs)
```

<a id="sym-273434"></a>

## FMoverSchedulingInfo::ShouldExecuteAtTime

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 90 · function

```
bool FMoverSchedulingInfo::ShouldExecuteAtTime(const FMoverTime & ServerTime) const
```

AST · строки 90–93

```
92 Возвращает bIsFixedDt ? ShouldExecuteAtFrame(ServerTime.FrameCount) : ShouldExecuteAtTimeMs(ServerTime.TimeMs)
```

<a id="sym-273435"></a>

## FMoverSchedulingInfo::ShouldExecuteAtFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 95 · function

```
bool FMoverSchedulingInfo::ShouldExecuteAtFrame(int32 CurrentServerFrame) const
```

AST · строки 95–99

```
97 Вызывает ensureMsgf(bIsFixedDt, TEXT("In variable delta time mode, use ShouldExecuteAtTimeMs"))
98 Возвращает (ensure(ServerExecutionTime.FrameCount != INDEX_NONE) && CurrentServerFrame >= ServerExecutionTime.FrameCount)
```

<a id="sym-273436"></a>

## FMoverSchedulingInfo::ShouldExecuteAtTimeMs

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 101 · function

```
bool FMoverSchedulingInfo::ShouldExecuteAtTimeMs(double CurrentServerTimeMs) const
```

AST · строки 101–105

```
103 Вызывает ensureMsgf(!bIsFixedDt, TEXT("In fixed delta time mode, use ShouldExecuteAtFrame"))
104 Возвращает (CurrentServerTimeMs >= ServerExecutionTime.TimeMs)
```

<a id="sym-273437"></a>

## FMoverSchedulingInfo::ShouldRollBackAtTimeStep

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 107 · function

```
bool FMoverSchedulingInfo::ShouldRollBackAtTimeStep(const FMoverTimeStep & NewTimeStep) const
```

AST · строки 107–110

```
109 Возвращает bIsFixedDt ? ShouldRollBackAtFrame(NewTimeStep.ServerFrame) : ShouldRollBackAtTimeMs(NewTimeStep.BaseSimTimeMs)
```

<a id="sym-273438"></a>

## FMoverSchedulingInfo::ShouldRollBackAtFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 112 · function

```
bool FMoverSchedulingInfo::ShouldRollBackAtFrame(int32 NewServerFrame) const
```

AST · строки 112–116

```
114 Вызывает ensureMsgf(bIsFixedDt, TEXT("In variable delta time mode, use ShouldRollBackAtTimeMs"))
115 Возвращает (ensure(NewServerFrame != INDEX_NONE) && ServerIssuanceTime.FrameCount >= NewServerFrame)
```

<a id="sym-273439"></a>

## FMoverSchedulingInfo::ShouldRollBackAtTimeMs

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 118 · function

```
bool FMoverSchedulingInfo::ShouldRollBackAtTimeMs(double NewServerTimeMs) const
```

AST · строки 118–122

```
120 Вызывает ensureMsgf(!bIsFixedDt, TEXT("In fixed delta time mode, use ShouldRollBackAtFrame"))
121 Возвращает (ServerIssuanceTime.TimeMs >= NewServerTimeMs)
```

<a id="sym-273440"></a>

## FMoverSchedulingInfo::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 124 · function

```
FString FMoverSchedulingInfo::ToString() const
```

AST · строки 124–127

```
126 Возвращает FString::Printf(TEXT("Issuance: %s | Execution: %s | bIsFixedDt = %d "), *ServerIssuanceTime.ToString(), *ServerExecutionTime.ToString(), bIsFixedDt ? 1 : 0)
```

<a id="sym-273441"></a>

## FScheduledInstantMovementEffect::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 159 · function

```
void FScheduledInstantMovementEffect::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 159–162

```
161 Вызывает Out.Appendf("Scheduling = %s | Effect = %s", TCHAR_TO_ANSI(*SchedulingInfo.ToString()), Effect.IsValid() ? TCHAR_TO_ANSI(*Effect->ToSimpleString()) : "Invalid")
```

<a id="sym-273442"></a>

## FScheduledLayeredMove::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 174 · function

```
void FScheduledLayeredMove::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 174–177

```
176 Вызывает Out.Appendf("Scheduling = %s | Move = %s", TCHAR_TO_ANSI(*SchedulingInfo.ToString()), Move.IsValid() ? TCHAR_TO_ANSI(*Move->ToSimpleString()) : "Invalid")
```

<a id="sym-273443"></a>

## FMoverInputCmdContext::GetStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 196 · function

```
UScriptStruct * FMoverInputCmdContext::GetStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает StaticStruct()
```

<a id="sym-273444"></a>

## FMoverInputCmdContext::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 201 · function

```
void FMoverInputCmdContext::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 201–205

```
203 Объявляет — bool bIgnoredResult(false);
204 Вызывает InputCollection.NetSerialize(P.Ar, P.Map, bIgnoredResult)
```

<a id="sym-273445"></a>

## FMoverInputCmdContext::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 207 · function

```
void FMoverInputCmdContext::ToString(FAnsiStringBuilderBase & Out) const
```

Передаёт управление InputCollection.ToString с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает InputCollection.ToString(Out)
```

<a id="sym-273446"></a>

## FMoverInputCmdContext::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 212 · function

```
void FMoverInputCmdContext::Interpolate(const FMoverInputCmdContext * From,const FMoverInputCmdContext * To,float Pct)
```

Передаёт управление InputCollection.Interpolate с аргументами From->InputCollection, To->InputCollection, Pct. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает InputCollection.Interpolate(From->InputCollection, To->InputCollection, Pct)
```

<a id="sym-273447"></a>

## FMoverInputCmdContext::Reset

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 217 · function

```
void FMoverInputCmdContext::Reset()
```

Передаёт управление InputCollection.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает InputCollection.Empty()
```

<a id="sym-273448"></a>

## FMoverSyncState::FMoverSyncState

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 253 · function

```
FMoverSyncState::FMoverSyncState()
```

Выполняет присваивание MovementMode из NAME_None. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в MovementMode значение NAME_None
```

<a id="sym-273449"></a>

## FMoverSyncState::HasSameContents

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 258 · function

```
bool FMoverSyncState::HasSameContents(const FMoverSyncState & Other) const
```

AST · строки 258–265

```
260 Возвращает MovementMode == Other.MovementMode && LayeredMoves.HasSameContents(Other.LayeredMoves) && LayeredMoveInstances.HasSameContents(Other.LayeredMoveInstances) && MovementModifiers.HasSameContents(Other.MovementModifiers) && SyncStateCollection.HasSameContents(Other.SyncStateCollection)
```

<a id="sym-273450"></a>

## FMoverSyncState::GetStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 267 · function

```
UScriptStruct * FMoverSyncState::GetStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–267

```
267 Возвращает StaticStruct()
```

<a id="sym-273451"></a>

## FMoverSyncState::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 270 · function

```
void FMoverSyncState::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 270–279

```
272 Операция — P.Ar << MovementMode
273 Вызывает LayeredMoves.NetSerialize(P.Ar)
274 Вызывает LayeredMoveInstances.NetSerialize(P.Ar)
275 Вызывает MovementModifiers.NetSerialize(P.Ar)
277 Объявляет — bool bIgnoredResult(false);
278 Вызывает SyncStateCollection.NetSerialize(P.Ar, P.Map, bIgnoredResult)
```

<a id="sym-273452"></a>

## FMoverSyncState::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 281 · function

```
void FMoverSyncState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 281–288

```
283 Вызывает Out.Appendf("MovementMode: %s\n", TCHAR_TO_ANSI(*MovementMode.ToString()))
284 Вызывает Out.Appendf("Layered Moves: %s\n", TCHAR_TO_ANSI(*LayeredMoves.ToSimpleString()))
285 Вызывает Out.Appendf("Layered Moves: %s\n", TCHAR_TO_ANSI(*LayeredMoveInstances.ToSimpleString()))
286 Вызывает Out.Appendf("Movement Modifiers: %s\n", TCHAR_TO_ANSI(*MovementModifiers.ToSimpleString()))
287 Вызывает SyncStateCollection.ToString(Out)
```

<a id="sym-273453"></a>

## FMoverSyncState::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 290 · function

```
bool FMoverSyncState::ShouldReconcile(const FMoverSyncState & AuthorityState) const
```

AST · строки 290–295

```
292 Возвращает (MovementMode != AuthorityState.MovementMode) || SyncStateCollection.ShouldReconcile(AuthorityState.SyncStateCollection) || MovementModifiers.ShouldReconcile(AuthorityState.MovementModifiers)
```

<a id="sym-273454"></a>

## FMoverSyncState::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 297 · function

```
void FMoverSyncState::Interpolate(const FMoverSyncState * From,const FMoverSyncState * To,float Pct)
```

AST · строки 297–305

```
299 Записывает в MovementMode значение To->MovementMode
300 Записывает в LayeredMoves значение To->LayeredMoves
301 Записывает в LayeredMoveInstances значение To->LayeredMoveInstances
302 Записывает в MovementModifiers значение To->MovementModifiers
304 Вызывает SyncStateCollection.Interpolate(From->SyncStateCollection, To->SyncStateCollection, Pct)
```

<a id="sym-273455"></a>

## FMoverSyncState::Reset

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 309 · function

```
void FMoverSyncState::Reset()
```

AST · строки 309–316

```
311 Записывает в MovementMode значение NAME_None
312 Вызывает SyncStateCollection.Empty()
313 Вызывает LayeredMoves.Reset()
314 Вызывает LayeredMoveInstances.Reset()
315 Вызывает MovementModifiers.Reset()
```

<a id="sym-273456"></a>

## FMoverDoubleBuffer::SetBufferedData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 326 · function

```
void FMoverDoubleBuffer::SetBufferedData(const T & InDataToCopy)
```

AST · строки 326–330

```
328 Записывает в Buffer[0] значение InDataToCopy
329 Записывает в Buffer[1] значение InDataToCopy
```

<a id="sym-273457"></a>

## FMoverDoubleBuffer::GetReadable

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 333 · function

```
const T & FMoverDoubleBuffer::GetReadable() const
```

Возвращает результат индексирования Buffer значением ReadIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Buffer.

Границы Ctags · строки 333–336

```
335 Возвращает Buffer[ReadIndex]
```

<a id="sym-273458"></a>

## FMoverDoubleBuffer::GetWritable

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 339 · function

```
T & FMoverDoubleBuffer::GetWritable()
```

Границы Ctags · строки 339–342

```
341 Возвращает Buffer[(ReadIndex + 1) % 2]
```

<a id="sym-273459"></a>

## FMoverDoubleBuffer::Flip

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 345 · function

```
void FMoverDoubleBuffer::Flip()
```

AST · строки 345–348

```
347 Записывает в ReadIndex значение (ReadIndex + 1) % 2
```

<a id="sym-273460"></a>

## FMoverAuxStateContext::GetStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 362 · function

```
UScriptStruct * FMoverAuxStateContext::GetStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–362

```
362 Возвращает StaticStruct()
```

<a id="sym-273461"></a>

## FMoverAuxStateContext::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 364 · function

```
bool FMoverAuxStateContext::ShouldReconcile(const FMoverAuxStateContext & AuthorityState) const
```

Возвращает результат AuxStateCollection.ShouldReconcile с аргументами AuthorityState.AuxStateCollection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает AuxStateCollection.ShouldReconcile(AuthorityState.AuxStateCollection)
```

<a id="sym-273462"></a>

## FMoverAuxStateContext::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 369 · function

```
void FMoverAuxStateContext::NetSerialize(const FNetSerializeParams & P)
```

AST · строки 369–373

```
371 Объявляет — bool bIgnoredResult(false);
372 Вызывает AuxStateCollection.NetSerialize(P.Ar, P.Map, bIgnoredResult)
```

<a id="sym-273463"></a>

## FMoverAuxStateContext::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 375 · function

```
void FMoverAuxStateContext::ToString(FAnsiStringBuilderBase & Out) const
```

Передаёт управление AuxStateCollection.ToString с аргументами Out. Сам вызов записан как отдельная инструкция.

AST · строки 375–378

```
377 Вызывает AuxStateCollection.ToString(Out)
```

<a id="sym-273464"></a>

## FMoverAuxStateContext::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 380 · function

```
void FMoverAuxStateContext::Interpolate(const FMoverAuxStateContext * From,const FMoverAuxStateContext * To,float Pct)
```

Передаёт управление AuxStateCollection.Interpolate с аргументами From->AuxStateCollection, To->AuxStateCollection, Pct. Сам вызов записан как отдельная инструкция.

AST · строки 380–383

```
382 Вызывает AuxStateCollection.Interpolate(From->AuxStateCollection, To->AuxStateCollection, Pct)
```

<a id="sym-273465"></a>

## FMoverTickStartData::FMoverTickStartData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 398 · function

```
FMoverTickStartData::FMoverTickStartData()
```

AST · строки 398–398

```
398 Пустое тело функции.
```

<a id="sym-273466"></a>

## FMoverTickStartData::FMoverTickStartData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 399 · function

```
FMoverTickStartData::FMoverTickStartData(const FMoverInputCmdContext & InInputCmd,const FMoverSyncState & InSyncState,const FMoverAuxStateContext & InAuxState)
```

AST · строки 399–405

```
403 Инициализирует — : InputCmd(InInputCmd), SyncState(InSyncState), AuxState(InAuxState)
404 Пустое тело функции.
```

<a id="sym-273467"></a>

## FMoverTickEndData::FMoverTickEndData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 423 · function

```
FMoverTickEndData::FMoverTickEndData()
```

AST · строки 423–423

```
423 Пустое тело функции.
```

<a id="sym-273468"></a>

## FMoverTickEndData::FMoverTickEndData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 424 · function

```
FMoverTickEndData::FMoverTickEndData(const FMoverSyncState * SyncState,const FMoverAuxStateContext * AuxState)
```

AST · строки 424–430

```
428 Записывает в this->SyncState значение *SyncState
429 Записывает в this->AuxState значение *AuxState
```

<a id="sym-273469"></a>

## FMoverTickEndData::InitForNewFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 432 · function

```
void FMoverTickEndData::InitForNewFrame()
```

AST · строки 432–436

```
434 Вызывает MovementEndState.ResetToDefaults()
435 Вызывает MoveRecord.Reset()
```

<a id="sym-273470"></a>

## IMoverInputProducerInterface::ProduceInput

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 524 · prototype

```
void IMoverInputProducerInterface::ProduceInput(int32 SimTimeMs,FMoverInputCmdContext & InputCmdResult)
```

Явное объявление · строки 524–524

```
524 Событие IMoverInputProducerInterface::ProduceInput допускает переопределение в Blueprint. Нативная точка реализации — ProduceInput_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-273471"></a>

## FMoverSimulationEventData::FMoverSimulationEventData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 591 · function

```
FMoverSimulationEventData::FMoverSimulationEventData(const FMoverTimeStep & InEventTime,FEventProcessedCallbackPtr InEventProcessedCallback=nullptr)
```

AST · строки 591–595

```
592 Инициализирует — : EventProcessedCallback(InEventProcessedCallback) , Context(InEventTime)
594 Пустое тело функции.
```

<a id="sym-273472"></a>

## FMoverSimulationEventData::FMoverSimulationEventData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 597 · function

```
FMoverSimulationEventData::FMoverSimulationEventData()
```

AST · строки 597–597

```
597 Пустое тело функции.
```

<a id="sym-273473"></a>

## FMoverSimulationEventData::~FMoverSimulationEventData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 598 · prototype

```
FMoverSimulationEventData::~FMoverSimulationEventData()
```

Явное объявление · строки 598–598

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-273474"></a>

## FMoverSimulationEventData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 601 · prototype

```
UScriptStruct * FMoverSimulationEventData::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0273.md#sym-272017)

Комментарий исходника

```
User must override
```

<a id="sym-273475"></a>

## FMoverSimulationEventData::CastTo_Mutable

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 604 · function

```
T * FMoverSimulationEventData::CastTo_Mutable()
```

AST · строки 604–607

```
606 Возвращает T::StaticStruct() == GetScriptStruct() ? static_cast<T*>(this) : nullptr
```

<a id="sym-273476"></a>

## FMoverSimulationEventData::CastTo

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 610 · function

```
const T * FMoverSimulationEventData::CastTo() const
```

AST · строки 610–613

```
612 Возвращает const_cast<const T*>(const_cast<FMoverSimulationEventData*>(this)->CastTo_Mutable<T>())
```

<a id="sym-273477"></a>

## FMoverSimulationEventData::OnEventProcessed

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 615 · function

```
void FMoverSimulationEventData::OnEventProcessed(const FMoverSimEventGameThreadContext & GameThreadContext) const
```

AST · строки 615–621

```
617 Если (EventProcessedCallback)
619   Вызывает EventProcessedCallback(*this, GameThreadContext)
```

<a id="sym-273478"></a>

## FMoverSimulationEventData::SetEventProcessedCallback

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 623 · function

```
void FMoverSimulationEventData::SetEventProcessedCallback(FEventProcessedCallbackPtr Callback)
```

Выполняет присваивание EventProcessedCallback из Callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 623–626

```
625 Записывает в EventProcessedCallback значение Callback
```

<a id="sym-273479"></a>

## FMoverSimulationEventData::IsEqual

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 628 · function

```
bool FMoverSimulationEventData::IsEqual(const FMoverSimulationEventData & Other,int32 ServerFrameDiffTolerance=0) const
```

AST · строки 628–633

```
630 Возвращает (GetScriptStruct() == Other.GetScriptStruct()) && (Context.ServerFrame <= Other.Context.ServerFrame + ServerFrameDiffTolerance) && (Context.ServerFrame >= Other.Context.ServerFrame - ServerFrameDiffTolerance)
```

<a id="sym-273480"></a>

## FMovementModeChangedEventData::FMovementModeChangedEventData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 666 · function

```
FMovementModeChangedEventData::FMovementModeChangedEventData(const FMoverTimeStep & InEventTime,const FName InPreviousModeName,const FName InNewModeName,FEventProcessedCallbackPtr InEventProcessedCallback=nullptr)
```

AST · строки 666–671

```
667 Инициализирует — : FMoverSimulationEventData(InEventTime, InEventProcessedCallback) , PreviousModeName(InPreviousModeName) , NewModeName(InNewModeName)
670 Пустое тело функции.
```

<a id="sym-273481"></a>

## FMovementModeChangedEventData::FMovementModeChangedEventData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 672 · function

```
FMovementModeChangedEventData::FMovementModeChangedEventData()
```

AST · строки 672–672

```
672 Пустое тело функции.
```

<a id="sym-273482"></a>

## FMovementModeChangedEventData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 674 · function

```
UScriptStruct * FMovementModeChangedEventData::GetScriptStruct() const
```

Возвращает результат FMovementModeChangedEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает FMovementModeChangedEventData::StaticStruct()
```

<a id="sym-273483"></a>

## FMovementModeChangedEventData::IsEqual

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 679 · function

```
bool FMovementModeChangedEventData::IsEqual(const FMoverSimulationEventData & Other,int32 ServerFrameDiffTolerance=0) const
```

AST · строки 679–690

```
681 Если (Super::IsEqual(Other, ServerFrameDiffTolerance))
683   Объявляет — const FMovementModeChangedEventData& TypedOther = static_cast<const FMovementModeChangedEventData&>(Other);
684   Возвращает (PreviousModeName == TypedOther.PreviousModeName) && (NewModeName == TypedOther.NewModeName)
686 Иначе
688   Возвращает false
```

<a id="sym-273484"></a>

## FTeleportSucceededEventData::FTeleportSucceededEventData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 711 · function

```
FTeleportSucceededEventData::FTeleportSucceededEventData(const FMoverTimeStep & InEventTime,const FVector & InFromLocation,const FQuat & InFromRotation,const FVector & InToLocation,const FQuat & InToRotation)
```

AST · строки 711–718

```
712 Инициализирует — : FMoverSimulationEventData(InEventTime) , FromLocation(InFromLocation) , FromRotation(InFromRotation) , ToLocation(InToLocation) , ToRotation(InToRotation)
717 Пустое тело функции.
```

<a id="sym-273485"></a>

## FTeleportSucceededEventData::FTeleportSucceededEventData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 719 · function

```
FTeleportSucceededEventData::FTeleportSucceededEventData()
```

AST · строки 719–719

```
719 Пустое тело функции.
```

<a id="sym-273486"></a>

## FTeleportSucceededEventData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 721 · function

```
UScriptStruct * FTeleportSucceededEventData::GetScriptStruct() const
```

Возвращает результат FTeleportSucceededEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–724

```
723 Возвращает FTeleportSucceededEventData::StaticStruct()
```

<a id="sym-273487"></a>

## FTeleportSucceededEventData::IsEqual

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 726 · function

```
bool FTeleportSucceededEventData::IsEqual(const FMoverSimulationEventData & Other,int32 ServerFrameDiffTolerance=0) const
```

AST · строки 726–738

```
728 Если (Super::IsEqual(Other, ServerFrameDiffTolerance))
730   Объявляет — const FTeleportSucceededEventData& TypedOther = static_cast<const FTeleportSucceededEventData&>(Other);
731   Возвращает FromLocation.Equals(TypedOther.FromLocation) && FromRotation.Equals(TypedOther.FromRotation) && ToLocation.Equals(TypedOther.ToLocation) && ToRotation.Equals(TypedOther.ToRotation)
734 Иначе
736   Возвращает false
```

<a id="sym-273488"></a>

## FTeleportFailedEventData::FTeleportFailedEventData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 771 · function

```
FTeleportFailedEventData::FTeleportFailedEventData(const FMoverTimeStep & InEventTime,const FVector & InFromLocation,const FQuat & InFromRotation,const FVector & InToLocation,const FQuat & InToRotation,ETeleportFailureReason InTeleportFailureReason)
```

AST · строки 771–779

```
772 Инициализирует — : FMoverSimulationEventData(InEventTime) , FromLocation(InFromLocation) , FromRotation(InFromRotation) , ToLocation(InToLocation) , ToRotation(InToRotation) , TeleportFailureReason(InTeleportFailureReason)
778 Пустое тело функции.
```

<a id="sym-273489"></a>

## FTeleportFailedEventData::FTeleportFailedEventData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 780 · function

```
FTeleportFailedEventData::FTeleportFailedEventData()
```

AST · строки 780–780

```
780 Пустое тело функции.
```

<a id="sym-273490"></a>

## FTeleportFailedEventData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 782 · function

```
UScriptStruct * FTeleportFailedEventData::GetScriptStruct() const
```

Возвращает результат FTeleportFailedEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–785

```
784 Возвращает FTeleportFailedEventData::StaticStruct()
```

<a id="sym-273491"></a>

## FTeleportFailedEventData::IsEqual

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 787 · function

```
bool FTeleportFailedEventData::IsEqual(const FMoverSimulationEventData & Other,int32 ServerFrameDiffTolerance=0) const
```

AST · строки 787–799

```
789 Если (Super::IsEqual(Other, ServerFrameDiffTolerance))
791   Объявляет — const FTeleportFailedEventData& TypedOther = static_cast<const FTeleportFailedEventData&>(Other);
792   Возвращает FromLocation.Equals(TypedOther.FromLocation) && FromRotation.Equals(TypedOther.FromRotation) && ToLocation.Equals(TypedOther.ToLocation) && ToRotation.Equals(TypedOther.ToRotation)
795 Иначе
797   Возвращает false
```

<a id="sym-273492"></a>

## FMoverGameplayTagChangeEventData::FMoverGameplayTagChangeEventData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 829 · function

```
FMoverGameplayTagChangeEventData::FMoverGameplayTagChangeEventData(const FMoverTimeStep & InEventTime,const FGameplayTag & InTag,bool bInWasAdded,FEventProcessedCallbackPtr InEventProcessedCallback=nullptr)
```

AST · строки 829–835

```
830 Инициализирует — : FMoverSimulationEventData(InEventTime, InEventProcessedCallback) , Tag(InTag) , bWasAdded(bInWasAdded)
834 Записывает в bReEmitOnResim значение true
```

<a id="sym-273493"></a>

## FMoverGameplayTagChangeEventData::FMoverGameplayTagChangeEventData

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 836 · function

```
FMoverGameplayTagChangeEventData::FMoverGameplayTagChangeEventData()
```

Выполняет присваивание bReEmitOnResim из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 836–839

```
838 Записывает в bReEmitOnResim значение true
```

<a id="sym-273494"></a>

## FMoverGameplayTagChangeEventData::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 841 · function

```
UScriptStruct * FMoverGameplayTagChangeEventData::GetScriptStruct() const
```

Возвращает результат FMoverGameplayTagChangeEventData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 841–844

```
843 Возвращает FMoverGameplayTagChangeEventData::StaticStruct()
```

<a id="sym-273495"></a>

## FMoverGameplayTagChangeEventData::IsEqual

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 846 · function

```
bool FMoverGameplayTagChangeEventData::IsEqual(const FMoverSimulationEventData & Other,int32 ServerFrameDiffTolerance=0) const
```

AST · строки 846–854

```
848 Если (Super::IsEqual(Other, ServerFrameDiffTolerance))
850   Объявляет — const FMoverGameplayTagChangeEventData& TypedOther = static_cast<const FMoverGameplayTagChangeEventData&>(Other);
851   Возвращает Tag == TypedOther.Tag && bWasAdded == TypedOther.bWasAdded
853 Возвращает false
```

<a id="sym-273496"></a>

## UE::Mover::FSimulationOutputData::Reset

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 878 · prototype

```
void UE::Mover::FSimulationOutputData::Reset()
```

[Разбор связанной реализации](symbols-0273.md#sym-272018)

<a id="sym-273497"></a>

## UE::Mover::FSimulationOutputData::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 879 · prototype

```
void UE::Mover::FSimulationOutputData::Interpolate(const FSimulationOutputData & From,const FSimulationOutputData & To,float Alpha,double SimTimeMs)
```

[Разбор связанной реализации](symbols-0273.md#sym-272019)

<a id="sym-273498"></a>

## UE::Mover::FSimulationOutputData::IsValid

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 880 · function

```
bool UE::Mover::FSimulationOutputData::IsValid() const
```

AST · строки 880–883

```
882 Возвращает bIsValid && (SyncState.SyncStateCollection.GetDataArray().Num() > 0)
```

<a id="sym-273499"></a>

## UE::Mover::FSimulationOutputRecord::FData::Reset

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 899 · prototype

```
void UE::Mover::FSimulationOutputRecord::FData::Reset()
```

[Разбор связанной реализации](symbols-0273.md#sym-272020)

<a id="sym-273500"></a>

## UE::Mover::FSimulationOutputRecord::Add

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 905 · prototype

```
void UE::Mover::FSimulationOutputRecord::Add(const FMoverTimeStep & InTimeStep,const FSimulationOutputData & InData)
```

[Разбор связанной реализации](symbols-0273.md#sym-272021)

<a id="sym-273501"></a>

## UE::Mover::FSimulationOutputRecord::GetLatest

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 907 · prototype

```
const FSimulationOutputData & UE::Mover::FSimulationOutputRecord::GetLatest() const
```

[Разбор связанной реализации](symbols-0273.md#sym-272022)

<a id="sym-273502"></a>

## UE::Mover::FSimulationOutputRecord::CreateInterpolatedResult

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 910 · prototype

```
void UE::Mover::FSimulationOutputRecord::CreateInterpolatedResult(double AtBaseTimeMs,FMoverTimeStep & OutTimeStep,FSimulationOutputData & OutData)
```

[Разбор связанной реализации](symbols-0273.md#sym-272024)

Комментарий исходника

```
This will create an interpolated output and extract events from the stored data with time stamps up until the input time
```

<a id="sym-273503"></a>

## UE::Mover::FSimulationOutputRecord::Clear

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 912 · prototype

```
void UE::Mover::FSimulationOutputRecord::Clear()
```

[Разбор связанной реализации](symbols-0273.md#sym-272026)

<a id="sym-273504"></a>

## UE::Mover::FSimulationOutputRecord::PruneEventsFromFrame

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 915 · prototype

```
void UE::Mover::FSimulationOutputRecord::PruneEventsFromFrame(int32 FromServerFrame)
```

[Разбор связанной реализации](symbols-0273.md#sym-272027)

Комментарий исходника

```
Remove all queued events whose ServerFrame is >= FromServerFrame. Call this on the first resim frame after a rollback to discard stale predicted events.
```

<a id="sym-273505"></a>

## UE::Mover::FSimulationOutputRecord::LogTagInterpolate

Plugins/Experimental/Mover/Source/Mover/Public/MoverSimulationTypes.h, строка 937 · prototype

```
void UE::Mover::FSimulationOutputRecord::LogTagInterpolate(uint8 PrevIndex,double AtBaseTimeMs,bool bIsInterpolated) const
```

[Разбор связанной реализации](symbols-0273.md#sym-272023)

Комментарий исходника

```
Mover Gameplay Tag Logging
```

<a id="sym-273506"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 15 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_IsOnGround)
```

[Одноимённые определения макроса](macros.md#macro-1922)

Комментарий исходника

```
Gameplay tags
```

<a id="sym-273507"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 16 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_IsInAir)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-273508"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 17 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_IsFalling)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-273509"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 18 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_IsFlying)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-273510"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 19 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_IsSwimming)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-273511"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 20 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_IsCrouching)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-273512"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 21 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_IsNavWalking)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-273513"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 22 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_AnimRootMotion)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-273514"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 23 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_SkipAnimRootMotion)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-273515"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 24 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_SkipVerticalAnimRootMotion)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-273516"></a>

## UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 25 · prototype

```
UE_DECLARE_GAMEPLAY_TAG_EXTERN(Mover_DisableLanding)
```

[Одноимённые определения макроса](macros.md#macro-1922)

<a id="sym-273517"></a>

## FMoverOnImpactParams::FMoverOnImpactParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 69 · prototype

```
UE_API FMoverOnImpactParams::FMoverOnImpactParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-273518"></a>

## FMoverOnImpactParams::FMoverOnImpactParams

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 71 · prototype

```
UE_API FMoverOnImpactParams::FMoverOnImpactParams(const FName & ModeName,const FHitResult & Hit,const FVector & Delta)
```

[Разбор связанной реализации](symbols-0273.md#sym-272030)

<a id="sym-273519"></a>

## FMoverEventContext::FMoverEventContext

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 92 · prototype

```
UE_API FMoverEventContext::FMoverEventContext()
```

[Разбор связанной реализации](symbols-0273.md#sym-272031)

<a id="sym-273520"></a>

## FMoverEventContext::FMoverEventContext

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 93 · prototype

```
UE_API FMoverEventContext::FMoverEventContext(const FMoverTimeStep & InEventTime)
```

[Разбор связанной реализации](symbols-0273.md#sym-272032)

<a id="sym-273521"></a>

## FMoverTime::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 121 · function

```
FString FMoverTime::ToString() const
```

AST · строки 121–124

```
123 Возвращает (FrameCount != INDEX_NONE) ? FString::Printf(TEXT("FrameCount = %d, TimeMs = %.3f"), FrameCount, TimeMs) : FString::Printf(TEXT("TimeMs = %.3f"), TimeMs)
```

<a id="sym-273522"></a>

## FMoverTime::ElapsedSecondsTo

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 130 · function

```
double FMoverTime::ElapsedSecondsTo(const FMoverTime & Other,double FixedFrameDtSeconds) const
```

AST · строки 130–136

```
132 Если (FrameCount != INDEX_NONE)
133   Возвращает (double)(Other.FrameCount - FrameCount) * FixedFrameDtSeconds
134 Иначе
135   Возвращает (Other.TimeMs - TimeMs) * 0.001
```

<a id="sym-273523"></a>

## FMoverTimeStep::ToStartTime

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 177 · function

```
FMoverTime FMoverTimeStep::ToStartTime() const
```

AST · строки 177–183

```
179 Объявляет — FMoverTime T;
180 Записывает в T.FrameCount значение ServerFrame
181 Записывает в T.TimeMs значение BaseSimTimeMs
182 Возвращает T
```

<a id="sym-273524"></a>

## FMoverTimeStep::ToNextTime

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 189 · function

```
FMoverTime FMoverTimeStep::ToNextTime() const
```

AST · строки 189–195

```
191 Объявляет — FMoverTime T;
192 Записывает в T.FrameCount значение ServerFrame + 1
193 Записывает в T.TimeMs значение BaseSimTimeMs + (double)StepMs
194 Возвращает T
```

<a id="sym-273525"></a>

## FMoverDataStructBase::FMoverDataStructBase

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 207 · prototype

```
UE_API FMoverDataStructBase::FMoverDataStructBase()
```

[Разбор связанной реализации](symbols-0273.md#sym-272033)

<a id="sym-273526"></a>

## FMoverDataStructBase::~FMoverDataStructBase

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 208 · prototype

```
FMoverDataStructBase::~FMoverDataStructBase()
```

Явное объявление · строки 208–208

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-273527"></a>

## FMoverDataStructBase::Clone

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 211 · prototype

```
UE_API FMoverDataStructBase * FMoverDataStructBase::Clone() const
```

[Разбор связанной реализации](symbols-0273.md#sym-272034)

Комментарий исходника

```
return newly allocated copy of this FMoverDataStructBase. MUST be overridden by derived types.
```

<a id="sym-273528"></a>

## FMoverDataStructBase::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 213 · function

```
bool FMoverDataStructBase::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 213–217

```
215 Записывает в bOutSuccess значение true
216 Возвращает true
```

<a id="sym-273529"></a>

## FMoverDataStructBase::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 220 · prototype

```
UE_API UScriptStruct * FMoverDataStructBase::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0273.md#sym-272035)

Комментарий исходника

```
Gets the type info of this FMoverDataStructBase. MUST be overridden by derived types.
```

<a id="sym-273530"></a>

## FMoverDataStructBase::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 223 · function

```
void FMoverDataStructBase::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 223–223

```
223 Пустое тело функции.
```

<a id="sym-273531"></a>

## FMoverDataStructBase::AddReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 226 · function

```
void FMoverDataStructBase::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 226–226

```
226 Пустое тело функции.
```

<a id="sym-273532"></a>

## FMoverDataStructBase::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 233 · prototype

```
UE_API bool FMoverDataStructBase::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0273.md#sym-272036)

Комментарий исходника

```
Checks if the contained data is equal, within reason.
AuthorityState is guaranteed to be the same concrete type as 'this'.
Override for: All types that compose STATE data (sync or aux) and types that compose INPUT data for physics-based movement
```

<a id="sym-273533"></a>

## FMoverDataStructBase::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 240 · prototype

```
UE_API void FMoverDataStructBase::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0273.md#sym-272037)

Комментарий исходника

```
Interpolates contained data between a starting and ending block.
From and To are guaranteed to be the same concrete type as 'this'.
Override for: All types that compose STATE data (sync or aux) and types that compose INPUT data for physics-based movement
```

<a id="sym-273534"></a>

## FMoverDataStructBase::Merge

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 247 · prototype

```
UE_API void FMoverDataStructBase::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0273.md#sym-272038)

Комментарий исходника

```
Merges contained data from a previous frame with that of the current frame. For more information, see the comments on FNetworkPhysicsData::MergeData.
From is guaranteed to be the same concrete type as 'this'.
Override for: Types that compose INPUT data for physics-based movement
```

<a id="sym-273535"></a>

## FMoverDataStructBase::Decay

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 254 · function

```
void FMoverDataStructBase::Decay(float DecayAmount)
```

Границы Ctags · строки 254–254

```
254 Пустое тело функции.
```

<a id="sym-273536"></a>

## FMoverDataStructBase::GetDataScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 258 · prototype

```
UE_API const UScriptStruct * FMoverDataStructBase::GetDataScriptStruct() const
```

[Разбор связанной реализации](symbols-0273.md#sym-272039)

Комментарий исходника

```
Used to differentiate between this type, and a proxy data type. RARELY overridden by derived types.
```

<a id="sym-273537"></a>

## FMoverDataCollection::FMoverDataCollection

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 282 · prototype

```
UE_API FMoverDataCollection::FMoverDataCollection()
```

[Разбор связанной реализации](symbols-0273.md#sym-272040)

<a id="sym-273538"></a>

## FMoverDataCollection::Empty

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 284 · function

```
void FMoverDataCollection::Empty()
```

Передаёт управление DataArray.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 284–284

```
284 Вызывает DataArray.Empty()
```

<a id="sym-273539"></a>

## FMoverDataCollection::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 287 · prototype

```
UE_API bool FMoverDataCollection::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0273.md#sym-272041)

Комментарий исходника

```
Serialize all data in this collection
```

<a id="sym-273540"></a>

## FMoverDataCollection::SerializeDebugData

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 292 · prototype

```
UE_API bool FMoverDataCollection::SerializeDebugData(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0273.md#sym-272043)

Комментарий исходника

```
Serializes data in this collection for debug purposes.
  This is currently only usable in the context of sending mover info to the Chaos Visual Debugger
```

<a id="sym-273541"></a>

## FMoverDataCollection::operator =

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 295 · prototype

```
UE_API FMoverDataCollection & FMoverDataCollection::operator =(const FMoverDataCollection & Other)
```

[Разбор связанной реализации](symbols-0273.md#sym-272044)

Комментарий исходника

```
Copy operator - deep copy so it can be used for archiving/saving off data
```

<a id="sym-273542"></a>

## FMoverDataCollection::operator ==

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 298 · prototype

```
UE_API bool FMoverDataCollection::operator ==(const FMoverDataCollection & Other) const
```

[Разбор связанной реализации](symbols-0273.md#sym-272045)

Комментарий исходника

```
Comparison operator (deep) - needs matching struct types along with identical states in those structs. See also ShouldReconcile
```

<a id="sym-273543"></a>

## FMoverDataCollection::operator !=

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 301 · prototype

```
UE_API bool FMoverDataCollection::operator !=(const FMoverDataCollection & Other) const
```

[Разбор связанной реализации](symbols-0273.md#sym-272046)

Комментарий исходника

```
Comparison operator
```

<a id="sym-273544"></a>

## FMoverDataCollection::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 304 · prototype

```
UE_API bool FMoverDataCollection::ShouldReconcile(const FMoverDataCollection & Other) const
```

[Разбор связанной реализации](symbols-0273.md#sym-272047)

Комментарий исходника

```
Checks if the collections are significantly different enough (piece-wise) to need reconciliation. NOT an equality check.
```

<a id="sym-273545"></a>

## FMoverDataCollection::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 307 · prototype

```
UE_API void FMoverDataCollection::Interpolate(const FMoverDataCollection & From,const FMoverDataCollection & To,float Pct)
```

[Разбор связанной реализации](symbols-0273.md#sym-272048)

Комментарий исходника

```
Make this collection a piece-wise interpolation between 2 collections
```

<a id="sym-273546"></a>

## FMoverDataCollection::Merge

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 310 · prototype

```
UE_API void FMoverDataCollection::Merge(const FMoverDataCollection & From)
```

[Разбор связанной реализации](symbols-0273.md#sym-272049)

Комментарий исходника

```
Merge a previous frame's collection with this collection
```

<a id="sym-273547"></a>

## FMoverDataCollection::Decay

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 313 · prototype

```
UE_API void FMoverDataCollection::Decay(float DecayAmount)
```

[Разбор связанной реализации](symbols-0273.md#sym-272050)

Комментарий исходника

```
Decay input based on DecayAmount for resimulation and forward prediction
```

<a id="sym-273548"></a>

## FMoverDataCollection::HasSameContents

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 316 · prototype

```
UE_API bool FMoverDataCollection::HasSameContents(const FMoverDataCollection & Other) const
```

[Разбор связанной реализации](symbols-0273.md#sym-272051)

Комментарий исходника

```
Checks only whether there are matching structs inside, but NOT necessarily identical states of each one
```

<a id="sym-273549"></a>

## FMoverDataCollection::AddStructReferencedObjects

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 319 · prototype

```
UE_API void FMoverDataCollection::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0273.md#sym-272052)

Комментарий исходника

```
Exposes references to GC system
```

<a id="sym-273550"></a>

## FMoverDataCollection::ToString

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 322 · prototype

```
UE_API void FMoverDataCollection::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0273.md#sym-272053)

Комментарий исходника

```
Get string representation of all elements in this collection
```

<a id="sym-273551"></a>

## FMoverDataCollection::GetCollectionDataIterator

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 325 · prototype

```
UE_API TArray<TSharedPtr<FMoverDataStructBase>>::TConstIterator FMoverDataCollection::GetCollectionDataIterator() const
```

[Разбор связанной реализации](symbols-0273.md#sym-272054)

Комментарий исходника

```
Const access to data array of collections
```

<a id="sym-273552"></a>

## FMoverDataCollection::FindMutableDataByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 329 · function

```
T * FMoverDataCollection::FindMutableDataByType() const
```

AST · строки 329–337

```
331 Если (FMoverDataStructBase* FoundData = FindDataByType(T::StaticStruct()))
333   Возвращает static_cast<T*>(FoundData)
336 Возвращает nullptr
```

<a id="sym-273553"></a>

## FMoverDataCollection::FindDataByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 341 · function

```
const T * FMoverDataCollection::FindDataByType() const
```

AST · строки 341–349

```
343 Если (const FMoverDataStructBase* FoundData = FindDataByType(T::StaticStruct()))
345   Возвращает static_cast<const T*>(FoundData)
348 Возвращает nullptr
```

<a id="sym-273554"></a>

## FMoverDataCollection::FindOrAddDataByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 353 · function

```
const T & FMoverDataCollection::FindOrAddDataByType()
```

Границы Ctags · строки 353–361

```
355 Если (const T* ExistingData = FindDataByType<T>())
357   Возвращает *ExistingData
360 Возвращает *(static_cast<const T*>(AddDataByType(T::StaticStruct())))
```

<a id="sym-273555"></a>

## FMoverDataCollection::FindOrAddMutableDataByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 365 · function

```
T & FMoverDataCollection::FindOrAddMutableDataByType()
```

Границы Ctags · строки 365–373

```
367 Если (T* ExistingData = FindMutableDataByType<T>())
369   Возвращает *ExistingData
372 Возвращает *(static_cast<T*>(AddDataByType(T::StaticStruct())))
```

<a id="sym-273556"></a>

## FMoverDataCollection::FindOrAddMutableDataByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 377 · function

```
T & FMoverDataCollection::FindOrAddMutableDataByType(bool & bOutAdded)
```

Границы Ctags · строки 377–387

```
379 Если (T* ExistingData = FindMutableDataByType<T>())
381   Записывает в bOutAdded значение false
382   Возвращает *ExistingData
385 Записывает в bOutAdded значение true
386 Возвращает *(static_cast<T*>(AddDataByType(T::StaticStruct())))
```

<a id="sym-273557"></a>

## FMoverDataCollection::AddOrOverwriteData

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 390 · prototype

```
UE_API void FMoverDataCollection::AddOrOverwriteData(const TSharedPtr<FMoverDataStructBase> DataInstance)
```

[Разбор связанной реализации](symbols-0273.md#sym-272057)

Комментарий исходника

```
Adds this data instance to the collection, taking ownership of it. If an existing data struct of the same type is already there, it will be removed first.
```

<a id="sym-273558"></a>

## FMoverDataCollection::AddDataByCopy

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 395 · prototype

```
UE_API void FMoverDataCollection::AddDataByCopy(const FMoverDataStructBase * DataInstanceToCopy)
```

[Разбор связанной реализации](symbols-0273.md#sym-272058)

Комментарий исходника

```
Adds data to the collection by copying over an existing struct or cloning the provided struct if no matching struct exists. 
 This is different than AddOrOverwriteData because the instance isn't touched, avoiding memory allocation & array changing if a matching struct exists.
```

<a id="sym-273559"></a>

## FMoverDataCollection::GetDataArray

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 398 · function

```
const TArray<TSharedPtr<FMoverDataStructBase>> & FMoverDataCollection::GetDataArray() const
```

Границы Ctags · строки 398–401

```
400 Возвращает DataArray
```

<a id="sym-273560"></a>

## FMoverDataCollection::FindDataByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 404 · prototype

```
UE_API FMoverDataStructBase * FMoverDataCollection::FindDataByType(const UScriptStruct * DataStructType) const
```

[Разбор связанной реализации](symbols-0273.md#sym-272059)

Комментарий исходника

```
Find data of a specific type in the collection.
```

<a id="sym-273561"></a>

## FMoverDataCollection::FindOrAddDataByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 407 · prototype

```
UE_API FMoverDataStructBase * FMoverDataCollection::FindOrAddDataByType(const UScriptStruct * DataStructType)
```

[Разбор связанной реализации](symbols-0273.md#sym-272060)

Комментарий исходника

```
Find data of a specific type in the collection. If not found, a new default instance will be added.
```

<a id="sym-273562"></a>

## FMoverDataCollection::RemoveDataByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 410 · prototype

```
UE_API bool FMoverDataCollection::RemoveDataByType(const UScriptStruct * DataStructType)
```

[Разбор связанной реализации](symbols-0273.md#sym-272061)

Комментарий исходника

```
Removes data of a specific type in the collection. Returns true if data was removed.
```

<a id="sym-273563"></a>

## FMoverDataCollection::AddDataByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 413 · prototype

```
UE_API FMoverDataStructBase * FMoverDataCollection::AddDataByType(const UScriptStruct * DataStructType)
```

[Разбор связанной реализации](symbols-0273.md#sym-272056)

<a id="sym-273564"></a>

## FMoverDataCollection::CreateDataByType

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 414 · prototype

```
UE_API TSharedPtr<FMoverDataStructBase> FMoverDataCollection::CreateDataByType(const UScriptStruct * DataStructType)
```

[Разбор связанной реализации](symbols-0273.md#sym-272055)

<a id="sym-273565"></a>

## FMoverDataCollection::NetSerializeDataArray

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 417 · prototype

```
UE_API void FMoverDataCollection::NetSerializeDataArray(FArchive & Ar,UPackageMap * Map,TArray<TSharedPtr<FMoverDataStructBase>> & DataArray)
```

[Разбор связанной реализации](symbols-0273.md#sym-272062)

Комментарий исходника

```
Helper function for serializing array of data
```

<a id="sym-273566"></a>

## FMoverDataPersistence::FMoverDataPersistence

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 446 · function

```
FMoverDataPersistence::FMoverDataPersistence()
```

AST · строки 446–446

```
446 Пустое тело функции.
```

<a id="sym-273567"></a>

## FMoverDataPersistence::FMoverDataPersistence

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 448 · function

```
FMoverDataPersistence::FMoverDataPersistence(UScriptStruct * TypeToPersist,bool bShouldCopyBetweenFrames)
```

AST · строки 448–452

```
450 Записывает в RequiredType значение TypeToPersist
451 Записывает в bCopyFromPriorFrame значение bShouldCopyBetweenFrames
```

<a id="sym-273568"></a>

## UMoverDataCollectionLibrary::K2_AddDataToCollection

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 486 · prototype

```
UE_API void UMoverDataCollectionLibrary::K2_AddDataToCollection(FMoverDataCollection & Collection,const int32 & SourceAsRawBytes)
```

[Разбор связанной реализации](symbols-0273.md#sym-272063)

Комментарий исходника

```
Add a data struct to the collection, overwriting an existing one with the same type
@param SourceAsRawBytes		The data struct instance to add by copy, which must be a FMoverDataStructBase sub-type
```

<a id="sym-273569"></a>

## UMoverDataCollectionLibrary::K2_GetDataFromCollection

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 494 · prototype

```
UE_API void UMoverDataCollectionLibrary::K2_GetDataFromCollection(bool & DidSucceed,const FMoverDataCollection & Collection,int32 & TargetAsRawBytes)
```

[Разбор связанной реализации](symbols-0273.md#sym-272065)

Комментарий исходника

```
Retrieves data from a collection, by writing to a target instance if it contains one of the matching type.  Changes must be written back using AddDataToCollection.
@param DidSucceed			Flag indicating whether data was actually written to target struct instance
@param TargetAsRawBytes		The data struct instance to write to, which must be a FMoverDataStructBase sub-type
```

<a id="sym-273570"></a>

## UMoverDataCollectionLibrary::ClearDataFromCollection

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 500 · prototype

```
UE_API void UMoverDataCollectionLibrary::ClearDataFromCollection(FMoverDataCollection & Collection)
```

[Разбор связанной реализации](symbols-0273.md#sym-272067)

Комментарий исходника

```
Clears all data from a collection
```

<a id="sym-273571"></a>

## UMoverDataCollectionLibrary::DECLARE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 503 · prototype

```
UMoverDataCollectionLibrary::DECLARE_FUNCTION(execK2_AddDataToCollection)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-273572"></a>

## UMoverDataCollectionLibrary::DECLARE_FUNCTION

Plugins/Experimental/Mover/Source/Mover/Public/MoverTypes.h, строка 504 · prototype

```
UMoverDataCollectionLibrary::DECLARE_FUNCTION(execK2_GetDataFromCollection)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-273573"></a>

## FMoverUserDefinedDataStruct::ShouldReconcile

Plugins/Experimental/Mover/Source/Mover/Public/UserDefinedStructSupport.h, строка 33 · prototype

```
bool FMoverUserDefinedDataStruct::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0273.md#sym-272068)

Комментарий исходника

```
Implementation of FMoverDataStructBase
```

<a id="sym-273574"></a>

## FMoverUserDefinedDataStruct::Interpolate

Plugins/Experimental/Mover/Source/Mover/Public/UserDefinedStructSupport.h, строка 34 · prototype

```
void FMoverUserDefinedDataStruct::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float LerpFactor)
```

[Разбор связанной реализации](symbols-0273.md#sym-272069)

<a id="sym-273575"></a>

## FMoverUserDefinedDataStruct::Merge

Plugins/Experimental/Mover/Source/Mover/Public/UserDefinedStructSupport.h, строка 35 · prototype

```
void FMoverUserDefinedDataStruct::Merge(const FMoverDataStructBase & From)
```

[Разбор связанной реализации](symbols-0273.md#sym-272070)

<a id="sym-273576"></a>

## FMoverUserDefinedDataStruct::Clone

Plugins/Experimental/Mover/Source/Mover/Public/UserDefinedStructSupport.h, строка 36 · prototype

```
FMoverDataStructBase * FMoverUserDefinedDataStruct::Clone() const
```

[Разбор связанной реализации](symbols-0273.md#sym-272071)

<a id="sym-273577"></a>

## FMoverUserDefinedDataStruct::NetSerialize

Plugins/Experimental/Mover/Source/Mover/Public/UserDefinedStructSupport.h, строка 37 · prototype

```
bool FMoverUserDefinedDataStruct::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0273.md#sym-272072)

<a id="sym-273578"></a>

## FMoverUserDefinedDataStruct::ToString

Plugins/Experimental/Mover/Source/Mover/Public/UserDefinedStructSupport.h, строка 38 · prototype

```
void FMoverUserDefinedDataStruct::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0273.md#sym-272073)

<a id="sym-273579"></a>

## FMoverUserDefinedDataStruct::GetScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/UserDefinedStructSupport.h, строка 41 · function

```
UScriptStruct * FMoverUserDefinedDataStruct::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает StaticStruct()
```

<a id="sym-273580"></a>

## FMoverUserDefinedDataStruct::GetDataScriptStruct

Plugins/Experimental/Mover/Source/Mover/Public/UserDefinedStructSupport.h, строка 43 · prototype

```
const UScriptStruct * FMoverUserDefinedDataStruct::GetDataScriptStruct() const
```

[Разбор связанной реализации](symbols-0273.md#sym-272074)

Комментарий исходника

```
This returns the User-Defined Struct type
```

<a id="sym-273581"></a>

## FMoverUserDefinedDataStruct::NetSerializeUserDefinedStruct

Plugins/Experimental/Mover/Source/Mover/Public/UserDefinedStructSupport.h, строка 45 · prototype

```
bool FMoverUserDefinedDataStruct::NetSerializeUserDefinedStruct(FInstancedStruct & UDSStructInstance,FArchive & Ar,UPackageMap * Map)
```

[Разбор связанной реализации](symbols-0273.md#sym-272075)

<a id="sym-273582"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/Mover/Source/MoverCVDData/Private/MoverCVDDataWrappers.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMoverCVDData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-273583"></a>

## FMoverCVDSimDataWrapper::Serialize

Plugins/Experimental/Mover/Source/MoverCVDData/Private/MoverCVDDataWrappers.cpp, строка 12 · function

```
bool FMoverCVDSimDataWrapper::Serialize(FArchive & Ar)
```

AST · строки 12–53

```
14 Операция — Ar << bHasValidData
16 Если (!bHasValidData)
18   Возвращает !Ar.IsError()
21 Операция — Ar << SolverID
22 Операция — Ar << ParticleID
23 Операция — Ar << SyncStateBytes
24 Операция — Ar << SyncStateDataCollectionBytes
25 Операция — Ar << InputCmdBytes
26 Операция — Ar << InputMoverDataCollectionBytes
30 Объявляет — int32 NumSections = LocalSimDataSections.Num();
31 Операция — Ar << NumSections
32 Если (Ar.IsLoading())
37   Объявляет — constexpr int32 MaxExpectedSections = 256;
38   Если (NumSections < 0 || NumSections > MaxExpectedSections)
40     Вызывает UE_LOGF(LogMoverCVDData, Warning, "FMoverCVDSimDataWrapper::Serialize - Invalid NumSections (%d), expected 0..%d. Data may be corrupt.", NumSections, MaxExpectedSections)
41     Вызывает Ar.SetError()
42     Возвращает false
44   Вызывает LocalSimDataSections.SetNum(NumSections)
46 Перебор — for (TPair<FName, TArray<uint8>>& Section : LocalSimDataSections)
48   Операция — Ar << Section.Key
49   Операция — Ar << Section.Value
52 Возвращает !Ar.IsError()
```

<a id="sym-273584"></a>

## FMoverCVDSimDataWrapper::Serialize

Plugins/Experimental/Mover/Source/MoverCVDData/Public/MoverCVDDataWrappers.h, строка 33 · prototype

```
bool FMoverCVDSimDataWrapper::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0274.md#sym-273583)

<a id="sym-273585"></a>

## FMoverCVDEditorModule::StartupModule

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDEditor.cpp, строка 10 · function

```
void FMoverCVDEditorModule::StartupModule()
```

AST · строки 10–15

```
12 Объявляет — TSharedRef<FMoverCVDExtension> NewExtension = MakeShared<FMoverCVDExtension>();
13 Вызывает FChaosVDExtensionsManager::Get().RegisterExtension(NewExtension)
14 Вызывает AvailableExtensions.Add(NewExtension)
```

<a id="sym-273586"></a>

## FMoverCVDEditorModule::ShutdownModule

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDEditor.cpp, строка 17 · function

```
void FMoverCVDEditorModule::ShutdownModule()
```

AST · строки 17–28

```
19 Перебор — for (const TWeakPtr<FChaosVDExtension>& Extension : AvailableExtensions)
21   Если (const TSharedPtr<FChaosVDExtension>& ExtensionPtr = Extension.Pin())
23     Вызывает FChaosVDExtensionsManager::Get().UnRegisterExtension(ExtensionPtr.ToSharedRef())
27 Вызывает AvailableExtensions.Reset()
```

<a id="sym-273587"></a>

## FMoverCVDExtension::FMoverCVDExtension

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDExtension.cpp, строка 17 · function

```
FMoverCVDExtension::FMoverCVDExtension()
```

AST · строки 17–24

```
17 Инициализирует — : FChaosVDExtension()
19 Вызывает DataComponentsClasses.Add(UMoverCVDSimDataComponent::StaticClass())
21 Записывает в ExtensionName значение NMoverCVDExtension::ExtensionName
23 Вызывает FMoverCVDStyle::Initialize()
```

<a id="sym-273588"></a>

## FMoverCVDExtension::~FMoverCVDExtension

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDExtension.cpp, строка 26 · function

```
FMoverCVDExtension::~FMoverCVDExtension()
```

AST · строки 26–31

```
28 Вызывает DataComponentsClasses.Reset()
30 Вызывает FMoverCVDStyle::Shutdown()
```

<a id="sym-273589"></a>

## FMoverCVDExtension::RegisterDataProcessorsInstancesForProvider

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDExtension.cpp, строка 33 · function

```
void FMoverCVDExtension::RegisterDataProcessorsInstancesForProvider(const TSharedRef<FChaosVDTraceProvider> & InTraceProvider)
```

AST · строки 33–40

```
35 Вызывает FChaosVDExtension::RegisterDataProcessorsInstancesForProvider(InTraceProvider)
37 Объявляет — TSharedPtr<FMoverCVDSimDataProcessor> SimDataProcessor = MakeShared<FMoverCVDSimDataProcessor>();
38 Вызывает SimDataProcessor->SetTraceProvider(InTraceProvider)
39 Вызывает InTraceProvider->RegisterDataProcessor(SimDataProcessor)
```

<a id="sym-273590"></a>

## FMoverCVDExtension::GetSolverDataComponentsClasses

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDExtension.cpp, строка 42 · function

```
TConstArrayView<TSubclassOf<UActorComponent>> FMoverCVDExtension::GetSolverDataComponentsClasses()
```

AST · строки 42–45

```
44 Возвращает DataComponentsClasses
```

<a id="sym-273591"></a>

## FMoverCVDExtension::RegisterCustomTabSpawners

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDExtension.cpp, строка 47 · function

```
void FMoverCVDExtension::RegisterCustomTabSpawners(const TSharedRef<SChaosVDMainTab> & InParentTabWidget)
```

AST · строки 47–50

```
49 Вызывает InParentTabWidget->RegisterTabSpawner<FMoverCVDTab>(NMoverCVDExtension::MoverTabName)
```

<a id="sym-273592"></a>

## FMoverCVDExtension::FMoverCVDExtension

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDExtension.h, строка 18 · prototype

```
FMoverCVDExtension::FMoverCVDExtension()
```

[Разбор связанной реализации](symbols-0274.md#sym-273587)

<a id="sym-273593"></a>

## FMoverCVDExtension::RegisterDataProcessorsInstancesForProvider

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDExtension.h, строка 21 · prototype

```
void FMoverCVDExtension::RegisterDataProcessorsInstancesForProvider(const TSharedRef<FChaosVDTraceProvider> & InTraceProvider)
```

[Разбор связанной реализации](symbols-0274.md#sym-273589)

<a id="sym-273594"></a>

## FMoverCVDExtension::GetSolverDataComponentsClasses

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDExtension.h, строка 22 · prototype

```
TConstArrayView<TSubclassOf<UActorComponent>> FMoverCVDExtension::GetSolverDataComponentsClasses()
```

[Разбор связанной реализации](symbols-0274.md#sym-273590)

<a id="sym-273595"></a>

## FMoverCVDExtension::RegisterCustomTabSpawners

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDExtension.h, строка 25 · prototype

```
void FMoverCVDExtension::RegisterCustomTabSpawners(const TSharedRef<SChaosVDMainTab> & InParentTabWidget)
```

[Разбор связанной реализации](symbols-0274.md#sym-273591)

Комментарий исходника

```
Registers all available Tab Spawner instances in this extension, if any
```

<a id="sym-273596"></a>

## UMoverCVDSimDataComponent::UpdateFromSolverFrameData

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataComponent.cpp, строка 15 · function

```
void UMoverCVDSimDataComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

AST · строки 15–31

```
17 Вызывает Super::UpdateFromSolverFrameData(InSolverFrameData)
19 Если (TSharedPtr<FMoverCVDSimDataContainer> SimDataContainer = InSolverFrameData.GetCustomData().GetData<FMoverCVDSimDataContainer>())
21   Если (const TArray<TSharedPtr<FMoverCVDSimDataWrapper>>* RecordedData = SimDataContainer->SimDataBySolverID.Find(SolverID))
24     Вызывает FrameSimDataArray.Reset(RecordedData->Num())
25     Записывает в FrameSimDataArray значение *RecordedData
28     Вызывает DeserializedStates.Empty()
```

<a id="sym-273597"></a>

## UMoverCVDSimDataComponent::ClearData

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataComponent.cpp, строка 33 · function

```
void UMoverCVDSimDataComponent::ClearData()
```

Передаёт управление FrameSimDataArray.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает FrameSimDataArray.Reset()
```

<a id="sym-273598"></a>

## UMoverCVDSimDataComponent::FindAndUnwrapSimDataForParticle

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataComponent.cpp, строка 38 · function

```
bool UMoverCVDSimDataComponent::FindAndUnwrapSimDataForParticle(uint32 ParticleID,TSharedPtr<FMoverCVDSimDataWrapper> & OutSimDataWrapper,TSharedPtr<FMoverSyncState> & OutSyncState,TSharedPtr<FMoverInputCmdContext> & OutInputCmd,TArray<TPair<FName,TSharedPtr<FMoverDataCollection>>> & OutLocalSimDataSections)
```

AST · строки 38–75

```
41 Объявляет — TSharedPtr<FMoverCVDSimDataWrapper>* FoundSimData = FrameSimDataArray.FindByPredicate ( [&](const TSharedPtr<FMoverCVDSimDataWrapper>& SimData) { return (SimData->HasValidData() && (SimData->ParticleID == ParticleID)); } );
49 Если (!FoundSimData || !*FoundSimData)
51   Возвращает false
55 Объявляет — FMoverCVDSimDataWrapper* SimDataPtr = (*FoundSimData).Get();
56 Записывает в OutSimDataWrapper значение *FoundSimData
59 Объявляет — TSharedPtr<FDeserializedMoverStates> DeserializedMoverStates = DeserializedStates.FindOrAdd(SimDataPtr);
60 Если (!DeserializedMoverStates)
62   Записывает в DeserializedMoverStates значение MakeShared<FDeserializedMoverStates>()
65   Вызывает UE::MoverUtils::FMoverCVDRuntimeTrace::UnwrapSimData(*SimDataPtr, DeserializedMoverStates->InputCommand, DeserializedMoverStates->SyncState, DeserializedMoverStates->LocalSimDataSections)
67 Если (DeserializedMoverStates)
69   Записывает в OutSyncState значение DeserializedMoverStates->SyncState
70   Записывает в OutInputCmd значение DeserializedMoverStates->InputCommand
71   Записывает в OutLocalSimDataSections значение DeserializedMoverStates->LocalSimDataSections
74 Возвращает true
```

<a id="sym-273599"></a>

## UMoverCVDSimDataComponent::FindAndUnwrapSimDataForParticle::__anonf43c361e0102

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataComponent.cpp, строка 44 · function

```
UMoverCVDSimDataComponent::FindAndUnwrapSimDataForParticle::__anonf43c361e0102(const TSharedPtr<FMoverCVDSimDataWrapper>& SimData)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [&]
45 Возвращает (SimData->HasValidData() && (SimData->ParticleID == ParticleID))
```

<a id="sym-273600"></a>

## UMoverCVDSimDataComponent::UpdateFromSolverFrameData

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataComponent.h, строка 31 · prototype

```
void UMoverCVDSimDataComponent::UpdateFromSolverFrameData(const FChaosVDSolverFrameData & InSolverFrameData)
```

[Разбор связанной реализации](symbols-0274.md#sym-273596)

Комментарий исходника

```
That we chose to implement this function and not UpdateFromNewGameFrameData or UpdateFromNewSolverStageData is tied
to the implementation of FMoverCVDSimDataProcessor, which currently add ths information to FChaosVDTraceProvider::GetCurrentSolverFrame()
Eventually we will record information at different stages of a solver frame and will be using UpdateFromNewSolverStageData instead,
to show the state of the sync state at the beginning of the frame, then at the end
```

<a id="sym-273601"></a>

## UMoverCVDSimDataComponent::ClearData

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataComponent.h, строка 33 · prototype

```
void UMoverCVDSimDataComponent::ClearData()
```

[Разбор связанной реализации](symbols-0274.md#sym-273597)

<a id="sym-273602"></a>

## UMoverCVDSimDataComponent::GetFrameSimDataArray

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataComponent.h, строка 35 · function

```
TConstArrayView<TSharedPtr<FMoverCVDSimDataWrapper>> UMoverCVDSimDataComponent::GetFrameSimDataArray() const
```

AST · строки 35–38

```
37 Возвращает FrameSimDataArray
```

<a id="sym-273603"></a>

## UMoverCVDSimDataComponent::FindAndUnwrapSimDataForParticle

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataComponent.h, строка 40 · prototype

```
bool UMoverCVDSimDataComponent::FindAndUnwrapSimDataForParticle(uint32 ParticleID,TSharedPtr<FMoverCVDSimDataWrapper> & OutSimDataWrapper,TSharedPtr<FMoverSyncState> & OutSyncState,TSharedPtr<FMoverInputCmdContext> & OutInputCmd,TArray<TPair<FName,TSharedPtr<FMoverDataCollection>>> & OutLocalSimDataSections)
```

[Разбор связанной реализации](symbols-0274.md#sym-273598)

<a id="sym-273604"></a>

## FMoverCVDSimDataProcessor::FMoverCVDSimDataProcessor

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataProcessor.cpp, строка 7 · function

```
FMoverCVDSimDataProcessor::FMoverCVDSimDataProcessor()
```

AST · строки 7–11

```
7 Инициализирует — : FChaosVDDataProcessorBase(FMoverCVDSimDataWrapper::WrapperTypeName)
10 Записывает в bBackwardsCompatible значение false
```

<a id="sym-273605"></a>

## FMoverCVDSimDataProcessor::ProcessRawData

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataProcessor.cpp, строка 13 · function

```
bool FMoverCVDSimDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

AST · строки 13–38

```
15 Вызывает FChaosVDDataProcessorBase::ProcessRawData(InData)
17 Объявляет — const TSharedPtr<FChaosVDTraceProvider> ProviderSharedPtr = TraceProvider.Pin();
18 Если (!ensure(ProviderSharedPtr.IsValid()))
20   Возвращает false
23 Объявляет — const TSharedPtr<FMoverCVDSimDataWrapper> SimData = MakeShared<FMoverCVDSimDataWrapper>();
24 Объявляет — const bool bSuccess = Chaos::VisualDebugger::ReadDataFromBuffer(InData, *SimData, ProviderSharedPtr.ToSharedRef());
26 Если (bSuccess)
28   Если (FChaosVDSolverFrameData* CurrentSolverFrameData = ProviderSharedPtr->GetCurrentSolverFrame(SimData->SolverID))
30     Если (TSharedPtr<FMoverCVDSimDataContainer> SimDataContainer = CurrentSolverFrameData->GetCustomData().GetOrAddDefaultData<FMoverCVDSimDataContainer>())
32       Вызывает SimDataContainer->SimDataBySolverID.FindOrAdd(SimData->SolverID).Add(SimData)
37 Возвращает bSuccess
```

<a id="sym-273606"></a>

## FMoverCVDSimDataProcessor::FMoverCVDSimDataProcessor

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataProcessor.h, строка 13 · prototype

```
FMoverCVDSimDataProcessor::FMoverCVDSimDataProcessor()
```

[Разбор связанной реализации](symbols-0274.md#sym-273604)

<a id="sym-273607"></a>

## FMoverCVDSimDataProcessor::ProcessRawData

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataProcessor.h, строка 15 · prototype

```
bool FMoverCVDSimDataProcessor::ProcessRawData(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0274.md#sym-273605)

<a id="sym-273608"></a>

## UMoverCVDSimDataSettings::SetDataVisualizationFlags

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataSettings.cpp, строка 10 · function

```
void UMoverCVDSimDataSettings::SetDataVisualizationFlags(EMoverCVDSimDataVisualizationFlags NewFlags)
```

AST · строки 10–17

```
12 Если (UMoverCVDSimDataSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UMoverCVDSimDataSettings>())
14   Записывает в Settings->DebugDrawFlags значение static_cast<uint32>(NewFlags)
15   Вызывает Settings->BroadcastSettingsChanged()
```

<a id="sym-273609"></a>

## UMoverCVDSimDataSettings::GetDataVisualizationFlags

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataSettings.cpp, строка 19 · function

```
EMoverCVDSimDataVisualizationFlags UMoverCVDSimDataSettings::GetDataVisualizationFlags()
```

AST · строки 19–27

```
21 Если (UMoverCVDSimDataSettings* Settings = FChaosVDSettingsManager::Get().GetSettingsObject<UMoverCVDSimDataSettings>())
23   Возвращает static_cast<EMoverCVDSimDataVisualizationFlags>(Settings->DebugDrawFlags)
26 Возвращает EMoverCVDSimDataVisualizationFlags::None
```

<a id="sym-273610"></a>

## UMoverCVDSimDataSettings::CanVisualizationFlagBeChangedByUI

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataSettings.cpp, строка 29 · function

```
bool UMoverCVDSimDataSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

Возвращает результат Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI с аргументами Flag, DebugDrawFlags, EMoverCVDSimDataVisualizationFlags::EnableDraw. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Chaos::VisualDebugger::Utils::ShouldVisFlagBeEnabledInUI(Flag, DebugDrawFlags, EMoverCVDSimDataVisualizationFlags::EnableDraw)
```

<a id="sym-273611"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataSettings.h, строка 15 · prototype

```
ENUM_CLASS_FLAGS(EMoverCVDSimDataVisualizationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-273612"></a>

## UMoverCVDSimDataSettings::SetDataVisualizationFlags

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataSettings.h, строка 36 · prototype

```
void UMoverCVDSimDataSettings::SetDataVisualizationFlags(EMoverCVDSimDataVisualizationFlags NewFlags)
```

[Разбор связанной реализации](symbols-0274.md#sym-273608)

<a id="sym-273613"></a>

## UMoverCVDSimDataSettings::GetDataVisualizationFlags

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataSettings.h, строка 37 · prototype

```
EMoverCVDSimDataVisualizationFlags UMoverCVDSimDataSettings::GetDataVisualizationFlags()
```

[Разбор связанной реализации](symbols-0274.md#sym-273609)

<a id="sym-273614"></a>

## UMoverCVDSimDataSettings::CanVisualizationFlagBeChangedByUI

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDSimDataSettings.h, строка 39 · prototype

```
bool UMoverCVDSimDataSettings::CanVisualizationFlagBeChangedByUI(uint32 Flag)
```

[Разбор связанной реализации](symbols-0274.md#sym-273610)

<a id="sym-273615"></a>

## FMoverCVDStyle::Initialize

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.cpp, строка 15 · function

```
void FMoverCVDStyle::Initialize()
```

AST · строки 15–22

```
17 Если (!StyleInstance.IsValid())
19   Записывает в StyleInstance значение Create()
20   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-273616"></a>

## FMoverCVDStyle::Shutdown

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.cpp, строка 24 · function

```
void FMoverCVDStyle::Shutdown()
```

AST · строки 24–29

```
26 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
27 Вызывает ensure(StyleInstance.IsUnique())
28 Вызывает StyleInstance.Reset()
```

<a id="sym-273617"></a>

## FMoverCVDStyle::GetStyleSetName

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.cpp, строка 31 · function

```
FName FMoverCVDStyle::GetStyleSetName()
```

AST · строки 31–35

```
33 Объявляет — static FName StyleSetName(TEXT("MoverCVDStyle"));
34 Возвращает StyleSetName
```

<a id="sym-273618"></a>

## FMoverCVDStyle::Create

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.cpp, строка 39 · function

```
TSharedRef<FSlateStyleSet> FMoverCVDStyle::Create()
```

AST · строки 39–47

```
41 Объявляет — TSharedRef< FSlateStyleSet > Style = MakeShareable(new FSlateStyleSet("MoverCVDStyle"));
42 Вызывает Style->SetContentRoot(IPluginManager::Get().FindPlugin("Mover")->GetBaseDir() / TEXT("Resources"))
44 Вызывает Style->Set("TabIconMoverInfoPanel", new IMAGE_BRUSH_SVG(TEXT("MoverInfo"), Icon16x16))
46 Возвращает Style
```

<a id="sym-273619"></a>

## FMoverCVDStyle::ReloadTextures

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.cpp, строка 49 · function

```
void FMoverCVDStyle::ReloadTextures()
```

AST · строки 49–55

```
51 Если (FSlateApplication::IsInitialized())
53   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-273620"></a>

## FMoverCVDStyle::Get

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.cpp, строка 57 · function

```
const ISlateStyle & FMoverCVDStyle::Get()
```

Границы Ctags · строки 57–60

```
59 Возвращает *StyleInstance
```

<a id="sym-273621"></a>

## FMoverCVDStyle::Initialize

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.h, строка 15 · prototype

```
void FMoverCVDStyle::Initialize()
```

[Разбор связанной реализации](symbols-0274.md#sym-273615)

<a id="sym-273622"></a>

## FMoverCVDStyle::Shutdown

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.h, строка 17 · prototype

```
void FMoverCVDStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0274.md#sym-273616)

<a id="sym-273623"></a>

## FMoverCVDStyle::ReloadTextures

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.h, строка 19 · prototype

```
void FMoverCVDStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0274.md#sym-273619)

<a id="sym-273624"></a>

## FMoverCVDStyle::Get

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.h, строка 21 · prototype

```
const ISlateStyle & FMoverCVDStyle::Get()
```

[Разбор связанной реализации](symbols-0274.md#sym-273620)

<a id="sym-273625"></a>

## FMoverCVDStyle::GetStyleSetName

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.h, строка 23 · prototype

```
FName FMoverCVDStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0274.md#sym-273617)

<a id="sym-273626"></a>

## FMoverCVDStyle::Create

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDStyle.h, строка 27 · prototype

```
TSharedRef<FSlateStyleSet> FMoverCVDStyle::Create()
```

[Разбор связанной реализации](symbols-0274.md#sym-273618)

<a id="sym-273627"></a>

## FMoverCVDTab::FMoverCVDTab

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.cpp, строка 20 · function

```
FMoverCVDTab::FMoverCVDTab(const FName & InTabID,TSharedPtr<FTabManager> InTabManager,TWeakPtr<SChaosVDMainTab> InOwningTabWidget)
```

AST · строки 20–31

```
21 Инициализирует — : FChaosVDObjectDetailsTab(InTabID, InTabManager, InOwningTabWidget)
24 Если (TSharedPtr<SChaosVDMainTab> OwningTabWidgetSharedPtr = OwningTabWidget.Pin())
26   Если (TSharedPtr<FChaosVDScene> Scene = OwningTabWidgetSharedPtr->GetScene())
28     Записывает в SceneWeakPtr значение Scene
```

<a id="sym-273628"></a>

## FMoverCVDTab::~FMoverCVDTab

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.cpp, строка 33 · function

```
FMoverCVDTab::~FMoverCVDTab()
```

AST · строки 33–39

```
35 Если (TSharedPtr<FChaosVDScene> Scene = SceneWeakPtr.Pin())
37   Вызывает Scene->OnSceneUpdated().RemoveAll(this)
```

<a id="sym-273629"></a>

## FMoverCVDTab::HandleTabSpawnRequest

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.cpp, строка 41 · function

```
TSharedRef<SDockTab> FMoverCVDTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

AST · строки 41–57

```
44 Если (TSharedPtr<FChaosVDScene> Scene = SceneWeakPtr.Pin())
46   Вызывает Scene->OnSceneUpdated().AddSP(this, &FMoverCVDTab::HandleSceneUpdated)
49 Объявляет — TSharedRef<SDockTab> Tab = FChaosVDObjectDetailsTab::HandleTabSpawnRequest(Args);
52 Вызывает Tab->SetLabel(Args.GetTabId().ToText())
54 Вызывает Tab->SetTabIcon(FMoverCVDStyle::Get().GetBrush("TabIconMoverInfoPanel"))
56 Возвращает Tab
```

<a id="sym-273630"></a>

## FMoverCVDTab::HandleSolverDataSelectionChange

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.cpp, строка 59 · function

```
void FMoverCVDTab::HandleSolverDataSelectionChange(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & SelectionHandle)
```

AST · строки 59–64

```
63 Завершает вызов без значения
```

<a id="sym-273631"></a>

## FMoverCVDTab::RetrieveAllSolversMoverDataComponents

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.cpp, строка 66 · function

```
void FMoverCVDTab::RetrieveAllSolversMoverDataComponents()
```

AST · строки 66–89

```
68 Вызывает SolverToSimDataComponentMap.Empty()
70 Объявляет — const TSharedPtr<FChaosVDScene> Scene = SceneWeakPtr.Pin();
71 Если (Scene)
73   Объявляет — const FChaosVDSolverInfoByIDMap& SolverInfoByIDMap = Scene->GetSolverInfoActorsMap();
74   Перебор — for (const auto& It : SolverInfoByIDMap)
76     Объявляет — int32 SolverID = It.Key;
79     Объявляет — const AActor* SolverInfoActor = reinterpret_cast<const AActor*>(It.Value);
80     Если (SolverInfoActor)
82       Если (UMoverCVDSimDataComponent* SolverSimDataComponent = SolverInfoActor->FindComponentByClass<UMoverCVDSimDataComponent>())
84         Вызывает SolverToSimDataComponentMap.Add(SolverID, SolverSimDataComponent)
```

<a id="sym-273632"></a>

## FMoverCVDTab::FindMoverDataComponentForSolver

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.cpp, строка 91 · function

```
TWeakObjectPtr<UMoverCVDSimDataComponent> * FMoverCVDTab::FindMoverDataComponentForSolver(int32 SolverID)
```

AST · строки 91–104

```
93 Объявляет — TWeakObjectPtr<UMoverCVDSimDataComponent>* FoundSimDataComponent = SolverToSimDataComponentMap.Find(SolverID);
94 Если (!FoundSimDataComponent || FoundSimDataComponent->IsStale())
97   Вызывает RetrieveAllSolversMoverDataComponents()
100   Записывает в FoundSimDataComponent значение SolverToSimDataComponentMap.Find(SolverID)
103 Возвращает FoundSimDataComponent
```

<a id="sym-273633"></a>

## FMoverCVDTab::DisplaySingleParticleInfo

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.cpp, строка 106 · function

```
void FMoverCVDTab::DisplaySingleParticleInfo(int32 SelectedSolverID,int32 SelectedParticleID)
```

AST · строки 106–190

```
110 Объявляет — bool IsParticleBeingSelected = (SelectedParticleID != INDEX_NONE && SelectedSolverID != INDEX_NONE);
111 Объявляет — bool WasDataFoundForParticle = false;
112 Если (IsParticleBeingSelected)
115   Объявляет — TWeakObjectPtr<UMoverCVDSimDataComponent>* FoundSimDataComponent = FindMoverDataComponentForSolver(SelectedSolverID);
116   Если (FoundSimDataComponent)
119     Объявляет — TStrongObjectPtr<UMoverCVDSimDataComponent> SimDataComponentSharedPtr = FoundSimDataComponent->Pin();
120     Объявляет — UMoverCVDSimDataComponent* SimDataComponent = SimDataComponentSharedPtr.Get();
121     Если (IsValid(SimDataComponent))
123       Если (SimDataComponent->FindAndUnwrapSimDataForParticle(SelectedParticleID, MoverSimDataWrapper, MoverSyncState, MoverInputCmd, MoverLocalSimDataSections))
125         Если (MoverSimDataWrapper && MoverInputCmd && MoverSyncState)
127           Если (DetailsPanelView)
129             Вызывает MultiViewWrapper.Clear()
131             Объявляет — static const FName InputCommandCategory("InputCommand");
132             Объявляет — static const FName SyncStateCategory("SyncState");
135             Вызывает MultiViewWrapper.AddData(MoverSimDataWrapper.Get())
138             Перебор — for (const TSharedPtr<FMoverDataStructBase>& InputDataStructSharedPtr : MoverInputCmd->InputCollection.GetDataArray())
140               Если (FMoverDataStructBase* MoverDataStructBase = InputDataStructSharedPtr.Get())
142                 Вызывает MultiViewWrapper.AddData(MakeShared<FStructOnScope>(MoverDataStructBase->GetScriptStruct(), reinterpret_cast<uint8*>(MoverDataStructBase)), InputCommandCategory)
146             Вызывает MultiViewWrapper.AddData(MoverSyncState.Get(), SyncStateCategory)
148             Перебор — for (const TSharedPtr<FMoverDataStructBase>& SyncStateDataStructSharedPtr : MoverSyncState->SyncStateCollection.GetDataArray())
150               Если (FMoverDataStructBase* MoverDataStructBase = SyncStateDataStructSharedPtr.Get())
152                 Вызывает MultiViewWrapper.AddData(MakeShared<FStructOnScope>(MoverDataStructBase->GetScriptStruct(), reinterpret_cast<uint8*>(MoverDataStructBase)), SyncStateCategory)
157             Перебор — for (const TPair<FName, TSharedPtr<FMoverDataCollection>>& Section : MoverLocalSimDataSections)
159               Если (Section.Value)
161                 Перебор — for (const TSharedPtr<FMoverDataStructBase>& LocalSimDataStructSharedPtr : Section.Value->GetDataArray())
163                   Если (FMoverDataStructBase* MoverDataStructBase = LocalSimDataStructSharedPtr.Get())
165                     Вызывает MultiViewWrapper.AddData(MakeShared<FStructOnScope>(MoverDataStructBase->GetScriptStruct(), reinterpret_cast<uint8*>(MoverDataStructBase)), Section.Key)
171             Записывает в WasDataFoundForParticle значение true
173             Вызывает SetStructToInspect(&MultiViewWrapper)
178         Записывает в CurrentlyDisplayedSolverID значение SelectedSolverID
179         Записывает в CurrentlyDisplayedParticleID значение SelectedParticleID
185 Если (!WasDataFoundForParticle)
187   Записывает в CurrentlyDisplayedSolverID значение INDEX_NONE
188   Записывает в CurrentlyDisplayedParticleID значение INDEX_NONE
```

<a id="sym-273634"></a>

## FMoverCVDTab::DisplayMoverInfoForSelectedElements

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.cpp, строка 192 · function

```
void FMoverCVDTab::DisplayMoverInfoForSelectedElements(const TArray<FTypedElementHandle> & SelectedElementHandles)
```

AST · строки 192–220

```
194 Если (DetailsPanelView)
196   Вызывает DetailsPanelView->SetSelectedStruct(nullptr)
198   Объявляет — bool ShouldClearSimDataDetailsPanel = true;
199   Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
200   Цикл — for (int32 SelectionIndex = 0; SelectionIndex < SelectedElementHandles.Num(); ++SelectionIndex)
202     Если (const FChaosVDSceneParticle* Particle = GetStructDataFromTypedElementHandle<FChaosVDSceneParticle>(SelectedElementHandles[SelectionIndex]))
204       Объявляет — int32 SelectedParticleID = Particle->GetParticleData()->ParticleIndex;
205       Объявляет — int32 SelectedSolverID = Particle->GetParticleData()->SolverID;
206       Записывает в ShouldClearSimDataDetailsPanel значение false
207       Вызывает DisplaySingleParticleInfo(SelectedSolverID, SelectedParticleID)
210       Выходит из ближайшего цикла или switch — break;
215   Если (ShouldClearSimDataDetailsPanel)
217     Вызывает DetailsPanelView->SetSelectedStruct(nullptr)
```

<a id="sym-273635"></a>

## FMoverCVDTab::HandleSceneUpdated

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.cpp, строка 222 · function

```
void FMoverCVDTab::HandleSceneUpdated()
```

AST · строки 222–242

```
225 Объявляет — bool IsParticleSelected = (CurrentlyDisplayedSolverID != INDEX_NONE && CurrentlyDisplayedParticleID != INDEX_NONE);
227 Если (!IsParticleSelected)
229   Завершает вызов без значения
232 Объявляет — const TSharedPtr<FChaosVDScene> Scene = SceneWeakPtr.Pin();
233 Если (!Scene)
235   Завершает вызов без значения
238 Объявляет — bool ShouldClearSimDataDetailsPanel = true;
239 Объявляет — using namespace Chaos::VD::TypedElementDataUtil;
240 Объявляет — TArray<FTypedElementHandle> SelectedParticlesHandles = Scene->GetSelectedElementHandles();
241 Вызывает DisplayMoverInfoForSelectedElements(SelectedParticlesHandles)
```

<a id="sym-273636"></a>

## FMoverCVDTab::HandlePostSelectionChange

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.cpp, строка 244 · function

```
void FMoverCVDTab::HandlePostSelectionChange(const UTypedElementSelectionSet * ChangedSelectionSet)
```

AST · строки 244–250

```
247 Объявляет — TArray<FTypedElementHandle> SelectedParticlesHandles;
248 Вызывает ChangedSelectionSet->GetSelectedElementHandles(SelectedParticlesHandles, UChaosVDSelectionInterface::StaticClass())
249 Вызывает DisplayMoverInfoForSelectedElements(SelectedParticlesHandles)
```

<a id="sym-273637"></a>

## FMoverCVDTab::FMoverCVDTab

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.h, строка 26 · prototype

```
FMoverCVDTab::FMoverCVDTab(const FName & InTabID,TSharedPtr<FTabManager> InTabManager,TWeakPtr<SChaosVDMainTab> InOwningTabWidget)
```

[Разбор связанной реализации](symbols-0274.md#sym-273627)

<a id="sym-273638"></a>

## FMoverCVDTab::~FMoverCVDTab

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.h, строка 27 · prototype

```
FMoverCVDTab::~FMoverCVDTab()
```

[Разбор связанной реализации](symbols-0274.md#sym-273628)

<a id="sym-273639"></a>

## FMoverCVDTab::HandleTabSpawnRequest

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.h, строка 30 · prototype

```
TSharedRef<SDockTab> FMoverCVDTab::HandleTabSpawnRequest(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0274.md#sym-273629)

Комментарий исходника

```
Implementation of FChaosVDObjectDetailsTab
```

<a id="sym-273640"></a>

## FMoverCVDTab::HandlePostSelectionChange

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.h, строка 31 · prototype

```
void FMoverCVDTab::HandlePostSelectionChange(const UTypedElementSelectionSet * ChangedSelectionSet)
```

[Разбор связанной реализации](symbols-0274.md#sym-273636)

<a id="sym-273641"></a>

## FMoverCVDTab::HandleSolverDataSelectionChange

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.h, строка 33 · prototype

```
void FMoverCVDTab::HandleSolverDataSelectionChange(const TSharedPtr<FChaosVDSolverDataSelectionHandle> & SelectionHandle)
```

[Разбор связанной реализации](symbols-0274.md#sym-273630)

<a id="sym-273642"></a>

## FMoverCVDTab::HandleSceneUpdated

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.h, строка 36 · prototype

```
void FMoverCVDTab::HandleSceneUpdated()
```

[Разбор связанной реализации](symbols-0274.md#sym-273635)

Комментарий исходника

```
Scene callbacks
```

<a id="sym-273643"></a>

## FMoverCVDTab::DisplaySingleParticleInfo

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.h, строка 39 · prototype

```
void FMoverCVDTab::DisplaySingleParticleInfo(int32 SelectedSolverID,int32 SelectedParticleID)
```

[Разбор связанной реализации](symbols-0274.md#sym-273633)

<a id="sym-273644"></a>

## FMoverCVDTab::DisplayMoverInfoForSelectedElements

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.h, строка 40 · prototype

```
void FMoverCVDTab::DisplayMoverInfoForSelectedElements(const TArray<FTypedElementHandle> & SelectedElementHandles)
```

[Разбор связанной реализации](symbols-0274.md#sym-273634)

<a id="sym-273645"></a>

## FMoverCVDTab::RetrieveAllSolversMoverDataComponents

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.h, строка 43 · prototype

```
void FMoverCVDTab::RetrieveAllSolversMoverDataComponents()
```

[Разбор связанной реализации](symbols-0274.md#sym-273631)

Комментарий исходника

```
This function retrieves and caches all the mover data components for all solvers, populating SolverToSimDataComponentMap
```

<a id="sym-273646"></a>

## FMoverCVDTab::FindMoverDataComponentForSolver

Plugins/Experimental/Mover/Source/MoverCVDEditor/Private/MoverCVDTab.h, строка 45 · prototype

```
TWeakObjectPtr<UMoverCVDSimDataComponent> * FMoverCVDTab::FindMoverDataComponentForSolver(int32 SolverID)
```

[Разбор связанной реализации](symbols-0274.md#sym-273632)

<a id="sym-273647"></a>

## FMoverCVDEditorModule::StartupModule

Plugins/Experimental/Mover/Source/MoverCVDEditor/Public/MoverCVDEditor.h, строка 21 · prototype

```
void FMoverCVDEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273585)

<a id="sym-273648"></a>

## FMoverCVDEditorModule::ShutdownModule

Plugins/Experimental/Mover/Source/MoverCVDEditor/Public/MoverCVDEditor.h, строка 22 · prototype

```
void FMoverCVDEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273586)

<a id="sym-273649"></a>

## UK2Node_PlayMontageOnMoverActor::UK2Node_PlayMontageOnMoverActor

Plugins/Experimental/Mover/Source/MoverEditor/Private/K2Node_PlayMontageOnMoverActor.cpp, строка 13 · function

```
UK2Node_PlayMontageOnMoverActor::UK2Node_PlayMontageOnMoverActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в ProxyFactoryFunctionName значение GET_FUNCTION_NAME_CHECKED(UPlayMoverMontageCallbackProxy, CreateProxyObjectForPlayMoverMontage)
17 Записывает в ProxyFactoryClass значение UPlayMoverMontageCallbackProxy::StaticClass()
18 Записывает в ProxyClass значение UPlayMoverMontageCallbackProxy::StaticClass()
```

<a id="sym-273650"></a>

## UK2Node_PlayMontageOnMoverActor::GetTooltipText

Plugins/Experimental/Mover/Source/MoverEditor/Private/K2Node_PlayMontageOnMoverActor.cpp, строка 21 · function

```
FText UK2Node_PlayMontageOnMoverActor::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "K2Node_PlayMontageOnMoverActor_Tooltip", "Plays a Montage on an actor with Mover and SkeletalMesh components. Used for networked animation root motion.\nThe Primary Visual Component will be used if set, or the first skeletal mesh. See @SetPrimaryVisualComponent". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("K2Node_PlayMontageOnMoverActor_Tooltip", "Plays a Montage on an actor with Mover and SkeletalMesh components. Used for networked animation root motion.\nThe Primary Visual Component will be used if set, or the first skeletal mesh. See @SetPrimaryVisualComponent")
```

<a id="sym-273651"></a>

## UK2Node_PlayMontageOnMoverActor::GetNodeTitle

Plugins/Experimental/Mover/Source/MoverEditor/Private/K2Node_PlayMontageOnMoverActor.cpp, строка 26 · function

```
FText UK2Node_PlayMontageOnMoverActor::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 26–29

```
28 Возвращает LOCTEXT("PlayMontageOnMoverActor", "Play Montage (Mover Actor)")
```

<a id="sym-273652"></a>

## UK2Node_PlayMontageOnMoverActor::GetMenuCategory

Plugins/Experimental/Mover/Source/MoverEditor/Private/K2Node_PlayMontageOnMoverActor.cpp, строка 31 · function

```
FText UK2Node_PlayMontageOnMoverActor::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "PlayMontageCategory", "Animation|Montage". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("PlayMontageCategory", "Animation|Montage")
```

<a id="sym-273653"></a>

## UK2Node_PlayMontageOnMoverActor::GetPinHoverText

Plugins/Experimental/Mover/Source/MoverEditor/Private/K2Node_PlayMontageOnMoverActor.cpp, строка 39 · function

```
void UK2Node_PlayMontageOnMoverActor::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

AST · строки 39–53

```
41 Вызывает Super::GetPinHoverText(Pin, HoverTextOut)
43 Если (Pin.PinName == NAME_OnNotifyBegin)
45   Объявляет — FText ToolTipText = LOCTEXT("K2Node_PlayMontageOnMoverActor_OnNotifyBegin_Tooltip", "Event called when using a PlayMontageNotify or PlayMontageNotifyWindow Notify in a Montage.");
46   Записывает в HoverTextOut значение FString::Printf(TEXT("%s\n%s"), *ToolTipText.ToString(), *HoverTextOut)
48 Иначе
48   Если (Pin.PinName == NAME_OnNotifyEnd)
50     Объявляет — FText ToolTipText = LOCTEXT("K2Node_PlayMontageOnMoverActor_OnNotifyEnd_Tooltip", "Event called when using a PlayMontageNotifyWindow Notify in a Montage.");
51     Записывает в HoverTextOut значение FString::Printf(TEXT("%s\n%s"), *ToolTipText.ToString(), *HoverTextOut)
```

<a id="sym-273654"></a>

## UK2Node_PlayMontageOnMoverActor::GetTooltipText

Plugins/Experimental/Mover/Source/MoverEditor/Public/K2Node_PlayMontageOnMoverActor.h, строка 24 · prototype

```
FText UK2Node_PlayMontageOnMoverActor::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273650)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-273655"></a>

## UK2Node_PlayMontageOnMoverActor::GetNodeTitle

Plugins/Experimental/Mover/Source/MoverEditor/Public/K2Node_PlayMontageOnMoverActor.h, строка 25 · prototype

```
FText UK2Node_PlayMontageOnMoverActor::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273651)

<a id="sym-273656"></a>

## UK2Node_PlayMontageOnMoverActor::GetPinHoverText

Plugins/Experimental/Mover/Source/MoverEditor/Public/K2Node_PlayMontageOnMoverActor.h, строка 26 · prototype

```
void UK2Node_PlayMontageOnMoverActor::GetPinHoverText(const UEdGraphPin & Pin,FString & HoverTextOut) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273653)

<a id="sym-273657"></a>

## UK2Node_PlayMontageOnMoverActor::GetMenuCategory

Plugins/Experimental/Mover/Source/MoverEditor/Public/K2Node_PlayMontageOnMoverActor.h, строка 30 · prototype

```
FText UK2Node_PlayMontageOnMoverActor::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273652)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-273658"></a>

## FRigUnit_GenerateMoverTrajectory_Execute

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Graph/RigUnit_GenerateMoverTrajectory.cpp, строка 11 · function

```
FRigUnit_GenerateMoverTrajectory_Execute()
```

AST · строки 11–51

```
13 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigUnit_GenerateMoverTrajectory_Execute)
14 Объявляет — using namespace UE::UAF;
18 Объявляет — FPoseSearchTrajectoryData::FSampling TrajectoryDataSampling;
19 Записывает в TrajectoryDataSampling.NumHistorySamples значение NumHistorySamples
20 Записывает в TrajectoryDataSampling.SecondsPerHistorySample значение HistorySamplingInterval
21 Записывает в TrajectoryDataSampling.NumPredictionSamples значение NumPredictionSamples
22 Записывает в TrajectoryDataSampling.SecondsPerPredictionSample значение PredictionSamplingInterval
27 Объявляет — FVector CurrentPosition = FVector::ZeroVector;
28 Объявляет — FVector CurrentVelocity = FVector::ZeroVector;
29 Объявляет — FQuat CurrentFacing = FQuat::Identity;
31 Если (MoverComponent == nullptr)
34   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not generate trajectory - Mover component is not valid."))
35   Завершает вызов без значения
38 Вызывает UMoverTrajectoryPredictor::GetCurrentState(*MoverComponent, CurrentPosition, CurrentFacing, CurrentVelocity)
39 Вызывает UPoseSearchTrajectoryLibrary::InitTrajectorySamples(InOutTrajectory, CurrentPosition, CurrentFacing, TrajectoryDataSampling, DeltaTime)
40 Вызывает UPoseSearchTrajectoryLibrary::UpdateHistory_TransformHistory(InOutTrajectory, CurrentPosition, CurrentVelocity, TrajectoryDataSampling, DeltaTime)
45 Записывает в InOutTrajectory.Samples[NumHistorySamples].TimeInSeconds значение DeltaTime
46 Записывает в InOutTrajectory.Samples[NumHistorySamples].Position значение CurrentPosition
47 Записывает в InOutTrajectory.Samples[NumHistorySamples].Facing значение CurrentFacing
49 Вызывает UMoverTrajectoryPredictor::Predict(*MoverComponent, InOutTrajectory, NumPredictionSamples, PredictionSamplingInterval, NumHistorySamples, static_cast<float>(MoverSamplingFrameRate.AsInterval()))
```

<a id="sym-273659"></a>

## FRigUnit_GenerateMoverTrajectory::RIGVM_METHOD

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Graph/RigUnit_GenerateMoverTrajectory.h, строка 22 · prototype

```
FRigUnit_GenerateMoverTrajectory::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-273660"></a>

## FRigUnit_MoverToggleRootMotion_Execute

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Graph/RigUnit_MoverToggleRootMotion.cpp, строка 10 · function

```
FRigUnit_MoverToggleRootMotion_Execute()
```

AST · строки 10–45

```
12 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FRigUnit_MoverToggleRootMotion_Execute)
13 Объявляет — using namespace UE::UAF;
15 Если (!MoverComponent || !MoverComponent->HasBeenInitialized())
17   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not toggle root motion - No valid mover component provided, or component has not been initialized yet."))
18   Завершает вызов без значения
21 Объявляет — TWeakObjectPtr<UMoverComponent> WeakMoverComponent = MoverComponent;
22 Объявляет — auto MoverComponentTask = [bRootMotionEnabled, WeakMoverComponent]() { if (UMoverComponent* MoverComponent = WeakMoverComponent.Get()) { if (bRootMotionEnabled) { MoverComponent->QueueLayeredMove(MakeShared<FLayeredMove_RootMotionAttribute>()); } else { MoverComponent->CancelFeaturesWithTag(Mover_AnimRootMotion_MeshAttribute); } } };
37 Если (bToggleOnGameThread)
39   Вызывает FAnimNextModuleInstance::RunTaskOnGameThread(MoverComponentTask)
41 Иначе
43   Вызывает MoverComponentTask()
```

<a id="sym-273661"></a>

## FRigUnit_MoverToggleRootMotion_Execute::__anona3f048cd0102

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Graph/RigUnit_MoverToggleRootMotion.cpp, строка 23 · function

```
FRigUnit_MoverToggleRootMotion_Execute::__anona3f048cd0102()
```

Лямбда AST · строки 23–35

```
22 Захват лямбды — [bRootMotionEnabled, WeakMoverComponent]
24 Если (UMoverComponent* MoverComponent = WeakMoverComponent.Get())
26   Если (bRootMotionEnabled)
28     Вызывает MoverComponent->QueueLayeredMove(MakeShared<FLayeredMove_RootMotionAttribute>())
30   Иначе
32     Вызывает MoverComponent->CancelFeaturesWithTag(Mover_AnimRootMotion_MeshAttribute)
```

<a id="sym-273662"></a>

## FRigUnit_MoverToggleRootMotion::RIGVM_METHOD

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Graph/RigUnit_MoverToggleRootMotion.h, строка 27 · prototype

```
FRigUnit_MoverToggleRootMotion::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-273663"></a>

## FRigUnit_GetTrajectorySampleAtTime_Execute

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Graph/RigUnit_TrajectoryAnalysis.cpp, строка 6 · function

```
FRigUnit_GetTrajectorySampleAtTime_Execute()
```

Передаёт управление UPoseSearchTrajectoryLibrary::GetTransformTrajectorySampleAtTime с аргументами InTrajectory, Time, OutTrajectorySample, bExtrapolate. Сам вызов записан как отдельная инструкция.

AST · строки 6–9

```
8 Вызывает UPoseSearchTrajectoryLibrary::GetTransformTrajectorySampleAtTime(InTrajectory, Time, OutTrajectorySample, bExtrapolate)
```

<a id="sym-273664"></a>

## FRigUnit_GetTrajectoryVelocity_Execute

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Graph/RigUnit_TrajectoryAnalysis.cpp, строка 11 · function

```
FRigUnit_GetTrajectoryVelocity_Execute()
```

Передаёт управление UPoseSearchTrajectoryLibrary::GetTransformTrajectoryVelocity с аргументами InTrajectory, Time1, Time2, OutVelocity, bExtrapolate. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает UPoseSearchTrajectoryLibrary::GetTransformTrajectoryVelocity(InTrajectory, Time1, Time2, OutVelocity, bExtrapolate)
```

<a id="sym-273665"></a>

## FRigUnit_GetTrajectoryAngularVelocity_Execute

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Graph/RigUnit_TrajectoryAnalysis.cpp, строка 16 · function

```
FRigUnit_GetTrajectoryAngularVelocity_Execute()
```

Передаёт управление UPoseSearchTrajectoryLibrary::GetTransformTrajectoryAngularVelocity с аргументами InTrajectory, Time1, Time2, OutAngularVelocity, bExtrapolate. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает UPoseSearchTrajectoryLibrary::GetTransformTrajectoryAngularVelocity(InTrajectory, Time1, Time2, OutAngularVelocity, bExtrapolate)
```

<a id="sym-273666"></a>

## FRigUnit_GetTrajectorySampleAtTime::RIGVM_METHOD

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Graph/RigUnit_TrajectoryAnalysis.h, строка 19 · prototype

```
FRigUnit_GetTrajectorySampleAtTime::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-273667"></a>

## FRigUnit_GetTrajectoryVelocity::RIGVM_METHOD

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Graph/RigUnit_TrajectoryAnalysis.h, строка 47 · prototype

```
FRigUnit_GetTrajectoryVelocity::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-273668"></a>

## FRigUnit_GetTrajectoryAngularVelocity::RIGVM_METHOD

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Graph/RigUnit_TrajectoryAnalysis.h, строка 79 · prototype

```
FRigUnit_GetTrajectoryAngularVelocity::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-273669"></a>

## FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::GetDisplayName

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Module/RigVMTrait_ModuleEventDependency_MoverComponentTickFunctions.cpp, строка 8 · function

```
FString FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::GetDisplayName() const
```

AST · строки 8–11

```
10 Возвращает StaticStruct()->GetDisplayNameText().ToString()
```

<a id="sym-273670"></a>

## FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::OnAddDependency

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Module/RigVMTrait_ModuleEventDependency_MoverComponentTickFunctions.cpp, строка 14 · function

```
void FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::OnAddDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 14–46

```
16 Объявляет — UActorComponent* AnimNextComponent = Cast<UActorComponent>(InContext.Object);
17 Если (AnimNextComponent == nullptr)
19   Завершает вызов без значения
22 Объявляет — AActor* Actor = AnimNextComponent->GetOwner();
23 Если (Actor == nullptr)
25   Завершает вызов без значения
28 Объявляет — UMoverStandaloneLiaisonComponent* MoverStandaloneComponent = Actor->FindComponentByClass<UMoverStandaloneLiaisonComponent>();
29 Если (MoverStandaloneComponent == nullptr)
31   Завершает вызов без значения
34 Если (FTickFunction* MoverDependentTickFunction = MoverStandaloneComponent->FindTickFunction(DependentMoverTickPhase))
37   Если (Ordering == EAnimNextModuleEventDependencyOrdering::Before)
39     Вызывает InContext.TickFunction.AddPrerequisite(MoverStandaloneComponent, *MoverDependentTickFunction)
41   Иначе
43     Вызывает MoverDependentTickFunction->AddPrerequisite(AnimNextComponent, InContext.TickFunction)
```

<a id="sym-273671"></a>

## FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::OnRemoveDependency

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Module/RigVMTrait_ModuleEventDependency_MoverComponentTickFunctions.cpp, строка 49 · function

```
void FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::OnRemoveDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 49–81

```
51 Объявляет — UActorComponent* AnimNextComponent = Cast<UActorComponent>(InContext.Object);
52 Если (AnimNextComponent == nullptr)
54   Завершает вызов без значения
57 Объявляет — AActor* Actor = AnimNextComponent->GetOwner();
58 Если (Actor == nullptr)
60   Завершает вызов без значения
63 Объявляет — UMoverStandaloneLiaisonComponent* MoverStandaloneComponent = Actor->FindComponentByClass<UMoverStandaloneLiaisonComponent>();
64 Если (MoverStandaloneComponent == nullptr)
66   Завершает вызов без значения
69 Если (FTickFunction* MoverDependentTickFunction = MoverStandaloneComponent->FindTickFunction(DependentMoverTickPhase))
72   Если (Ordering == EAnimNextModuleEventDependencyOrdering::Before)
74     Вызывает InContext.TickFunction.RemovePrerequisite(MoverStandaloneComponent, *MoverDependentTickFunction)
76   Иначе
78     Вызывает MoverDependentTickFunction->RemovePrerequisite(AnimNextComponent, InContext.TickFunction)
```

<a id="sym-273672"></a>

## FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::GetDisplayName

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Module/RigVMTrait_ModuleEventDependency_MoverComponentTickFunctions.h, строка 21 · prototype

```
FString FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273669)

<a id="sym-273673"></a>

## FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::OnAddDependency

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Module/RigVMTrait_ModuleEventDependency_MoverComponentTickFunctions.h, строка 25 · prototype

```
void FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::OnAddDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273670)

Комментарий исходника

```
FAnimNextModuleEventDependency interface
```

<a id="sym-273674"></a>

## FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::OnRemoveDependency

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/Module/RigVMTrait_ModuleEventDependency_MoverComponentTickFunctions.h, строка 26 · prototype

```
void FRigVMTrait_ModuleEventDependency_MoverComponentTickFunctions::OnRemoveDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273671)

<a id="sym-273675"></a>

## FMoverAnimNextModule::StartupModule

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/MoverAnimNextModule.cpp, строка 15 · function

```
void FMoverAnimNextModule::StartupModule()
```

AST · строки 15–36

```
17 Объявляет — static UScriptStruct* const AllowedStructTypes[] = { FMoverPredictTrajectoryParams::StaticStruct(), // Todo: remove FTrajectorySampleInfo::StaticStruct(), // Todo: remove FPoseSearchTrajectoryData::StaticStruct(), FTransformTrajectory::StaticStruct(), TBaseStructure<FFrameRate>::Get() };
26 Объявляет — static TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation> const AllowedObjectTypes[] = { { UMoverComponent::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UMoverTrajectoryPredictor::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, // Doesn't seem like anim next supports interfaces };
32 Объявляет — FRigVMRegistry& RigVMRegistry = FRigVMRegistry::Get();
33 Вызывает RigVMRegistry.RegisterStructTypes(AllowedStructTypes)
34 Вызывает RigVMRegistry.RegisterObjectTypes(AllowedObjectTypes)
```

<a id="sym-273676"></a>

## FMoverAnimNextModule::ShutdownModule

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Private/MoverAnimNextModule.cpp, строка 38 · function

```
void FMoverAnimNextModule::ShutdownModule()
```

AST · строки 38–42

```
39 Пустое тело функции.
```

<a id="sym-273677"></a>

## FMoverAnimNextModule::StartupModule

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Public/MoverAnimNextModule.h, строка 13 · prototype

```
void FMoverAnimNextModule::StartupModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273675)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-273678"></a>

## FMoverAnimNextModule::ShutdownModule

Plugins/Experimental/MoverAnimNext/Source/MoverAnimNext/Public/MoverAnimNextModule.h, строка 14 · prototype

```
void FMoverAnimNextModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273676)

<a id="sym-273679"></a>

## FZipliningState::Clone

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningMode.cpp, строка 21 · function

```
FMoverDataStructBase * FZipliningState::Clone() const
```

AST · строки 21–25

```
23 Объявляет — FZipliningState* CopyPtr = new FZipliningState(*this);
24 Возвращает CopyPtr
```

<a id="sym-273680"></a>

## FZipliningState::NetSerialize

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningMode.cpp, строка 27 · function

```
bool FZipliningState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 27–36

```
29 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
31 Операция — Ar << ZiplineActor
32 Вызывает Ar.SerializeBits(&bIsMovingAtoB,1)
34 Записывает в bOutSuccess значение true
35 Возвращает true
```

<a id="sym-273681"></a>

## FZipliningState::ToString

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningMode.cpp, строка 38 · function

```
void FZipliningState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 38–44

```
40 Вызывает Super::ToString(Out)
42 Вызывает Out.Appendf("ZiplineActor: %s\n", *GetNameSafe(ZiplineActor))
43 Вызывает Out.Appendf("IsMovingAtoB: %d\n", bIsMovingAtoB)
```

<a id="sym-273682"></a>

## FZipliningState::ShouldReconcile

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningMode.cpp, строка 46 · function

```
bool FZipliningState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 46–52

```
48 Объявляет — const FZipliningState* AuthorityZiplineState = static_cast<const FZipliningState*>(&AuthorityState);
50 Возвращает (ZiplineActor != AuthorityZiplineState->ZiplineActor) || (bIsMovingAtoB != AuthorityZiplineState->bIsMovingAtoB)
```

<a id="sym-273683"></a>

## FZipliningState::Interpolate

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningMode.cpp, строка 54 · function

```
void FZipliningState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 54–61

```
56 Объявляет — const FZipliningState* FromState = static_cast<const FZipliningState*>(&From);
57 Объявляет — const FZipliningState* ToState = static_cast<const FZipliningState*>(&To);
59 Записывает в ZiplineActor значение ToState->ZiplineActor
60 Записывает в bIsMovingAtoB значение ToState->bIsMovingAtoB
```

<a id="sym-273684"></a>

## UZipliningMode::UZipliningMode

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningMode.cpp, строка 67 · function

```
UZipliningMode::UZipliningMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 67–71

```
68 Инициализирует — : Super(ObjectInitializer)
70 Вызывает Transitions.Add(CreateDefaultSubobject<UZiplineEndTransition>(TEXT("ZiplineEndTransition")))
```

<a id="sym-273685"></a>

## UZipliningMode::GenerateMove_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningMode.cpp, строка 74 · function

```
void UZipliningMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 74–81

```
76 Объявляет — UMoverComponent* MoverComp = GetMoverComponent();
79 Записывает в OutProposedMove значение FProposedMove()
```

<a id="sym-273686"></a>

## UZipliningMode::SimulationTick_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningMode.cpp, строка 83 · function

```
void UZipliningMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST с фрагментами · строки 83–243

```
86 Объявляет — const FZipliningState* StartingZipState = Params.StartState.SyncState.SyncStateCollection.FindDataByType<FZipliningState>();
88 Объявляет — FMoverDefaultSyncState& OutputSyncState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
89 Объявляет — FZipliningState& OutZipState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FZipliningState>();
91 Объявляет — USceneComponent* UpdatedComponent = Params.MovingComps.UpdatedComponent.Get();
92 Объявляет — UMoverComponent* MoverComp = Params.MovingComps.MoverComponent.Get();
93 Объявляет — AActor* MoverActor = MoverComp->GetOwner();
95 Объявляет — USceneComponent* StartPoint = nullptr;
96 Объявляет — USceneComponent* EndPoint = nullptr;
97 Объявляет — FVector ZipDirection;
98 Объявляет — FVector FlatFacingDir;
100 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
102 Объявляет — FVector ActorOrigin;
103 Объявляет — FVector BoxExtent;
104 Вызывает MoverActor->GetActorBounds(true, OUT ActorOrigin, OUT BoxExtent)
105 Объявляет — const FVector ActorToZiplineOffset = MoverComp->GetUpDirection() * BoxExtent.Z;
107 Если (!StartingZipState)
113   Объявляет — TArray<AActor*> OverlappingActors;
114   Вызывает MoverComp->GetOwner()->GetOverlappingActors(OUT OverlappingActors)
116   Перебор — for (AActor* CandidateActor : OverlappingActors)
118     Объявляет — bool bIsZipline = UKismetSystemLibrary::DoesImplementInterface(CandidateActor, UZipline::StaticClass());
120     Если (bIsZipline)
122       Объявляет — const FVector MoverLoc = UpdatedComponent->GetComponentLocation();
123       Объявляет — USceneComponent* ZipPointA = IZipline::Execute_GetStartComponent(CandidateActor);
124       Объявляет — USceneComponent* ZipPointB = IZipline::Execute_GetEndComponent(CandidateActor);
126       Если (FVector::DistSquared(ZipPointA->GetComponentLocation(), MoverLoc) < FVector::DistSquared(ZipPointB->GetComponentLocation(), MoverLoc))
128         Записывает в OutZipState.bIsMovingAtoB значение true
129         Записывает в StartPoint значение ZipPointA
130         Записывает в EndPoint значение ZipPointB
132       Иначе
134         Записывает в OutZipState.bIsMovingAtoB значение false
135         Записывает в StartPoint значение ZipPointB
136         Записывает в EndPoint значение ZipPointA
139       Записывает в ZipDirection значение (EndPoint->GetComponentLocation() - StartPoint->GetComponentLocation()).GetSafeNormal()
141       Объявляет — const FVector WarpLocation = StartPoint->GetComponentLocation() - ActorToZiplineOffset;
143       Записывает в FlatFacingDir значение FVector::VectorPlaneProject(ZipDirection, MoverComp->GetUpDirection()).GetSafeNormal()
145       Записывает в OutZipState.ZiplineActor значение CandidateActor
147       Вызывает UpdatedComponent->GetOwner()->TeleportTo(WarpLocation, FlatFacingDir.ToOrientationRotator())
149       Выходит из ближайшего цикла или switch — break;
154   Если (!StartPoint || !EndPoint)
156     Объявляет — FName DefaultAirMode = DefaultModeNames::Falling;
157     Если (UCommonLegacyMovementSettings* LegacySettings = MoverComp->FindSharedSettings_Mutable<UCommonLegacyMovementSettings>())
159       Записывает в DefaultAirMode значение LegacySettings->AirMovementModeName
162     Записывает в OutputState.MovementEndState.NextModeName значение DefaultAirMode
163     Записывает в OutputState.MovementEndState.RemainingMs значение Params.TimeStep.StepMs
164     Завершает вызов без значения
168 Иначе
170   Вызывает check(StartingZipState->ZiplineActor)
171   Записывает в OutZipState значение *StartingZipState
173   Объявляет — USceneComponent* ZipPointA = IZipline::Execute_GetStartComponent(StartingZipState->ZiplineActor);
174   Объявляет — USceneComponent* ZipPointB = IZipline::Execute_GetEndComponent(StartingZipState->ZiplineActor);
176   Если (StartingZipState->bIsMovingAtoB)
178     Записывает в StartPoint значение ZipPointA
179     Записывает в EndPoint значение ZipPointB
181   Иначе
183     Записывает в StartPoint значение ZipPointB
184     Записывает в EndPoint значение ZipPointA
187   Записывает в ZipDirection значение (EndPoint->GetComponentLocation() - StartPoint->GetComponentLocation()).GetSafeNormal()
188   Записывает в FlatFacingDir значение FVector::VectorPlaneProject(ZipDirection, MoverComp->GetUpDirection()).GetSafeNormal()
193 Объявляет — const FVector StepStartPos = UpdatedComponent->GetComponentLocation() + ActorToZiplineOffset;
194 Объявляет — const FVector DesiredEndPos = StepStartPos + (ZipDirection * MaxSpeed * DeltaSeconds);
196 Объявляет — FVector ActualEndPos = FMath::ClosestPointOnSegment(DesiredEndPos, StartPoint->GetComponentLocation(), EndPoint->GetComponentLocation());
200 Объявляет — bool bWillReachEndPosition = (ActualEndPos - EndPoint->GetComponentLocation()).IsNearlyZero();
202 Объявляет — FVector MoveDelta = ActualEndPos - StepStartPos;
206 Объявляет — FMovementRecord MoveRecord;
207 Вызывает MoveRecord.SetDeltaSeconds(DeltaSeconds)
210 Если (!MoveDelta.IsNearlyZero())
213   Объявляет — FHitResult Hit(1.f);
215   Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(Params.MovingComps, MoveDelta, FlatFacingDir.ToOrientationQuat(), true, Hit, ETeleportType::None, MoveRecord)
219 Объявляет — const FVector FinalLocation = UpdatedComponent->GetComponentLocation();
220 Объявляет — const FVector FinalVelocity = MoveRecord.GetRelevantVelocity();
222 Вызывает OutputSyncState.SetTransforms_WorldSpace(FinalLocation, UpdatedComponent->GetComponentRotation(), FinalVelocity, FVector::ZeroVector, nullptr)
228 Записывает в UpdatedComponent->ComponentVelocity значение FinalVelocity
231 Если (bWillReachEndPosition)
233   Объявляет — FName DefaultAirMode = DefaultModeNames::Falling;
234   Если (UCommonLegacyMovementSettings* LegacySettings = MoverComp->FindSharedSettings_Mutable<UCommonLegacyMovementSettings>())
236     Записывает в DefaultAirMode значение LegacySettings->AirMovementModeName
239   Записывает в OutputState.MovementEndState.NextModeName значение DefaultAirMode
```

<a id="sym-273687"></a>

## UZiplineStartTransition::UZiplineStartTransition

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningTransitions.cpp, строка 13 · function

```
UZiplineStartTransition::UZiplineStartTransition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–16

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-273688"></a>

## UZiplineStartTransition::Evaluate_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningTransitions.cpp, строка 18 · function

```
FTransitionEvalResult UZiplineStartTransition::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

AST с фрагментами · строки 18–50

```
20 Объявляет — FTransitionEvalResult EvalResult = FTransitionEvalResult::NoTransition;
22 Объявляет — UCharacterMoverComponent* MoverComp = Cast<UCharacterMoverComponent>(Params.MovingComps.MoverComponent.Get());
24 Объявляет — const FMoverSyncState& SyncState = Params.StartState.SyncState;
26 Если (MoverComp && MoverComp->IsAirborne() && SyncState.MovementMode != ZipliningModeName)
28   Если (const FMoverExampleAbilityInputs* AbilityInputs = Params.StartState.InputCmd.InputCollection.FindDataByType<FMoverExampleAbilityInputs>())
30     Если (AbilityInputs->bWantsToStartZiplining)
32       Объявляет — TArray<AActor*> OverlappingActors;
33       Вызывает MoverComp->GetOwner()->GetOverlappingActors(OUT OverlappingActors)
35       Перебор — for (AActor* CandidateActor : OverlappingActors)
37         Объявляет — bool bIsZipline = UKismetSystemLibrary::DoesImplementInterface(CandidateActor, UZipline::StaticClass());
39         Если (bIsZipline)
41           Записывает в EvalResult.NextMode значение ZipliningModeName
42           Выходит из ближайшего цикла или switch — break;
49 Возвращает EvalResult
```

<a id="sym-273689"></a>

## UZiplineEndTransition::UZiplineEndTransition

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningTransitions.cpp, строка 56 · function

```
UZiplineEndTransition::UZiplineEndTransition(const FObjectInitializer & ObjectInitializer)
```

AST · строки 56–59

```
57 Инициализирует — : Super(ObjectInitializer)
58 Пустое тело функции.
```

<a id="sym-273690"></a>

## UZiplineEndTransition::Evaluate_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningTransitions.cpp, строка 62 · function

```
FTransitionEvalResult UZiplineEndTransition::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

AST · строки 62–75

```
64 Объявляет — FTransitionEvalResult EvalResult = FTransitionEvalResult::NoTransition;
66 Если (const FCharacterDefaultInputs* DefaultInputs = Params.StartState.InputCmd.InputCollection.FindDataByType<FCharacterDefaultInputs>())
68   Если (DefaultInputs->bIsJumpJustPressed)
70     Записывает в EvalResult.NextMode значение AutoExitToMode
74 Возвращает EvalResult
```

<a id="sym-273691"></a>

## UZiplineEndTransition::Trigger_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/CharacterVariants/Ziplining/ZipliningTransitions.cpp, строка 77 · function

```
void UZiplineEndTransition::Trigger_Implementation(const FSimulationTickParams & Params)
```

AST · строки 77–80

```
78 Пустое тело функции.
```

<a id="sym-273692"></a>

## UFollowPathMode::UFollowPathMode

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 11 · function

```
UFollowPathMode::UFollowPathMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-273693"></a>

## UFollowPathMode::GenerateMove_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 16 · function

```
void UFollowPathMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 16–19

```
17 Пустое тело функции.
```

<a id="sym-273694"></a>

## UFollowPathMode::SimulationTick_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 21 · function

```
void UFollowPathMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 21–106

```
23 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
24 Объявляет — USceneComponent* UpdatedComponent = Params.MovingComps.UpdatedComponent.Get();
26 Объявляет — const FMoverDefaultSyncState* StartingMoveState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
27 Объявляет — const FFollowPathState* StartingPathState = StartState.SyncState.SyncStateCollection.FindDataByType<FFollowPathState>();
29 Объявляет — FMoverDefaultSyncState& OutputMoveState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
30 Объявляет — FFollowPathState& OutputPathState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FFollowPathState>();
32 Объявляет — FVector StartingLocation = StartingMoveState->GetLocation_WorldSpace();
33 Объявляет — FRotator StartingRotation = StartingMoveState->GetOrientation_WorldSpace();
35 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
38 Если (!StartingPathState || !StartingPathState->HasValidPathState())
41   Записывает в OutputPathState.BaseLocation значение UpdatedComponent->GetComponentLocation()
42   Записывает в OutputPathState.CurrentPathPos значение 0.f
43   Записывает в OutputPathState.CurrentDirectionMod значение 1.f
45   Если (ControlPoints.Num() > 0)
47     Объявляет — FInterpControlPoint& StartPoint = ControlPoints[0];
48     Записывает в StartingLocation значение StartPoint.bPositionIsRelative ? OutputPathState.BaseLocation + StartPoint.PositionControlPoint : StartPoint.PositionControlPoint
50   Иначе
52     Записывает в StartingLocation значение UpdatedComponent->GetComponentLocation()
56   Объявляет — FHitResult IgnoredHit(1.f);
57   Вызывает UpdatedComponent->MoveComponent(StartingLocation - OutputPathState.BaseLocation, UpdatedComponent->GetComponentRotation(), false, &IgnoredHit)
60 Объявляет — float RemainingSecs = DeltaSeconds;
62 Цикл с условием — while (RemainingSecs > 0.f)
64   Объявляет — float StepSecs = RemainingSecs;
65   Обновляет RemainingSecs операцией -= с StepSecs
68   Объявляет — float DurationPctRemainder = 0.f;
69   Объявляет — bool bStopped = false;
70   Объявляет — float NewDirectionMod = OutputPathState.CurrentDirectionMod;
72   Записывает в OutputPathState.CurrentPathPos значение CalculateNewPathPct(OutputPathState.CurrentPathPos, OutputPathState.CurrentDirectionMod, DeltaSeconds, /* out */ bStopped, /* out */ DurationPctRemainder, /* out */ NewDirectionMod)
74   Записывает в OutputPathState.CurrentDirectionMod значение NewDirectionMod
77   Если (DurationPctRemainder != 0.f && !bStopped)
79     Обновляет RemainingSecs операцией += с (DurationPctRemainder * Duration)
83   Объявляет — FVector MoveDelta = ComputeMoveDelta(StartingLocation, OutputPathState.BaseLocation, OutputPathState.CurrentPathPos);
85   Объявляет — FRotator DesiredOrientation = ComputeMoveOrientation(OutputPathState.CurrentPathPos, OutputPathState.BaseLocation, UpdatedComponent->GetComponentRotation());
88   Объявляет — FHitResult IgnoredHit(1.f);
89   Вызывает UpdatedComponent->MoveComponent(MoveDelta, DesiredOrientation, false, &IgnoredHit)
93 Объявляет — FVector Velocity = (UpdatedComponent->GetComponentLocation() - StartingLocation) / DeltaSeconds;
96 Объявляет — FRotator NewRotation = UpdatedComponent->GetComponentRotation();
97 Объявляет — FVector AngularVelocityDegrees = UMovementUtils::ComputeAngularVelocityDegrees(StartingRotation, NewRotation, DeltaSeconds);
99 Вызывает OutputMoveState.SetTransforms_WorldSpace( UpdatedComponent->GetComponentLocation(), NewRotation, Velocity, AngularVelocityDegrees, nullptr )
105 Записывает в UpdatedComponent->ComponentVelocity значение Velocity
```

<a id="sym-273695"></a>

## UFollowPathMode::Activate

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 108 · function

```
void UFollowPathMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

AST · строки 108–114

```
110 Вызывает Super::Activate(Context, PrevModeName, SimContext, StartState, OutSyncState, OutAuxState)
112 Вызывает UpdateControlPoints(true)
113 Записывает в TimeMultiplier значение 1.f / (Duration > UE_KINDA_SMALL_NUMBER ? Duration : UE_KINDA_SMALL_NUMBER)
```

<a id="sym-273696"></a>

## UFollowPathMode::UpdateControlPoints

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 116 · function

```
void UFollowPathMode::UpdateControlPoints(bool InForceUpdate)
```

AST · строки 116–215

```
118 Объявляет — const USceneComponent* UpdatedComponent = nullptr;
119 Объявляет — const UObject* OwnerObject = GetOuter();
122 Цикл с условием — while (OwnerObject != nullptr)
124   Если (const AActor* OwnerActor = Cast<const AActor>(OwnerObject))
126     Записывает в UpdatedComponent значение OwnerActor->GetRootComponent()
127     Выходит из ближайшего цикла или switch — break;
129   Иначе
131     Записывает в OwnerObject значение OwnerObject->GetOuter()
135 Если (UpdatedComponent != nullptr)
137   Если (InForceUpdate == true)
139     Объявляет — FVector BasePosition = UpdatedComponent->GetComponentLocation();
141     Записывает в TotalDistance значение 0.0f
142     Вызывает ControlPointPathTangents.SetNumUninitialized(ControlPoints.Num())
144     Если (ControlPoints.Num() > 0)
146       Объявляет — FVector CurrentPos = ControlPoints[0].PositionControlPoint;
147       Если (ControlPoints[0].bPositionIsRelative == true)
149         Обновляет CurrentPos операцией += с BasePosition
153       Цикл — for (int32 ControlPoint = 0; ControlPoint < ControlPoints.Num(); ControlPoint++)
155         Если (ControlPoint + 1 < ControlPoints.Num())
157           Объявляет — FVector NextPosition = ControlPoints[ControlPoint + 1].PositionControlPoint;
158           Если (ControlPoints[ControlPoint + 1].bPositionIsRelative == true)
160             Обновляет NextPosition операцией += с BasePosition
162           Записывает в ControlPoints[ControlPoint].DistanceToNext значение (NextPosition - CurrentPos).Size()
164           Обновляет TotalDistance операцией += с ControlPoints[ControlPoint].DistanceToNext
165           Записывает в CurrentPos значение NextPosition
167         Иначе
169           Записывает в ControlPoints[ControlPoint].DistanceToNext значение 0.0f
170           Записывает в ControlPoints[ControlPoint].Percentage значение 1.0f
171           Записывает в ControlPoints[ControlPoint].StartTime значение 1.0f
174       Объявляет — float Percent = 0.0f;
176       Цикл — for (int32 ControlPoint = 0; ControlPoint < ControlPoints.Num(); ControlPoint++)
178         Записывает в ControlPoints[ControlPoint].StartTime значение Percent
179         Если (ControlPoints[ControlPoint].DistanceToNext != 0.0f)
181           Записывает в ControlPoints[ControlPoint].Percentage значение ControlPoints[ControlPoint].DistanceToNext / TotalDistance
182           Обновляет Percent операцией += с ControlPoints[ControlPoint].Percentage
187       Если (ControlPoints.Num() > 1)
189         Цикл — for (int32 i = 0; i < ControlPoints.Num(); ++i)
191           Если (i == 0)
193             Записывает в ControlPointPathTangents[i] значение (ControlPoints[i+1].PositionControlPoint - ControlPoints[i].PositionControlPoint).GetSafeNormal()
195           Иначе
195             Если (i == ControlPoints.Num() - 1)
197               Записывает в ControlPointPathTangents[i] значение (ControlPoints[i].PositionControlPoint - ControlPoints[i-1].PositionControlPoint).GetSafeNormal()
199             Иначе
201               Записывает в ControlPointPathTangents[i] значение ( (ControlPoints[i].PositionControlPoint - ControlPoints[i-1].PositionControlPoint).GetSafeNormal() + (ControlPoints[i+1].PositionControlPoint - ControlPoints[i].PositionControlPoint).GetSafeNormal() )
204               Вызывает ControlPointPathTangents[i].Normalize()
208       Иначе
210         Записывает в ControlPointPathTangents[0] значение FVector::ForwardVector
```

<a id="sym-273697"></a>

## UFollowPathMode::CalculateNewPathPct

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 218 · function

```
float UFollowPathMode::CalculateNewPathPct(float InPathPct,float InDirectionMod,float InDeltaSecs,bool & OutStopped,float & OutTimeRemainder,float & OutNewDirectionMod) const
```

AST · строки 218–260

```
220 Записывает в OutTimeRemainder значение 0.0f
221 Объявляет — float NewPathPct = InPathPct;
222 Записывает в OutStopped значение false
223 Записывает в OutNewDirectionMod значение InDirectionMod
225 Обновляет NewPathPct операцией += с ((InDeltaSecs * TimeMultiplier) * InDirectionMod)
226 Если (NewPathPct >= 1.0f)
228   Записывает в OutTimeRemainder значение NewPathPct - 1.0f
229   Если (BehaviourType == EInterpToBehaviourType::OneShot)
231     Записывает в NewPathPct значение 1.0f
232     Записывает в OutStopped значение true
234   Иначе
234     Если (BehaviourType == EInterpToBehaviourType::Loop_Reset)
236       Записывает в NewPathPct значение 0.0f
238     Иначе
240       Записывает в OutNewDirectionMod значение -InDirectionMod
241       Записывает в NewPathPct значение 1.0f
244 Иначе
244   Если (NewPathPct < 0.0f)
246     Записывает в OutTimeRemainder значение -NewPathPct
247     Если (BehaviourType == EInterpToBehaviourType::OneShot_Reverse)
249       Записывает в NewPathPct значение 0.0f
250       Записывает в OutStopped значение true
252     Иначе
252       Если (BehaviourType == EInterpToBehaviourType::PingPong)
254         Записывает в OutNewDirectionMod значение -InDirectionMod
255         Записывает в NewPathPct значение 0.0f
259 Возвращает NewPathPct
```

<a id="sym-273698"></a>

## UFollowPathMode::ComputeMoveDelta

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 264 · function

```
FVector UFollowPathMode::ComputeMoveDelta(const FVector CurrentPos,const FVector BaseLocation,const float TargetPathPct) const
```

AST · строки 264–309

```
266 Объявляет — FVector MoveDelta = FVector::ZeroVector;
267 Объявляет — FVector NewPosition = CurrentPos;
269 Объявляет — float PathPct = 0.0f;
270 Объявляет — int32 CurrentControlPoint = INDEX_NONE;
272 Если (TargetPathPct >= 1.0f)
274   Записывает в CurrentControlPoint значение ControlPoints.Num() - 1
276 Иначе
278   Цикл — for (int32 iSpline = 0; iSpline < ControlPoints.Num(); iSpline++)
280     Объявляет — float NextTime = PathPct + ControlPoints[iSpline].Percentage;
281     Если (TargetPathPct < NextTime)
283       Записывает в CurrentControlPoint значение iSpline
284       Выходит из ближайшего цикла или switch — break;
286     Записывает в PathPct значение NextTime
290 Если (CurrentControlPoint != INDEX_NONE)
292   Объявляет — float Base = TargetPathPct - ControlPoints[CurrentControlPoint].StartTime;
293   Объявляет — float ThisAlpha = Base / ControlPoints[CurrentControlPoint].Percentage;
294   Объявляет — FVector BeginControlPoint = ControlPoints[CurrentControlPoint].PositionControlPoint + (ControlPoints[CurrentControlPoint].bPositionIsRelative ? BaseLocation : FVector::ZeroVector);
296   Объявляет — int32 NextControlPoint = FMath::Clamp(CurrentControlPoint + 1, 0, ControlPoints.Num() - 1);
297   Объявляет — FVector EndControlPoint = ControlPoints[NextControlPoint].PositionControlPoint;
298   Записывает в EndControlPoint значение ControlPoints[NextControlPoint].PositionControlPoint + (ControlPoints[NextControlPoint].bPositionIsRelative ? BaseLocation : FVector::ZeroVector)
300   Записывает в NewPosition значение FMath::Lerp(BeginControlPoint, EndControlPoint, ThisAlpha)
303 Если (CurrentPos != NewPosition)
305   Записывает в MoveDelta значение NewPosition - CurrentPos
307 Возвращает MoveDelta
```

<a id="sym-273699"></a>

## UFollowPathMode::ComputeMoveOrientation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 311 · function

```
FRotator UFollowPathMode::ComputeMoveOrientation(const float TargetPathPos,const FVector & BaseLocation,FRotator DefaultOrientation) const
```

AST · строки 311–334

```
313 Объявляет — FRotator ReturnOrientation;
315 Если (RotationType == EFollowPathRotationType::AlignWithPathTangents)
317   Записывает в ReturnOrientation значение ComputeInterpolatedTangentFromPathPct(TargetPathPos).ToOrientationRotator()
319 Иначе
319   Если (RotationType == EFollowPathRotationType::AlignWithPath)
321     Записывает в ReturnOrientation значение ComputeTangentFromPathPct(TargetPathPos, BaseLocation).ToOrientationRotator()
323   Иначе
323     Если (RotationType == EFollowPathRotationType::Fixed)
325       Записывает в ReturnOrientation значение DefaultOrientation
327     Иначе
329       Вызывает UE_LOGF(LogMover, Warning, "EFollowPathRotationType %i is not supported yet. Using default orietation instead", int(RotationType))
330       Записывает в ReturnOrientation значение DefaultOrientation
333 Возвращает ReturnOrientation
```

<a id="sym-273700"></a>

## UFollowPathMode::ComputeInterpolatedTangentFromPathPct

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 336 · function

```
FVector UFollowPathMode::ComputeInterpolatedTangentFromPathPct(const float PathPct) const
```

AST · строки 336–387

```
338 Если (ControlPoints.IsEmpty())
340   Возвращает FVector::ForwardVector
343 Объявляет — FVector InfluenceTangentA(FVector::ForwardVector), InfluenceTangentB(FVector::ForwardVector);
344 Объявляет — float InfluencePctA(0.5f), InfluencePctB(0.5f);
346 Если (PathPct <= 0.f || ControlPoints.Num() == 1)
348   Записывает в InfluenceTangentA значение InfluenceTangentB = ControlPointPathTangents[0]
349   Записывает в InfluencePctA значение InfluencePctB = ControlPoints[0].Percentage
352 Иначе
352   Если (PathPct >= 1.f)
354     Записывает в InfluenceTangentA значение InfluenceTangentB = ControlPointPathTangents[ControlPoints.Num() - 1]
355     Записывает в InfluencePctA значение InfluencePctB = ControlPoints[ControlPoints.Num() - 1].Percentage
358   Иначе
360     Цикл — for (int32 i = 0; i < ControlPoints.Num() - 1; ++i)
362       Если (PathPct < ControlPoints[i+1].StartTime)
364         Записывает в InfluenceTangentA значение ControlPointPathTangents[i]
365         Записывает в InfluencePctA значение ControlPoints[i].StartTime
367         Записывает в InfluenceTangentB значение ControlPointPathTangents[i+1]
368         Записывает в InfluencePctB значение ControlPoints[i+1].StartTime
369         Выходит из ближайшего цикла или switch — break;
376 Объявляет — float TotalWeight = InfluencePctB - InfluencePctA;
378 Если (FMath::IsNearlyZero(TotalWeight))
380   Возвращает (InfluenceTangentA + InfluenceTangentB).GetSafeNormal()
383 Объявляет — FVector InterpolatedTangent = (InfluenceTangentA * (1.f - (FMath::Abs(InfluencePctA - PathPct) / TotalWeight))) + (InfluenceTangentB * (1.f - (FMath::Abs(InfluencePctB - PathPct) / TotalWeight)));
386 Возвращает InterpolatedTangent.GetSafeNormal()
```

<a id="sym-273701"></a>

## UFollowPathMode::ComputeTangentFromPathPct

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 389 · function

```
FVector UFollowPathMode::ComputeTangentFromPathPct(const float PathPct,const FVector & BaseLocation) const
```

AST · строки 389–408

```
391 Если (ControlPoints.Num() > 1)
393   Объявляет — float PathPctAtNextPoint = 0.f;
395   Цикл — for (int32 i=0; i < ControlPoints.Num()-1; ++i)
397     Обновляет PathPctAtNextPoint операцией += с ControlPoints[i].Percentage
398     Если (PathPct < PathPctAtNextPoint)
400       Объявляет — const FVector FromPos = ControlPoints[i].PositionControlPoint + (ControlPoints[i].bPositionIsRelative ? BaseLocation : FVector::ZeroVector);
401       Объявляет — const FVector ToPos = ControlPoints[i+1].PositionControlPoint + (ControlPoints[i+1].bPositionIsRelative ? BaseLocation : FVector::ZeroVector);
403       Возвращает (ToPos-FromPos).GetSafeNormal()
407 Возвращает FVector::ForwardVector
```

<a id="sym-273702"></a>

## UFollowPathMode::PostEditChangeProperty

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 412 · function

```
void UFollowPathMode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 412–420

```
414 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
416 Если (ControlPoints.Num() != 0)
418   Вызывает UpdateControlPoints(true)
```

<a id="sym-273703"></a>

## FFollowPathState::Clone

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowPathMode.cpp, строка 428 · function

```
FMoverDataStructBase * FFollowPathState::Clone() const
```

AST · строки 428–432

```
430 Объявляет — FFollowPathState* CopyPtr = new FFollowPathState(*this);
431 Возвращает CopyPtr
```

<a id="sym-273704"></a>

## FollowSplineMode::Utils::Private::ComputeRangeInputValue

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 14 · function

```
float FollowSplineMode::Utils::Private::ComputeRangeInputValue(const USplineComponent * ControlSpline,FSplineOffsetRangeInput RangeOffsetInput)
```

AST · строки 14–38

```
16 Выбор ветви — switch (RangeOffsetInput.OffsetUnit)
18   Ветка ESplineOffsetUnit::Percentage
20     Возвращает FMath::Clamp(RangeOffsetInput.Value, 0.0f, 1.0f) * ControlSpline->Duration
22   Ветка ESplineOffsetUnit::DurationAbsoluteSeconds
24     Возвращает FMath::Clamp(RangeOffsetInput.Value, 0.0f, ControlSpline->Duration)
26   Ветка ESplineOffsetUnit::DistanceAbsolute
28     Объявляет — const float SplineTime = ControlSpline->GetTimeAtDistanceAlongSpline(RangeOffsetInput.Value);
29     Возвращает FMath::Clamp(SplineTime, 0.0f, ControlSpline->Duration)
31   Ветка default
33     Вызывает UE_LOGF(LogMover, Warning, "Unknown Spline Offset Unit")
34     Выходит из ближайшего цикла или switch — break;
37 Возвращает 0.0f
```

<a id="sym-273705"></a>

## UFollowSplineMode::UFollowSplineMode

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 42 · function

```
UFollowSplineMode::UFollowSplineMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–49

```
43 Инициализирует — : Super(ObjectInitializer), BehaviourType(EInterpToBehaviourType::OneShot), RotationType(EFollowSplineRotationType::FollowSplineTangent), StartOffset({.Value = 0.0f, .OffsetUnit = ESplineOffsetUnit::Percentage}), EndOffset({.Value = 1.0f, .OffsetUnit = ESplineOffsetUnit::Percentage })
48 Пустое тело функции.
```

<a id="sym-273706"></a>

## UFollowSplineMode::GenerateMove_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 51 · function

```
void UFollowSplineMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

AST · строки 51–54

```
52 Пустое тело функции.
```

<a id="sym-273707"></a>

## UFollowSplineMode::SimulationTick_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 56 · function

```
void UFollowSplineMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

AST · строки 56–149

```
58 Объявляет — const FMoverTickStartData& StartState = Params.StartState;
59 Объявляет — const FMovingComponentSet& MovingComps = Params.MovingComps;
61 Объявляет — const FMoverDefaultSyncState* StartingMoveState = StartState.SyncState.SyncStateCollection.FindDataByType<FMoverDefaultSyncState>();
62 Объявляет — const FFollowSplineState* StartingPathState = StartState.SyncState.SyncStateCollection.FindDataByType<FFollowSplineState>();
64 Объявляет — FMoverDefaultSyncState& OutputMoveState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FMoverDefaultSyncState>();
65 Объявляет — FFollowSplineState& OutputPathState = OutputState.SyncState.SyncStateCollection.FindOrAddMutableDataByType<FFollowSplineState>();
67 Объявляет — FVector StartingLocation = StartingMoveState->GetLocation_WorldSpace();
68 Объявляет — FRotator StartingOrientation = StartingMoveState->GetOrientation_WorldSpace();
70 Объявляет — const float DeltaSeconds = Params.TimeStep.StepMs * 0.001f;
72 Если (!ControlSpline)
74   Завершает вызов без значения
78 Записывает в StartReversedMultiplier значение StartReveresed ? -1 : 1
79 Записывает в StartOffsetSeconds значение FollowSplineMode::Utils::Private::ComputeRangeInputValue(ControlSpline, StartOffset)
80 Записывает в EndOffsetSeconds значение FollowSplineMode::Utils::Private::ComputeRangeInputValue(ControlSpline, EndOffset)
83 Если (!ensureMsgf(StartOffsetSeconds < EndOffsetSeconds, TEXT("StartOffset should be less than EndOffset. To reverse the direction use the bSplineFollowDirection property. Aborting.")))
85   Завершает вызов без значения
88 Записывает в FollowDuration значение EndOffsetSeconds - StartOffsetSeconds
90 Если (!StartingPathState || (StartingPathState && StartingPathState->CurrentSplineTime == -1.0f))
93   Обновляет CurrentSplineTime операцией += с DeltaSeconds
95 Иначе
97   Записывает в CurrentSplineTime значение StartingPathState->CurrentSplineTime + DeltaSeconds
98   Записывает в FollowDirectionMultiplier значение StartingPathState->CurrentDirectionMultiplier
101 Объявляет — float MeasuredSplineTime = CurrentSplineTime;
104 Если (InterpolationCurve)
106   Объявляет — const float CurrentSplinePct = FMath::Clamp(MeasuredSplineTime / FollowDuration, 0.0f, 1.0f);
107   Записывает в MeasuredSplineTime значение FollowDuration * FMath::Clamp(InterpolationCurve->GetFloatValue(CurrentSplinePct), 0.0f,1.0f)
111 Объявляет — float CustomFollowDuration = FollowDuration;
112 Если (CustomDurationSecondsOverride > 0.0f)
114   Записывает в CustomFollowDuration значение CustomDurationSecondsOverride
118 Объявляет — const float MappedSplineTime = FMath::GetMappedRangeValueClamped( FVector2f(0.0f, 2.0f * CustomFollowDuration), FVector2f(StartOffsetSeconds, EndOffsetSeconds + FollowDuration), MeasuredSplineTime);
124 Если (CanMove(MappedSplineTime))
127   Объявляет — const FTransform SplineTransform = GetTransformAtTime(MappedSplineTime, MovingComps.UpdatedComponent->GetComponentRotation());
128   Объявляет — const FVector MoveDelta = SplineTransform.GetLocation() - StartingLocation;
129   Объявляет — const FVector Velocity = DeltaSeconds > UE_SMALL_NUMBER ? MoveDelta / DeltaSeconds : FVector::ZeroVector;
131   Объявляет — FMovementRecord& MoveRecord = OutputState.MoveRecord;
132   Вызывает MoveRecord.SetDeltaSeconds(DeltaSeconds)
134   Объявляет — FHitResult MoveHitResult;
136   Вызывает UMovementUtils::TrySafeMoveUpdatedComponent(MovingComps, MoveDelta, SplineTransform.GetRotation(), true, MoveHitResult, ETeleportType::None, MoveRecord)
138   Вызывает UpdatePathState(OutputPathState)
139   Объявляет — FRotator NewRotation = MovingComps.UpdatedComponent->GetComponentRotation();
140   Объявляет — FVector AngularVelocityDegrees = UMovementUtils::ComputeAngularVelocityDegrees(StartingOrientation, NewRotation, DeltaSeconds);
143   Вызывает OutputMoveState.SetTransforms_WorldSpace(MovingComps.UpdatedComponent->GetComponentLocation(), NewRotation, Velocity, AngularVelocityDegrees, nullptr)
```

<a id="sym-273708"></a>

## UFollowSplineMode::SetControlSpline

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 151 · function

```
void UFollowSplineMode::SetControlSpline(const AActor * SplineProviderActor,FSplineOffsetRangeInput Offset)
```

AST · строки 151–167

```
153 Если (SplineProviderActor)
155   Если (USplineComponent* SplineComponent = SplineProviderActor->GetComponentByClass<USplineComponent>())
157     Объявляет — using namespace FollowSplineMode::Utils::Private;
158     Записывает в ControlSpline значение SplineComponent
160     Объявляет — const float StartOffsetTime = ComputeRangeInputValue(ControlSpline, StartOffset);
161     Объявляет — const float EndOffsetTime = ComputeRangeInputValue(ControlSpline, EndOffset);
162     Объявляет — const float InitialOffsetTime = ComputeRangeInputValue(ControlSpline, Offset);
164     Записывает в CurrentSplineTime значение FMath::Clamp(InitialOffsetTime, StartOffsetTime, EndOffsetTime) - StartOffsetTime
```

<a id="sym-273709"></a>

## UFollowSplineMode::OnRegistered

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 169 · function

```
void UFollowSplineMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

AST · строки 169–174

```
171 Вызывает Super::OnRegistered(ModeName, SimContext)
173 Вызывает ConfigureSplineData()
```

<a id="sym-273710"></a>

## UFollowSplineMode::ConfigureSplineData

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 176 · function

```
void UFollowSplineMode::ConfigureSplineData()
```

AST · строки 176–198

```
179 Если (ControlSpline)
181   Завершает вызов без значения
185 Объявляет — const UObject* OwnerObject = GetOuter();
186 Цикл с условием — while (OwnerObject != nullptr)
188   Если (const AActor* OwnerActor = Cast<const AActor>(OwnerObject))
190     Вызывает SetControlSpline(OwnerActor)
191     Выходит из ближайшего цикла или switch — break;
193   Иначе
195     Записывает в OwnerObject значение OwnerObject->GetOuter()
```

<a id="sym-273711"></a>

## UFollowSplineMode::GetTransformAtTime

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 200 · function

```
FTransform UFollowSplineMode::GetTransformAtTime(float MeasuredSplineTime,const FRotator & DefaultOrientation)
```

AST · строки 200–219

```
202 Объявляет — const float BehaviorSplineTime = ApplyBehaviorType(MeasuredSplineTime);
203 Объявляет — const float DirectionSplineTime = ApplyFollowDirection(BehaviorSplineTime);
205 Объявляет — FTransform SplineTransform = ControlSpline->GetTransformAtTime(DirectionSplineTime, ESplineCoordinateSpace::World, bConstantFollowVelocity);
206 Если (RotationType == EFollowSplineRotationType::NoRotation)
208   Объявляет — const FQuat RotationQuat(DefaultOrientation);
209   Вызывает SplineTransform.SetRotation(RotationQuat)
211 Иначе
211   Если (bOrientMoverToMovement)
213     Объявляет — const FVector Tangent = FMath::Sign(OrientationMultiplier * FollowDirectionMultiplier * StartReversedMultiplier) * ControlSpline->GetTangentAtTime(DirectionSplineTime, ESplineCoordinateSpace::World, bConstantFollowVelocity);
214     Объявляет — const FQuat Orientation = Tangent.ToOrientationQuat();
215     Вызывает SplineTransform.SetRotation(Orientation)
218 Возвращает SplineTransform
```

<a id="sym-273712"></a>

## UFollowSplineMode::ApplyBehaviorType

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 221 · function

```
float UFollowSplineMode::ApplyBehaviorType(float MeasuredSplineTime)
```

AST · строки 221–271

```
223 Выбор ветви — switch (BehaviourType)
225   Ветка EInterpToBehaviourType::OneShot_Reverse
227     Записывает в MeasuredSplineTime значение EndOffsetSeconds - MeasuredSplineTime + StartOffsetSeconds
228     Если (MeasuredSplineTime >= EndOffsetSeconds)
230       Записывает в MeasuredSplineTime значение EndOffsetSeconds
233     Если (bOrientMoverToMovement)
235       Записывает в OrientationMultiplier значение -1
237     Иначе
239       Записывает в OrientationMultiplier значение 1
241     Выходит из ближайшего цикла или switch — break;
243   Ветка EInterpToBehaviourType::Loop_Reset
245     Если (MeasuredSplineTime >= EndOffsetSeconds)
247       Записывает в MeasuredSplineTime значение StartOffsetSeconds
248       Записывает в CurrentSplineTime значение 0.0f
250     Выходит из ближайшего цикла или switch — break;
252   Ветка EInterpToBehaviourType::PingPong
254     Если (MeasuredSplineTime >= EndOffsetSeconds)
256       Записывает в FollowDirectionMultiplier значение -1
259     Если (MeasuredSplineTime >= EndOffsetSeconds + FollowDuration)
261       Записывает в bResetPingPong значение true
264   Ветка EInterpToBehaviourType::OneShot
266   Ветка default
267     Выходит из ближайшего цикла или switch — break;
270 Возвращает MeasuredSplineTime
```

<a id="sym-273713"></a>

## UFollowSplineMode::ApplyFollowDirection

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 273 · function

```
float UFollowSplineMode::ApplyFollowDirection(float MeasuredSplineTime)
```

AST · строки 273–292

```
276 Цикл с условием — while (MeasuredSplineTime < StartOffsetSeconds)
278   Обновляет MeasuredSplineTime операцией += с FollowDuration
280 Цикл с условием — while (MeasuredSplineTime > EndOffsetSeconds)
282   Обновляет MeasuredSplineTime операцией -= с FollowDuration
286 Если (FMath::Sign(FollowDirectionMultiplier * StartReversedMultiplier) < 0)
288   Записывает в MeasuredSplineTime значение EndOffsetSeconds - MeasuredSplineTime + StartOffsetSeconds
291 Возвращает MeasuredSplineTime
```

<a id="sym-273714"></a>

## UFollowSplineMode::UpdatePathState

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 294 · function

```
void UFollowSplineMode::UpdatePathState(FFollowSplineState & OutputPathState)
```

AST · строки 294–307

```
296 Если (bResetPingPong)
298   Записывает в OutputPathState.CurrentSplineTime значение 0.0f
299   Записывает в OutputPathState.CurrentDirectionMultiplier значение 1
300   Записывает в bResetPingPong значение false
302 Иначе
304   Записывает в OutputPathState.CurrentSplineTime значение CurrentSplineTime
305   Записывает в OutputPathState.CurrentDirectionMultiplier значение FollowDirectionMultiplier
```

<a id="sym-273715"></a>

## UFollowSplineMode::CanMove

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 309 · function

```
bool UFollowSplineMode::CanMove(float MeasuredSplineTime) const
```

AST · строки 309–328

```
311 Выбор ветви — switch (BehaviourType)
313   Ветка EInterpToBehaviourType::Loop_Reset
315   Ветка EInterpToBehaviourType::PingPong
317     Возвращает true
319   Ветка EInterpToBehaviourType::OneShot_Reverse
321   Ветка EInterpToBehaviourType::OneShot
323   Ветка default
324     Выходит из ближайшего цикла или switch — break;
327 Возвращает (StartOffsetSeconds <= MeasuredSplineTime) && (MeasuredSplineTime <= EndOffsetSeconds)
```

<a id="sym-273716"></a>

## FFollowSplineState::Clone

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MovementBases/FollowSplineMode.cpp, строка 330 · function

```
FMoverDataStructBase * FFollowSplineState::Clone() const
```

AST · строки 330–334

```
332 Объявляет — FFollowSplineState* CopyPtr = new FFollowSplineState(*this);
333 Возвращает CopyPtr
```

<a id="sym-273717"></a>

## AMoverExamplesCharacter::AMoverExamplesCharacter

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 20 · function

```
AMoverExamplesCharacter::AMoverExamplesCharacter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–37

```
21 Инициализирует — : Super(ObjectInitializer) , NavMoverComponent(nullptr)
24 Записывает в PrimaryActorTick.bCanEverTick значение true
26 Вызывает SetReplicatingMovement(false)
28 Объявляет — auto IsImplementedInBlueprint = [](const UFunction* Func) -> bool { return Func && ensure(Func->GetOuter()) && Func->GetOuter()->IsA(UBlueprintGeneratedClass::StaticClass()); };
34 Объявляет — static FName ProduceInputBPFuncName = FName(TEXT("OnProduceInputInBlueprint"));
35 Объявляет — UFunction* ProduceInputFunction = GetClass()->FindFunctionByName(ProduceInputBPFuncName);
36 Записывает в bHasProduceInputinBpFunc значение IsImplementedInBlueprint(ProduceInputFunction)
```

<a id="sym-273718"></a>

## AMoverExamplesCharacter::AMoverExamplesCharacter::__anonb46f19510102

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 29 · function

```
bool AMoverExamplesCharacter::AMoverExamplesCharacter::__anonb46f19510102(const UFunction* Func)
```

Лямбда AST · строки 29–32

```
28 Захват лямбды — []
30 Возвращает Func && ensure(Func->GetOuter()) && Func->GetOuter()->IsA(UBlueprintGeneratedClass::StaticClass())
```

<a id="sym-273719"></a>

## AMoverExamplesCharacter::PostInitializeComponents

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 39 · function

```
void AMoverExamplesCharacter::PostInitializeComponents()
```

AST · строки 39–52

```
41 Вызывает Super::PostInitializeComponents()
43 Записывает в CharacterMotionComponent значение FindComponentByClass<UCharacterMoverComponent>()
45 Если (CharacterMotionComponent)
47   Если (USceneComponent* UpdatedComponent = CharacterMotionComponent->GetUpdatedComponent())
49     Вызывает UpdatedComponent->SetCanEverAffectNavigation(bCanAffectNavigationGeneration)
```

<a id="sym-273720"></a>

## AMoverExamplesCharacter::Tick

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 55 · function

```
void AMoverExamplesCharacter::Tick(float DeltaTime)
```

AST · строки 55–75

```
57 Вызывает Super::Tick(DeltaTime)
63 Если (APlayerController* PC = Cast<APlayerController>(GetController()))
66   Объявляет — static float LookRateYaw = 100.f;
67   Объявляет — static float LookRatePitch = 100.f;
69   Вызывает PC->AddYawInput(CachedLookInput.Yaw * LookRateYaw * DeltaTime)
70   Вызывает PC->AddPitchInput(-CachedLookInput.Pitch * LookRatePitch * DeltaTime)
74 Записывает в CachedLookInput значение FRotator::ZeroRotator
```

<a id="sym-273721"></a>

## AMoverExamplesCharacter::BeginPlay

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 77 · function

```
void AMoverExamplesCharacter::BeginPlay()
```

AST · строки 77–88

```
79 Вызывает Super::BeginPlay()
81 Если (APlayerController* PC = Cast<APlayerController>(GetController()))
83   Записывает в PC->PlayerCameraManager->ViewPitchMax значение 89.0f
84   Записывает в PC->PlayerCameraManager->ViewPitchMin значение -89.0f
87 Записывает в NavMoverComponent значение FindComponentByClass<UNavMoverComponent>()
```

<a id="sym-273722"></a>

## AMoverExamplesCharacter::SetupPlayerInputComponent

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 91 · function

```
void AMoverExamplesCharacter::SetupPlayerInputComponent(UInputComponent * PlayerInputComponent)
```

AST · строки 91–106

```
93 Вызывает Super::SetupPlayerInputComponent(PlayerInputComponent)
96 Если (UEnhancedInputComponent* Input = Cast<UEnhancedInputComponent>(PlayerInputComponent))
98   Вызывает Input->BindAction(MoveInputAction, ETriggerEvent::Triggered, this, &AMoverExamplesCharacter::OnMoveTriggered)
99   Вызывает Input->BindAction(MoveInputAction, ETriggerEvent::Completed, this, &AMoverExamplesCharacter::OnMoveCompleted)
100   Вызывает Input->BindAction(LookInputAction, ETriggerEvent::Triggered, this, &AMoverExamplesCharacter::OnLookTriggered)
101   Вызывает Input->BindAction(LookInputAction, ETriggerEvent::Completed, this, &AMoverExamplesCharacter::OnLookCompleted)
102   Вызывает Input->BindAction(JumpInputAction, ETriggerEvent::Started, this, &AMoverExamplesCharacter::OnJumpStarted)
103   Вызывает Input->BindAction(JumpInputAction, ETriggerEvent::Completed, this, &AMoverExamplesCharacter::OnJumpReleased)
104   Вызывает Input->BindAction(FlyInputAction, ETriggerEvent::Triggered, this, &AMoverExamplesCharacter::OnFlyTriggered)
```

<a id="sym-273723"></a>

## AMoverExamplesCharacter::GetNavAgentLocation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 109 · function

```
FVector AMoverExamplesCharacter::GetNavAgentLocation() const
```

AST · строки 109–125

```
111 Объявляет — FVector AgentLocation = FNavigationSystem::InvalidLocation;
112 Объявляет — const USceneComponent* UpdatedComponent = CharacterMotionComponent ? CharacterMotionComponent->GetUpdatedComponent() : nullptr;
114 Если (NavMoverComponent)
116   Записывает в AgentLocation значение NavMoverComponent->GetFeetLocation()
119 Если (FNavigationSystem::IsValidLocation(AgentLocation) == false && UpdatedComponent != nullptr)
121   Записывает в AgentLocation значение UpdatedComponent->GetComponentLocation() - FVector(0,0,UpdatedComponent->Bounds.BoxExtent.Z)
124 Возвращает AgentLocation
```

<a id="sym-273724"></a>

## AMoverExamplesCharacter::UpdateNavigationRelevance

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 127 · function

```
void AMoverExamplesCharacter::UpdateNavigationRelevance()
```

AST · строки 127–136

```
129 Если (CharacterMotionComponent)
131   Если (USceneComponent* UpdatedComponent = CharacterMotionComponent->GetUpdatedComponent())
133     Вызывает UpdatedComponent->SetCanEverAffectNavigation(bCanAffectNavigationGeneration)
```

<a id="sym-273725"></a>

## AMoverExamplesCharacter::ProduceInput_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 138 · function

```
void AMoverExamplesCharacter::ProduceInput_Implementation(int32 SimTimeMs,FMoverInputCmdContext & InputCmdResult)
```

AST · строки 138–146

```
140 Вызывает OnProduceInput((float)SimTimeMs, InputCmdResult)
142 Если (bHasProduceInputinBpFunc)
144   Записывает в InputCmdResult значение OnProduceInputInBlueprint((float)SimTimeMs, InputCmdResult)
```

<a id="sym-273726"></a>

## AMoverExamplesCharacter::OnProduceInput

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 149 · function

```
void AMoverExamplesCharacter::OnProduceInput(float DeltaMs,FMoverInputCmdContext & OutInputCmd)
```

AST · строки 149–302

```
164 Объявляет — FCharacterDefaultInputs& CharacterInputs = OutInputCmd.InputCollection.FindOrAddMutableDataByType<FCharacterDefaultInputs>();
166 Если (GetController() == nullptr)
168   Если (GetLocalRole() == ENetRole::ROLE_Authority && GetRemoteRole() == ENetRole::ROLE_SimulatedProxy)
170     Объявляет — static const FCharacterDefaultInputs DoNothingInput;
172     Записывает в CharacterInputs значение DoNothingInput
176   Завершает вызов без значения
179 Если (USpringArmComponent* SpringComp = FindComponentByClass<USpringArmComponent>())
182   Записывает в SpringComp->bUsePawnControlRotation значение true
185 Записывает в CharacterInputs.ControlRotation значение FRotator::ZeroRotator
187 Объявляет — APlayerController* PC = Cast<APlayerController>(GetController());
188 Если (PC)
190   Записывает в CharacterInputs.ControlRotation значение PC->GetControlRotation()
193 Объявляет — bool bRequestedNavMovement = false;
194 Если (NavMoverComponent)
196   Записывает в bRequestedNavMovement значение NavMoverComponent->ConsumeNavMovementData(CachedMoveInputIntent, CachedMoveInputVelocity)
200 Объявляет — bool bUsingInputIntentForMove = CachedMoveInputVelocity.IsZero();
202 Если (bUsingInputIntentForMove)
204   Объявляет — const FVector FinalDirectionalIntent = CharacterInputs.ControlRotation.RotateVector(CachedMoveInputIntent);
205   Вызывает CharacterInputs.SetMoveInput(EMoveInputType::DirectionalIntent, FinalDirectionalIntent)
207 Иначе
209   Вызывает CharacterInputs.SetMoveInput(EMoveInputType::Velocity, CachedMoveInputVelocity)
213 Если (bRequestedNavMovement)
215   Записывает в CachedMoveInputIntent значение FVector::ZeroVector
216   Записывает в CachedMoveInputVelocity значение FVector::ZeroVector
219 Объявляет — static float RotationMagMin(1e-3f);
221 Объявляет — const bool bHasAffirmativeMoveInput = (CharacterInputs.GetMoveInput().Size() >= RotationMagMin);
224 Записывает в CharacterInputs.OrientationIntent значение FVector::ZeroVector
227 Если (bHasAffirmativeMoveInput)
229   Если (bOrientRotationToMovement)
232     Записывает в CharacterInputs.OrientationIntent значение CharacterInputs.GetMoveInput().GetSafeNormal()
234   Иначе
237     Записывает в CharacterInputs.OrientationIntent значение CharacterInputs.ControlRotation.Vector().GetSafeNormal()
240   Записывает в LastAffirmativeOrientationIntent значение CharacterInputs.OrientationIntent
242 Иначе
242   Если (bMaintainLastInputOrientation)
245     Записывает в CharacterInputs.OrientationIntent значение LastAffirmativeOrientationIntent
248 Записывает в CharacterInputs.bIsJumpPressed значение bIsJumpPressed
249 Записывает в CharacterInputs.bIsJumpJustPressed значение bIsJumpJustPressed
251 Если (bShouldToggleFlying)
253   Если (!bIsFlyingActive)
255     Записывает в CharacterInputs.SuggestedMovementMode значение DefaultModeNames::Flying
257   Иначе
259     Записывает в CharacterInputs.SuggestedMovementMode значение DefaultModeNames::Falling
262   Записывает в bIsFlyingActive значение !bIsFlyingActive
264 Иначе
266   Записывает в CharacterInputs.SuggestedMovementMode значение NAME_None
270 Записывает в CharacterInputs.bUsingMovementBase значение false
272 Если (bUseBaseRelativeMovement)
274   Если (const UCharacterMoverComponent* MoverComp = GetComponentByClass<UCharacterMoverComponent>())
276     Если (UPrimitiveComponent* MovementBase = MoverComp->GetMovementBase())
278       Объявляет — FName MovementBaseBoneName = MoverComp->GetMovementBaseBoneName();
280       Объявляет — FVector RelativeMoveInput, RelativeOrientDir;
282       Вызывает UBasedMovementUtils::TransformWorldDirectionToBased(MovementBase, MovementBaseBoneName, CharacterInputs.GetMoveInput(), RelativeMoveInput)
283       Вызывает UBasedMovementUtils::TransformWorldDirectionToBased(MovementBase, MovementBaseBoneName, CharacterInputs.OrientationIntent, RelativeOrientDir)
285       Вызывает CharacterInputs.SetMoveInput(CharacterInputs.GetMoveInputType(), RelativeMoveInput)
286       Записывает в CharacterInputs.OrientationIntent значение RelativeOrientDir
288       Записывает в CharacterInputs.bUsingMovementBase значение true
289       Записывает в CharacterInputs.MovementBase значение MovementBase
290       Записывает в CharacterInputs.MovementBaseBoneName значение MovementBaseBoneName
299 Записывает в bIsJumpJustPressed значение false
300 Записывает в bShouldToggleFlying значение false
```

<a id="sym-273727"></a>

## AMoverExamplesCharacter::OnMoveTriggered

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 304 · function

```
void AMoverExamplesCharacter::OnMoveTriggered(const FInputActionValue & Value)
```

AST · строки 304–310

```
306 Объявляет — const FVector MovementVector = Value.Get<FVector>();
307 Записывает в CachedMoveInputIntent.X значение FMath::Clamp(MovementVector.X, -1.0f, 1.0f)
308 Записывает в CachedMoveInputIntent.Y значение FMath::Clamp(MovementVector.Y, -1.0f, 1.0f)
309 Записывает в CachedMoveInputIntent.Z значение FMath::Clamp(MovementVector.Z, -1.0f, 1.0f)
```

<a id="sym-273728"></a>

## AMoverExamplesCharacter::OnMoveCompleted

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 312 · function

```
void AMoverExamplesCharacter::OnMoveCompleted(const FInputActionValue & Value)
```

Выполняет присваивание CachedMoveInputIntent из FVector::ZeroVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–315

```
314 Записывает в CachedMoveInputIntent значение FVector::ZeroVector
```

<a id="sym-273729"></a>

## AMoverExamplesCharacter::OnLookTriggered

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 317 · function

```
void AMoverExamplesCharacter::OnLookTriggered(const FInputActionValue & Value)
```

AST · строки 317–322

```
319 Объявляет — const FVector2D LookVector = Value.Get<FVector2D>();
320 Записывает в CachedLookInput.Yaw значение CachedTurnInput.Yaw = FMath::Clamp(LookVector.X, -1.0f, 1.0f)
321 Записывает в CachedLookInput.Pitch значение CachedTurnInput.Pitch = FMath::Clamp(LookVector.Y, -1.0f, 1.0f)
```

<a id="sym-273730"></a>

## AMoverExamplesCharacter::OnLookCompleted

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 324 · function

```
void AMoverExamplesCharacter::OnLookCompleted(const FInputActionValue & Value)
```

AST · строки 324–328

```
326 Записывает в CachedLookInput значение FRotator::ZeroRotator
327 Записывает в CachedTurnInput значение FRotator::ZeroRotator
```

<a id="sym-273731"></a>

## AMoverExamplesCharacter::OnJumpStarted

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 330 · function

```
void AMoverExamplesCharacter::OnJumpStarted(const FInputActionValue & Value)
```

AST · строки 330–334

```
332 Записывает в bIsJumpJustPressed значение !bIsJumpPressed
333 Записывает в bIsJumpPressed значение true
```

<a id="sym-273732"></a>

## AMoverExamplesCharacter::OnJumpReleased

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 336 · function

```
void AMoverExamplesCharacter::OnJumpReleased(const FInputActionValue & Value)
```

AST · строки 336–340

```
338 Записывает в bIsJumpPressed значение false
339 Записывает в bIsJumpJustPressed значение false
```

<a id="sym-273733"></a>

## AMoverExamplesCharacter::OnFlyTriggered

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesCharacter.cpp, строка 342 · function

```
void AMoverExamplesCharacter::OnFlyTriggered(const FInputActionValue & Value)
```

Выполняет присваивание bShouldToggleFlying из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 342–345

```
344 Записывает в bShouldToggleFlying значение true
```

<a id="sym-273734"></a>

## AMoverExamplesGameMode::AMoverExamplesGameMode

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesGameMode.cpp, строка 9 · function

```
AMoverExamplesGameMode::AMoverExamplesGameMode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в GameStateClass значение AMoverExamplesGameState::StaticClass()
```

<a id="sym-273735"></a>

## AMoverExamplesGameMode::ChoosePlayerStart_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesGameMode.cpp, строка 15 · function

```
AActor * AMoverExamplesGameMode::ChoosePlayerStart_Implementation(AController * Player)
```

AST · строки 15–46

```
17 Объявляет — TArray<APlayerStart*> ClearPlayerStarts;
19 Объявляет — APlayerStart* BestPS = nullptr;
21 Цикл — for (TActorIterator<APlayerStart> It(GetWorld()); It; ++It)
23   Объявляет — APlayerStart* CandidatePS = *It;
24   Если (CandidatePS->IsA<APlayerStartPIE>())
27     Записывает в BestPS значение CandidatePS
28     Выходит из ближайшего цикла или switch — break;
30   Иначе
32     Если (CanPlayerPawnFit(CandidatePS, Player))
34       Вызывает ClearPlayerStarts.Add(CandidatePS)
39 Если (BestPS == nullptr && ClearPlayerStarts.Num() > 0)
41   Записывает в BestPS значение ClearPlayerStarts[FMath::RandHelper(ClearPlayerStarts.Num())]
41   Операция — ;
45 Возвращает BestPS ? BestPS : Super::ChoosePlayerStart_Implementation(Player)
```

<a id="sym-273736"></a>

## AMoverExamplesGameMode::CanPlayerPawnFit

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesGameMode.cpp, строка 50 · function

```
bool AMoverExamplesGameMode::CanPlayerPawnFit(const APlayerStart * SpawnPoint,const AController * Player) const
```

AST · строки 50–68

```
52 Объявляет — APawn* MyDefaultPawn = DefaultPawnClass->GetDefaultObject<APawn>();
54 Объявляет — static constexpr float OtherPawnCheckRadiusSq = 60.f * 60.f;
56 Объявляет — const FVector SpawnLocation = SpawnPoint->GetActorLocation();
58 Перебор — for (APawn* OtherPawn : TActorRange<APawn>(GetWorld()))
60   Если (OtherPawn != MyDefaultPawn && FVector::DistSquared(SpawnLocation, OtherPawn->GetActorLocation()) < OtherPawnCheckRadiusSq)
63     Возвращает false
67 Возвращает true
```

<a id="sym-273737"></a>

## FMoverExamplesModule::StartupModule

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesModule.cpp, строка 7 · function

```
void FMoverExamplesModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-273738"></a>

## FMoverExamplesModule::ShutdownModule

Plugins/Experimental/MoverExamples/Source/MoverExamples/Private/MoverExamplesModule.cpp, строка 12 · function

```
void FMoverExamplesModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-273739"></a>

## FMoverExampleAbilityInputs::GENERATED_USTRUCT_BODY

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/AbilityInputs.h, строка 13 · prototype

```
FMoverExampleAbilityInputs::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-273740"></a>

## FMoverExampleAbilityInputs::ShouldReconcile

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/AbilityInputs.h, строка 31 · function

```
bool FMoverExampleAbilityInputs::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 31–39

```
33 Объявляет — const FMoverExampleAbilityInputs& TypedAuthority = static_cast<const FMoverExampleAbilityInputs&>(AuthorityState);
34 Возвращает (TypedAuthority.bIsDashJustPressed != bIsDashJustPressed) || (TypedAuthority.bIsAimPressed != bIsAimPressed) || (TypedAuthority.bIsVaultJustPressed != bIsVaultJustPressed) || (TypedAuthority.bWantsToStartZiplining != bWantsToStartZiplining) || (TypedAuthority.bWantsToBeCrouched != bWantsToBeCrouched)
```

<a id="sym-273741"></a>

## FMoverExampleAbilityInputs::Interpolate

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/AbilityInputs.h, строка 41 · function

```
void FMoverExampleAbilityInputs::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float LerpFactor)
```

AST · строки 41–57

```
43 Объявляет — const FMoverExampleAbilityInputs& FromInputs = static_cast<const FMoverExampleAbilityInputs&>(From);
44 Объявляет — const FMoverExampleAbilityInputs& ToInputs = static_cast<const FMoverExampleAbilityInputs&>(To);
49 Записывает в bIsDashJustPressed значение FromInputs.bIsDashJustPressed | ToInputs.bIsDashJustPressed
50 Записывает в bIsVaultJustPressed значение FromInputs.bIsVaultJustPressed | ToInputs.bIsVaultJustPressed
51 Записывает в bWantsToStartZiplining значение FromInputs.bWantsToStartZiplining | ToInputs.bWantsToStartZiplining
54 Объявляет — const FMoverExampleAbilityInputs& SourceInputs = (LerpFactor < 0.5f) ? FromInputs : ToInputs;
55 Записывает в bIsAimPressed значение SourceInputs.bIsAimPressed
56 Записывает в bWantsToBeCrouched значение SourceInputs.bWantsToBeCrouched
```

<a id="sym-273742"></a>

## FMoverExampleAbilityInputs::Merge

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/AbilityInputs.h, строка 59 · function

```
void FMoverExampleAbilityInputs::Merge(const FMoverDataStructBase & From)
```

AST · строки 59–68

```
61 Объявляет — const FMoverExampleAbilityInputs& TypedFrom = static_cast<const FMoverExampleAbilityInputs&>(From);
63 Обновляет bIsDashJustPressed операцией |= с TypedFrom.bIsDashJustPressed
64 Обновляет bIsAimPressed операцией |= с TypedFrom.bIsAimPressed
65 Обновляет bIsVaultJustPressed операцией |= с TypedFrom.bIsVaultJustPressed
66 Обновляет bWantsToStartZiplining операцией |= с TypedFrom.bWantsToStartZiplining
67 Обновляет bWantsToBeCrouched операцией |= с TypedFrom.bWantsToBeCrouched
```

<a id="sym-273743"></a>

## FMoverExampleAbilityInputs::Clone

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/AbilityInputs.h, строка 71 · function

```
FMoverDataStructBase * FMoverExampleAbilityInputs::Clone() const
```

AST · строки 71–76

```
74 Объявляет — FMoverExampleAbilityInputs* CopyPtr = new FMoverExampleAbilityInputs(*this);
75 Возвращает CopyPtr
```

<a id="sym-273744"></a>

## FMoverExampleAbilityInputs::NetSerialize

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/AbilityInputs.h, строка 78 · function

```
bool FMoverExampleAbilityInputs::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 78–90

```
80 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
82 Вызывает Ar.SerializeBits(&bIsDashJustPressed, 1)
83 Вызывает Ar.SerializeBits(&bIsAimPressed, 1)
84 Вызывает Ar.SerializeBits(&bIsVaultJustPressed, 1)
85 Вызывает Ar.SerializeBits(&bWantsToStartZiplining, 1)
86 Вызывает Ar.SerializeBits(&bWantsToBeCrouched, 1)
88 Записывает в bOutSuccess значение true
89 Возвращает true
```

<a id="sym-273745"></a>

## FMoverExampleAbilityInputs::GetScriptStruct

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/AbilityInputs.h, строка 92 · function

```
UScriptStruct * FMoverExampleAbilityInputs::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает StaticStruct()
```

<a id="sym-273746"></a>

## FMoverExampleAbilityInputs::ToString

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/AbilityInputs.h, строка 94 · function

```
void FMoverExampleAbilityInputs::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 94–102

```
96 Вызывает Super::ToString(Out)
97 Вызывает Out.Appendf("bIsDashJustPressed: %i\n", bIsDashJustPressed)
98 Вызывает Out.Appendf("bIsAimPressed: %i\n", bIsAimPressed)
99 Вызывает Out.Appendf("bIsVaultJustPressed: %i\n", bIsVaultJustPressed)
100 Вызывает Out.Appendf("bWantsToStartZiplining: %i\n", bWantsToStartZiplining)
101 Вызывает Out.Appendf("bWantsToBeCrouched: %i\n", bWantsToBeCrouched)
```

<a id="sym-273747"></a>

## FMoverExampleAbilityInputs::AddReferencedObjects

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/AbilityInputs.h, строка 104 · function

```
void FMoverExampleAbilityInputs::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-273748"></a>

## UMoverExampleAbilityInputsLibrary::GetMoverExampleAbilityInputs

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/AbilityInputs.h, строка 114 · function

```
FMoverExampleAbilityInputs UMoverExampleAbilityInputsLibrary::GetMoverExampleAbilityInputs(const FMoverDataCollection & FromCollection)
```

AST · строки 114–122

```
116 Если (const FMoverExampleAbilityInputs* FoundInputs = FromCollection.FindDataByType<FMoverExampleAbilityInputs>())
118   Возвращает *FoundInputs
121 Возвращает FMoverExampleAbilityInputs()
```

<a id="sym-273749"></a>

## IZipline::GetStartComponent

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZiplineInterface.h, строка 26 · prototype

```
USceneComponent * IZipline::GetStartComponent()
```

Явное объявление · строки 26–26

```
26 Событие IZipline::GetStartComponent допускает переопределение в Blueprint. Нативная точка реализации — GetStartComponent_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-273750"></a>

## IZipline::GetEndComponent

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZiplineInterface.h, строка 29 · prototype

```
USceneComponent * IZipline::GetEndComponent()
```

Явное объявление · строки 29–29

```
29 Событие IZipline::GetEndComponent допускает переопределение в Blueprint. Нативная точка реализации — GetEndComponent_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-273751"></a>

## UZipliningMode::GenerateMove_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningMode.h, строка 23 · prototype

```
void UZipliningMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273685)

<a id="sym-273752"></a>

## UZipliningMode::SimulationTick_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningMode.h, строка 24 · prototype

```
void UZipliningMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0274.md#sym-273686)

<a id="sym-273753"></a>

## FZipliningState::GENERATED_USTRUCT_BODY

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningMode.h, строка 36 · prototype

```
FZipliningState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-273754"></a>

## FZipliningState::FZipliningState

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningMode.h, строка 41 · function

```
FZipliningState::FZipliningState()
```

AST · строки 41–44

```
42 Инициализирует — : bIsMovingAtoB(true)
43 Пустое тело функции.
```

<a id="sym-273755"></a>

## FZipliningState::Clone

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningMode.h, строка 46 · prototype

```
FMoverDataStructBase * FZipliningState::Clone() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273679)

<a id="sym-273756"></a>

## FZipliningState::NetSerialize

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningMode.h, строка 47 · prototype

```
bool FZipliningState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0274.md#sym-273680)

<a id="sym-273757"></a>

## FZipliningState::GetScriptStruct

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningMode.h, строка 48 · function

```
UScriptStruct * FZipliningState::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает StaticStruct()
```

<a id="sym-273758"></a>

## FZipliningState::ToString

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningMode.h, строка 49 · prototype

```
void FZipliningState::ToString(FAnsiStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273681)

<a id="sym-273759"></a>

## FZipliningState::ShouldReconcile

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningMode.h, строка 50 · prototype

```
bool FZipliningState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273682)

<a id="sym-273760"></a>

## FZipliningState::Interpolate

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningMode.h, строка 51 · prototype

```
void FZipliningState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

[Разбор связанной реализации](symbols-0274.md#sym-273683)

<a id="sym-273761"></a>

## UZiplineStartTransition::Evaluate_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningTransitions.h, строка 19 · prototype

```
FTransitionEvalResult UZiplineStartTransition::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273688)

<a id="sym-273762"></a>

## UZiplineEndTransition::Evaluate_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningTransitions.h, строка 34 · prototype

```
FTransitionEvalResult UZiplineEndTransition::Evaluate_Implementation(const FSimulationTickParams & Params) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273690)

<a id="sym-273763"></a>

## UZiplineEndTransition::Trigger_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/CharacterVariants/Ziplining/ZipliningTransitions.h, строка 35 · prototype

```
void UZiplineEndTransition::Trigger_Implementation(const FSimulationTickParams & Params)
```

[Разбор связанной реализации](symbols-0274.md#sym-273691)

<a id="sym-273764"></a>

## UFollowPathMode::GenerateMove_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 39 · prototype

```
void UFollowPathMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273693)

<a id="sym-273765"></a>

## UFollowPathMode::SimulationTick_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 40 · prototype

```
void UFollowPathMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0274.md#sym-273694)

<a id="sym-273766"></a>

## UFollowPathMode::Activate

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 42 · prototype

```
void UFollowPathMode::Activate(const FMoverEventContext & Context,FName PrevModeName,const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,FMoverSyncState * OutSyncState,FMoverAuxStateContext * OutAuxState)
```

[Разбор связанной реализации](symbols-0274.md#sym-273695)

<a id="sym-273767"></a>

## UFollowPathMode::UpdateControlPoints

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 64 · prototype

```
void UFollowPathMode::UpdateControlPoints(bool InForceUpdate)
```

[Разбор связанной реализации](symbols-0274.md#sym-273696)

Комментарий исходника

```
Update the control points. Adjusts the positions of there are any actor control points as well as updating the spline type
```

<a id="sym-273768"></a>

## UFollowPathMode::CalculateNewPathPct

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 67 · prototype

```
float UFollowPathMode::CalculateNewPathPct(float InPathPct,float InDirectionMod,float InDeltaSecs,bool & OutStopped,float & OutTimeRemainder,float & OutNewDirectionMod) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273697)

Комментарий исходника

```
Based on current path pct + direction + time step, find the next path pct, possibly stopping or changing direction mid-step
```

<a id="sym-273769"></a>

## UFollowPathMode::ComputeMoveDelta

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 70 · prototype

```
FVector UFollowPathMode::ComputeMoveDelta(const FVector CurrentPos,const FVector BaseLocation,const float TargetPathPos) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273698)

Комментарий исходника

```
Find the necessary move delta to get onto path at a certain pct, based on current location
```

<a id="sym-273770"></a>

## UFollowPathMode::ComputeMoveOrientation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 72 · prototype

```
FRotator UFollowPathMode::ComputeMoveOrientation(const float TargetPathPos,const FVector & BaseLocation,FRotator DefaultOrientation) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273699)

<a id="sym-273771"></a>

## UFollowPathMode::ComputeInterpolatedTangentFromPathPct

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 74 · prototype

```
FVector UFollowPathMode::ComputeInterpolatedTangentFromPathPct(const float PathPct) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273700)

<a id="sym-273772"></a>

## UFollowPathMode::ComputeTangentFromPathPct

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 76 · prototype

```
FVector UFollowPathMode::ComputeTangentFromPathPct(const float PathPct,const FVector & BaseLocation) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273701)

<a id="sym-273773"></a>

## UFollowPathMode::PostEditChangeProperty

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 80 · prototype

```
void UFollowPathMode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0274.md#sym-273702)

Комментарий исходника

```
~ Begin UObject Interface.
```

<a id="sym-273774"></a>

## FFollowPathState::GENERATED_USTRUCT_BODY

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 99 · prototype

```
FFollowPathState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-273775"></a>

## FFollowPathState::FFollowPathState

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 107 · function

```
FFollowPathState::FFollowPathState()
```

AST · строки 107–112

```
108 Инициализирует — : BaseLocation(FVector::ZeroVector) , CurrentPathPos(-1.0f) , CurrentDirectionMod(1.0f)
111 Пустое тело функции.
```

<a id="sym-273776"></a>

## FFollowPathState::HasValidPathState

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 114 · function

```
bool FFollowPathState::HasValidPathState() const
```

AST · строки 114–114

```
114 Возвращает (CurrentPathPos >= 0.0f)
```

<a id="sym-273777"></a>

## FFollowPathState::Clone

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 116 · prototype

```
FMoverDataStructBase * FFollowPathState::Clone() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273703)

<a id="sym-273778"></a>

## FFollowPathState::NetSerialize

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 119 · function

```
bool FFollowPathState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 119–129

```
121 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
123 Операция — Ar << BaseLocation
124 Операция — Ar << CurrentPathPos
125 Операция — Ar << CurrentDirectionMod
127 Записывает в bOutSuccess значение true
128 Возвращает true
```

<a id="sym-273779"></a>

## FFollowPathState::GetScriptStruct

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 131 · function

```
UScriptStruct * FFollowPathState::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает StaticStruct()
```

<a id="sym-273780"></a>

## FFollowPathState::ToString

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 133 · function

```
void FFollowPathState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 133–140

```
135 Вызывает Super::ToString(Out)
137 Вызывает Out.Appendf("BaseLocation: %s\n", *BaseLocation.ToCompactString())
138 Вызывает Out.Appendf("CurrentPathPos: %.2f\n", CurrentPathPos)
139 Вызывает Out.Appendf("CurrentDirectionMod: %.1f\n", CurrentDirectionMod)
```

<a id="sym-273781"></a>

## FFollowPathState::ShouldReconcile

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 142 · function

```
bool FFollowPathState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 142–149

```
144 Объявляет — const FFollowPathState* AuthoritySyncState = static_cast<const FFollowPathState*>(&AuthorityState);
146 Возвращает !FVector::PointsAreSame(BaseLocation, AuthoritySyncState->BaseLocation) || !FMath::IsNearlyEqual(CurrentPathPos, AuthoritySyncState->CurrentPathPos) || !FMath::IsNearlyEqual(CurrentDirectionMod, AuthoritySyncState->CurrentDirectionMod)
```

<a id="sym-273782"></a>

## FFollowPathState::Interpolate

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowPathMode.h, строка 151 · function

```
void FFollowPathState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 151–159

```
153 Объявляет — const FFollowPathState* FromState = static_cast<const FFollowPathState*>(&From);
154 Объявляет — const FFollowPathState* ToState = static_cast<const FFollowPathState*>(&To);
156 Записывает в BaseLocation значение ToState->BaseLocation
157 Записывает в CurrentPathPos значение FMath::Lerp(FromState->CurrentPathPos, ToState->CurrentPathPos, Pct)
158 Записывает в CurrentDirectionMod значение ToState->CurrentDirectionMod
```

<a id="sym-273783"></a>

## UFollowSplineMode::GenerateMove_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 58 · prototype

```
void UFollowSplineMode::GenerateMove_Implementation(const FMoverSimContext & SimContext,const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,FProposedMove & OutProposedMove) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273706)

<a id="sym-273784"></a>

## UFollowSplineMode::SimulationTick_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 60 · prototype

```
void UFollowSplineMode::SimulationTick_Implementation(const FSimulationTickParams & Params,FMoverTickEndData & OutputState)
```

[Разбор связанной реализации](symbols-0274.md#sym-273707)

<a id="sym-273785"></a>

## UFollowSplineMode::SetControlSpline

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 63 · prototype

```
void UFollowSplineMode::SetControlSpline(const AActor * SplineProviderActor,FSplineOffsetRangeInput Offset=FSplineOffsetRangeInput ())
```

[Разбор связанной реализации](symbols-0274.md#sym-273708)

<a id="sym-273786"></a>

## UFollowSplineMode::OnRegistered

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 102 · prototype

```
void UFollowSplineMode::OnRegistered(const FName ModeName,const FMoverSimContext & SimContext)
```

[Разбор связанной реализации](symbols-0274.md#sym-273709)

<a id="sym-273787"></a>

## UFollowSplineMode::ConfigureSplineData

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 104 · prototype

```
void UFollowSplineMode::ConfigureSplineData()
```

[Разбор связанной реализации](symbols-0274.md#sym-273710)

<a id="sym-273788"></a>

## UFollowSplineMode::CanMove

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 105 · prototype

```
bool UFollowSplineMode::CanMove(float MeasuredSplineTime) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273715)

<a id="sym-273789"></a>

## UFollowSplineMode::GetTransformAtTime

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 107 · prototype

```
FTransform UFollowSplineMode::GetTransformAtTime(float MeasuredSplineTime,const FRotator & DefaultOrientation)
```

[Разбор связанной реализации](symbols-0274.md#sym-273711)

<a id="sym-273790"></a>

## UFollowSplineMode::ApplyBehaviorType

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 109 · prototype

```
float UFollowSplineMode::ApplyBehaviorType(float MeasuredSplineTime)
```

[Разбор связанной реализации](symbols-0274.md#sym-273712)

<a id="sym-273791"></a>

## UFollowSplineMode::ApplyFollowDirection

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 110 · prototype

```
float UFollowSplineMode::ApplyFollowDirection(float MeasuredSplineTime)
```

[Разбор связанной реализации](symbols-0274.md#sym-273713)

<a id="sym-273792"></a>

## UFollowSplineMode::UpdatePathState

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 112 · prototype

```
void UFollowSplineMode::UpdatePathState(FFollowSplineState & OutputPathState)
```

[Разбор связанной реализации](symbols-0274.md#sym-273714)

<a id="sym-273793"></a>

## FFollowSplineState::GENERATED_USTRUCT_BODY

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 137 · prototype

```
FFollowSplineState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-273794"></a>

## FFollowSplineState::FFollowSplineState

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 142 · function

```
FFollowSplineState::FFollowSplineState()
```

AST · строки 142–146

```
143 Инициализирует — : CurrentSplineTime(-1.0f) , CurrentDirectionMultiplier(1)
145 Пустое тело функции.
```

<a id="sym-273795"></a>

## FFollowSplineState::Clone

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 148 · prototype

```
FMoverDataStructBase * FFollowSplineState::Clone() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273716)

<a id="sym-273796"></a>

## FFollowSplineState::NetSerialize

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 150 · function

```
bool FFollowSplineState::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 150–159

```
152 Вызывает Super::NetSerialize(Ar, Map, bOutSuccess)
154 Операция — Ar << CurrentSplineTime
155 Операция — Ar << CurrentDirectionMultiplier
157 Записывает в bOutSuccess значение true
158 Возвращает true
```

<a id="sym-273797"></a>

## FFollowSplineState::GetScriptStruct

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 161 · function

```
UScriptStruct * FFollowSplineState::GetScriptStruct() const
```

Возвращает результат StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает StaticStruct()
```

<a id="sym-273798"></a>

## FFollowSplineState::ToString

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 163 · function

```
void FFollowSplineState::ToString(FAnsiStringBuilderBase & Out) const
```

AST · строки 163–169

```
165 Вызывает Super::ToString(Out)
167 Вызывает Out.Appendf("CurrentSplineTime: %.2f\n", CurrentSplineTime)
168 Вызывает Out.Appendf("CurrentDirectionMultiplier: %d\n", CurrentDirectionMultiplier)
```

<a id="sym-273799"></a>

## FFollowSplineState::ShouldReconcile

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 171 · function

```
bool FFollowSplineState::ShouldReconcile(const FMoverDataStructBase & AuthorityState) const
```

AST · строки 171–177

```
173 Объявляет — const FFollowSplineState* AuthoritySyncState = static_cast<const FFollowSplineState*>(&AuthorityState);
175 Возвращает !FMath::IsNearlyEqual(CurrentSplineTime, AuthoritySyncState->CurrentSplineTime) || (CurrentDirectionMultiplier != AuthoritySyncState->CurrentDirectionMultiplier)
```

<a id="sym-273800"></a>

## FFollowSplineState::Interpolate

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MovementBases/FollowSplineMode.h, строка 179 · function

```
void FFollowSplineState::Interpolate(const FMoverDataStructBase & From,const FMoverDataStructBase & To,float Pct)
```

AST · строки 179–193

```
181 Объявляет — const FFollowSplineState* FromState = static_cast<const FFollowSplineState*>(&From);
182 Объявляет — const FFollowSplineState* ToState = static_cast<const FFollowSplineState*>(&To);
184 Записывает в CurrentSplineTime значение FMath::Lerp(FromState->CurrentSplineTime, ToState->CurrentSplineTime, Pct)
185 Если (Pct >= 0.5f)
187   Записывает в CurrentDirectionMultiplier значение ToState->CurrentDirectionMultiplier
189 Иначе
191   Записывает в CurrentDirectionMultiplier значение FromState->CurrentDirectionMultiplier
```

<a id="sym-273801"></a>

## AMoverExamplesCharacter::AMoverExamplesCharacter

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 27 · prototype

```
AMoverExamplesCharacter::AMoverExamplesCharacter(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0274.md#sym-273717)

Комментарий исходника

```
Sets default values for this pawn's properties
```

<a id="sym-273802"></a>

## AMoverExamplesCharacter::Tick

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 32 · prototype

```
void AMoverExamplesCharacter::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0274.md#sym-273720)

Комментарий исходника

```
Called every frame
```

<a id="sym-273803"></a>

## AMoverExamplesCharacter::BeginPlay

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 34 · prototype

```
void AMoverExamplesCharacter::BeginPlay()
```

[Разбор связанной реализации](symbols-0274.md#sym-273721)

<a id="sym-273804"></a>

## AMoverExamplesCharacter::PostInitializeComponents

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 36 · prototype

```
void AMoverExamplesCharacter::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0274.md#sym-273719)

<a id="sym-273805"></a>

## AMoverExamplesCharacter::SetupPlayerInputComponent

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 39 · prototype

```
void AMoverExamplesCharacter::SetupPlayerInputComponent(class UInputComponent * PlayerInputComponent)
```

[Разбор связанной реализации](symbols-0274.md#sym-273722)

Комментарий исходника

```
Called to bind functionality to input
```

<a id="sym-273806"></a>

## AMoverExamplesCharacter::GetMoverComponent

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 43 · function

```
UCharacterMoverComponent * AMoverExamplesCharacter::GetMoverComponent() const
```

AST · строки 43–43

```
43 Возвращает CharacterMotionComponent
```

<a id="sym-273807"></a>

## AMoverExamplesCharacter::RequestMoveByIntent

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 47 · function

```
void AMoverExamplesCharacter::RequestMoveByIntent(const FVector & DesiredIntent)
```

Выполняет присваивание CachedMoveInputIntent из DesiredIntent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в CachedMoveInputIntent значение DesiredIntent
```

<a id="sym-273808"></a>

## AMoverExamplesCharacter::RequestMoveByVelocity

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 51 · function

```
void AMoverExamplesCharacter::RequestMoveByVelocity(const FVector & DesiredVelocity)
```

Выполняет присваивание CachedMoveInputVelocity из DesiredVelocity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в CachedMoveInputVelocity значение DesiredVelocity
```

<a id="sym-273809"></a>

## AMoverExamplesCharacter::GetNavAgentLocation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 54 · prototype

```
FVector AMoverExamplesCharacter::GetNavAgentLocation() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273723)

Комментарий исходника

```
~ Begin INavAgentInterface Interface
```

<a id="sym-273810"></a>

## AMoverExamplesCharacter::UpdateNavigationRelevance

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 57 · prototype

```
void AMoverExamplesCharacter::UpdateNavigationRelevance()
```

[Разбор связанной реализации](symbols-0274.md#sym-273724)

<a id="sym-273811"></a>

## AMoverExamplesCharacter::ProduceInput_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 61 · prototype

```
void AMoverExamplesCharacter::ProduceInput_Implementation(int32 SimTimeMs,FMoverInputCmdContext & InputCmdResult)
```

[Разбор связанной реализации](symbols-0274.md#sym-273725)

Комментарий исходника

```
Entry point for input production. Do not override. To extend in derived character types, override OnProduceInput for native types or implement "Produce Input" blueprint event
```

<a id="sym-273812"></a>

## AMoverExamplesCharacter::OnProduceInput

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 64 · prototype

```
void AMoverExamplesCharacter::OnProduceInput(float DeltaMs,FMoverInputCmdContext & InputCmdResult)
```

[Разбор связанной реализации](symbols-0274.md#sym-273726)

Комментарий исходника

```
Override this function in native class to author input for the next simulation frame. Consider also calling Super method.
```

<a id="sym-273813"></a>

## AMoverExamplesCharacter::OnProduceInputInBlueprint

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 68 · prototype

```
FMoverInputCmdContext AMoverExamplesCharacter::OnProduceInputInBlueprint(float DeltaMs,FMoverInputCmdContext InputCmd)
```

Явное объявление · строки 68–68

```
68 Объявляет событие AMoverExamplesCharacter::OnProduceInputInBlueprint для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-273814"></a>

## AMoverExamplesCharacter::OnMoveTriggered

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 126 · prototype

```
void AMoverExamplesCharacter::OnMoveTriggered(const FInputActionValue & Value)
```

[Разбор связанной реализации](symbols-0274.md#sym-273727)

<a id="sym-273815"></a>

## AMoverExamplesCharacter::OnMoveCompleted

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 127 · prototype

```
void AMoverExamplesCharacter::OnMoveCompleted(const FInputActionValue & Value)
```

[Разбор связанной реализации](symbols-0274.md#sym-273728)

<a id="sym-273816"></a>

## AMoverExamplesCharacter::OnLookTriggered

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 128 · prototype

```
void AMoverExamplesCharacter::OnLookTriggered(const FInputActionValue & Value)
```

[Разбор связанной реализации](symbols-0274.md#sym-273729)

<a id="sym-273817"></a>

## AMoverExamplesCharacter::OnLookCompleted

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 129 · prototype

```
void AMoverExamplesCharacter::OnLookCompleted(const FInputActionValue & Value)
```

[Разбор связанной реализации](symbols-0274.md#sym-273730)

<a id="sym-273818"></a>

## AMoverExamplesCharacter::OnJumpStarted

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 130 · prototype

```
void AMoverExamplesCharacter::OnJumpStarted(const FInputActionValue & Value)
```

[Разбор связанной реализации](symbols-0274.md#sym-273731)

<a id="sym-273819"></a>

## AMoverExamplesCharacter::OnJumpReleased

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 131 · prototype

```
void AMoverExamplesCharacter::OnJumpReleased(const FInputActionValue & Value)
```

[Разбор связанной реализации](symbols-0274.md#sym-273732)

<a id="sym-273820"></a>

## AMoverExamplesCharacter::OnFlyTriggered

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesCharacter.h, строка 132 · prototype

```
void AMoverExamplesCharacter::OnFlyTriggered(const FInputActionValue & Value)
```

[Разбор связанной реализации](symbols-0274.md#sym-273733)

<a id="sym-273821"></a>

## AMoverExamplesGameMode::AMoverExamplesGameMode

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesGameMode.h, строка 18 · prototype

```
AMoverExamplesGameMode::AMoverExamplesGameMode(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0274.md#sym-273734)

<a id="sym-273822"></a>

## AMoverExamplesGameMode::AllowCheats

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesGameMode.h, строка 20 · function

```
bool AMoverExamplesGameMode::AllowCheats(APlayerController * P)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–20

```
20 Возвращает true
```

<a id="sym-273823"></a>

## AMoverExamplesGameMode::ChoosePlayerStart_Implementation

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesGameMode.h, строка 23 · prototype

```
AActor * AMoverExamplesGameMode::ChoosePlayerStart_Implementation(AController * Player)
```

[Разбор связанной реализации](symbols-0274.md#sym-273735)

Комментарий исходника

```
select best spawn point for player
```

<a id="sym-273824"></a>

## AMoverExamplesGameMode::CanPlayerPawnFit

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesGameMode.h, строка 26 · prototype

```
bool AMoverExamplesGameMode::CanPlayerPawnFit(const APlayerStart * SpawnPoint,const AController * Player) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273736)

<a id="sym-273825"></a>

## AMoverExamplesGameState::AMoverExamplesGameState

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesGameState.h, строка 16 · prototype

```
AMoverExamplesGameState::AMoverExamplesGameState()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-273826"></a>

## FMoverExamplesModule::StartupModule

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesModule.h, строка 13 · prototype

```
void FMoverExamplesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273737)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-273827"></a>

## FMoverExamplesModule::ShutdownModule

Plugins/Experimental/MoverExamples/Source/MoverExamples/Public/MoverExamplesModule.h, строка 14 · prototype

```
void FMoverExamplesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273738)

<a id="sym-273828"></a>

## FMoverIntegrationsModule::StartupModule

Plugins/Experimental/MoverIntegrations/Source/MoverIntegrations/Private/MoverIntegrations.cpp, строка 7 · function

```
void FMoverIntegrationsModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-273829"></a>

## FMoverIntegrationsModule::ShutdownModule

Plugins/Experimental/MoverIntegrations/Source/MoverIntegrations/Private/MoverIntegrations.cpp, строка 12 · function

```
void FMoverIntegrationsModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-273830"></a>

## FMoverIntegrationsModule::StartupModule

Plugins/Experimental/MoverIntegrations/Source/MoverIntegrations/Public/MoverIntegrations.h, строка 15 · prototype

```
void FMoverIntegrationsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273828)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-273831"></a>

## FMoverIntegrationsModule::ShutdownModule

Plugins/Experimental/MoverIntegrations/Source/MoverIntegrations/Public/MoverIntegrations.h, строка 16 · prototype

```
void FMoverIntegrationsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273829)

<a id="sym-273832"></a>

## UMassMoverInputComponent::BeginPlay

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MassMoverInputComponent.cpp, строка 6 · function

```
void UMassMoverInputComponent::BeginPlay()
```

AST · строки 6–13

```
8 Вызывает Super::BeginPlay()
11 Записывает в DesiredRotation значение GetOwner()->GetActorRotation().Quaternion()
12 Записывает в DesiredVelocity значение FVector::Zero()
```

<a id="sym-273833"></a>

## UMassMoverInputComponent::ProduceInput_Implementation

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MassMoverInputComponent.cpp, строка 15 · function

```
void UMassMoverInputComponent::ProduceInput_Implementation(int32 DeltaMs,FMoverInputCmdContext & OutInputCmd)
```

AST · строки 15–21

```
17 Объявляет — FCharacterDefaultInputs& CharacterInputs = OutInputCmd.InputCollection.FindOrAddMutableDataByType<FCharacterDefaultInputs>();
19 Вызывает CharacterInputs.SetMoveInput(EMoveInputType::Velocity, DesiredVelocity)
20 Записывает в CharacterInputs.OrientationIntent значение DesiredRotation.GetForwardVector()
```

<a id="sym-273834"></a>

## UMassToMoverInputTranslator::UMassToMoverInputTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MassMoverInputTranslator.cpp, строка 10 · function

```
UMassToMoverInputTranslator::UMassToMoverInputTranslator()
```

AST · строки 10–15

```
10 Инициализирует — : EntityQuery(*this)
12 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
13 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Movement)
14 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::UpdateWorldFromMass
```

<a id="sym-273835"></a>

## UMassToMoverInputTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MassMoverInputTranslator.cpp, строка 17 · function

```
void UMassToMoverInputTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 17–22

```
19 Вызывает EntityQuery.AddRequirement<FLightweightMoverInputWrapperFragment>(EMassFragmentAccess::ReadOnly)
20 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadOnly)
21 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-273836"></a>

## UMassToMoverInputTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MassMoverInputTranslator.cpp, строка 24 · function

```
void UMassToMoverInputTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 24–44

```
26 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FLightweightMoverInputWrapperFragment> MoverInputList = Context.GetFragmentView<FLightweightMoverInputWrapperFragment>(); const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const int32 NumEntities = Context.GetNumEntities(); for (int32 i = 0; i < NumEntities; ++i) { // Do not pin since expensive. Assume the start to end execution of mass is within a frame & thus GC is not a concern. if (UMassMoverInputComponent* MoverInput = MoverInputList[i].MoverInputComponent.Get()) { MoverInput->SetDesiredVelocity(VelocityList[i].Value); MoverInput->SetDesiredRotation(TransformList[i].GetTransform().GetRotation()); } } })
```

<a id="sym-273837"></a>

## UMassToMoverInputTranslator::Execute::__anonc9750e840102

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MassMoverInputTranslator.cpp, строка 27 · function

```
UMassToMoverInputTranslator::Execute::__anonc9750e840102(FMassExecutionContext& Context)
```

Лямбда AST · строки 27–43

```
26 Захват лямбды — [this]
28 Объявляет — const TConstArrayView<FLightweightMoverInputWrapperFragment> MoverInputList = Context.GetFragmentView<FLightweightMoverInputWrapperFragment>();
29 Объявляет — const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>();
30 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
32 Объявляет — const int32 NumEntities = Context.GetNumEntities();
34 Цикл — for (int32 i = 0; i < NumEntities; ++i)
37   Если (UMassMoverInputComponent* MoverInput = MoverInputList[i].MoverInputComponent.Get())
39     Вызывает MoverInput->SetDesiredVelocity(VelocityList[i].Value)
40     Вызывает MoverInput->SetDesiredRotation(TransformList[i].GetTransform().GetRotation())
```

<a id="sym-273838"></a>

## UMoverInputToMassTranslator::UMoverInputToMassTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MassMoverInputTranslator.cpp, строка 48 · function

```
UMoverInputToMassTranslator::UMoverInputToMassTranslator()
```

AST · строки 48–52

```
48 Инициализирует — : EntityQuery(*this)
50 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
51 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SyncWorldToMass
```

<a id="sym-273839"></a>

## UMoverInputToMassTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MassMoverInputTranslator.cpp, строка 54 · function

```
void UMoverInputToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 54–59

```
56 Вызывает EntityQuery.AddRequirement<FMoverWrapperFragment>(EMassFragmentAccess::ReadOnly)
57 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadWrite)
58 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-273840"></a>

## UMoverInputToMassTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MassMoverInputTranslator.cpp, строка 61 · function

```
void UMoverInputToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 61–81

```
63 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FMoverWrapperFragment> MoverInputList = Context.GetFragmentView<FMoverWrapperFragment>(); const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>(); const TArrayView<FTransformFragment> TransformList = Context.GetMutableFragmentView<FTransformFragment>(); const int32 NumEntities = Context.GetNumEntities(); for (int32 i = 0; i < NumEntities; ++i) { // Do not pin since expensive. Assume the start to end execution of mass is within a frame & thus GC is not a concern. if (const UMoverComponent* Mover = MoverInputList[i].MoverComponent.Get()) { VelocityList[i].Value = Mover->GetVelocity(); TransformList[i].SetTransform(Mover->GetUpdatedComponentTransform()); } } })
```

<a id="sym-273841"></a>

## UMoverInputToMassTranslator::Execute::__anonc9750e840202

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MassMoverInputTranslator.cpp, строка 64 · function

```
UMoverInputToMassTranslator::Execute::__anonc9750e840202(FMassExecutionContext& Context)
```

Лямбда AST · строки 64–80

```
63 Захват лямбды — [this]
65 Объявляет — const TConstArrayView<FMoverWrapperFragment> MoverInputList = Context.GetFragmentView<FMoverWrapperFragment>();
66 Объявляет — const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>();
67 Объявляет — const TArrayView<FTransformFragment> TransformList = Context.GetMutableFragmentView<FTransformFragment>();
69 Объявляет — const int32 NumEntities = Context.GetNumEntities();
71 Цикл — for (int32 i = 0; i < NumEntities; ++i)
74   Если (const UMoverComponent* Mover = MoverInputList[i].MoverComponent.Get())
76     Записывает в VelocityList[i].Value значение Mover->GetVelocity()
77     Вызывает TransformList[i].SetTransform(Mover->GetUpdatedComponentTransform())
```

<a id="sym-273842"></a>

## __anon1eeee24a0111::AsComponent

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverInputTrait.cpp, строка 16 · function

```
T * __anon1eeee24a0111::AsComponent(UObject & Owner)
```

AST · строки 16–32

```
18 Объявляет — T* Component = nullptr;
19 Если (AActor* AsActor = Cast<AActor>(&Owner))
21   Записывает в Component значение AsActor->FindComponentByClass<T>()
23 Иначе
25   Записывает в Component значение Cast<T>(&Owner)
28 Вызывает UE_CVLOG_UELOG(Component == nullptr, &Owner, LogMass, Error, TEXT("Trying to extract %s from %s failed") , *T::StaticClass()->GetName(), *Owner.GetName())
31 Возвращает Component
```

<a id="sym-273843"></a>

## UMoverInputTrait::BuildTemplate

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverInputTrait.cpp, строка 35 · function

```
void UMoverInputTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 35–68

```
37 Вызывает BuildContext.RequireFragment<FMassVelocityFragment>()
38 Вызывает BuildContext.RequireFragment<FTransformFragment>()
39 Вызывает BuildContext.AddFragment<FLightweightMoverInputWrapperFragment>()
40 Вызывает BuildContext.AddFragment<FMoverWrapperFragment>()
42 Вызывает BuildContext.GetMutableObjectFragmentInitializers().Add([this](UObject& Owner, const FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection) { if (UMassMoverInputComponent* MoverInputComponent = AsComponent<UMassMoverInputComponent>(Owner)) { FLightweightMoverInputWrapperFragment& MoverInputWrapper = EntityView.GetFragmentData<FLightweightMoverInputWrapperFragment>(); MoverInputWrapper.MoverInputComponent = MoverInputComponent; } // the entity is the authority if (CurrentDirection == EMassTranslationDirection::MassToActor) { // Do nothing } // actor is the authority else { if (UMoverComponent* MoverComponent = AsComponent<UMoverComponent>(Owner)) { FMoverWrapperFragment& MoverWrapper = EntityView.GetFragmentData<FMoverWrapperFragment>(); MoverWrapper.MoverComponent = MoverComponent; FTransformFragment& TransformFragment = EntityView.GetFragmentData<FTransformFragment>(); TransformFragment.SetTransform(MoverComponent->GetUpdatedComponentTransform()); } } })
```

<a id="sym-273844"></a>

## UMoverInputTrait::BuildTemplate::__anon1eeee24a0202

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverInputTrait.cpp, строка 43 · function

```
UMoverInputTrait::BuildTemplate::__anon1eeee24a0202(UObject& Owner, const FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection)
```

Лямбда AST · строки 43–67

```
42 Захват лямбды — [this]
44 Если (UMassMoverInputComponent* MoverInputComponent = AsComponent<UMassMoverInputComponent>(Owner))
46   Объявляет — FLightweightMoverInputWrapperFragment& MoverInputWrapper = EntityView.GetFragmentData<FLightweightMoverInputWrapperFragment>();
47   Записывает в MoverInputWrapper.MoverInputComponent значение MoverInputComponent
51 Если (CurrentDirection == EMassTranslationDirection::MassToActor)
56 Иначе
58   Если (UMoverComponent* MoverComponent = AsComponent<UMoverComponent>(Owner))
60     Объявляет — FMoverWrapperFragment& MoverWrapper = EntityView.GetFragmentData<FMoverWrapperFragment>();
61     Записывает в MoverWrapper.MoverComponent значение MoverComponent
63     Объявляет — FTransformFragment& TransformFragment = EntityView.GetFragmentData<FTransformFragment>();
64     Вызывает TransformFragment.SetTransform(MoverComponent->GetUpdatedComponentTransform())
```

<a id="sym-273845"></a>

## UE::Mass::Mover::Private::AsComponent

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassAgentTraits.cpp, строка 17 · function

```
T * UE::Mass::Mover::Private::AsComponent(UObject & Owner)
```

AST · строки 17–33

```
19 Объявляет — T* Component = nullptr;
20 Если (AActor* AsActor = Cast<AActor>(&Owner))
22   Записывает в Component значение AsActor->FindComponentByClass<T>()
24 Иначе
26   Записывает в Component значение Cast<T>(&Owner)
29 Вызывает UE_CVLOG_UELOG(Component == nullptr, &Owner, LogMass, Error, TEXT("Trying to extract %s from %s failed") , *T::StaticClass()->GetName(), *Owner.GetName())
32 Возвращает Component
```

<a id="sym-273846"></a>

## UMoverMassAgentTrait::BuildTemplate

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassAgentTraits.cpp, строка 40 · function

```
void UMoverMassAgentTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 40–100

```
42 Вызывает BuildContext.AddFragment<FNavMoverComponentWrapperFragment>()
43 Вызывает BuildContext.AddFragment<FMassVelocityFragment>()
44 Вызывает BuildContext.AddFragment<FTransformFragment>()
46 Вызывает BuildContext.GetMutableObjectFragmentInitializers().Add([this](UObject& Owner, FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection) { if (UNavMoverComponent* NavMoverComponent = UE::Mass::Mover::Private::AsComponent<UNavMoverComponent>(Owner)) { FNavMoverComponentWrapperFragment& ComponentFragment = EntityView.GetFragmentData<FNavMoverComponentWrapperFragment>(); ComponentFragment.Component = NavMoverComponent; FMassVelocityFragment& VelocityFragment = EntityView.GetFragmentData<FMassVelocityFragment>(); // the entity is the authority if (CurrentDirection == EMassTranslationDirection::MassToActor) { NavMoverComponent->RequestDirectMove(VelocityFragment.Value, /*bForceMaxSpeed*/false); } // actor is the authority else { VelocityFragment.Value = NavMoverComponent->GetVelocityForNavMovement(); } if (bSyncTransform) { FTransformFragment& TransformFragment = EntityView.GetFragmentData<FTransformFragment>(); // the entity is the authority if (CurrentDirection == EMassTranslationDirection::MassToActor) { if (USceneComponent* UpdatedObjectAsSceneComponent = Cast<USceneComponent>(NavMoverComponent->GetUpdatedObject())) { // TODO: Mover also doesn't like setting transforms directly and may cause a warning about outside systems modifying the updated component UpdatedObjectAsSceneComponent->SetWorldTransform(TransformFragment.GetTransform()); } } // actor is the authority else { if (const USceneComponent* UpdatedObjectAsSceneComponent = Cast<USceneComponent>(NavMoverComponent->GetUpdatedObject())) { TransformFragment.SetTransform(UpdatedObjectAsSceneComponent->GetComponentTransform()); } } } } })
91 Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::ActorToMass) || BuildContext.IsInspectingData())
93   Вызывает BuildContext.AddTranslator<UMassNavMoverToMassTranslator>()
96 Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::MassToActor) || BuildContext.IsInspectingData())
98   Вызывает BuildContext.AddTranslator<UMassToNavMoverTranslator>()
```

<a id="sym-273847"></a>

## UMoverMassAgentTrait::BuildTemplate::__anon6695acd00102

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassAgentTraits.cpp, строка 47 · function

```
UMoverMassAgentTrait::BuildTemplate::__anon6695acd00102(UObject& Owner, FMassEntityView& EntityView, const EMassTranslationDirection CurrentDirection)
```

Лямбда AST · строки 47–89

```
46 Захват лямбды — [this]
48 Если (UNavMoverComponent* NavMoverComponent = UE::Mass::Mover::Private::AsComponent<UNavMoverComponent>(Owner))
50   Объявляет — FNavMoverComponentWrapperFragment& ComponentFragment = EntityView.GetFragmentData<FNavMoverComponentWrapperFragment>();
51   Записывает в ComponentFragment.Component значение NavMoverComponent
53   Объявляет — FMassVelocityFragment& VelocityFragment = EntityView.GetFragmentData<FMassVelocityFragment>();
56   Если (CurrentDirection == EMassTranslationDirection::MassToActor)
58     Вызывает NavMoverComponent->RequestDirectMove(VelocityFragment.Value, /*bForceMaxSpeed*/false)
61   Иначе
63     Записывает в VelocityFragment.Value значение NavMoverComponent->GetVelocityForNavMovement()
66   Если (bSyncTransform)
68     Объявляет — FTransformFragment& TransformFragment = EntityView.GetFragmentData<FTransformFragment>();
71     Если (CurrentDirection == EMassTranslationDirection::MassToActor)
73       Если (USceneComponent* UpdatedObjectAsSceneComponent = Cast<USceneComponent>(NavMoverComponent->GetUpdatedObject()))
76         Вызывает UpdatedObjectAsSceneComponent->SetWorldTransform(TransformFragment.GetTransform())
80     Иначе
82       Если (const USceneComponent* UpdatedObjectAsSceneComponent = Cast<USceneComponent>(NavMoverComponent->GetUpdatedObject()))
84         Вызывает TransformFragment.SetTransform(UpdatedObjectAsSceneComponent->GetComponentTransform())
```

<a id="sym-273848"></a>

## UMoverMassAgentOrientationSyncTrait::BuildTemplate

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassAgentTraits.cpp, строка 105 · function

```
void UMoverMassAgentOrientationSyncTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 105–120

```
107 Вызывает BuildContext.RequireFragment<FNavMoverComponentWrapperFragment>()
109 Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::ActorToMass) || BuildContext.IsInspectingData())
112   Вызывает BuildContext.AddTranslator<UMassNavMoverActorOrientationToMassTranslator>()
115 Если (EnumHasAnyFlags(SyncDirection, EMassTranslationDirection::MassToActor) || BuildContext.IsInspectingData())
118   Вызывает BuildContext.AddTranslator<UMassOrientationToNavMoverActorOrientationTranslator>()
```

<a id="sym-273849"></a>

## FMoverMassIntegrationModule::StartupModule

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassIntegration.cpp, строка 7 · function

```
void FMoverMassIntegrationModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-273850"></a>

## FMoverMassIntegrationModule::ShutdownModule

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassIntegration.cpp, строка 12 · function

```
void FMoverMassIntegrationModule::ShutdownModule()
```

AST · строки 12–15

```
13 Пустое тело функции.
```

<a id="sym-273851"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassMoverTranslator,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-273852"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogMassMoverTranslator)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-273853"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 16 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassMoverDivergence,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-273854"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogMassMoverDivergence)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-273855"></a>

## UMassNavMoverToMassTranslator::UMassNavMoverToMassTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 22 · function

```
UMassNavMoverToMassTranslator::UMassNavMoverToMassTranslator()
```

AST · строки 22–28

```
23 Инициализирует — : EntityQuery(*this)
25 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
26 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SyncWorldToMass
27 Вызывает RequiredTags.Add<FMassNavMoverCopyToMassTag>()
```

<a id="sym-273856"></a>

## UMassNavMoverToMassTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 30 · function

```
void UMassNavMoverToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 30–37

```
32 Вызывает AddRequiredTagsToQuery(EntityQuery)
33 Вызывает EntityQuery.AddRequirement<FNavMoverComponentWrapperFragment>(EMassFragmentAccess::ReadOnly)
34 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
35 Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadWrite)
36 Вызывает EntityQuery.AddRequirement<FMassDesiredMovementFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-273857"></a>

## UMassNavMoverToMassTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 39 · function

```
void UMassNavMoverToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 39–80

```
41 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FNavMoverComponentWrapperFragment> ComponentList = Context.GetFragmentView<FNavMoverComponentWrapperFragment>(); const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>(); const TArrayView<FMassDesiredMovementFragment> DesiredMovementList = Context.GetMutableFragmentView<FMassDesiredMovementFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (const UNavMoverComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get()) { LocationList[EntityIt].GetMutableTransform().SetLocation(AsMovementComponent->GetFeetLocation()); VelocityList[EntityIt].Value = AsMovementComponent->GetVelocityForNavMovement(); DesiredMovementList[EntityIt].DesiredMaxSpeedOverride = AsMovementComponent->GetMaxSpeedForNavMovement(); #if WITH_MASSENTITY_DEBUG const bool bDisplayDebug = UE::Mass::Debug::IsDebuggingEntity(Context.GetEntity(EntityIt)); if (bDisplayDebug) { const FVector& PreviousVelocity = VelocityList[EntityIt].DebugPreviousValue; const FVector ZOffset(0,0,5); const FVector& Location = LocationList[EntityIt].GetTransform().GetLocation() + ZOffset; constexpr FVector::FReal VelocityDeltaSquared = 1; if (FVector::DistSquared(PreviousVelocity, AsMovementComponent->GetVelocityForNavMovement()) > VelocityDeltaSquared) { // Draw expected and current velocities UE_VLOG_ARROW(this, LogMassMoverDivergence, Log, Location, Location + VelocityList[EntityIt].Value, FColor::Orange, TEXT("Current\nSpeed %.1f"), VelocityList[EntityIt].Value.Size()); UE_VLOG_ARROW(this, LogMassMoverDivergence, Log, Location, Location + PreviousVelocity, FColor::Green, TEXT("Expected\nSpeed %.1f"), PreviousVelocity.Size()); } } #endif //WITH_MASSENTITY_DEBUG } } })
```

<a id="sym-273858"></a>

## UMassNavMoverToMassTranslator::Execute::__anon449c72c70102

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 42 · function

```
UMassNavMoverToMassTranslator::Execute::__anon449c72c70102(FMassExecutionContext& Context)
```

Лямбда AST · строки 42–79

```
41 Захват лямбды — [this]
43 Объявляет — const TConstArrayView<FNavMoverComponentWrapperFragment> ComponentList = Context.GetFragmentView<FNavMoverComponentWrapperFragment>();
44 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
45 Объявляет — const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>();
46 Объявляет — const TArrayView<FMassDesiredMovementFragment> DesiredMovementList = Context.GetMutableFragmentView<FMassDesiredMovementFragment>();
48 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
50   Если (const UNavMoverComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get())
52     Вызывает LocationList[EntityIt].GetMutableTransform().SetLocation(AsMovementComponent->GetFeetLocation())
53     Записывает в VelocityList[EntityIt].Value значение AsMovementComponent->GetVelocityForNavMovement()
55     Записывает в DesiredMovementList[EntityIt].DesiredMaxSpeedOverride значение AsMovementComponent->GetMaxSpeedForNavMovement()
57     Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
58       Объявляет — const bool bDisplayDebug = UE::Mass::Debug::IsDebuggingEntity(Context.GetEntity(EntityIt));
59       Если (bDisplayDebug)
61         Объявляет — const FVector& PreviousVelocity = VelocityList[EntityIt].DebugPreviousValue;
62         Объявляет — const FVector ZOffset(0,0,5);
63         Объявляет — const FVector& Location = LocationList[EntityIt].GetTransform().GetLocation() + ZOffset;
65         Объявляет — constexpr FVector::FReal VelocityDeltaSquared = 1;
66         Если (FVector::DistSquared(PreviousVelocity, AsMovementComponent->GetVelocityForNavMovement()) > VelocityDeltaSquared)
69           Вызывает UE_VLOG_ARROW(this, LogMassMoverDivergence, Log, Location, Location + VelocityList[EntityIt].Value, FColor::Orange, TEXT("Current\nSpeed %.1f"), VelocityList[EntityIt].Value.Size())
72           Вызывает UE_VLOG_ARROW(this, LogMassMoverDivergence, Log, Location, Location + PreviousVelocity, FColor::Green, TEXT("Expected\nSpeed %.1f"), PreviousVelocity.Size())
```

<a id="sym-273859"></a>

## UMassToNavMoverTranslator::UMassToNavMoverTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 85 · function

```
UMassToNavMoverTranslator::UMassToNavMoverTranslator()
```

AST · строки 85–92

```
86 Инициализирует — : EntityQuery(*this)
88 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
89 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::UpdateWorldFromMass
90 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Movement)
91 Вызывает RequiredTags.Add<FMassCopyToNavMoverTag>()
```

<a id="sym-273860"></a>

## UMassToNavMoverTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 94 · function

```
void UMassToNavMoverTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 94–106

```
96 Вызывает AddRequiredTagsToQuery(EntityQuery)
97 Вызывает EntityQuery.AddRequirement<FNavMoverComponentWrapperFragment>(EMassFragmentAccess::ReadWrite)
99 Ветка препроцессора — #if WITH_MASSENTITY_DEBUG
100   Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadWrite)
101   Ветка препроцессора — #else
102     Вызывает EntityQuery.AddRequirement<FMassVelocityFragment>(EMassFragmentAccess::ReadOnly)
105 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-273861"></a>

## UMassToNavMoverTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 108 · function

```
void UMassToNavMoverTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 108–152

```
110 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TArrayView<FNavMoverComponentWrapperFragment> ComponentList = Context.GetMutableFragmentView<FNavMoverComponentWrapperFragment>(); #if WITH_MASSGAMEPLAY_DEBUG const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>(); #else const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>(); #endif //WITH_MASSGAMEPLAY_DEBUG const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (UNavMoverComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get()) { FVector RequestedMove = VelocityList[EntityIt].Value; RequestedMove.Z = 0.0f; #if WITH_MASSGAMEPLAY_DEBUG // Store requested velocity. VelocityList[EntityIt].DebugPreviousValue = RequestedMove; #endif //WITH_MASSGAMEPLAY_DEBUG AsMovementComponent->RequestDirectMove(RequestedMove, /*bForceMaxSpeed=*/false); #if WITH_MASSGAMEPLAY_DEBUG bool bDisplayDebug = UE::Mass::Debug::IsDebuggingEntity(Context.GetEntity(EntityIt)); if (bDisplayDebug) { const FVector ActorLocation = AsMovementComponent->GetFeetLocation(); const FVector EntityLocation = LocationList[EntityIt].GetTransform().GetLocation(); UE_VLOG_ARROW(AsMovementComponent, LogMassMoverTranslator, Display, ActorLocation, ActorLocation + RequestedMove, FColor::Green, TEXT("Requested Move: %s"), *(RequestedMove.ToString())); UE_VLOG_SPHERE(AsMovementComponent, LogMassMoverTranslator, Display, EntityLocation, 5.0f, FColor::White, TEXT("EntityLocation: %s"), *(RequestedMove.ToString())); UE_VLOG_SPHERE(AsMovementComponent, LogMassMoverTranslator, Display, EntityLocation + RequestedMove, 5.0f, FColor::Blue, TEXT("EntityPrediction: %s"), *(RequestedMove.ToString())); } #endif // WITH_MASSGAMEPLAY_DEBUG } } })
```

<a id="sym-273862"></a>

## UMassToNavMoverTranslator::Execute::__anon449c72c70202

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 111 · function

```
UMassToNavMoverTranslator::Execute::__anon449c72c70202(FMassExecutionContext& Context)
```

Лямбда AST · строки 111–151

```
110 Захват лямбды — [this]
112 Объявляет — const TArrayView<FNavMoverComponentWrapperFragment> ComponentList = Context.GetMutableFragmentView<FNavMoverComponentWrapperFragment>();
114 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
115   Объявляет — const TArrayView<FMassVelocityFragment> VelocityList = Context.GetMutableFragmentView<FMassVelocityFragment>();
116   Ветка препроцессора — #else
117     Объявляет — const TConstArrayView<FMassVelocityFragment> VelocityList = Context.GetFragmentView<FMassVelocityFragment>();
120 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
122 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
124   Если (UNavMoverComponent* AsMovementComponent = ComponentList[EntityIt].Component.Get())
126     Объявляет — FVector RequestedMove = VelocityList[EntityIt].Value;
127     Записывает в RequestedMove.Z значение 0.0f
129     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
131       Записывает в VelocityList[EntityIt].DebugPreviousValue значение RequestedMove
134     Вызывает AsMovementComponent->RequestDirectMove(RequestedMove, /*bForceMaxSpeed=*/false)
136     Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
137       Объявляет — bool bDisplayDebug = UE::Mass::Debug::IsDebuggingEntity(Context.GetEntity(EntityIt));
138       Если (bDisplayDebug)
140         Объявляет — const FVector ActorLocation = AsMovementComponent->GetFeetLocation();
141         Объявляет — const FVector EntityLocation = LocationList[EntityIt].GetTransform().GetLocation();
143         Вызывает UE_VLOG_ARROW(AsMovementComponent, LogMassMoverTranslator, Display, ActorLocation, ActorLocation + RequestedMove, FColor::Green, TEXT("Requested Move: %s"), *(RequestedMove.ToString()))
144         Вызывает UE_VLOG_SPHERE(AsMovementComponent, LogMassMoverTranslator, Display, EntityLocation, 5.0f, FColor::White, TEXT("EntityLocation: %s"), *(RequestedMove.ToString()))
145         Вызывает UE_VLOG_SPHERE(AsMovementComponent, LogMassMoverTranslator, Display, EntityLocation + RequestedMove, 5.0f, FColor::Blue, TEXT("EntityPrediction: %s"), *(RequestedMove.ToString()))
```

<a id="sym-273863"></a>

## UMassNavMoverActorOrientationToMassTranslator::UMassNavMoverActorOrientationToMassTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 158 · function

```
UMassNavMoverActorOrientationToMassTranslator::UMassNavMoverActorOrientationToMassTranslator()
```

AST · строки 158–165

```
159 Инициализирует — : EntityQuery(*this)
161 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
162 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::SyncWorldToMass
163 Вызывает RequiredTags.Add<FMassNavMoverActorOrientationCopyToMassTag>()
164 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-273864"></a>

## UMassNavMoverActorOrientationToMassTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 167 · function

```
void UMassNavMoverActorOrientationToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 167–172

```
169 Вызывает AddRequiredTagsToQuery(EntityQuery)
170 Вызывает EntityQuery.AddRequirement<FNavMoverComponentWrapperFragment>(EMassFragmentAccess::ReadOnly)
171 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-273865"></a>

## UMassNavMoverActorOrientationToMassTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 174 · function

```
void UMassNavMoverActorOrientationToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 174–192

```
176 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TConstArrayView<FNavMoverComponentWrapperFragment> ComponentList = Context.GetFragmentView<FNavMoverComponentWrapperFragment>(); const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (const UNavMoverComponent* AsNavMoverComponent = ComponentList[EntityIt].Component.Get()) { if (const USceneComponent* UpdatedComponent = Cast<USceneComponent>(AsNavMoverComponent->GetUpdatedObject())) { LocationList[EntityIt].GetMutableTransform().SetRotation(UpdatedComponent->GetComponentTransform().GetRotation()); } } } })
```

<a id="sym-273866"></a>

## UMassNavMoverActorOrientationToMassTranslator::Execute::__anon449c72c70302

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 177 · function

```
UMassNavMoverActorOrientationToMassTranslator::Execute::__anon449c72c70302(FMassExecutionContext& Context)
```

Лямбда AST · строки 177–191

```
176 Захват лямбды — [this]
178 Объявляет — const TConstArrayView<FNavMoverComponentWrapperFragment> ComponentList = Context.GetFragmentView<FNavMoverComponentWrapperFragment>();
179 Объявляет — const TArrayView<FTransformFragment> LocationList = Context.GetMutableFragmentView<FTransformFragment>();
181 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
183   Если (const UNavMoverComponent* AsNavMoverComponent = ComponentList[EntityIt].Component.Get())
185     Если (const USceneComponent* UpdatedComponent = Cast<USceneComponent>(AsNavMoverComponent->GetUpdatedObject()))
187       Вызывает LocationList[EntityIt].GetMutableTransform().SetRotation(UpdatedComponent->GetComponentTransform().GetRotation())
```

<a id="sym-273867"></a>

## UMassOrientationToNavMoverActorOrientationTranslator::UMassOrientationToNavMoverActorOrientationTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 197 · function

```
UMassOrientationToNavMoverActorOrientationTranslator::UMassOrientationToNavMoverActorOrientationTranslator()
```

AST · строки 197–205

```
198 Инициализирует — : EntityQuery(*this)
200 Записывает в ExecutionFlags значение (int32)EProcessorExecutionFlags::AllNetModes
201 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::UpdateWorldFromMass
202 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Movement)
203 Вызывает RequiredTags.Add<FMassOrientationCopyToNavMoverActorOrientationTag>()
204 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-273868"></a>

## UMassOrientationToNavMoverActorOrientationTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 207 · function

```
void UMassOrientationToNavMoverActorOrientationTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 207–213

```
209 Вызывает AddRequiredTagsToQuery(EntityQuery)
210 Вызывает EntityQuery.AddRequirement<FNavMoverComponentWrapperFragment>(EMassFragmentAccess::ReadWrite)
211 Вызывает EntityQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
212 Вызывает EntityQuery.RequireMutatingWorldAccess()
```

<a id="sym-273869"></a>

## UMassOrientationToNavMoverActorOrientationTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 215 · function

```
void UMassOrientationToNavMoverActorOrientationTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 215–236

```
217 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const TArrayView<FNavMoverComponentWrapperFragment> ComponentList = Context.GetMutableFragmentView<FNavMoverComponentWrapperFragment>(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { if (const UNavMoverComponent* AsNavMoverComponent = ComponentList[EntityIt].Component.Get()) { if (USceneComponent* UpdatedComponent = Cast<USceneComponent>(AsNavMoverComponent->GetUpdatedObject())) { // TODO: Set OrientToMovement to true or false here - currently this isn't an option the Mover component but it should be
					// TODO: Mover also doesn't like setting rotation directly and may cause a warning about outside systems modifying the updated component const FTransformFragment& Transform = TransformList[EntityIt]; UpdatedComponent->SetWorldRotation(Transform.GetTransform().GetRotation()); } } } })
```

<a id="sym-273870"></a>

## UMassOrientationToNavMoverActorOrientationTranslator::Execute::__anon449c72c70402

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Private/MoverMassTranslators.cpp, строка 218 · function

```
UMassOrientationToNavMoverActorOrientationTranslator::Execute::__anon449c72c70402(FMassExecutionContext& Context)
```

Лямбда AST · строки 218–235

```
217 Захват лямбды — [this]
219 Объявляет — const TArrayView<FNavMoverComponentWrapperFragment> ComponentList = Context.GetMutableFragmentView<FNavMoverComponentWrapperFragment>();
220 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
222 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
224   Если (const UNavMoverComponent* AsNavMoverComponent = ComponentList[EntityIt].Component.Get())
226     Если (USceneComponent* UpdatedComponent = Cast<USceneComponent>(AsNavMoverComponent->GetUpdatedObject()))
230       Объявляет — const FTransformFragment& Transform = TransformList[EntityIt];
231       Вызывает UpdatedComponent->SetWorldRotation(Transform.GetTransform().GetRotation())
```

<a id="sym-273871"></a>

## UMassMoverInputComponent::BeginPlay

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputComponent.h, строка 20 · prototype

```
UE_API void UMassMoverInputComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0274.md#sym-273832)

<a id="sym-273872"></a>

## UMassMoverInputComponent::GetDesiredVelocity

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputComponent.h, строка 22 · function

```
const FVector & UMassMoverInputComponent::GetDesiredVelocity() const
```

Границы Ctags · строки 22–22

```
22 Возвращает DesiredVelocity
```

<a id="sym-273873"></a>

## UMassMoverInputComponent::SetDesiredVelocity

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputComponent.h, строка 23 · function

```
void UMassMoverInputComponent::SetDesiredVelocity(const FVector & NewDesiredVelocity)
```

Выполняет присваивание DesiredVelocity из NewDesiredVelocity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в DesiredVelocity значение NewDesiredVelocity
```

<a id="sym-273874"></a>

## UMassMoverInputComponent::GetDesiredRotation

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputComponent.h, строка 25 · function

```
const FQuat & UMassMoverInputComponent::GetDesiredRotation() const
```

Границы Ctags · строки 25–25

```
25 Возвращает DesiredRotation
```

<a id="sym-273875"></a>

## UMassMoverInputComponent::SetDesiredRotation

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputComponent.h, строка 26 · function

```
void UMassMoverInputComponent::SetDesiredRotation(const FQuat & NewDesiredRotation)
```

Выполняет присваивание DesiredRotation из NewDesiredRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в DesiredRotation значение NewDesiredRotation
```

<a id="sym-273876"></a>

## UMassMoverInputComponent::ProduceInput_Implementation

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputComponent.h, строка 28 · prototype

```
UE_API void UMassMoverInputComponent::ProduceInput_Implementation(int32 SimTimeMs,FMoverInputCmdContext & InputCmdResult)
```

[Разбор связанной реализации](symbols-0274.md#sym-273833)

<a id="sym-273877"></a>

## UMassToMoverInputTranslator::UMassToMoverInputTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputTranslator.h, строка 40 · prototype

```
UE_API UMassToMoverInputTranslator::UMassToMoverInputTranslator()
```

[Разбор связанной реализации](symbols-0274.md#sym-273834)

<a id="sym-273878"></a>

## UMassToMoverInputTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputTranslator.h, строка 43 · prototype

```
UE_API void UMassToMoverInputTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0274.md#sym-273835)

<a id="sym-273879"></a>

## UMassToMoverInputTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputTranslator.h, строка 44 · prototype

```
UE_API void UMassToMoverInputTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0274.md#sym-273836)

<a id="sym-273880"></a>

## UMoverInputToMassTranslator::UMoverInputToMassTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputTranslator.h, строка 57 · prototype

```
UE_API UMoverInputToMassTranslator::UMoverInputToMassTranslator()
```

[Разбор связанной реализации](symbols-0274.md#sym-273838)

<a id="sym-273881"></a>

## UMoverInputToMassTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputTranslator.h, строка 60 · prototype

```
UE_API void UMoverInputToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0274.md#sym-273839)

<a id="sym-273882"></a>

## UMoverInputToMassTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MassMoverInputTranslator.h, строка 61 · prototype

```
UE_API void UMoverInputToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0274.md#sym-273840)

<a id="sym-273883"></a>

## UMoverInputTrait::BuildTemplate

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverInputTrait.h, строка 19 · prototype

```
UE_API void UMoverInputTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273843)

<a id="sym-273884"></a>

## UMoverMassAgentTrait::BuildTemplate

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassAgentTraits.h, строка 23 · prototype

```
UE_API void UMoverMassAgentTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273846)

<a id="sym-273885"></a>

## UMoverMassAgentOrientationSyncTrait::BuildTemplate

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassAgentTraits.h, строка 42 · prototype

```
UE_API void UMoverMassAgentOrientationSyncTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

[Разбор связанной реализации](symbols-0274.md#sym-273848)

<a id="sym-273886"></a>

## FMoverMassIntegrationModule::StartupModule

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassIntegration.h, строка 13 · prototype

```
void FMoverMassIntegrationModule::StartupModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273849)

<a id="sym-273887"></a>

## FMoverMassIntegrationModule::ShutdownModule

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassIntegration.h, строка 14 · prototype

```
void FMoverMassIntegrationModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273850)

<a id="sym-273888"></a>

## UMassNavMoverToMassTranslator::UMassNavMoverToMassTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 38 · prototype

```
UE_API UMassNavMoverToMassTranslator::UMassNavMoverToMassTranslator()
```

[Разбор связанной реализации](symbols-0274.md#sym-273855)

<a id="sym-273889"></a>

## UMassNavMoverToMassTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 41 · prototype

```
UE_API void UMassNavMoverToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0274.md#sym-273856)

<a id="sym-273890"></a>

## UMassNavMoverToMassTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 42 · prototype

```
UE_API void UMassNavMoverToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0274.md#sym-273857)

<a id="sym-273891"></a>

## UMassToNavMoverTranslator::UMassToNavMoverTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 64 · prototype

```
UE_API UMassToNavMoverTranslator::UMassToNavMoverTranslator()
```

[Разбор связанной реализации](symbols-0274.md#sym-273859)

<a id="sym-273892"></a>

## UMassToNavMoverTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 67 · prototype

```
UE_API void UMassToNavMoverTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0274.md#sym-273860)

<a id="sym-273893"></a>

## UMassToNavMoverTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 68 · prototype

```
UE_API void UMassToNavMoverTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0274.md#sym-273861)

<a id="sym-273894"></a>

## UMassNavMoverActorOrientationToMassTranslator::UMassNavMoverActorOrientationToMassTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 89 · prototype

```
UE_API UMassNavMoverActorOrientationToMassTranslator::UMassNavMoverActorOrientationToMassTranslator()
```

[Разбор связанной реализации](symbols-0274.md#sym-273863)

<a id="sym-273895"></a>

## UMassNavMoverActorOrientationToMassTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 92 · prototype

```
UE_API void UMassNavMoverActorOrientationToMassTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0274.md#sym-273864)

<a id="sym-273896"></a>

## UMassNavMoverActorOrientationToMassTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 93 · prototype

```
UE_API void UMassNavMoverActorOrientationToMassTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0274.md#sym-273865)

<a id="sym-273897"></a>

## UMassOrientationToNavMoverActorOrientationTranslator::UMassOrientationToNavMoverActorOrientationTranslator

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 115 · prototype

```
UE_API UMassOrientationToNavMoverActorOrientationTranslator::UMassOrientationToNavMoverActorOrientationTranslator()
```

[Разбор связанной реализации](symbols-0274.md#sym-273867)

<a id="sym-273898"></a>

## UMassOrientationToNavMoverActorOrientationTranslator::ConfigureQueries

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 118 · prototype

```
UE_API void UMassOrientationToNavMoverActorOrientationTranslator::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

[Разбор связанной реализации](symbols-0274.md#sym-273868)

<a id="sym-273899"></a>

## UMassOrientationToNavMoverActorOrientationTranslator::Execute

Plugins/Experimental/MoverIntegrations/Source/MoverMassIntegration/Public/MoverMassTranslators.h, строка 119 · prototype

```
UE_API void UMassOrientationToNavMoverActorOrientationTranslator::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0274.md#sym-273869)

<a id="sym-273900"></a>

## FMoverTestsModule::StartupModule

Plugins/Experimental/MoverTests/Source/MoverTests/Private/MoverTests.cpp, строка 7 · function

```
void FMoverTestsModule::StartupModule()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-273901"></a>

## FMoverTestsModule::ShutdownModule

Plugins/Experimental/MoverTests/Source/MoverTests/Private/MoverTests.cpp, строка 12 · function

```
void FMoverTestsModule::ShutdownModule()
```

AST · строки 12–16

```
13 Пустое тело функции.
```

<a id="sym-273902"></a>

## AdvanceTimeStepFrame

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 12 · function

```
void AdvanceTimeStepFrame(FMoverTimeStep & TimeStepToModify)
```

AST · строки 12–17

```
14 Операция — ++TimeStepToModify.ServerFrame
15 Обновляет TimeStepToModify.BaseSimTimeMs операцией += с FixedMsPerFrame
16 Записывает в TimeStepToModify.StepMs значение FixedMsPerFrame
```

<a id="sym-273903"></a>

## AdvanceTimeStepFrame

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 90 · prototype

```
AdvanceTimeStepFrame(CurrentSimTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-273904"></a>

## AdvanceTimeStepFrame

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 111 · prototype

```
AdvanceTimeStepFrame(CurrentSimTime)
```

Комментарий исходника

```
Test predictive use
```

<a id="sym-273905"></a>

## TrySet

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 126 · prototype

```
RBBBExternalAccessor. TrySet(Integer32TestEntryName,LastNonPredictedValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-273906"></a>

## AdvanceTimeStepFrame

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 133 · prototype

```
AdvanceTimeStepFrame(PredictionTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-273907"></a>

## bDidRead

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 135 · prototype

```
bool bDidRead(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-273908"></a>

## bDidWrite

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 135 · prototype

```
bool bDidWrite(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-273909"></a>

## CHECK

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 139 · prototype

```
CHECK(bDidRead)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-273910"></a>

## CHECK

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 145 · prototype

```
CHECK(bDidRead)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-273911"></a>

## CHECK

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 151 · prototype

```
CHECK(bDidWrite)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-273912"></a>

## CHECK

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 155 · prototype

```
CHECK(bDidRead)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-273913"></a>

## CHECK

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 159 · prototype

```
CHECK(bDidRead)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-273914"></a>

## CHECK

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 164 · prototype

```
CHECK(bDidRead)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-273915"></a>

## CHECK

Plugins/Experimental/MoverTests/Source/MoverTests/Private/RollbackBlackboardTests.cpp, строка 168 · prototype

```
CHECK(bDidRead)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-273916"></a>

## FTestCustomLayeredMove::FTestCustomLayeredMove

Plugins/Experimental/MoverTests/Source/MoverTests/Private/TestCustomLayeredMoves.cpp, строка 7 · function

```
FTestCustomLayeredMove::FTestCustomLayeredMove()
```

AST · строки 7–11

```
9 Записывает в DurationMs значение 0.f
10 Записывает в MixMode значение EMoveMixMode::OverrideVelocity
```

<a id="sym-273917"></a>

## FTestCustomLayeredMove::GenerateMove

Plugins/Experimental/MoverTests/Source/MoverTests/Private/TestCustomLayeredMoves.cpp, строка 13 · function

```
bool FTestCustomLayeredMove::GenerateMove(const FMoverTickStartData & SimState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

AST · строки 13–20

```
15 Записывает в OutProposedMove.MixMode значение MixMode
16 Записывает в OutProposedMove.LinearVelocity значение LaunchVelocity
17 Записывает в OutProposedMove.PreferredMode значение ForceMovementMode
19 Возвращает true
```

<a id="sym-273918"></a>

## FTestCustomLayeredMove::OnStart

Plugins/Experimental/MoverTests/Source/MoverTests/Private/TestCustomLayeredMoves.cpp, строка 22 · function

```
void FTestCustomLayeredMove::OnStart(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard)
```

Передаёт управление UE_LOGF с аргументами LogMover, Log, "Custom test layered move started!". Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает UE_LOGF(LogMover, Log, "Custom test layered move started!")
```

<a id="sym-273919"></a>

## FTestCustomLayeredMove::OnEnd

Plugins/Experimental/MoverTests/Source/MoverTests/Private/TestCustomLayeredMoves.cpp, строка 27 · function

```
void FTestCustomLayeredMove::OnEnd(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

Передаёт управление UE_LOGF с аргументами LogMover, Log, "Custom test layered move ended!". Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает UE_LOGF(LogMover, Log, "Custom test layered move ended!")
```

<a id="sym-273920"></a>

## FTestCustomLayeredMove::Clone

Plugins/Experimental/MoverTests/Source/MoverTests/Private/TestCustomLayeredMoves.cpp, строка 32 · function

```
FLayeredMoveBase * FTestCustomLayeredMove::Clone() const
```

AST · строки 32–36

```
34 Объявляет — FTestCustomLayeredMove* CopyPtr = new FTestCustomLayeredMove(*this);
35 Возвращает CopyPtr
```

<a id="sym-273921"></a>

## FTestCustomLayeredMove::NetSerialize

Plugins/Experimental/MoverTests/Source/MoverTests/Private/TestCustomLayeredMoves.cpp, строка 38 · function

```
void FTestCustomLayeredMove::NetSerialize(FArchive & Ar)
```

AST · строки 38–53

```
40 Вызывает Super::NetSerialize(Ar)
42 Вызывает SerializePackedVector<10, 16>(LaunchVelocity, Ar)
44 Объявляет — bool bUsingForcedMovementMode = !ForceMovementMode.IsNone();
46 Вызывает Ar.SerializeBits(&bUsingForcedMovementMode, 1)
48 Если (bUsingForcedMovementMode)
50   Операция — Ar << ForceMovementMode
```

<a id="sym-273922"></a>

## FTestCustomLayeredMove::GetScriptStruct

Plugins/Experimental/MoverTests/Source/MoverTests/Private/TestCustomLayeredMoves.cpp, строка 55 · function

```
UScriptStruct * FTestCustomLayeredMove::GetScriptStruct() const
```

Возвращает результат FTestCustomLayeredMove::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FTestCustomLayeredMove::StaticStruct()
```

<a id="sym-273923"></a>

## FTestCustomLayeredMove::ToSimpleString

Plugins/Experimental/MoverTests/Source/MoverTests/Private/TestCustomLayeredMoves.cpp, строка 60 · function

```
FString FTestCustomLayeredMove::ToSimpleString() const
```

AST · строки 60–63

```
62 Возвращает FString::Printf(TEXT("Custom Test Move"))
```

<a id="sym-273924"></a>

## FTestCustomLayeredMove::AddReferencedObjects

Plugins/Experimental/MoverTests/Source/MoverTests/Private/TestCustomLayeredMoves.cpp, строка 65 · function

```
void FTestCustomLayeredMove::AddReferencedObjects(class FReferenceCollector & Collector)
```

Передаёт управление Super::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Super::AddReferencedObjects(Collector)
```

<a id="sym-273925"></a>

## FMoverTestsModule::StartupModule

Plugins/Experimental/MoverTests/Source/MoverTests/Public/MoverTests.h, строка 13 · prototype

```
void FMoverTestsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273900)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-273926"></a>

## FMoverTestsModule::ShutdownModule

Plugins/Experimental/MoverTests/Source/MoverTests/Public/MoverTests.h, строка 14 · prototype

```
void FMoverTestsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0274.md#sym-273901)

<a id="sym-273927"></a>

## FTestCustomLayeredMove::FTestCustomLayeredMove

Plugins/Experimental/MoverTests/Source/MoverTests/Public/TestCustomLayeredMoves.h, строка 16 · prototype

```
GENERATED_USTRUCT_BODY () FTestCustomLayeredMove::FTestCustomLayeredMove()
```

Вхождение вызова · строки 16–16

```
16 В теле другой функции вызывается FTestCustomLayeredMove(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-273928"></a>

## FTestCustomLayeredMove::~FTestCustomLayeredMove

Plugins/Experimental/MoverTests/Source/MoverTests/Public/TestCustomLayeredMoves.h, строка 17 · function

```
FTestCustomLayeredMove::~FTestCustomLayeredMove()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-273929"></a>

## FTestCustomLayeredMove::OnStart

Plugins/Experimental/MoverTests/Source/MoverTests/Public/TestCustomLayeredMoves.h, строка 27 · prototype

```
void FTestCustomLayeredMove::OnStart(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard)
```

[Разбор связанной реализации](symbols-0274.md#sym-273918)

<a id="sym-273930"></a>

## FTestCustomLayeredMove::OnEnd

Plugins/Experimental/MoverTests/Source/MoverTests/Public/TestCustomLayeredMoves.h, строка 29 · prototype

```
void FTestCustomLayeredMove::OnEnd(const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,double CurrentSimTimeMs)
```

[Разбор связанной реализации](symbols-0274.md#sym-273919)

<a id="sym-273931"></a>

## FTestCustomLayeredMove::GenerateMove

Plugins/Experimental/MoverTests/Source/MoverTests/Public/TestCustomLayeredMoves.h, строка 32 · prototype

```
bool FTestCustomLayeredMove::GenerateMove(const FMoverTickStartData & StartState,const FMoverTimeStep & TimeStep,const UMoverComponent * MoverComp,UMoverBlackboard * SimBlackboard,FProposedMove & OutProposedMove)
```

[Разбор связанной реализации](symbols-0274.md#sym-273917)

Комментарий исходника

```
Generate a movement
```

<a id="sym-273932"></a>

## FTestCustomLayeredMove::Clone

Plugins/Experimental/MoverTests/Source/MoverTests/Public/TestCustomLayeredMoves.h, строка 34 · prototype

```
FLayeredMoveBase * FTestCustomLayeredMove::Clone() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273920)

<a id="sym-273933"></a>

## FTestCustomLayeredMove::NetSerialize

Plugins/Experimental/MoverTests/Source/MoverTests/Public/TestCustomLayeredMoves.h, строка 36 · prototype

```
void FTestCustomLayeredMove::NetSerialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0274.md#sym-273921)

<a id="sym-273934"></a>

## FTestCustomLayeredMove::GetScriptStruct

Plugins/Experimental/MoverTests/Source/MoverTests/Public/TestCustomLayeredMoves.h, строка 38 · prototype

```
UScriptStruct * FTestCustomLayeredMove::GetScriptStruct() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273922)

<a id="sym-273935"></a>

## FTestCustomLayeredMove::ToSimpleString

Plugins/Experimental/MoverTests/Source/MoverTests/Public/TestCustomLayeredMoves.h, строка 40 · prototype

```
FString FTestCustomLayeredMove::ToSimpleString() const
```

[Разбор связанной реализации](symbols-0274.md#sym-273923)

<a id="sym-273936"></a>

## FTestCustomLayeredMove::AddReferencedObjects

Plugins/Experimental/MoverTests/Source/MoverTests/Public/TestCustomLayeredMoves.h, строка 42 · prototype

```
void FTestCustomLayeredMove::AddReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0274.md#sym-273924)

<a id="sym-273937"></a>

## UE::MovieScene::AnimMixerBakeEvaluation::FBakeEvaluationScope::FBakeEvaluationScope

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBakeEvaluation.cpp, строка 38 · function

```
UE::MovieScene::AnimMixerBakeEvaluation::FBakeEvaluationScope::FBakeEvaluationScope(UMovieSceneEntitySystemLinker * InLinker,FInstanceHandle InInstanceHandle,UMovieSceneAnimationMixerTrack * InMixerTrack,const FBakeFilter & Filter)
```

AST · строки 38–89

```
43 Инициализирует — : Linker(InLinker) , InstanceHandle(InInstanceHandle) , MixerTrack(InMixerTrack)
47 Записывает в Runner значение &Linker->GetRunner().Get()
48 Вызывает check(Runner)
51 Объявляет — FInstanceRegistry* Registry = Linker->GetInstanceRegistry();
52 Записывает в OriginalContext значение Registry->GetContext(InstanceHandle)
57 Записывает в OriginalTarget значение MixerTrack->MixedAnimationTarget
59 Объявляет — FMovieSceneMixerBakeTarget BakeTarget;
60 Записывает в BakeTarget.ScopeID значение GBakeScopeIDCounter.Increment()
61 Записывает в BakeTarget.Filter значение Filter
65 Если (!Filter.bSkipRootMotionConversion)
67   Записывает в CaptureTarget значение MakeShared<FTransform>(FTransform::Identity)
68   Записывает в BakeTarget.Filter.CaptureAnimSpaceRoot значение CaptureTarget
70   Записывает в CaptureAccumTarget значение MakeShared<FTransform>(FTransform::Identity)
71   Записывает в BakeTarget.Filter.CaptureAnimSpaceAccumulated значение CaptureAccumTarget
74 Записывает в MixerTrack->MixedAnimationTarget значение TInstancedStruct<FMovieSceneMixedAnimationTarget>::Make<FMovieSceneMixerBakeTarget>(MoveTemp(BakeTarget))
78 Вызывает InvalidateEntities()
81 Записывает в BakeSystem значение Linker->FindSystem<UMovieSceneMixerBakeTargetSystem>()
82 Если (!BakeSystem)
84   Записывает в BakeSystem значение Linker->LinkSystem<UMovieSceneMixerBakeTargetSystem>()
86 Вызывает check(BakeSystem)
87 Записывает в BakeSystem->bBakeActive значение true
88 Вызывает BakeSystem->BakedResults.Reset()
```

<a id="sym-273938"></a>

## UE::MovieScene::AnimMixerBakeEvaluation::FBakeEvaluationScope::~FBakeEvaluationScope

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBakeEvaluation.cpp, строка 91 · function

```
UE::MovieScene::AnimMixerBakeEvaluation::FBakeEvaluationScope::~FBakeEvaluationScope()
```

AST · строки 91–107

```
94 Записывает в BakeSystem->bBakeActive значение false
97 Записывает в MixerTrack->MixedAnimationTarget значение OriginalTarget
100 Вызывает InvalidateEntities()
105 Вызывает Runner->QueueUpdate(OriginalContext, InstanceHandle)
106 Вызывает Runner->Flush()
```

<a id="sym-273939"></a>

## UE::MovieScene::AnimMixerBakeEvaluation::FBakeEvaluationScope::InvalidateEntities

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBakeEvaluation.cpp, строка 111 · function

```
void UE::MovieScene::AnimMixerBakeEvaluation::FBakeEvaluationScope::InvalidateEntities()
```

AST · строки 111–119

```
113 Объявляет — FInstanceRegistry* Registry = Linker->GetInstanceRegistry();
114 Если (Registry->IsHandleValid(InstanceHandle))
116   Объявляет — FSequenceInstance& Instance = Registry->MutateInstance(InstanceHandle);
117   Вызывает Instance.InvalidateCachedData()
```

<a id="sym-273940"></a>

## UE::MovieScene::AnimMixerBakeEvaluation::FBakeEvaluationScope::FlushAtTime

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBakeEvaluation.cpp, строка 123 · function

```
FBakeResult UE::MovieScene::AnimMixerBakeEvaluation::FBakeEvaluationScope::FlushAtTime(FFrameTime Time)
```

AST · строки 123–165

```
125 Объявляет — FFrameRate FrameRate = OriginalContext.GetFrameRate();
126 Объявляет — FMovieSceneEvaluationRange Range(Time, FrameRate);
127 Объявляет — FMovieSceneContext BakeContext(Range, EMovieScenePlayerStatus::Jumping);
128 Вызывает BakeContext.SetHasJumped(true)
129 Вызывает BakeContext.SetIsSilent(true)
131 Объявляет — int32 ResultIndexBefore = BakeSystem->BakedResults.Num();
133 Вызывает Runner->QueueUpdate(BakeContext, InstanceHandle)
134 Вызывает Runner->Flush()
136 Объявляет — FBakeResult Result;
137 Записывает в Result.Time значение Time
138 Если (BakeSystem->BakedResults.Num() > ResultIndexBefore)
140   Объявляет — UMovieSceneMixerBakeTargetSystem::FBakedResult& Baked = BakeSystem->BakedResults.Last();
141   Записывает в Result.RootMotionTransform значение Baked.RootMotionTransform
142   Записывает в Result.Pose значение MoveTemp(Baked.Pose)
143   Записывает в Result.Curves значение MoveTemp(Baked.Curves)
144   Записывает в Result.Attributes значение MoveTemp(Baked.Attributes)
150 Если (CaptureTarget)
152   Записывает в Result.AnimationSpaceRootMotion значение *CaptureTarget
154 Иначе
156   Записывает в Result.AnimationSpaceRootMotion значение Result.RootMotionTransform
159 Если (CaptureAccumTarget)
161   Записывает в Result.AnimSpaceAccumulatedTransform значение *CaptureAccumTarget
164 Возвращает Result
```

<a id="sym-273941"></a>

## UE::MovieScene::AnimMixerBakeEvaluation::EvaluateAtTime

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBakeEvaluation.cpp, строка 168 · function

```
FBakeResult UE::MovieScene::AnimMixerBakeEvaluation::EvaluateAtTime(UMovieSceneEntitySystemLinker * Linker,FInstanceHandle InstanceHandle,UMovieSceneAnimationMixerTrack * MixerTrack,FFrameTime Time,const FBakeFilter & Filter)
```

AST · строки 168–182

```
175 Если (!Linker || !MixerTrack)
177   Возвращает FBakeResult{ Time }
180 Объявляет — FBakeEvaluationScope Scope(Linker, InstanceHandle, MixerTrack, Filter);
181 Возвращает Scope.FlushAtTime(Time)
```

<a id="sym-273942"></a>

## UE::MovieScene::AnimMixerBakeEvaluation::EvaluateRange

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBakeEvaluation.cpp, строка 184 · function

```
TArray<FBakeResult> UE::MovieScene::AnimMixerBakeEvaluation::EvaluateRange(UMovieSceneEntitySystemLinker * Linker,FInstanceHandle InstanceHandle,UMovieSceneAnimationMixerTrack * MixerTrack,FFrameTime StartTime,FFrameTime FrameStep,int32 NumSamples,const FBakeFilter & Filter)
```

AST · строки 184–211

```
193 Объявляет — TArray<FBakeResult> Results;
194 Если (!Linker || !MixerTrack || NumSamples <= 0)
196   Возвращает Results
199 Вызывает Results.Reserve(NumSamples)
201 Объявляет — FBakeEvaluationScope Scope(Linker, InstanceHandle, MixerTrack, Filter);
203 Объявляет — FFrameTime CurrentTime = StartTime;
204 Цикл — for (int32 i = 0; i < NumSamples; ++i)
206   Вызывает Results.Add(Scope.FlushAtTime(CurrentTime))
207   Обновляет CurrentTime операцией += с FrameStep
210 Возвращает Results
```

<a id="sym-273943"></a>

## UE::MovieScene::AnimMixerBoneMatching::ComputeMatchOffset

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBoneMatching.cpp, строка 24 · function

```
FTransform UE::MovieScene::AnimMixerBoneMatching::ComputeMatchOffset(const FTransform & UnderlyingBoneCS,const FTransform & SectionBoneCS,const FTransform & SectionRootCS,const FTransform & SectionBoneRelToRoot,const FMovieSceneBoneMatchData & Settings)
```

AST · строки 24–101

```
32 Объявляет — const bool bAnyRotation = Settings.bMatchRotationX || Settings.bMatchRotationY || Settings.bMatchRotationZ;
33 Объявляет — FQuat DeltaRot = FQuat::Identity;
35 Если (bAnyRotation)
37   Объявляет — ERotationOrder RotationOrder = FindBestRotationOrder( Settings.bMatchRotationX, Settings.bMatchRotationY, Settings.bMatchRotationZ);
40   Объявляет — FQuat UnderlyingBoneQuat = UnderlyingBoneCS.GetRotation();
41   Объявляет — FQuat SecBoneQuat = SectionBoneCS.GetRotation();
42   Вызывает UnderlyingBoneQuat.EnforceShortestArcWith(SecBoneQuat)
46   Объявляет — FRotator UnderlyingRotation(FRotator::MakeFromEuler(EulerFromQuat(UnderlyingBoneQuat, RotationOrder)));
47   Объявляет — FRotator SecBoneRotation(FRotator::MakeFromEuler(EulerFromQuat(SecBoneQuat, RotationOrder)));
48   Вызывает SecBoneRotation.SetClosestToMe(UnderlyingRotation)
50   Если (!Settings.bMatchRotationZ)
52     Записывает в UnderlyingRotation.Yaw значение SecBoneRotation.Yaw
54   Если (!Settings.bMatchRotationY)
56     Записывает в UnderlyingRotation.Pitch значение SecBoneRotation.Pitch
58   Если (!Settings.bMatchRotationX)
60     Записывает в UnderlyingRotation.Roll значение SecBoneRotation.Roll
63   Объявляет — FQuat AdjustedUnderlyingQuat = QuatFromEuler(UnderlyingRotation.Euler(), RotationOrder);
68   Записывает в DeltaRot значение SectionRootCS.GetRotation().Inverse() * AdjustedUnderlyingQuat * SectionBoneRelToRoot.GetRotation().Inverse()
69   Вызывает DeltaRot.Normalize()
74 Объявляет — FQuat NewRootRot = SectionRootCS.GetRotation() * DeltaRot;
75 Объявляет — FTransform RotatedRoot(NewRootRot, SectionRootCS.GetTranslation());
76 Вызывает RotatedRoot.SetScale3D(FVector::OneVector)
77 Объявляет — FTransform PredictedBone = SectionBoneRelToRoot * RotatedRoot;
81 Объявляет — FVector TransDelta = UnderlyingBoneCS.GetTranslation() - PredictedBone.GetTranslation();
83 Если (!Settings.bMatchLocationX)
85   Записывает в TransDelta.X значение 0.0
87 Если (!Settings.bMatchLocationY)
89   Записывает в TransDelta.Y значение 0.0
91 Если (!Settings.bMatchLocationZ)
93   Записывает в TransDelta.Z значение 0.0
97 Объявляет — FTransform NewRoot(NewRootRot, SectionRootCS.GetTranslation() + TransDelta);
98 Вызывает NewRoot.SetScale3D(FVector::OneVector)
100 Возвращает SectionRootCS.GetRelativeTransformReverse(NewRoot)
```

<a id="sym-273944"></a>

## UE::MovieScene::AnimMixerBoneMatching::ResolveMatchTime

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBoneMatching.cpp, строка 104 · function

```
FFrameTime UE::MovieScene::AnimMixerBoneMatching::ResolveMatchTime(UMovieSceneSection * TargetSection,const FMovieSceneBoneMatchData & Settings,const FBoneMatchingContext & Context)
```

AST · строки 104–169

```
109 Выбор ветви — switch (Settings.MatchTimeMode)
111   Ветка EBoneMatchTimeMode::AtStartOfSelectedSection
112     Если (TargetSection->HasStartFrame())
114       Возвращает FFrameTime(TargetSection->GetInclusiveStartFrame())
116     Выходит из ближайшего цикла или switch — break;
118   Ветка EBoneMatchTimeMode::AtEndOfSelectedSection
119     Если (TargetSection->HasEndFrame())
121       Возвращает FFrameTime(TargetSection->GetExclusiveEndFrame() - 1)
123     Выходит из ближайшего цикла или switch — break;
125   Ветка EBoneMatchTimeMode::AtStartOfReferenceSection
126     Если (UMovieSceneSection* Ref = Settings.ReferenceSection.Get())
128       Если (Ref->HasStartFrame())
130         Возвращает FFrameTime(Ref->GetInclusiveStartFrame())
133     Выходит из ближайшего цикла или switch — break;
135   Ветка EBoneMatchTimeMode::AtEndOfReferenceSection
136     Если (UMovieSceneSection* Ref = Settings.ReferenceSection.Get())
138       Если (Ref->HasEndFrame())
140         Возвращает FFrameTime(Ref->GetExclusiveEndFrame() - 1)
143     Выходит из ближайшего цикла или switch — break;
145   Ветка EBoneMatchTimeMode::InBetween
146     Если (UMovieSceneSection* Ref = Settings.ReferenceSection.Get())
149       Объявляет — FFrameNumber TargetStart = TargetSection->HasStartFrame() ? TargetSection->GetInclusiveStartFrame() : FFrameNumber(0);
150       Объявляет — FFrameNumber RefEnd = Ref->HasEndFrame() ? Ref->GetExclusiveEndFrame() : TargetStart;
152       Возвращает FFrameTime((TargetStart.Value + RefEnd.Value) / 2)
154     Выходит из ближайшего цикла или switch — break;
156   Ветка EBoneMatchTimeMode::AtCurrentTime
157     Возвращает Context.CurrentTime
159   Ветка default
160     Выходит из ближайшего цикла или switch — break;
164 Если (TargetSection->HasStartFrame())
166   Возвращает FFrameTime(TargetSection->GetInclusiveStartFrame())
168 Возвращает FFrameTime(0)
```

<a id="sym-273945"></a>

## UE::MovieScene::AnimMixerBoneMatching::ExtractBoneComponentSpaceTransform

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBoneMatching.cpp, строка 175 · function

```
FTransform UE::MovieScene::AnimMixerBoneMatching::ExtractBoneComponentSpaceTransform(const UE::UAF::FLODPose & Pose,FName BoneName)
```

AST · строки 175–201

```
179 Если (!Pose.IsValid() || BoneName.IsNone())
181   Возвращает FTransform::Identity
184 Объявляет — FBoneIndexType BoneIndex = Pose.FindLODBoneIndexFromBoneName(BoneName);
185 Если (BoneIndex == INVALID_BONE_INDEX)
187   Возвращает FTransform::Identity
190 Объявляет — FTransform ComponentSpace = (FTransform)Pose.LocalTransformsView[BoneIndex];
192 Объявляет — FBoneIndexType ParentIndex = Pose.GetLODBoneParentIndex(BoneIndex);
193 Цикл с условием — while (ParentIndex != INVALID_BONE_INDEX)
195   Объявляет — FTransform ParentLocal = (FTransform)Pose.LocalTransformsView[ParentIndex];
196   Записывает в ComponentSpace значение ComponentSpace * ParentLocal
197   Записывает в ParentIndex значение Pose.GetLODBoneParentIndex(ParentIndex)
200 Возвращает ComponentSpace
```

<a id="sym-273946"></a>

## UE::MovieScene::AnimMixerBoneMatching::ComputeBoneMatch

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBoneMatching.cpp, строка 203 · function

```
FMovieSceneBoneMatchData UE::MovieScene::AnimMixerBoneMatching::ComputeBoneMatch(UMovieSceneSection * TargetSection,const FMovieSceneBoneMatchData & Settings,const FBoneMatchingContext & Context)
```

AST · строки 203–277

```
208 Объявляет — FMovieSceneBoneMatchData Result = Settings;
209 Записывает в Result.bIsValid значение false
210 Записывает в Result.bIsDirty значение false
211 Записывает в Result.MatchTransform значение FTransform::Identity
213 Если (!TargetSection || !Context.Linker || !Context.MixerTrack || Settings.BoneName.IsNone())
215   Возвращает Result
218 Объявляет — FFrameTime MatchTime = ResolveMatchTime(TargetSection, Settings, Context);
223 Объявляет — AnimMixerBakeEvaluation::FBakeFilter UnderlyingFilter;
224 Вызывает UnderlyingFilter.ExcludeSections.Add(FObjectKey(TargetSection))
225 Записывает в UnderlyingFilter.MaxPriority значение TargetSection->GetRowIndex()
226 Записывает в UnderlyingFilter.bSkipRootMotionConversion значение false
228 Объявляет — AnimMixerBakeEvaluation::FBakeResult UnderlyingResult = AnimMixerBakeEvaluation::EvaluateAtTime( Context.Linker, Context.InstanceHandle, Context.MixerTrack, MatchTime, UnderlyingFilter);
235 Объявляет — FTransform UnderlyingBoneRelToRoot = ExtractBoneComponentSpaceTransform(UnderlyingResult.Pose, Settings.BoneName);
236 Вызывает UnderlyingBoneRelToRoot.NormalizeRotation()
237 Объявляет — FTransform UnderlyingRootCS = UnderlyingResult.AnimationSpaceRootMotion;
238 Вызывает UnderlyingRootCS.NormalizeRotation()
240 Объявляет — FTransform UnderlyingBoneCS = UnderlyingBoneRelToRoot * UnderlyingRootCS;
244 Объявляет — AnimMixerBakeEvaluation::FBakeFilter SectionFilter;
245 Вызывает SectionFilter.IncludeOnlySections.Add(FObjectKey(TargetSection))
246 Записывает в SectionFilter.bSkipRootMotionConversion значение true
248 Объявляет — AnimMixerBakeEvaluation::FBakeResult SectionResult = AnimMixerBakeEvaluation::EvaluateAtTime( Context.Linker, Context.InstanceHandle, Context.MixerTrack, MatchTime, SectionFilter);
253 Объявляет — FTransform SectionBoneRelToRoot = ExtractBoneComponentSpaceTransform(SectionResult.Pose, Settings.BoneName);
254 Вызывает SectionBoneRelToRoot.NormalizeRotation()
255 Объявляет — FTransform SectionRootCS = SectionResult.RootMotionTransform;
256 Вызывает SectionRootCS.NormalizeRotation()
257 Объявляет — FTransform SectionBoneCS = SectionBoneRelToRoot * SectionRootCS;
259 Если (!UnderlyingResult.IsValid() || !SectionResult.IsValid())
267   Объявляет — FMovieSceneBoneMatchData Preserved = Settings;
268   Записывает в Preserved.bIsDirty значение true
269   Возвращает Preserved
272 Записывает в Result.MatchTransform значение ComputeMatchOffset(UnderlyingBoneCS, SectionBoneCS, SectionRootCS, SectionBoneRelToRoot, Settings)
273 Записывает в Result.bIsValid значение true
274 Записывает в Result.MatchTime значение MatchTime.FloorToFrame()
276 Возвращает Result
```

<a id="sym-273947"></a>

## UE::MovieScene::AnimMixerBoneMatching::DoesSectionAffectBoneMatch

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBoneMatching.cpp, строка 279 · function

```
bool UE::MovieScene::AnimMixerBoneMatching::DoesSectionAffectBoneMatch(UMovieSceneSection * UpdatedSection,UMovieSceneSection * Other,FFrameNumber MatchKeyTime,UMovieSceneSection * OtherReferenceSection)
```

AST · строки 279–309

```
285 Если (!UpdatedSection || !Other)
287   Возвращает false
290 Если (OtherReferenceSection == UpdatedSection)
292   Возвращает true
296 Если (UpdatedSection->GetRowIndex() > Other->GetRowIndex())
298   Возвращает false
303 Если (UpdatedSection->HasStartFrame() && UpdatedSection->GetInclusiveStartFrame() > MatchKeyTime)
305   Возвращает false
308 Возвращает true
```

<a id="sym-273948"></a>

## UE::MovieScene::AnimMixerBoneMatching::PropagateRematch

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBoneMatching.cpp, строка 311 · function

```
void UE::MovieScene::AnimMixerBoneMatching::PropagateRematch(UMovieSceneSection * UpdatedSection,const FBoneMatchingContext & Context,TSet<UMovieSceneSection * > & Visited)
```

AST · строки 311–385

```
316 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = Context.MixerTrack;
317 Если (!MixerTrack)
319   Завершает вызов без значения
322 Перебор — for (UMovieSceneSection* Other : MixerTrack->GetAllSections())
324   Если (!Other || Other == UpdatedSection || Visited.Contains(Other))
326     Переходит к следующей итерации — continue;
328   Если (Other->IsA<UMovieSceneAnimTransitionSectionBase>())
330     Переходит к следующей итерации — continue;
333   Объявляет — UMovieSceneRootMotionSettingsDecoration* Decoration = Other->FindDecoration<UMovieSceneRootMotionSettingsDecoration>();
334   Если (!Decoration || !Decoration->HasBoneMatch())
336     Переходит к следующей итерации — continue;
339   Объявляет — TMovieSceneChannelData<FMovieSceneBoneMatchData> Data = Decoration->BoneMatchChannel.GetData();
340   Объявляет — TArrayView<FMovieSceneBoneMatchData> Values = Data.GetValues();
341   Объявляет — TArrayView<const FFrameNumber> Times = Data.GetTimes();
342   Если (Values.Num() == 0 || Times.Num() == 0)
344     Переходит к следующей итерации — continue;
347   Объявляет — FMovieSceneBoneMatchData& KeyValue = Values[0];
348   Объявляет — const FFrameNumber KeyTime = Times[0];
349   Объявляет — UMovieSceneSection* RefSection = KeyValue.ReferenceSection.Get();
351   Если (!DoesSectionAffectBoneMatch(UpdatedSection, Other, KeyTime, RefSection))
353     Переходит к следующей итерации — continue;
356   Вызывает Visited.Add(Other)
359   Если (RefSection)
361     Объявляет — TRange<FFrameNumber> Overlap = TRange<FFrameNumber>::Intersection(Other->GetRange(), RefSection->GetRange());
362     Если (Overlap.IsEmpty() || !Overlap.Contains(KeyTime))
364       Вызывает Decoration->Modify()
365       Записывает в KeyValue.bIsValid значение false
366       Записывает в KeyValue.bIsDirty значение true
367       Переходит к следующей итерации — continue;
371   Объявляет — FBoneMatchingContext ChainContext = Context;
372   Записывает в ChainContext.CurrentTime значение FFrameTime(KeyTime)
374   Объявляет — FMovieSceneBoneMatchData Result = ComputeBoneMatch(Other, KeyValue, ChainContext);
377   Вызывает Decoration->Modify()
378   Записывает в KeyValue значение Result
380   Если (Result.bIsValid)
382     Вызывает PropagateRematch(Other, Context, Visited)
```

<a id="sym-273949"></a>

## FBusDependencyGraph::TopologicalSort

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBusUtils.cpp, строка 17 · function

```
TArray<int32> FBusDependencyGraph::TopologicalSort()
```

AST · строки 17–75

```
19 Объявляет — TMap<FName, int32> WriterByBus;
20 Цикл — for (int32 i = 0; i < Nodes.Num(); ++i)
22   Если (!Nodes[i].WritesToBus.IsNone())
24     Вызывает WriterByBus.Add(Nodes[i].WritesToBus, i)
26   Записывает в Nodes[i].InDegree значение 0
27   Вызывает Nodes[i].Dependents.Reset()
30 Цикл — for (int32 ReaderIdx = 0; ReaderIdx < Nodes.Num(); ++ReaderIdx)
32   Перебор — for (const FName& ReadBus : Nodes[ReaderIdx].ReadsFromBuses)
34     Если (ReadBus == Nodes[ReaderIdx].WritesToBus)
36       Переходит к следующей итерации — continue;
38     Если (int32* WriterIdx = WriterByBus.Find(ReadBus))
40       Если (*WriterIdx != ReaderIdx)
42         Вызывает Nodes[*WriterIdx].Dependents.AddUnique(ReaderIdx)
43         Операция — Nodes[ReaderIdx].InDegree++
49 Объявляет — TArray<int32> Queue;
50 Цикл — for (int32 i = 0; i < Nodes.Num(); ++i)
52   Если (Nodes[i].InDegree == 0)
54     Вызывает Queue.Add(i)
58 Объявляет — TArray<int32> Result;
59 Вызывает Result.Reserve(Nodes.Num())
60 Объявляет — int32 QueueHead = 0;
61 Цикл с условием — while (QueueHead < Queue.Num())
63   Объявляет — int32 Current = Queue[QueueHead++];
64   Вызывает Result.Add(Current)
65   Перебор — for (int32 DepIdx : Nodes[Current].Dependents)
67     Если (--Nodes[DepIdx].InDegree == 0)
69       Вызывает Queue.Add(DepIdx)
74 Возвращает Result
```

<a id="sym-273950"></a>

## FBusDependencyGraph::IsReachable

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBusUtils.cpp, строка 77 · function

```
bool FBusDependencyGraph::IsReachable(FName StartBus,FName TargetBus) const
```

AST · строки 77–113

```
79 Объявляет — TMap<FName, TArrayView<const FName>> AdjMap;
80 Перебор — for (const FNode& Node : Nodes)
82   Если (!Node.WritesToBus.IsNone() && !Node.ReadsFromBuses.IsEmpty())
84     Вызывает AdjMap.Add(Node.WritesToBus, Node.ReadsFromBuses)
88 Объявляет — TSet<FName> Visited;
89 Объявляет — TArray<FName> Stack;
90 Вызывает Stack.Add(StartBus)
91 Цикл с условием — while (!Stack.IsEmpty())
93   Объявляет — FName Current = Stack.Pop();
94   Если (Current == TargetBus)
96     Возвращает true
98   Если (Visited.Contains(Current))
100     Переходит к следующей итерации — continue;
102   Вызывает Visited.Add(Current)
104   Если (const TArrayView<const FName>* Reads = AdjMap.Find(Current))
106     Перебор — for (const FName& Name : *Reads)
108       Вызывает Stack.Add(Name)
112 Возвращает false
```

<a id="sym-273951"></a>

## __anond905f6610111::GatherBusReads

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBusUtils.cpp, строка 122 · function

```
TArray<FName> __anond905f6610111::GatherBusReads(UMovieSceneAnimationMixerTrack * Track)
```

AST · строки 122–136

```
124 Объявляет — TArray<FName> Reads;
125 Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
127   Если (UMovieSceneAnimBusSection* BusSection = Cast<UMovieSceneAnimBusSection>(Section))
129     Если (!BusSection->BusName.IsNone())
131       Вызывает Reads.AddUnique(BusSection->BusName)
135 Возвращает Reads
```

<a id="sym-273952"></a>

## __anond905f6610111::BuildGraphFromTracks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBusUtils.cpp, строка 138 · function

```
FBusDependencyGraph __anond905f6610111::BuildGraphFromTracks(TArrayView<UMovieSceneAnimationMixerTrack * const> MixerTracks)
```

AST · строки 138–154

```
140 Объявляет — FBusDependencyGraph Graph;
141 Перебор — for (UMovieSceneAnimationMixerTrack* Track : MixerTracks)
143   Объявляет — const FMovieSceneAnimBusTarget* BusTarget = Track->MixedAnimationTarget.GetPtr<FMovieSceneAnimBusTarget>();
144   Если (!BusTarget || BusTarget->BusName.IsNone())
146     Переходит к следующей итерации — continue;
149   Объявляет — FBusDependencyGraph::FNode& Node = Graph.Nodes.AddDefaulted_GetRef();
150   Записывает в Node.WritesToBus значение BusTarget->BusName
151   Записывает в Node.ReadsFromBuses значение GatherBusReads(Track)
153 Возвращает Graph
```

<a id="sym-273953"></a>

## __anond905f6610111::GatherMixerTracksRecursive

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBusUtils.cpp, строка 156 · function

```
void __anond905f6610111::GatherMixerTracksRecursive(UMovieSceneSequence * Sequence,TArray<UMovieSceneAnimationMixerTrack * > & OutTracks,TSet<UMovieSceneSequence * > & Visited)
```

AST · строки 156–198

```
158 Если (!Sequence || Visited.Contains(Sequence))
160   Завершает вызов без значения
162 Вызывает Visited.Add(Sequence)
164 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
165 Если (!MovieScene)
167   Завершает вызов без значения
170 Объявляет — const UMovieScene* ConstMovieScene = MovieScene;
171 Перебор — for (const FMovieSceneBinding& Binding : ConstMovieScene->GetBindings())
173   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
175     Если (UMovieSceneAnimationMixerTrack* MixerTrack = Cast<UMovieSceneAnimationMixerTrack>(Track))
177       Вызывает OutTracks.Add(MixerTrack)
182 Перебор — for (UMovieSceneTrack* MasterTrack : MovieScene->GetTracks())
184   Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(MasterTrack))
186     Перебор — for (UMovieSceneSection* Section : SubTrack->GetAllSections())
188       Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
190         Если (UMovieSceneSequence* SubSequence = SubSection->GetSequence())
192           Вызывает GatherMixerTracksRecursive(SubSequence, OutTracks, Visited)
```

<a id="sym-273954"></a>

## FAnimMixerBusUtils::GatherBusNamesFromSequence

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBusUtils.cpp, строка 206 · function

```
TArray<FName> FAnimMixerBusUtils::GatherBusNamesFromSequence(UMovieSceneSequence * RootSequence)
```

AST · строки 206–239

```
208 Объявляет — TSet<FName> BusNames;
210 Объявляет — TArray<UMovieSceneAnimationMixerTrack*> Tracks;
211 Объявляет — TSet<UMovieSceneSequence*> Visited;
212 Вызывает GatherMixerTracksRecursive(RootSequence, Tracks, Visited)
214 Перебор — for (UMovieSceneAnimationMixerTrack* Track : Tracks)
216   Если (const FMovieSceneAnimBusTarget* BusTarget = Track->MixedAnimationTarget.GetPtr<FMovieSceneAnimBusTarget>())
218     Если (!BusTarget->BusName.IsNone())
220       Вызывает BusNames.Add(BusTarget->BusName)
224   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
226     Если (UMovieSceneAnimBusSection* BusSection = Cast<UMovieSceneAnimBusSection>(Section))
228       Если (!BusSection->BusName.IsNone())
230         Вызывает BusNames.Add(BusSection->BusName)
236 Объявляет — TArray<FName> Result = BusNames.Array();
237 Вызывает Result.Sort(FNameLexicalLess())
238 Возвращает Result
```

<a id="sym-273955"></a>

## FAnimMixerBusUtils::ComputeBusEvaluationOrder

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBusUtils.cpp, строка 241 · function

```
TArray<FName> FAnimMixerBusUtils::ComputeBusEvaluationOrder(TArrayView<UMovieSceneAnimationMixerTrack * const> MixerTracks)
```

AST · строки 241–285

```
243 Объявляет — FBusDependencyGraph Graph = BuildGraphFromTracks(MixerTracks);
244 Если (Graph.Nodes.IsEmpty())
246   Возвращает {}
251 Объявляет — TSet<FName> SelfReferencingBuses;
252 Перебор — for (const FBusDependencyGraph::FNode& Node : Graph.Nodes)
254   Если (Node.ReadsFromBuses.Contains(Node.WritesToBus))
256     Вызывает SelfReferencingBuses.Add(Node.WritesToBus)
257     Вызывает ensureMsgf(false, TEXT("Bus '%s' reads from itself."), *Node.WritesToBus.ToString())
261 Объявляет — TArray<int32> Sorted = Graph.TopologicalSort();
263 Если (Sorted.Num() < Graph.Nodes.Num())
265   Перебор — for (const FBusDependencyGraph::FNode& Node : Graph.Nodes)
267     Если (Node.InDegree > 0)
269       Вызывает ensureMsgf(false, TEXT("Bus dependency cycle detected involving bus '%s'."), *Node.WritesToBus.ToString())
274 Объявляет — TArray<FName> Result;
275 Вызывает Result.Reserve(Sorted.Num())
276 Перебор — for (int32 Idx : Sorted)
278   Объявляет — FName BusName = Graph.Nodes[Idx].WritesToBus;
279   Если (!SelfReferencingBuses.Contains(BusName))
281     Вызывает Result.Add(BusName)
284 Возвращает Result
```

<a id="sym-273956"></a>

## FAnimMixerBusUtils::ValidateBusTopology

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBusUtils.cpp, строка 287 · function

```
FAnimMixerBusValidationResult FAnimMixerBusUtils::ValidateBusTopology(TArrayView<UMovieSceneAnimationMixerTrack * const> MixerTracks)
```

AST · строки 287–386

```
289 Объявляет — FAnimMixerBusValidationResult Result;
291 Объявляет — TArray<FName> Writers;
292 Объявляет — TArray<FName> Readers;
294 Перебор — for (UMovieSceneAnimationMixerTrack* Track : MixerTracks)
296   Если (const FMovieSceneAnimBusTarget* BusTarget = Track->MixedAnimationTarget.GetPtr<FMovieSceneAnimBusTarget>())
298     Если (!BusTarget->BusName.IsNone())
300       Вызывает Writers.Add(BusTarget->BusName)
304   Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
306     Если (UMovieSceneAnimBusSection* BusSection = Cast<UMovieSceneAnimBusSection>(Section))
308       Если (!BusSection->BusName.IsNone())
310         Вызывает Readers.Add(BusSection->BusName)
317 Объявляет — TMap<FName, int32> WriterCounts;
318 Перебор — for (const FName& Name : Writers)
320   Операция — WriterCounts.FindOrAdd(Name)++
322 Перебор — for (const auto& Pair : WriterCounts)
324   Если (Pair.Value > 1)
326     Вызывает Result.Warnings.Add(FString::Printf( TEXT("Multiple mixers write to bus '%s'. Only one will take effect per frame."), *Pair.Key.ToString()))
333 Объявляет — TSet<FName> WrittenBuses(Writers);
334 Перебор — for (const FName& Name : Readers)
336   Если (!WrittenBuses.Contains(Name))
338     Вызывает Result.Warnings.Add(FString::Printf( TEXT("Bus section references bus '%s' but no mixer targets that bus."), *Name.ToString()))
345 Объявляет — TSet<FName> ReadBuses(Readers);
346 Перебор — for (const FName& Name : Writers)
348   Если (!ReadBuses.Contains(Name))
350     Вызывает Result.Warnings.Add(FString::Printf( TEXT("Mixer targets bus '%s' but no bus section reads from it."), *Name.ToString()))
357 Объявляет — FBusDependencyGraph Graph = BuildGraphFromTracks(MixerTracks);
359 Перебор — for (const FBusDependencyGraph::FNode& Node : Graph.Nodes)
361   Если (Node.ReadsFromBuses.Contains(Node.WritesToBus))
363     Вызывает Result.Errors.Add(FString::Printf( TEXT("Mixer reads from bus '%s' which it also writes to."), *Node.WritesToBus.ToString()))
369 Объявляет — TArray<int32> Sorted = Graph.TopologicalSort();
370 Если (Sorted.Num() < Graph.Nodes.Num())
372   Объявляет — TArray<FString> CycleBuses;
373   Цикл — for (int32 i = 0; i < Graph.Nodes.Num(); ++i)
375     Если (Graph.Nodes[i].InDegree > 0)
377       Вызывает CycleBuses.Add(Graph.Nodes[i].WritesToBus.ToString())
380   Вызывает Result.Errors.Add(FString::Printf( TEXT("Bus dependency cycle detected involving buses: %s."), *FString::Join(CycleBuses, TEXT(", "))))
385 Возвращает Result
```

<a id="sym-273957"></a>

## FAnimMixerBusUtils::WouldBusSectionCreateCycle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBusUtils.cpp, строка 388 · function

```
bool FAnimMixerBusUtils::WouldBusSectionCreateCycle(FName BusName,UMovieSceneAnimationMixerTrack * Track,TArrayView<UMovieSceneAnimationMixerTrack * const> MixerTracks)
```

AST · строки 388–420

```
391 Если (!Track || BusName.IsNone())
393   Возвращает false
396 Объявляет — const FMovieSceneAnimBusTarget* BusTarget = Track->MixedAnimationTarget.GetPtr<FMovieSceneAnimBusTarget>();
397 Если (!BusTarget || BusTarget->BusName.IsNone())
399   Возвращает false
402 Если (BusTarget->BusName == BusName)
404   Возвращает true
407 Объявляет — FBusDependencyGraph Graph = BuildGraphFromTracks(MixerTracks);
410 Перебор — for (FBusDependencyGraph::FNode& Node : Graph.Nodes)
412   Если (Node.WritesToBus == BusTarget->BusName)
414     Вызывает Node.ReadsFromBuses.AddUnique(BusName)
415     Выходит из ближайшего цикла или switch — break;
419 Возвращает Graph.IsReachable(BusName, BusTarget->BusName)
```

<a id="sym-273958"></a>

## FAnimMixerBusUtils::WouldBusTargetCreateCycle

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerBusUtils.cpp, строка 422 · function

```
bool FAnimMixerBusUtils::WouldBusTargetCreateCycle(FName BusName,UMovieSceneAnimationMixerTrack * Track,TArrayView<UMovieSceneAnimationMixerTrack * const> MixerTracks)
```

AST · строки 422–457

```
425 Если (!Track || BusName.IsNone())
427   Возвращает false
430 Объявляет — TArray<FName> TrackReads = GatherBusReads(Track);
431 Если (TrackReads.IsEmpty())
433   Возвращает false
436 Если (TrackReads.Contains(BusName))
438   Возвращает true
441 Объявляет — FBusDependencyGraph Graph = BuildGraphFromTracks(MixerTracks);
444 Объявляет — FBusDependencyGraph::FNode& HypNode = Graph.Nodes.AddDefaulted_GetRef();
445 Записывает в HypNode.WritesToBus значение BusName
446 Записывает в HypNode.ReadsFromBuses значение TrackReads
448 Перебор — for (const FName& ReadBus : TrackReads)
450   Если (Graph.IsReachable(ReadBus, BusName))
452     Возвращает true
456 Возвращает false
```

<a id="sym-273959"></a>

## UE::MovieScene::FAnimMixerComponentTypes::Get

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerComponentTypes.cpp, строка 21 · function

```
FAnimMixerComponentTypes * UE::MovieScene::FAnimMixerComponentTypes::Get()
```

AST · строки 21–29

```
23 Если (!GAnimMixerComponentTypes.IsValid())
25   Вызывает check(!GAnimMixerComponentTypesDestroyed)
26   Вызывает GAnimMixerComponentTypes.Reset(new FAnimMixerComponentTypes)
28 Возвращает GAnimMixerComponentTypes.Get()
```

<a id="sym-273960"></a>

## UE::MovieScene::FAnimMixerComponentTypes::Destroy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerComponentTypes.cpp, строка 31 · function

```
void UE::MovieScene::FAnimMixerComponentTypes::Destroy()
```

AST · строки 31–35

```
33 Вызывает GAnimMixerComponentTypes.Reset()
34 Записывает в GAnimMixerComponentTypesDestroyed значение true
```

<a id="sym-273961"></a>

## UE::MovieScene::FAnimMixerComponentTypes::FAnimMixerComponentTypes

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimMixerComponentTypes.cpp, строка 37 · function

```
UE::MovieScene::FAnimMixerComponentTypes::FAnimMixerComponentTypes()
```

AST · строки 37–87

```
39 Объявляет — FBuiltInComponentTypes* BuiltInTypes = FBuiltInComponentTypes::Get();
40 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
42 Вызывает ComponentRegistry->NewComponentType(&Priority, TEXT("Mixed Animation Priority"))
43 Вызывает ComponentRegistry->NewComponentType(&Target, TEXT("Mixed Animation Target"))
44 Вызывает ComponentRegistry->NewComponentType(&Task, TEXT("Mixed Animation Task"))
45 Вызывает ComponentRegistry->NewComponentType(&MixerTask, TEXT("Mixed Animation Mixer Task"))
46 Вызывает ComponentRegistry->NewComponentType(&BlendProviderData, TEXT("Mixed Animation Blend Provider Data"))
47 Вызывает ComponentRegistry->NewComponentType(&RootMotionSettings, TEXT("Root Motion Settings"))
48 Вызывает ComponentRegistry->NewComponentType(&MeshComponent, TEXT("Mixed Animation Mesh Component"))
49 Вызывает ComponentRegistry->NewComponentType(&MixerRootMotion, TEXT("Root Motion"))
50 Вызывает ComponentRegistry->NewComponentType(&MixerEntry, TEXT("MixerEntry"))
51 Вызывает ComponentRegistry->NewComponentType(&RootDestination, TEXT("Root Destination"))
52 Вызывает ComponentRegistry->NewComponentType(&MixerLayer, TEXT("Mixer Layer"))
53 Вызывает ComponentRegistry->NewComponentType(&MirrorTable, TEXT("Mirror Table"))
54 Вызывает ComponentRegistry->NewComponentType(&BoneMatchTransform, TEXT("Bone Match Transform"))
55 Вызывает ComponentRegistry->NewComponentType(&GapBehavior, TEXT("Gap Behavior"))
56 Вызывает ComponentRegistry->NewComponentType(&EntityOwner, TEXT("Entity Owner"))
57 Вызывает ComponentRegistry->NewComponentType(&LayerBlendTask, TEXT("Layer Blend Task"))
58 Вызывает ComponentRegistry->NewComponentType(&BusName, TEXT("Bus Name"))
60 Записывает в Tags.Transition значение ComponentRegistry->NewTag(TEXT("Transition"))
61 Записывает в Tags.SkipPoseWeight значение ComponentRegistry->NewTag(TEXT("Skip Pose Weight"))
62 Записывает в Tags.LayerWeight значение ComponentRegistry->NewTag(TEXT("Layer Weight"))
63 Записывает в Tags.PreBakeRootMotion значение ComponentRegistry->NewTag(TEXT("Pre Bake Root Motion"))
65 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(Priority)
66 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(Target)
67 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(Task)
68 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(MixerTask)
69 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(BlendProviderData)
70 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(RootMotionSettings)
71 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(MeshComponent)
72 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(MixerRootMotion)
73 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(RootDestination)
74 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(MixerLayer)
75 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(GapBehavior)
76 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(EntityOwner)
77 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(BoneMatchTransform)
79 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(MirrorTable)
80 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(BusName)
82 Вызывает ComponentRegistry->Factories.DefineChildComponent(RootDestination, MixerRootMotion)
83 Вызывает ComponentRegistry->Factories.DefineChildComponent(Task, MixerEntry)
85 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.Transition, Tags.Transition)
86 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.LayerWeight, Tags.LayerWeight)
```

<a id="sym-273962"></a>

## FAnimNode_SequencerMixerTarget::FAnimNode_SequencerMixerTarget

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimNode_SequencerMixerTarget.cpp, строка 16 · function

```
FAnimNode_SequencerMixerTarget::FAnimNode_SequencerMixerTarget()
```

AST · строки 16–19

```
17 Инициализирует — : TargetName(DefaultTargetName)
18 Пустое тело функции.
```

<a id="sym-273963"></a>

## FAnimNode_SequencerMixerTarget::Initialize_AnyThread

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimNode_SequencerMixerTarget.cpp, строка 21 · function

```
void FAnimNode_SequencerMixerTarget::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST · строки 21–25

```
23 Вызывает FAnimNode_Base::Initialize_AnyThread(Context)
24 Вызывает SourcePose.Initialize(Context)
```

<a id="sym-273964"></a>

## FAnimNode_SequencerMixerTarget::CacheBones_AnyThread

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimNode_SequencerMixerTarget.cpp, строка 27 · function

```
void FAnimNode_SequencerMixerTarget::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST · строки 27–31

```
29 Вызывает FAnimNode_Base::CacheBones_AnyThread(Context)
30 Вызывает SourcePose.CacheBones(Context)
```

<a id="sym-273965"></a>

## FAnimNode_SequencerMixerTarget::Update_AnyThread

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimNode_SequencerMixerTarget.cpp, строка 33 · function

```
void FAnimNode_SequencerMixerTarget::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST · строки 33–48

```
35 Вызывает FAnimNode_Base::Update_AnyThread(Context)
36 Вызывает SourcePose.Update(Context)
40 Если (UAnimInstance* AnimInstance = Cast<UAnimInstance>(Context.AnimInstanceProxy->GetAnimInstanceObject()))
42   Объявляет — FAnimSubsystem_SequencerMixer& MixerSubsystem = AnimInstance->GetSubsystem<FAnimSubsystem_SequencerMixer>();
43   Перебор — for (FSequencerMixerPendingNotifyBatch& Batch : MixerSubsystem.ConsumePendingNotifyBatches(TargetName))
45     Вызывает Context.AnimInstanceProxy->AddAnimNotifies(Batch.Notifies, Batch.Weight)
```

<a id="sym-273966"></a>

## FAnimNode_SequencerMixerTarget::Evaluate_AnyThread

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimNode_SequencerMixerTarget.cpp, строка 50 · function

```
void FAnimNode_SequencerMixerTarget::Evaluate_AnyThread(FPoseContext & Output)
```

AST · строки 50–55

```
52 Вызывает SourcePose.Evaluate(Output)
54 Вызывает ApplySequencerMixedPose(Output, TargetName)
```

<a id="sym-273967"></a>

## FAnimNode_SequencerMixerTarget::ApplySequencerMixedPose

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimNode_SequencerMixerTarget.cpp, строка 57 · function

```
void FAnimNode_SequencerMixerTarget::ApplySequencerMixedPose(FPoseContext & Output,FName InTargetName)
```

AST · строки 57–125

```
59 Объявляет — UAnimInstance* AnimInstance = Cast<UAnimInstance>(Output.GetAnimInstanceObject());
61 Объявляет — const FAnimSubsystem_SequencerMixer& MixerSubsystem = AnimInstance->GetSubsystem<FAnimSubsystem_SequencerMixer>();
63 Объявляет — const TSharedPtr<FAnimNextEvaluationTask>* MixerTask = MixerSubsystem.GetEvalTask(InTargetName);
64 Если (!MixerTask || !MixerTask->IsValid())
66   Завершает вызов без значения
69 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = AnimInstance->GetSkelMeshComponent();
71 Если (!SkeletalMeshComponent)
73   Завершает вызов без значения
76 Объявляет — int32 LODLevel = Output.AnimInstanceProxy->GetLODLevel();
78 Объявляет — using namespace UE::UAF;
80 Объявляет — FDataHandle RefPoseHandle = FDataRegistry::Get()->GetOrGenerateReferencePose(SkeletalMeshComponent);
81 Объявляет — FAnimNextGraphReferencePose GraphReferencePose(RefPoseHandle);
83 Объявляет — const UE::UAF::FReferencePose& RefPose = RefPoseHandle.GetRef<UE::UAF::FReferencePose>();
84 Объявляет — FAnimNextGraphLODPose ResultPose;
85 Записывает в ResultPose.LODPose значение FLODPoseHeap(RefPose, LODLevel, true, Output.ExpectsAdditivePose())
88 Объявляет — bool bHasValidOutput = false;
89 Объявляет — FEvaluationVM EvaluationVM(EEvaluationFlags::All, RefPose, LODLevel);
93 Объявляет — FKeyframeState Keyframe = EvaluationVM.MakeReferenceKeyframe(false);
94 Вызывает FGenerationTools::RemapPose(Output, Keyframe.Pose)
95 Вызывает Keyframe.Curves.CopyFrom(Output.Curve)
97 Вызывает Keyframe.Attributes.CopyFrom(Output.CustomAttributes)
99 Вызывает EvaluationVM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(Keyframe)))
101 Вызывает MixerTask->Get()->Execute(EvaluationVM)
103 Объявляет — TUniquePtr<FKeyframeState> EvaluatedKeyframe;
104 Если (EvaluationVM.PopValue(KEYFRAME_STACK_NAME, EvaluatedKeyframe))
106   Вызывает ResultPose.LODPose.CopyFrom(EvaluatedKeyframe->Pose)
107   Вызывает ResultPose.Curves.CopyFrom(EvaluatedKeyframe->Curves)
108   Вызывает ResultPose.Attributes.CopyFrom(EvaluatedKeyframe->Attributes)
109   Записывает в bHasValidOutput значение true
112 Если (!bHasValidOutput)
115   Объявляет — FKeyframeState ReferenceKeyframe = EvaluationVM.MakeReferenceKeyframe(Output.ExpectsAdditivePose());
116   Вызывает ResultPose.LODPose.CopyFrom(ReferenceKeyframe.Pose)
117   Вызывает ResultPose.Curves.CopyFrom(ReferenceKeyframe.Curves)
118   Вызывает ResultPose.Attributes.CopyFrom(ReferenceKeyframe.Attributes)
122 Вызывает FGenerationTools::RemapPose(ResultPose.LODPose, Output)
123 Вызывает Output.Curve.CopyFrom(ResultPose.Curves)
124 Вызывает FGenerationTools::RemapAttributes(ResultPose.LODPose, ResultPose.Attributes, Output)
```

<a id="sym-273968"></a>

## FAnimSubsystem_SequencerMixer::Initialize_WorkerThread

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimSubsystem_SequencerMixer.cpp, строка 5 · function

```
void FAnimSubsystem_SequencerMixer::Initialize_WorkerThread()
```

AST · строки 5–9

```
7 Вызывает TargetToTaskMap.Empty()
8 Вызывает TargetToPendingNotifiesMap.Empty()
```

<a id="sym-273969"></a>

## FAnimSubsystem_SequencerMixer::RegisterEvalTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimSubsystem_SequencerMixer.cpp, строка 11 · function

```
void FAnimSubsystem_SequencerMixer::RegisterEvalTask(const FName TargetName,TSharedPtr<FAnimNextEvaluationTask> EvalTask)
```

AST · строки 11–15

```
14 Записывает в TargetToTaskMap.FindOrAdd(TargetName) значение EvalTask
```

<a id="sym-273970"></a>

## FAnimSubsystem_SequencerMixer::GetEvalTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimSubsystem_SequencerMixer.cpp, строка 17 · function

```
const TSharedPtr<FAnimNextEvaluationTask> * FAnimSubsystem_SequencerMixer::GetEvalTask(const FName TargetName) const
```

Возвращает результат TargetToTaskMap.Find с аргументами TargetName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает TargetToTaskMap.Find(TargetName)
```

<a id="sym-273971"></a>

## FAnimSubsystem_SequencerMixer::ResetEvalTasks

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimSubsystem_SequencerMixer.cpp, строка 22 · function

```
void FAnimSubsystem_SequencerMixer::ResetEvalTasks()
```

AST · строки 22–26

```
24 Вызывает TargetToTaskMap.Reset()
25 Вызывает TargetToPendingNotifiesMap.Reset()
```

<a id="sym-273972"></a>

## FAnimSubsystem_SequencerMixer::StagePendingNotifyBatches

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimSubsystem_SequencerMixer.cpp, строка 28 · function

```
void FAnimSubsystem_SequencerMixer::StagePendingNotifyBatches(const FName TargetName,TArray<FSequencerMixerPendingNotifyBatch> && InBatches)
```

AST · строки 28–31

```
30 Записывает в TargetToPendingNotifiesMap.FindOrAdd(TargetName) значение MoveTemp(InBatches)
```

<a id="sym-273973"></a>

## FAnimSubsystem_SequencerMixer::ConsumePendingNotifyBatches

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/AnimSubsystem_SequencerMixer.cpp, строка 33 · function

```
TArray<FSequencerMixerPendingNotifyBatch> FAnimSubsystem_SequencerMixer::ConsumePendingNotifyBatches(const FName TargetName)
```

AST · строки 33–42

```
35 Объявляет — TArray<FSequencerMixerPendingNotifyBatch> Result;
36 Если (TArray<FSequencerMixerPendingNotifyBatch>* Found = TargetToPendingNotifiesMap.Find(TargetName))
38   Записывает в Result значение MoveTemp(*Found)
39   Вызывает TargetToPendingNotifiesMap.Remove(TargetName)
41 Возвращает Result
```

<a id="sym-273974"></a>

## FAnimNextTransitionEvaluationTask::Update

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/EvaluationVM/Tasks/TransitionEvaluationTask.cpp, строка 7 · function

```
void FAnimNextTransitionEvaluationTask::Update(const TSharedPtr<FAnimNextEvaluationTask> & InFromTask,const TSharedPtr<FAnimNextEvaluationTask> & InToTask,double InBlendWeight,float InDeltaTime)
```

AST · строки 7–17

```
13 Записывает в FromTask значение InFromTask
14 Записывает в ToTask значение InToTask
15 Записывает в BlendWeight значение InBlendWeight
16 Записывает в DeltaTime значение InDeltaTime
```

<a id="sym-273975"></a>

## UMovieSceneAnimBusSection::UMovieSceneAnimBusSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimBusSection.cpp, строка 16 · function

```
UMovieSceneAnimBusSection::UMovieSceneAnimBusSection()
```

AST · строки 16–25

```
18 Записывает в bSupportsInfiniteRange значение true
19 Вызывает SetRange(TRange<FFrameNumber>::All())
20 Записывает в BlendType значение EMovieSceneBlendType::Absolute
21 Вызывает SetColorTint(BusSectionTintColor)
24 Вызывает Weight.SetDefault(1.0f)
```

<a id="sym-273976"></a>

## UMovieSceneAnimBusSection::CacheChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimBusSection.cpp, строка 27 · function

```
EMovieSceneChannelProxyType UMovieSceneAnimBusSection::CacheChannelProxy()
```

AST · строки 27–42

```
29 Объявляет — FMovieSceneChannelProxyData Channels;
31 Ветка препроцессора — #if WITH_EDITOR
32   Объявляет — static FMovieSceneChannelMetaData MetaData("Weight", LOCTEXT("WeightChannelName", "Weight"));
33   Записывает в MetaData.bCanCollapseToTrack значение false
35   Вызывает Channels.Add(Weight, MetaData, TMovieSceneExternalValue<float>())
36   Ветка препроцессора — #else
37     Вызывает Channels.Add(Weight)
40 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
41 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-273977"></a>

## UMovieSceneAnimBusSection::ImportEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimBusSection.cpp, строка 44 · function

```
void UMovieSceneAnimBusSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 44–92

```
46 Объявляет — using namespace UE::MovieScene;
48 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponentTypes = FAnimMixerComponentTypes::Get();
49 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
51 Вызывает BuildDefaultComponents(EntityLinker, Params, OutImportedEntity)
53 Если (BusName.IsNone())
55   Завершает вызов без значения
59 Объявляет — UMovieSceneAnimationMixerTrack* MixerTrack = GetTypedOuter<UMovieSceneAnimationMixerTrack>();
60 Объявляет — UMovieSceneAnimationMixerLayer* Layer = nullptr;
61 Если (MixerTrack)
63   Записывает в Layer значение MixerTrack->GetLayerForSection(this)
69 Объявляет — TSharedPtr<FAnimNextEvaluationTask> NullTask;
70 Объявляет — TSharedPtr<FMovieSceneAnimMixerEntry> NullEntry;
73 Объявляет — TInstancedStruct<FMovieSceneMixedAnimationTarget> ResolvedTarget;
74 Если (MixerTrack && MixerTrack->MixedAnimationTarget.IsValid())
76   Записывает в ResolvedTarget значение MixerTrack->MixedAnimationTarget
79 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponentTypes->GenericObjectBinding, Params.GetObjectBindingID()) .Add(BuiltInComponentTypes->BoundObjectResolver, UMovieSceneSkeletalAnimationSystem::ResolveSkeletalMeshComponentBinding) .Add(AnimMixerComponentTypes->Priority, GetRowIndex()) .Add(AnimMixerComponentTypes->Task, NullTask) .Add(AnimMixerComponentTypes->MixerEntry, NullEntry) .Add(AnimMixerComponentTypes->EntityOwner, FObjectKey(this)) .Add(AnimMixerComponentTypes->BusName, BusName) .AddConditional(BuiltInComponentTypes->WeightChannel, &Weight, Weight.HasAnyData()) .AddConditional(AnimMixerComponentTypes->MixerLayer, Layer, Layer != nullptr) .AddConditional(AnimMixerComponentTypes->Target, ResolvedTarget, ResolvedTarget.IsValid()) .AddMutualComponents())
```

<a id="sym-273978"></a>

## FAnimNextCrossfadeTransitionTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimCrossfadeTransitionSection.cpp, строка 19 · function

```
FAnimNextCrossfadeTransitionTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextCrossfadeTransitionTask)
```

Границы Ctags · строки 19–50

```
24 Если (!FromTask && !ToTask)
26   Завершает вызов без значения
28 Если (!FromTask)
30   Вызывает ToTask->Execute(VM)
31   Завершает вызов без значения
33 Если (!ToTask)
35   Вызывает FromTask->Execute(VM)
36   Завершает вызов без значения
40 Вызывает FromTask->Execute(VM)
43 Вызывает ToTask->Execute(VM)
47 Объявляет — FAnimNextBlendTwoKeyframesPreserveRootMotionTask BlendTask = FAnimNextBlendTwoKeyframesPreserveRootMotionTask::Make(static_cast<float>(BlendWeight));
49 Вызывает BlendTask.Execute(VM)
```

<a id="sym-273979"></a>

## UMovieSceneAnimCrossfadeTransitionSection::UMovieSceneAnimCrossfadeTransitionSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimCrossfadeTransitionSection.cpp, строка 53 · function

```
UMovieSceneAnimCrossfadeTransitionSection::UMovieSceneAnimCrossfadeTransitionSection(const FObjectInitializer & ObjInit)
```

AST · строки 53–58

```
54 Инициализирует — : Super(ObjInit)
57 Вызывает InitializeDefaultCurve()
```

<a id="sym-273980"></a>

## UMovieSceneAnimCrossfadeTransitionSection::InitializeDefaultCurve

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimCrossfadeTransitionSection.cpp, строка 60 · function

```
void UMovieSceneAnimCrossfadeTransitionSection::InitializeDefaultCurve()
```

AST · строки 60–77

```
62 Вызывает BlendCurve.Reset()
64 Объявляет — TRange<FFrameNumber> Range = GetRange();
66 Если (Range.IsEmpty() || !Range.HasLowerBound() || !Range.HasUpperBound())
68   Вызывает BlendCurve.SetDefault(0.0f)
69   Завершает вызов без значения
73 Объявляет — FFrameNumber StartFrame = Range.GetLowerBoundValue();
74 Объявляет — FFrameNumber EndFrame = Range.GetUpperBoundValue();
75 Вызывает BlendCurve.AddCubicKey(StartFrame, 0.0f, RCTM_Auto)
76 Вызывает BlendCurve.AddCubicKey(EndFrame, 1.0f, RCTM_Auto)
```

<a id="sym-273981"></a>

## UMovieSceneAnimCrossfadeTransitionSection::CreateTransitionTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimCrossfadeTransitionSection.cpp, строка 79 · function

```
TSharedPtr<FAnimNextTransitionEvaluationTask> UMovieSceneAnimCrossfadeTransitionSection::CreateTransitionTask() const
```

AST · строки 79–82

```
81 Возвращает MakeShared<FAnimNextCrossfadeTransitionTask>()
```

<a id="sym-273982"></a>

## UMovieSceneAnimCrossfadeTransitionSection::GetTransitionIconStyleName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimCrossfadeTransitionSection.cpp, строка 84 · function

```
FName UMovieSceneAnimCrossfadeTransitionSection::GetTransitionIconStyleName() const
```

AST · строки 84–89

```
88 Возвращает NAME_None
```

<a id="sym-273983"></a>

## UMovieSceneAnimCrossfadeTransitionSection::GetTransitionDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimCrossfadeTransitionSection.cpp, строка 91 · function

```
FText UMovieSceneAnimCrossfadeTransitionSection::GetTransitionDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneAnimCrossfadeTransitionSection", "CrossfadeDisplayName", "Crossfade". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает NSLOCTEXT("MovieSceneAnimCrossfadeTransitionSection", "CrossfadeDisplayName", "Crossfade")
```

<a id="sym-273984"></a>

## UMovieSceneAnimCrossfadeTransitionSection::RebuildChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimCrossfadeTransitionSection.cpp, строка 96 · function

```
void UMovieSceneAnimCrossfadeTransitionSection::RebuildChannelProxy(FMovieSceneChannelProxyData & Channels)
```

AST · строки 96–110

```
98 Ветка препроцессора — #if WITH_EDITOR
99   Объявляет — FMovieSceneChannelMetaData MetaData(TEXT("BlendCurve"), NSLOCTEXT("MovieSceneAnimCrossfadeTransitionSection", "BlendCurve", "Blend"));
101   Записывает в MetaData.bCanCollapseToTrack значение false
102   Вызывает Channels.Add( BlendCurve, MetaData, TMovieSceneExternalValue<float>() )
107   Ветка препроцессора — #else
108     Вызывает Channels.Add(BlendCurve)
```

<a id="sym-273985"></a>

## FAnimNextInertialDeadBlendTransitionTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimInertialDeadBlendTransitionSection.cpp, строка 32 · prototype

```
FAnimNextInertialDeadBlendTransitionTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextInertialDeadBlendTransitionTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-273986"></a>

## FAnimNextInertialDeadBlendTransitionTask::Update

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimInertialDeadBlendTransitionSection.cpp, строка 50 · function

```
void FAnimNextInertialDeadBlendTransitionTask::Update(const TSharedPtr<FAnimNextEvaluationTask> & InFromTask,const TSharedPtr<FAnimNextEvaluationTask> & InToTask,double InBlendWeight,float InDeltaTime)
```

AST · строки 50–67

```
57 Вызывает FAnimNextTransitionEvaluationTask::Update(InFromTask, InToTask, InBlendWeight, InDeltaTime)
60 Если (bTransitionInitialized)
62   Обновляет TimeSinceTransitionStart операцией += с InDeltaTime
66 Обновляет PoseDeltaTime операцией += с InDeltaTime
```

<a id="sym-273987"></a>

## FAnimNextInertialDeadBlendTransitionTask::Execute

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimInertialDeadBlendTransitionSection.cpp, строка 69 · function

```
void FAnimNextInertialDeadBlendTransitionTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 69–196

```
71 Объявляет — using namespace UE::UAF;
74 Если (!FromTask && !ToTask)
76   Завершает вызов без значения
78 Если (!FromTask)
80   Вызывает ToTask->Execute(VM)
81   Завершает вызов без значения
83 Если (!ToTask)
85   Вызывает FromTask->Execute(VM)
86   Завершает вызов без значения
93 Если (!bHasPrevPose && (!bHasCurrPose || PoseDeltaTime <= UE_SMALL_NUMBER))
95   Вызывает FromTask->Execute(VM)
97   Если (!bHasCurrPose)
99     Если (const TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0))
101       Если (*Keyframe)
103         Вызывает CurrFromPose.SetNumUninitialized((*Keyframe)->Pose.LocalTransforms.Num())
104         Вызывает CopyTransforms(CurrFromPose.GetView(), (*Keyframe)->Pose.LocalTransforms.GetConstView())
105         Записывает в bHasCurrPose значение true
109     Записывает в PoseDeltaTime значение 0.0f
112   Завершает вызов без значения
116 Если (!bHasPrevPose && PoseDeltaTime > UE_SMALL_NUMBER)
119   Записывает в PrevFromPose значение MoveTemp(CurrFromPose)
122   Вызывает FromTask->Execute(VM)
124   Объявляет — const TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0);
125   Если (!Keyframe || !(*Keyframe))
128     Объявляет — TUniquePtr<FKeyframeState> DiscardedKeyframe;
129     Операция — (void)VM.PopValue(KEYFRAME_STACK_NAME, DiscardedKeyframe)
130     Записывает в CurrFromPose значение MoveTemp(PrevFromPose)
131     Завершает вызов без значения
134   Вызывает CurrFromPose.SetNumUninitialized((*Keyframe)->Pose.LocalTransforms.Num())
135   Вызывает CopyTransforms(CurrFromPose.GetView(), (*Keyframe)->Pose.LocalTransforms.GetConstView())
138   Объявляет — TUniquePtr<FKeyframeState> PoppedKeyframe;
139   Операция — (void)VM.PopValue(KEYFRAME_STACK_NAME, PoppedKeyframe)
141   Записывает в bHasPrevPose значение true
144   Вызывает ToTask->Execute(VM)
147   Если (const TUniquePtr<FKeyframeState>* ToKeyframe = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0))
150     Объявляет — FAnimNextDeadBlendingTransitionTask TransitionTask = FAnimNextDeadBlendingTransitionTask::Make( &DeadBlendState, &CurrFromPose, &PrevFromPose, PoseDeltaTime, ExtrapolationParams);
158     Вызывает TransitionTask.Execute(VM)
161   Записывает в bTransitionInitialized значение true
162   Записывает в TimeSinceTransitionStart значение 0.0f
163   Записывает в PoseDeltaTime значение 0.0f
167   Объявляет — FAnimNextDeadBlendingApplyTask ApplyTask = FAnimNextDeadBlendingApplyTask::Make( &DeadBlendState, BlendDuration, TimeSinceTransitionStart, BlendModeParam, CustomBlendCurveParam.Get());
174   Вызывает ApplyTask.Execute(VM)
177   Завершает вызов без значения
181 Если (bTransitionInitialized)
184   Вызывает ToTask->Execute(VM)
187   Объявляет — FAnimNextDeadBlendingApplyTask ApplyTask = FAnimNextDeadBlendingApplyTask::Make( &DeadBlendState, BlendDuration, TimeSinceTransitionStart, BlendModeParam, CustomBlendCurveParam.Get());
194   Вызывает ApplyTask.Execute(VM)
```

<a id="sym-273988"></a>

## UMovieSceneAnimInertialDeadBlendTransitionSection::UMovieSceneAnimInertialDeadBlendTransitionSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimInertialDeadBlendTransitionSection.cpp, строка 199 · function

```
UMovieSceneAnimInertialDeadBlendTransitionSection::UMovieSceneAnimInertialDeadBlendTransitionSection(const FObjectInitializer & ObjInit)
```

AST · строки 199–202

```
200 Инициализирует — : Super(ObjInit)
201 Пустое тело функции.
```

<a id="sym-273989"></a>

## UMovieSceneAnimInertialDeadBlendTransitionSection::CreateTransitionTask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimInertialDeadBlendTransitionSection.cpp, строка 204 · function

```
TSharedPtr<FAnimNextTransitionEvaluationTask> UMovieSceneAnimInertialDeadBlendTransitionSection::CreateTransitionTask() const
```

AST · строки 204–235

```
206 Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
207 Если (!MovieScene)
209   Возвращает nullptr
211 Объявляет — TSharedPtr<FAnimNextInertialDeadBlendTransitionTask> Task = MakeShared<FAnimNextInertialDeadBlendTransitionTask>();
214 Объявляет — TRange<FFrameNumber> Range = GetRange();
215 Если (Range.HasLowerBound() && Range.HasUpperBound())
217   Объявляет — FFrameNumber Duration = Range.GetUpperBoundValue() - Range.GetLowerBoundValue();
219   Объявляет — FFrameRate TickResolution = MovieScene->GetTickResolution();
220   Записывает в Task->BlendDuration значение static_cast<float>(Duration.Value) / static_cast<float>(TickResolution.AsDecimal())
224 Записывает в Task->BlendModeParam значение BlendMode
225 Записывает в Task->CustomBlendCurveParam значение CustomBlendCurve
227 Записывает в Task->ExtrapolationParams.ExtrapolationHalfLife значение ExtrapolationHalfLife
228 Записывает в Task->ExtrapolationParams.ExtrapolationHalfLifeMin значение ExtrapolationHalfLifeMin
229 Записывает в Task->ExtrapolationParams.ExtrapolationHalfLifeMax значение ExtrapolationHalfLifeMax
230 Записывает в Task->ExtrapolationParams.MaximumTranslationVelocity значение MaximumTranslationVelocity
231 Записывает в Task->ExtrapolationParams.MaximumRotationVelocity значение FMath::DegreesToRadians(MaximumRotationVelocity)
232 Записывает в Task->ExtrapolationParams.MaximumScaleVelocity значение MaximumScaleVelocity
234 Возвращает Task
```

<a id="sym-273990"></a>

## UMovieSceneAnimInertialDeadBlendTransitionSection::GetTransitionIconStyleName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimInertialDeadBlendTransitionSection.cpp, строка 237 · function

```
FName UMovieSceneAnimInertialDeadBlendTransitionSection::GetTransitionIconStyleName() const
```

AST · строки 237–241

```
240 Возвращает NAME_None
```

<a id="sym-273991"></a>

## UMovieSceneAnimInertialDeadBlendTransitionSection::GetTransitionDisplayName

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimInertialDeadBlendTransitionSection.cpp, строка 243 · function

```
FText UMovieSceneAnimInertialDeadBlendTransitionSection::GetTransitionDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieSceneAnimInertialDeadBlendTransitionSection", "DisplayName", "Inertial Dead Blend". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает NSLOCTEXT("MovieSceneAnimInertialDeadBlendTransitionSection", "DisplayName", "Inertial Dead Blend")
```

<a id="sym-273992"></a>

## UMovieSceneAnimInertialDeadBlendTransitionSection::RebuildChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimInertialDeadBlendTransitionSection.cpp, строка 248 · function

```
void UMovieSceneAnimInertialDeadBlendTransitionSection::RebuildChannelProxy(FMovieSceneChannelProxyData & Channels)
```

AST · строки 248–251

```
249 Пустое тело функции.
```

<a id="sym-273993"></a>

## UMovieSceneAnimMixerLayerWeightSection::UMovieSceneAnimMixerLayerWeightSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerLayerWeightSection.cpp, строка 14 · function

```
UMovieSceneAnimMixerLayerWeightSection::UMovieSceneAnimMixerLayerWeightSection()
```

AST · строки 14–20

```
16 Записывает в BlendType значение EMovieSceneBlendType::Absolute
17 Вызывает SetColorTint(LayerWeightTintColor)
19 Записывает в SectionRange.Value значение TRange<FFrameNumber>::All()
```

<a id="sym-273994"></a>

## UMovieSceneAnimMixerLayerWeightSection::CacheChannelProxy

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerLayerWeightSection.cpp, строка 22 · function

```
EMovieSceneChannelProxyType UMovieSceneAnimMixerLayerWeightSection::CacheChannelProxy()
```

AST · строки 22–34

```
24 Объявляет — UMovieSceneLayerWeightDecoration* Decoration = GetTypedOuter<UMovieSceneLayerWeightDecoration>();
25 Если (IMovieSceneChannelDecoration* ChannelDecoration = Cast<IMovieSceneChannelDecoration>(Decoration))
27   Объявляет — FMovieSceneChannelProxyData ChannelProxyData;
28   Объявляет — EMovieSceneChannelProxyType ProxyType = ChannelDecoration->PopulateChannelProxy(ChannelProxyData);
29   Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(ChannelProxyData))
30   Возвращает ProxyType
32 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>()
33 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-273995"></a>

## UMovieSceneAnimMixerLayerWeightSection::ImportEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerLayerWeightSection.cpp, строка 36 · function

```
void UMovieSceneAnimMixerLayerWeightSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 36–67

```
39 Объявляет — using namespace UE::MovieScene;
41 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponentTypes = FAnimMixerComponentTypes::Get();
42 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
44 Вызывает BuildDefaultComponents(EntityLinker, Params, OutImportedEntity)
46 Если (!OwningLayer)
48   Завершает вызов без значения
51 Объявляет — UMovieSceneLayerWeightDecoration* Decoration = GetTypedOuter<UMovieSceneLayerWeightDecoration>();
52 Если (!Decoration)
54   Завершает вызов без значения
57 Объявляет — const FMovieSceneFloatChannel& WeightChannel = Decoration->GetWeightChannel();
59 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponentTypes->GenericObjectBinding, Params.GetObjectBindingID()) .Add(BuiltInComponentTypes->BoundObjectResolver, UMovieSceneSkeletalAnimationSystem::ResolveSkeletalMeshComponentBinding) .Add(AnimMixerComponentTypes->MixerLayer, OwningLayer) .AddConditional(BuiltInComponentTypes->WeightChannel, &WeightChannel, WeightChannel.HasAnyData()) .AddTag(AnimMixerComponentTypes->Tags.LayerWeight) .AddMutualComponents())
```

<a id="sym-273996"></a>

## UMovieSceneAnimMixerMaskSection::UMovieSceneAnimMixerMaskSection

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerMaskSection.cpp, строка 16 · function

```
UMovieSceneAnimMixerMaskSection::UMovieSceneAnimMixerMaskSection()
```

AST · строки 16–22

```
18 Записывает в BlendType значение EMovieSceneBlendType::Absolute
21 Вызывает SetColorTint(MaskTintColor)
```

<a id="sym-273997"></a>

## UMovieSceneAnimMixerMaskSection::SetBlendMask

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerMaskSection.cpp, строка 24 · function

```
void UMovieSceneAnimMixerMaskSection::SetBlendMask(UObject * InMask)
```

AST · строки 24–30

```
26 Если (UUAFBlendMask* InBlendMask = Cast<UUAFBlendMask>(InMask))
28   Записывает в BlendMask значение InBlendMask
```

<a id="sym-273998"></a>

## UMovieSceneAnimMixerMaskSection::ImportEntityImpl

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerMaskSection.cpp, строка 32 · function

```
void UMovieSceneAnimMixerMaskSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 32–60

```
35 Объявляет — using namespace UE::MovieScene;
37 Объявляет — const FAnimMixerComponentTypes* AnimMixerComponentTypes = FAnimMixerComponentTypes::Get();
38 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
41 Вызывает BuildDefaultComponents(EntityLinker, Params, OutImportedEntity)
43 Если (!OwningLayer)
45   Завершает вызов без значения
48 Объявляет — FMovieSceneMaskBlendProviderData BlendData;
50 Записывает в BlendData.BlendMask значение BlendMask
53 Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add(BuiltInComponentTypes->GenericObjectBinding, Params.GetObjectBindingID()) .Add(BuiltInComponentTypes->BoundObjectResolver, UMovieSceneSkeletalAnimationSystem::ResolveSkeletalMeshComponentBinding) .Add(AnimMixerComponentTypes->MixerLayer, OwningLayer) .Add(AnimMixerComponentTypes->BlendProviderData, TInstancedStruct<FMovieSceneMaskBlendProviderData>::Make(MoveTemp(BlendData))) .AddMutualComponents())
```

<a id="sym-273999"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerModule.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogMovieSceneAnimMixer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-274000"></a>

## UE::MovieScene::FMovieSceneAnimMixerModule::StartupModule

Plugins/Experimental/MovieSceneAnimMixer/Source/MovieSceneAnimMixer/Private/MovieSceneAnimMixerModule.cpp, строка 38 · function

```
void UE::MovieScene::FMovieSceneAnimMixerModule::StartupModule()
```

AST · строки 38–71

```
40 Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
41   Объявляет — ISettingsModule& SettingsModule = FModuleManager::Get().LoadModuleChecked<ISettingsModule>("Settings");
43   Вызывает SettingsModule.RegisterSettings("Plugins", "Animation", "AnimMixer", LOCTEXT("RuntimeSettingsName", "Anim Mixer"), LOCTEXT("RuntimeSettingsDescription", "Configure project settings relating to the Anim Mixer Plugin"), GetMutableDefault<UMovieSceneAnimMixerSettings>() )
50 Вызывает CVarDefaultAnimNextInjectionSite->Set(*GetMutableDefault<UMovieSceneAnimMixerSettings>()->DefaultInjectionSite.ToString(), ECVF_SetByProjectSetting)
53 Если (IConsoleVariable* CVarUseLegacyControlRigTemplate = IConsoleManager::Get().FindConsoleVariable(TEXT("ControlRig.UseLegacySequencerTemplate")))
55   Вызывает CVarUseLegacyControlRigTemplate->Set(false, ECVF_SetByGameSetting)
59 Вызывает IMovieSceneModule::Get().RegisterCompatibleDecoration(UMovieSceneAnimationMixerTrack::StaticClass(), UMovieSceneRootMotionTargetDecoration::StaticClass())
62 Вызывает IMovieSceneModule::Get().RegisterCompatibleDecoration(UMovieSceneSkeletalAnimationSection::StaticClass(), UMovieSceneRootMotionSettingsDecoration::StaticClass())
63 Вызывает IMovieSceneModule::Get().RegisterCompatibleDecoration(UMovieSceneAnimBusSection::StaticClass(), UMovieSceneRootMotionSettingsDecoration::StaticClass())
65 Вызывает IMovieSceneModule::Get().RegisterCompatibleDecoration(UMovieSceneAnimationMixerLayer::StaticClass(), UMovieSceneAnimationMaskDecoration::StaticClass())
66 Вызывает IMovieSceneModule::Get().RegisterCompatibleDecoration(UMovieSceneAnimationMixerLayer::StaticClass(), UMovieSceneLayerWeightDecoration::StaticClass())
68 Вызывает IMovieSceneModule::Get().RegisterCompatibleDecoration(UMovieSceneSkeletalAnimationSection::StaticClass(), UMovieSceneMirroringDecoration::StaticClass())
70 Вызывает IModularFeatures::Get().RegisterModularFeature(IAnimGraphRuntime_SequencerMixerTargetConnector::GetModularFeatureName(), this)
```

