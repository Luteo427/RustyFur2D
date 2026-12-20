# Записи 379001–380000

[По модулям](README.md) · [Предыдущий том](symbols-0379.md) · [Следующий том](symbols-0381.md)

<a id="sym-379001"></a>

## FNiagaraSystemInstance::SetPaused

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 143 · prototype

```
void FNiagaraSystemInstance::SetPaused(bool bInPaused)
```

[Разбор связанной реализации](symbols-0376.md#sym-375203)

<a id="sym-379002"></a>

## FNiagaraSystemInstance::IsPaused

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 144 · function

```
bool FNiagaraSystemInstance::IsPaused() const
```

AST · строки 144–144

```
144 Возвращает (SystemInstanceState == ENiagaraSystemInstanceState::PendingSpawnPaused) || (SystemInstanceState == ENiagaraSystemInstanceState::Paused)
```

<a id="sym-379003"></a>

## FNiagaraSystemInstance::SetSolo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 146 · prototype

```
void FNiagaraSystemInstance::SetSolo(bool bInSolo)
```

[Разбор связанной реализации](symbols-0376.md#sym-375191)

<a id="sym-379004"></a>

## FNiagaraSystemInstance::SetGpuComputeDebug

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 148 · prototype

```
void FNiagaraSystemInstance::SetGpuComputeDebug(bool bEnableDebug)
```

[Разбор связанной реализации](symbols-0376.md#sym-375192)

<a id="sym-379005"></a>

## FNiagaraSystemInstance::SetWarmupSettings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 149 · prototype

```
void FNiagaraSystemInstance::SetWarmupSettings(int32 WarmupTickCount,float WarmupTickDelta)
```

[Разбор связанной реализации](symbols-0376.md#sym-375195)

<a id="sym-379006"></a>

## FNiagaraSystemInstance::GetPrereqComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 151 · prototype

```
UActorComponent * FNiagaraSystemInstance::GetPrereqComponent() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375196)

<a id="sym-379007"></a>

## FNiagaraSystemInstance::BindParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 153 · prototype

```
void FNiagaraSystemInstance::BindParameters()
```

[Разбор связанной реализации](symbols-0376.md#sym-375213)

<a id="sym-379008"></a>

## FNiagaraSystemInstance::UnbindParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 154 · prototype

```
void FNiagaraSystemInstance::UnbindParameters(bool bFromComplete=false)
```

[Разбор связанной реализации](symbols-0376.md#sym-375214)

<a id="sym-379009"></a>

## FNiagaraSystemInstance::RebindParameterCollection

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 155 · prototype

```
void FNiagaraSystemInstance::RebindParameterCollection(UNiagaraParameterCollectionInstance * OldCollection,UNiagaraParameterCollectionInstance * NewCollection)
```

[Разбор связанной реализации](symbols-0376.md#sym-375215)

<a id="sym-379010"></a>

## FNiagaraSystemInstance::BindToParameterStore

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 159 · prototype

```
void FNiagaraSystemInstance::BindToParameterStore(FNiagaraParameterStore & ParameterStore)
```

[Разбор связанной реализации](symbols-0376.md#sym-375216)

Комментарий исходника

```
Bindings Override Parameters / Instance Parameters / System Simulation Parameters to the provded parameter store
I.e. binds all relevant parameters from us and parent, does not do children (i.e. emitters)
```

<a id="sym-379011"></a>

## FNiagaraSystemInstance::UnbindFromParameterStore

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 161 · prototype

```
void FNiagaraSystemInstance::UnbindFromParameterStore(FNiagaraParameterStore & ParameterStore)
```

[Разбор связанной реализации](symbols-0376.md#sym-375217)

Комментарий исходника

```
Unbinds the parameters that would be bound via BindToParameterStore
```

<a id="sym-379012"></a>

## FNiagaraSystemInstance::GetInstanceParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 163 · function

```
FNiagaraParameterStore & FNiagaraSystemInstance::GetInstanceParameters()
```

Границы Ctags · строки 163–163

```
163 Возвращает InstanceParameters
```

<a id="sym-379013"></a>

## FNiagaraSystemInstance::GetLWCConverter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 164 · prototype

```
FNiagaraLWCConverter FNiagaraSystemInstance::GetLWCConverter(bool bLocalSpaceEmitter=false) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375218)

<a id="sym-379014"></a>

## FNiagaraSystemInstance::GetLWCSimToWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 165 · prototype

```
FTransform FNiagaraSystemInstance::GetLWCSimToWorld(bool bLocalSpaceEmitter=false) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375219)

<a id="sym-379015"></a>

## FNiagaraSystemInstance::UpdateLWCTile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 166 · prototype

```
void FNiagaraSystemInstance::UpdateLWCTile(const FVector3f & InLWCTile,FNiagaraDataSet & EmitterDataSet)
```

[Разбор связанной реализации](symbols-0376.md#sym-375220)

<a id="sym-379016"></a>

## FNiagaraSystemInstance::GetParameterIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 168 · function

```
uint32 FNiagaraSystemInstance::GetParameterIndex(bool PreviousFrame=false) const
```

AST · строки 168–171

```
170 Возвращает (!!(PreviousFrame && ParametersValid) ^ !!CurrentFrameIndex) ? 1 : 0
```

<a id="sym-379017"></a>

## FNiagaraSystemInstance::FlipParameterBuffers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 173 · function

```
void FNiagaraSystemInstance::FlipParameterBuffers()
```

AST · строки 173–182

```
175 Записывает в CurrentFrameIndex значение ~CurrentFrameIndex
178 Если (CurrentFrameIndex == 1)
180   Записывает в ParametersValid значение true
```

<a id="sym-379018"></a>

## FNiagaraSystemInstance::GetGlobalParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 184 · function

```
const FNiagaraGlobalParameters & FNiagaraSystemInstance::GetGlobalParameters(bool PreviousFrame=false) const
```

Границы Ctags · строки 184–184

```
184 Возвращает GlobalParameters[GetParameterIndex(PreviousFrame)]
```

<a id="sym-379019"></a>

## FNiagaraSystemInstance::GetSystemParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 185 · function

```
const FNiagaraSystemParameters & FNiagaraSystemInstance::GetSystemParameters(bool PreviousFrame=false) const
```

Границы Ctags · строки 185–185

```
185 Возвращает SystemParameters[GetParameterIndex(PreviousFrame)]
```

<a id="sym-379020"></a>

## FNiagaraSystemInstance::GetOwnerParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 186 · function

```
const FNiagaraOwnerParameters & FNiagaraSystemInstance::GetOwnerParameters(bool PreviousFrame=false) const
```

Границы Ctags · строки 186–186

```
186 Возвращает OwnerParameters[GetParameterIndex(PreviousFrame)]
```

<a id="sym-379021"></a>

## FNiagaraSystemInstance::GetEmitterParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 187 · function

```
const FNiagaraEmitterParameters & FNiagaraSystemInstance::GetEmitterParameters(int32 EmitterIdx,bool PreviousFrame=false) const
```

Границы Ctags · строки 187–187

```
187 Возвращает EmitterParameters[EmitterIdx * 2 + GetParameterIndex(PreviousFrame)]
```

<a id="sym-379022"></a>

## FNiagaraSystemInstance::EditEmitterParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 188 · function

```
FNiagaraEmitterParameters & FNiagaraSystemInstance::EditEmitterParameters(int32 EmitterIdx)
```

Границы Ctags · строки 188–188

```
188 Возвращает EmitterParameters[EmitterIdx * 2 + GetParameterIndex()]
```

<a id="sym-379023"></a>

## FNiagaraSystemInstance::GetWorldManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 190 · prototype

```
FNiagaraWorldManager * FNiagaraSystemInstance::GetWorldManager() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375221)

<a id="sym-379024"></a>

## FNiagaraSystemInstance::RequiresGlobalDistanceField

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 191 · prototype

```
bool FNiagaraSystemInstance::RequiresGlobalDistanceField() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375222)

<a id="sym-379025"></a>

## FNiagaraSystemInstance::RequiresDepthBuffer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 192 · prototype

```
bool FNiagaraSystemInstance::RequiresDepthBuffer() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375223)

<a id="sym-379026"></a>

## FNiagaraSystemInstance::RequiresEarlyViewData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 193 · prototype

```
bool FNiagaraSystemInstance::RequiresEarlyViewData() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375224)

<a id="sym-379027"></a>

## FNiagaraSystemInstance::RequiresViewUniformBuffer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 194 · prototype

```
bool FNiagaraSystemInstance::RequiresViewUniformBuffer() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375225)

<a id="sym-379028"></a>

## FNiagaraSystemInstance::RequiresRayTracingScene

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 195 · prototype

```
bool FNiagaraSystemInstance::RequiresRayTracingScene() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375226)

<a id="sym-379029"></a>

## FNiagaraSystemInstance::RequiresCurrentFrameNDC

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 196 · prototype

```
bool FNiagaraSystemInstance::RequiresCurrentFrameNDC() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375227)

<a id="sym-379030"></a>

## FNiagaraSystemInstance::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 199 · prototype

```
void FNiagaraSystemInstance::Reset(EResetMode Mode)
```

[Разбор связанной реализации](symbols-0376.md#sym-375204)

Комментарий исходника

```
Requests the the simulation be reset on the next tick.
```

<a id="sym-379031"></a>

## FNiagaraSystemInstance::ManualTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 202 · prototype

```
void FNiagaraSystemInstance::ManualTick(float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0376.md#sym-375245)

Комментарий исходника

```
Manually advances the simulation. Ticks on the game thread.
```

<a id="sym-379032"></a>

## FNiagaraSystemInstance::MultiTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 210 · prototype

```
bool FNiagaraSystemInstance::MultiTick(int32 TicksToProcess,float DeltaSecondsPerTick,float MaxSimTime,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0376.md#sym-375246)

Комментарий исходника

```
Manually advances the simulation by multiple ticks. Ticks on the game thread.
 If MaxSimTime >= 0, then unprocessed ticks will be discarded after the time is elapsed to prevent stalling the game thread.
 Returns true if we hit MaxSimTime before processing all the requested ticks

 Note that this overrides a system's fixed tick delta time (if it has one) and uses DeltaSecondsPerTick instead.
```

<a id="sym-379033"></a>

## FNiagaraSystemInstance::SimCacheTick_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 213 · prototype

```
void FNiagaraSystemInstance::SimCacheTick_GameThread(UNiagaraSimCache * SimCache,float DesiredAge,float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0376.md#sym-375247)

Комментарий исходника

```
Ticks the system using the a SimCache.
```

<a id="sym-379034"></a>

## FNiagaraSystemInstance::SimCacheTickFinalize_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 215 · prototype

```
void FNiagaraSystemInstance::SimCacheTickFinalize_GameThread()
```

[Разбор связанной реализации](symbols-0376.md#sym-375248)

Комментарий исходника

```
Final step after concurrent tick has run.
```

<a id="sym-379035"></a>

## FNiagaraSystemInstance::Tick_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 218 · prototype

```
void FNiagaraSystemInstance::Tick_GameThread(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375253)

Комментарий исходника

```
Initial phase of system instance tick. Must be executed on the game thread.
```

<a id="sym-379036"></a>

## FNiagaraSystemInstance::Tick_Concurrent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 220 · prototype

```
void FNiagaraSystemInstance::Tick_Concurrent(bool bEnqueueGPUTickIfNeeded=true)
```

[Разбор связанной реализации](symbols-0376.md#sym-375254)

Комментарий исходника

```
Secondary phase of the system instance tick that can be executed on any thread.
```

<a id="sym-379037"></a>

## FNiagaraSystemInstance::FinalizeTick_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 225 · prototype

```
void FNiagaraSystemInstance::FinalizeTick_GameThread(bool bEnqueueGPUTickIfNeeded=true)
```

[Разбор связанной реализации](symbols-0376.md#sym-375256)

Комментарий исходника

```
Final phase of system instance tick. Must be executed on the game thread. 
Returns whether the Finalize was actually done. It's possible for the finalize in a task to have already been done earlier on the GT by a WaitForAsyncAndFinalize call.
```

<a id="sym-379038"></a>

## FNiagaraSystemInstance::GenerateAndSubmitGPUTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 227 · prototype

```
void FNiagaraSystemInstance::GenerateAndSubmitGPUTick()
```

[Разбор связанной реализации](symbols-0376.md#sym-375257)

<a id="sym-379039"></a>

## FNiagaraSystemInstance::InitGPUTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 228 · prototype

```
void FNiagaraSystemInstance::InitGPUTick(FNiagaraGPUSystemTick & OutTick)
```

[Разбор связанной реализации](symbols-0376.md#sym-375259)

<a id="sym-379040"></a>

## FNiagaraSystemInstance::SetPendingFinalize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 230 · function

```
void FNiagaraSystemInstance::SetPendingFinalize(FNiagaraSystemInstanceFinalizeRef InFinalizeRef)
```

Выполняет присваивание FinalizeRef из InFinalizeRef. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 230–230

```
230 Записывает в FinalizeRef значение InFinalizeRef
```

<a id="sym-379041"></a>

## FNiagaraSystemInstance::HasPendingFinalize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 231 · function

```
bool FNiagaraSystemInstance::HasPendingFinalize() const
```

Возвращает результат FinalizeRef.IsPending без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–231

```
231 Возвращает FinalizeRef.IsPending()
```

<a id="sym-379042"></a>

## FNiagaraSystemInstance::WaitForConcurrentTickDoNotFinalize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 237 · prototype

```
void FNiagaraSystemInstance::WaitForConcurrentTickDoNotFinalize(bool bEnsureComplete=false)
```

[Разбор связанной реализации](symbols-0376.md#sym-375250)

Комментарий исходника

```
Wait for any pending concurrent work to complete, must be called on the GameThread.
This will NOT call finalize on the instance so can leave a dangling finalize task.
```

<a id="sym-379043"></a>

## FNiagaraSystemInstance::WaitForConcurrentTickAndFinalize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 243 · prototype

```
void FNiagaraSystemInstance::WaitForConcurrentTickAndFinalize(bool bEnsureComplete=false)
```

[Разбор связанной реализации](symbols-0376.md#sym-375251)

Комментарий исходника

```
Wait for any pending concurrent work to complete, must be called on the GameThread.
The instance will be finalized if pending, this can complete the instance and remove it from the system simulation.
```

<a id="sym-379044"></a>

## FNiagaraSystemInstance::HandleCompletion

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 246 · prototype

```
bool FNiagaraSystemInstance::HandleCompletion()
```

[Разбор связанной реализации](symbols-0376.md#sym-375252)

Комментарий исходника

```
Handles completion of the system and returns true if the system is complete.
```

<a id="sym-379045"></a>

## FNiagaraSystemInstance::SetEmitterEnable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 248 · prototype

```
void FNiagaraSystemInstance::SetEmitterEnable(FName EmitterName,bool bNewEnableState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375178)

<a id="sym-379046"></a>

## FNiagaraSystemInstance::TickDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 251 · prototype

```
void FNiagaraSystemInstance::TickDataInterfaces(float DeltaSeconds,bool bPostSimulate)
```

[Разбор связанной реализации](symbols-0376.md#sym-375234)

Комментарий исходника

```
Perform per-tick updates on data interfaces that need it. This can cause systems to complete so cannot be parallelized.
```

<a id="sym-379047"></a>

## FNiagaraSystemInstance::GetRequestedExecutionState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 253 · function

```
ENiagaraExecutionState FNiagaraSystemInstance::GetRequestedExecutionState() const
```

AST · строки 253–253

```
253 Возвращает RequestedExecutionState
```

<a id="sym-379048"></a>

## FNiagaraSystemInstance::SetRequestedExecutionState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 254 · prototype

```
void FNiagaraSystemInstance::SetRequestedExecutionState(ENiagaraExecutionState InState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375180)

<a id="sym-379049"></a>

## FNiagaraSystemInstance::GetActualExecutionState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 256 · function

```
ENiagaraExecutionState FNiagaraSystemInstance::GetActualExecutionState()
```

AST · строки 256–256

```
256 Возвращает ActualExecutionState
```

<a id="sym-379050"></a>

## FNiagaraSystemInstance::SetActualExecutionState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 257 · prototype

```
void FNiagaraSystemInstance::SetActualExecutionState(ENiagaraExecutionState InState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375181)

<a id="sym-379051"></a>

## FNiagaraSystemInstance::IsComplete

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 266 · function

```
bool FNiagaraSystemInstance::IsComplete() const
```

AST · строки 266–266

```
266 Возвращает ActualExecutionState == ENiagaraExecutionState::Complete || ActualExecutionState == ENiagaraExecutionState::Disabled
```

<a id="sym-379052"></a>

## FNiagaraSystemInstance::IsDisabled

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 267 · function

```
bool FNiagaraSystemInstance::IsDisabled() const
```

Результат определяет оператор == для левого операнда ActualExecutionState и правого операнда ENiagaraExecutionState::Disabled.

AST · строки 267–267

```
267 Возвращает ActualExecutionState == ENiagaraExecutionState::Disabled
```

<a id="sym-379053"></a>

## FNiagaraSystemInstance::GetSimulationForHandle

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 270 · prototype

```
FNiagaraEmitterInstancePtr FNiagaraSystemInstance::GetSimulationForHandle(const FNiagaraEmitterHandle & EmitterHandle) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375264)

Комментарий исходника

```
Gets the simulation for the supplied emitter handle.
```

<a id="sym-379054"></a>

## FNiagaraSystemInstance::GetWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 272 · function

```
UWorld * FNiagaraSystemInstance::GetWorld() const
```

AST · строки 272–272

```
272 Возвращает World
```

<a id="sym-379055"></a>

## FNiagaraSystemInstance::GetSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 273 · function

```
UNiagaraSystem * FNiagaraSystemInstance::GetSystem() const
```

AST · строки 273–273

```
273 Возвращает System
```

<a id="sym-379056"></a>

## FNiagaraSystemInstance::GetAttachComponent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 274 · function

```
USceneComponent * FNiagaraSystemInstance::GetAttachComponent() const
```

Возвращает результат WeakAttachComponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает WeakAttachComponent.Get()
```

<a id="sym-379057"></a>

## FNiagaraSystemInstance::GetOverrideParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 275 · function

```
FNiagaraUserRedirectionParameterStore * FNiagaraSystemInstance::GetOverrideParameters()
```

AST · строки 275–275

```
275 Возвращает OverrideParameters
```

<a id="sym-379058"></a>

## FNiagaraSystemInstance::GetOverrideParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 276 · function

```
const FNiagaraUserRedirectionParameterStore * FNiagaraSystemInstance::GetOverrideParameters() const
```

AST · строки 276–276

```
276 Возвращает OverrideParameters
```

<a id="sym-379059"></a>

## FNiagaraSystemInstance::GetEmitters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 277 · function

```
TArrayView<FNiagaraEmitterInstanceRef> FNiagaraSystemInstance::GetEmitters()
```

AST · строки 277–277

```
277 Возвращает Emitters
```

<a id="sym-379060"></a>

## FNiagaraSystemInstance::GetEmitters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 278 · function

```
TConstArrayView<FNiagaraEmitterInstanceRef> FNiagaraSystemInstance::GetEmitters() const
```

AST · строки 278–278

```
278 Возвращает Emitters
```

<a id="sym-379061"></a>

## FNiagaraSystemInstance::GetSceneComponentUtils

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 281 · prototype

```
const INiagaraSceneComponentUtils & FNiagaraSystemInstance::GetSceneComponentUtils(FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0376.md#sym-375265)

<a id="sym-379062"></a>

## FNiagaraSystemInstance::GetLocalBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 283 · function

```
const FBox & FNiagaraSystemInstance::GetLocalBounds() const
```

Границы Ctags · строки 283–283

```
283 Возвращает LocalBounds
```

<a id="sym-379063"></a>

## FNiagaraSystemInstance::GetLWCTile

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 284 · function

```
const FVector3f & FNiagaraSystemInstance::GetLWCTile() const
```

Границы Ctags · строки 284–284

```
284 Возвращает LWCTile
```

<a id="sym-379064"></a>

## FNiagaraSystemInstance::GetEmitterExecutionOrder

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 285 · prototype

```
TConstArrayView<FNiagaraEmitterExecutionIndex> FNiagaraSystemInstance::GetEmitterExecutionOrder() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375266)

<a id="sym-379065"></a>

## FNiagaraSystemInstance::SetSystemFixedBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 287 · function

```
void FNiagaraSystemInstance::SetSystemFixedBounds(const FBox & InLocalBounds)
```

Выполняет присваивание FixedBounds_GT из InLocalBounds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–287

```
287 Записывает в FixedBounds_GT значение InLocalBounds
```

<a id="sym-379066"></a>

## FNiagaraSystemInstance::GetSystemFixedBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 288 · prototype

```
FBox FNiagaraSystemInstance::GetSystemFixedBounds() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375267)

<a id="sym-379067"></a>

## FNiagaraSystemInstance::SetEmitterFixedBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 289 · prototype

```
void FNiagaraSystemInstance::SetEmitterFixedBounds(FName EmitterName,const FBox & InLocalBounds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375268)

<a id="sym-379068"></a>

## FNiagaraSystemInstance::GetEmitterFixedBounds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 290 · prototype

```
FBox FNiagaraSystemInstance::GetEmitterFixedBounds(FName EmitterName) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375269)

<a id="sym-379069"></a>

## FNiagaraSystemInstance::GetEmitterByID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 292 · prototype

```
FNiagaraEmitterInstance * FNiagaraSystemInstance::GetEmitterByID(FNiagaraEmitterID ID) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375270)

<a id="sym-379070"></a>

## FNiagaraSystemInstance::SetForceSolo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 294 · prototype

```
void FNiagaraSystemInstance::SetForceSolo(bool bForceSolo)
```

[Разбор связанной реализации](symbols-0376.md#sym-375271)

<a id="sym-379071"></a>

## FNiagaraSystemInstance::IsSolo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 295 · function

```
bool FNiagaraSystemInstance::IsSolo() const
```

AST · строки 295–295

```
295 Возвращает bSolo
```

<a id="sym-379072"></a>

## FNiagaraSystemInstance::NeedsGPUTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 297 · function

```
bool FNiagaraSystemInstance::NeedsGPUTick() const
```

AST · строки 297–297

```
297 Возвращает ActiveGPUEmitterCount > 0 /*&& Component->IsRegistered()*/ && !IsComplete()
```

<a id="sym-379073"></a>

## FNiagaraSystemInstance::GetSystemGpuComputeProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 299 · function

```
FNiagaraSystemGpuComputeProxy * FNiagaraSystemInstance::GetSystemGpuComputeProxy()
```

Возвращает результат SystemGpuComputeProxy.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает SystemGpuComputeProxy.Get()
```

<a id="sym-379074"></a>

## FNiagaraSystemInstance::SetOnPostTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 302 · function

```
void FNiagaraSystemInstance::SetOnPostTick(const FOnPostTick & InPostTickDelegate)
```

Выполняет присваивание OnPostTickDelegate из InPostTickDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 302–302

```
302 Записывает в OnPostTickDelegate значение InPostTickDelegate
```

<a id="sym-379075"></a>

## FNiagaraSystemInstance::SetOnComplete

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 304 · function

```
void FNiagaraSystemInstance::SetOnComplete(const FOnComplete & InOnCompleteDelegate)
```

Выполняет присваивание OnCompleteDelegate из InOnCompleteDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 304–304

```
304 Записывает в OnCompleteDelegate значение InOnCompleteDelegate
```

<a id="sym-379076"></a>

## FNiagaraSystemInstance::OnInitialized

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 308 · prototype

```
FOnInitialized & FNiagaraSystemInstance::OnInitialized()
```

[Разбор связанной реализации](symbols-0376.md#sym-375276)

Комментарий исходника

```
Gets a multicast delegate which is called whenever this instance is initialized with an System asset.
```

<a id="sym-379077"></a>

## FNiagaraSystemInstance::OnReset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 311 · prototype

```
FOnReset & FNiagaraSystemInstance::OnReset()
```

[Разбор связанной реализации](symbols-0376.md#sym-375277)

Комментарий исходника

```
Gets a multicast delegate which is called whenever this instance is reset due to external changes in the source System asset.
```

<a id="sym-379078"></a>

## FNiagaraSystemInstance::OnDestroyed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 313 · prototype

```
FOnDestroyed & FNiagaraSystemInstance::OnDestroyed()
```

[Разбор связанной реализации](symbols-0376.md#sym-375278)

<a id="sym-379079"></a>

## FNiagaraSystemInstance::GetIsolateEnabled

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 317 · prototype

```
bool FNiagaraSystemInstance::GetIsolateEnabled() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375262)

<a id="sym-379080"></a>

## FNiagaraSystemInstance::GetId

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 320 · function

```
FNiagaraSystemInstanceID FNiagaraSystemInstance::GetId() const
```

AST · строки 320–320

```
320 Возвращает ID
```

<a id="sym-379081"></a>

## FNiagaraSystemInstance::FindDataInterfaceInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 323 · function

```
void * FNiagaraSystemInstance::FindDataInterfaceInstanceData(const UNiagaraDataInterface * Interface)
```

AST · строки 323–330

```
325 Если (auto* InstDataOffsetPair = DataInterfaceInstanceDataOffsets.FindByPredicate([&](auto& Pair){ return Pair.Key.Get() == Interface;}))
327   Возвращает &DataInterfaceInstanceData[InstDataOffsetPair->Value]
329 Возвращает nullptr
```

<a id="sym-379082"></a>

## FNiagaraSystemInstance::FindDataInterfaceInstanceData::__anon6458dcb80102

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 325 · function

```
FNiagaraSystemInstance::FindDataInterfaceInstanceData::__anon6458dcb80102(auto& Pair)
```

Лямбда AST · строки 325–325

```
325 Захват лямбды — [&]
325 Возвращает Pair.Key.Get() == Interface
```

<a id="sym-379083"></a>

## FNiagaraSystemInstance::FindTypedDataInterfaceInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 333 · function

```
TDataType * FNiagaraSystemInstance::FindTypedDataInterfaceInstanceData(const UNiagaraDataInterface * Interface)
```

AST · строки 333–340

```
335 Если (auto* InstDataOffsetPair = DataInterfaceInstanceDataOffsets.FindByPredicate([&](auto& Pair) { return Pair.Key.Get() == Interface; }))
337   Возвращает reinterpret_cast<TDataType*>(&DataInterfaceInstanceData[InstDataOffsetPair->Value])
339 Возвращает nullptr
```

<a id="sym-379084"></a>

## FNiagaraSystemInstance::FindTypedDataInterfaceInstanceData::__anon6458dcb80202

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 335 · function

```
FNiagaraSystemInstance::FindTypedDataInterfaceInstanceData::__anon6458dcb80202(auto& Pair)
```

Лямбда AST · строки 335–335

```
335 Захват лямбды — [&]
335 Возвращает Pair.Key.Get() == Interface
```

<a id="sym-379085"></a>

## FNiagaraSystemInstance::FindDataInterfaceInstanceDataIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 342 · function

```
int32 FNiagaraSystemInstance::FindDataInterfaceInstanceDataIndex(UNiagaraDataInterface * Interface)
```

AST · строки 342–345

```
344 Возвращает DataInterfaceInstanceDataOffsets.IndexOfByPredicate([&](auto& Pair) { return Pair.Key.Get() == Interface; })
```

<a id="sym-379086"></a>

## FNiagaraSystemInstance::FindDataInterfaceInstanceDataIndex::__anon6458dcb80302

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 344 · function

```
FNiagaraSystemInstance::FindDataInterfaceInstanceDataIndex::__anon6458dcb80302(auto& Pair)
```

Лямбда AST · строки 344–344

```
344 Захват лямбды — [&]
344 Возвращает Pair.Key.Get() == Interface
```

<a id="sym-379087"></a>

## FNiagaraSystemInstance::GetDataInterfaceInstanceDataInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 347 · function

```
const void FNiagaraSystemInstance::GetDataInterfaceInstanceDataInfo(int32 Index,UNiagaraDataInterface * & OutInterface,void * & OutInstanceData)
```

AST · строки 347–359

```
349 Если (DataInterfaceInstanceDataOffsets.IsValidIndex(Index))
351   Записывает в OutInterface значение DataInterfaceInstanceDataOffsets[Index].Key.Get()
352   Записывает в OutInstanceData значение &DataInterfaceInstanceData[DataInterfaceInstanceDataOffsets[Index].Value]
354 Иначе
356   Записывает в OutInterface значение nullptr
357   Записывает в OutInstanceData значение nullptr
```

<a id="sym-379088"></a>

## FNiagaraSystemInstance::FindDataInterfaceInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 361 · function

```
const void * FNiagaraSystemInstance::FindDataInterfaceInstanceData(const UNiagaraDataInterface * Interface) const
```

AST · строки 361–361

```
361 Возвращает const_cast<FNiagaraSystemInstance*>(this)->FindDataInterfaceInstanceData(Interface)
```

<a id="sym-379089"></a>

## FNiagaraSystemInstance::FindTypedDataInterfaceInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 363 · function

```
const TDataType * FNiagaraSystemInstance::FindTypedDataInterfaceInstanceData(const UNiagaraDataInterface * Interface) const
```

AST · строки 363–363

```
363 Возвращает const_cast<FNiagaraSystemInstance*>(this)->FindTypedDataInterfaceInstanceData<TDataType>(Interface)
```

<a id="sym-379090"></a>

## FNiagaraSystemInstance::GetPerInstanceDIFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 365 · function

```
const FNiagaraPerInstanceDIFuncInfo & FNiagaraSystemInstance::GetPerInstanceDIFunction(ENiagaraSystemSimulationScript ScriptType,int32 FuncIndex) const
```

Границы Ctags · строки 365–365

```
365 Возвращает PerInstanceDIFunctions[(int32)ScriptType][FuncIndex]
```

<a id="sym-379091"></a>

## FNiagaraSystemInstance::EvaluateBoundFunction

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 367 · prototype

```
void FNiagaraSystemInstance::EvaluateBoundFunction(FName FunctionName,bool & UsedOnCpu,bool & UsedOnGpu) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375272)

<a id="sym-379092"></a>

## FNiagaraSystemInstance::UsesCollection

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 370 · prototype

```
bool FNiagaraSystemInstance::UsesCollection(const UNiagaraParameterCollection * Collection) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375243)

<a id="sym-379093"></a>

## FNiagaraSystemInstance::GetPerInstanceDIFunctionNum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 372 · function

```
int32 FNiagaraSystemInstance::GetPerInstanceDIFunctionNum(ENiagaraSystemSimulationScript ScriptType) const
```

AST · строки 372–372

```
372 Возвращает PerInstanceDIFunctions[(int32)ScriptType].Num()
```

<a id="sym-379094"></a>

## FNiagaraSystemInstance::IsPendingSpawn

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 375 · function

```
bool FNiagaraSystemInstance::IsPendingSpawn() const
```

AST · строки 375–375

```
375 Возвращает (SystemInstanceState == ENiagaraSystemInstanceState::PendingSpawn) || (SystemInstanceState == ENiagaraSystemInstanceState::PendingSpawnPaused)
```

<a id="sym-379095"></a>

## FNiagaraSystemInstance::GetAge

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 377 · function

```
float FNiagaraSystemInstance::GetAge() const
```

AST · строки 377–377

```
377 Возвращает Age
```

<a id="sym-379096"></a>

## FNiagaraSystemInstance::GetTickCount

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 378 · function

```
int32 FNiagaraSystemInstance::GetTickCount() const
```

AST · строки 378–378

```
378 Возвращает TickCount
```

<a id="sym-379097"></a>

## FNiagaraSystemInstance::GetLastRenderTime

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 380 · function

```
float FNiagaraSystemInstance::GetLastRenderTime() const
```

AST · строки 380–380

```
380 Возвращает LastRenderTime
```

<a id="sym-379098"></a>

## FNiagaraSystemInstance::SetLastRenderTime

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 381 · function

```
void FNiagaraSystemInstance::SetLastRenderTime(float TimeSeconds)
```

Выполняет присваивание LastRenderTime из TimeSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 381–381

```
381 Записывает в LastRenderTime значение TimeSeconds
```

<a id="sym-379099"></a>

## FNiagaraSystemInstance::GetSystemSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 383 · function

```
TSharedPtr<FNiagaraSystemSimulation,ESPMode::ThreadSafe> FNiagaraSystemInstance::GetSystemSimulation() const
```

AST · строки 383–386

```
385 Возвращает SystemSimulation
```

<a id="sym-379100"></a>

## FNiagaraSystemInstance::IsReadyToRun

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 388 · prototype

```
bool FNiagaraSystemInstance::IsReadyToRun() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375208)

<a id="sym-379101"></a>

## FNiagaraSystemInstance::CreateParameterCollectionResolver

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 390 · prototype

```
const FNiagaraParameterCollectionResolver FNiagaraSystemInstance::CreateParameterCollectionResolver() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375206)

<a id="sym-379102"></a>

## FNiagaraSystemInstance::AdvanceSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 396 · prototype

```
void FNiagaraSystemInstance::AdvanceSimulation(int32 TickCountToSimulate,float TickDeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375207)

Комментарий исходника

```
Manually advances this system's simulation by the specified number of ticks and tick delta. 
To be advanced in this way a system must be in solo mode or moved into solo mode which will add additional overhead.
```

<a id="sym-379103"></a>

## FNiagaraSystemInstance::RequestCapture

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 400 · prototype

```
bool FNiagaraSystemInstance::RequestCapture(const FGuid & RequestId)
```

[Разбор связанной реализации](symbols-0376.md#sym-375184)

Комментарий исходника

```
Request that this simulation capture a frame. Cannot capture if disabled or already completed.
```

<a id="sym-379104"></a>

## FNiagaraSystemInstance::QueryCaptureResults

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 403 · prototype

```
bool FNiagaraSystemInstance::QueryCaptureResults(const FGuid & RequestId,TArray<TSharedPtr<struct FNiagaraScriptDebuggerInfo,ESPMode::ThreadSafe>> & OutCaptureResults)
```

[Разбор связанной реализации](symbols-0376.md#sym-375186)

Комментарий исходника

```
Poll for previous frame capture requests. Once queried and bool is returned, the results are cleared from this system instance.
```

<a id="sym-379105"></a>

## FNiagaraSystemInstance::GetActiveCaptureResults

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 406 · prototype

```
TArray<TSharedPtr<struct FNiagaraScriptDebuggerInfo,ESPMode::ThreadSafe>> * FNiagaraSystemInstance::GetActiveCaptureResults()
```

[Разбор связанной реализации](symbols-0376.md#sym-375187)

Комментарий исходника

```
Only call from within the script execution states. Value is null if not capturing a frame.
```

<a id="sym-379106"></a>

## FNiagaraSystemInstance::FinishCapture

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 409 · prototype

```
void FNiagaraSystemInstance::FinishCapture()
```

[Разбор связанной реализации](symbols-0376.md#sym-375185)

Комментарий исходника

```
Only call from within the script execution states. Does nothing if not capturing a frame.
```

<a id="sym-379107"></a>

## FNiagaraSystemInstance::ShouldCaptureThisFrame

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 412 · prototype

```
bool FNiagaraSystemInstance::ShouldCaptureThisFrame() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375190)

Комментарий исходника

```
Only call from within the script execution states. Value is false if not capturing a frame.
```

<a id="sym-379108"></a>

## FNiagaraSystemInstance::GetActiveCaptureWrite

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 415 · prototype

```
TSharedPtr<struct FNiagaraScriptDebuggerInfo,ESPMode::ThreadSafe> FNiagaraSystemInstance::GetActiveCaptureWrite(const FName & InHandleName,ENiagaraScriptUsage InUsage,const FGuid & InUsageId)
```

[Разбор связанной реализации](symbols-0376.md#sym-375188)

Комментарий исходника

```
Only call from within the script execution states. Value is nullptr if not capturing a frame.
```

<a id="sym-379109"></a>

## FNiagaraSystemInstance::Dump

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 420 · prototype

```
void FNiagaraSystemInstance::Dump() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375182)

Комментарий исходника

```
Dumps all of this systems info to the log.
```

<a id="sym-379110"></a>

## FNiagaraSystemInstance::DumpTickInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 423 · prototype

```
void FNiagaraSystemInstance::DumpTickInfo(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0376.md#sym-375183)

Комментарий исходника

```
Dumps information about the instances tick to the log
```

<a id="sym-379111"></a>

## FNiagaraSystemInstance::GetComputeDispatchInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 425 · function

```
FNiagaraGpuComputeDispatchInterface * FNiagaraSystemInstance::GetComputeDispatchInterface() const
```

Возвращает результат ComputeDispatchInterfacePtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–425

```
425 Возвращает ComputeDispatchInterfacePtr.Get()
```

<a id="sym-379112"></a>

## FNiagaraSystemInstance::AllocateSystemInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 427 · prototype

```
bool FNiagaraSystemInstance::AllocateSystemInstance(FNiagaraSystemInstancePtr & OutSystemInstanceAllocation,UWorld & InWorld,UNiagaraSystem & InAsset,FNiagaraUserRedirectionParameterStore * InOverrideParameters=nullptr,USceneComponent * InAttachComponent=nullptr,ENiagaraTickBehavior InTickBehavior=ENiagaraTickBehavior::UsePrereqs,bool bInPooled=false)
```

[Разбор связанной реализации](symbols-0376.md#sym-375199)

<a id="sym-379113"></a>

## FNiagaraSystemInstance::DeallocateSystemInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 430 · prototype

```
bool FNiagaraSystemInstance::DeallocateSystemInstance(FNiagaraSystemInstancePtr & SystemInstanceAllocation)
```

[Разбор связанной реализации](symbols-0376.md#sym-375200)

<a id="sym-379114"></a>

## FNiagaraSystemInstance::HasGPUEmitters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 432 · function

```
bool FNiagaraSystemInstance::HasGPUEmitters()
```

AST · строки 432–432

```
432 Возвращает bHasGPUEmitters
```

<a id="sym-379115"></a>

## FNiagaraSystemInstance::TickInstanceParameters_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 434 · prototype

```
void FNiagaraSystemInstance::TickInstanceParameters_GameThread(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375238)

<a id="sym-379116"></a>

## FNiagaraSystemInstance::TickInstanceParameters_Concurrent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 436 · prototype

```
void FNiagaraSystemInstance::TickInstanceParameters_Concurrent()
```

[Разбор связанной реализации](symbols-0376.md#sym-375239)

<a id="sym-379117"></a>

## FNiagaraSystemInstance::CreateEventDataSet

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 438 · prototype

```
FNiagaraDataSet * FNiagaraSystemInstance::CreateEventDataSet(FName EmitterName,FName EventName)
```

[Разбор связанной реализации](symbols-0376.md#sym-375241)

<a id="sym-379118"></a>

## FNiagaraSystemInstance::GetEventDataSet

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 439 · prototype

```
FNiagaraDataSet * FNiagaraSystemInstance::GetEventDataSet(FName EmitterName,FName EventName) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375242)

<a id="sym-379119"></a>

## FNiagaraSystemInstance::ClearEventDataSets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 440 · prototype

```
void FNiagaraSystemInstance::ClearEventDataSets()
```

[Разбор связанной реализации](symbols-0376.md#sym-375240)

<a id="sym-379120"></a>

## FNiagaraSystemInstance::SetLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 442 · prototype

```
void FNiagaraSystemInstance::SetLODDistance(float InLODDistance,float InMaxLODDistance,bool bOverride)
```

[Разбор связанной реализации](symbols-0380.md#sym-379150)

<a id="sym-379121"></a>

## FNiagaraSystemInstance::ClearLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 443 · prototype

```
void FNiagaraSystemInstance::ClearLODDistance()
```

[Разбор связанной реализации](symbols-0380.md#sym-379151)

<a id="sym-379122"></a>

## FNiagaraSystemInstance::GetCrashReporterTag

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 445 · prototype

```
const FString & FNiagaraSystemInstance::GetCrashReporterTag() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375279)

<a id="sym-379123"></a>

## FNiagaraSystemInstance::RaiseNeedsUIResync

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 448 · prototype

```
void FNiagaraSystemInstance::RaiseNeedsUIResync()
```

[Разбор связанной реализации](symbols-0376.md#sym-375260)

<a id="sym-379124"></a>

## FNiagaraSystemInstance::HandleNeedsUIResync

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 449 · prototype

```
bool FNiagaraSystemInstance::HandleNeedsUIResync()
```

[Разбор связанной реализации](symbols-0376.md#sym-375261)

<a id="sym-379125"></a>

## FNiagaraSystemInstance::GetTickBehavior

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 453 · function

```
ENiagaraTickBehavior FNiagaraSystemInstance::GetTickBehavior() const
```

AST · строки 453–453

```
453 Возвращает TickBehavior
```

<a id="sym-379126"></a>

## FNiagaraSystemInstance::SetTickBehavior

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 455 · prototype

```
void FNiagaraSystemInstance::SetTickBehavior(ENiagaraTickBehavior NewTickBehavior)
```

[Разбор связанной реализации](symbols-0376.md#sym-375237)

Комментарий исходника

```
Set a new tick behavior, this will not move the instance straight away and will wait until the next time it is evaluated
```

<a id="sym-379127"></a>

## FNiagaraSystemInstance::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 458 · prototype

```
ETickingGroup FNiagaraSystemInstance::CalculateTickGroup() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375236)

Комментарий исходника

```
Calculates which tick group the instance should be in.
```

<a id="sym-379128"></a>

## FNiagaraSystemInstance::GetWorldTransform

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 461 · function

```
const FTransform & FNiagaraSystemInstance::GetWorldTransform() const
```

Границы Ctags · строки 461–461

```
461 Возвращает WorldTransform
```

<a id="sym-379129"></a>

## FNiagaraSystemInstance::SetWorldTransform

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 463 · function

```
void FNiagaraSystemInstance::SetWorldTransform(const FTransform & InTransform)
```

Выполняет присваивание WorldTransform из InTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 463–463

```
463 Записывает в WorldTransform значение InTransform
```

<a id="sym-379130"></a>

## FNiagaraSystemInstance::GetSystemInstanceIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 465 · function

```
int32 FNiagaraSystemInstance::GetSystemInstanceIndex() const
```

AST · строки 465–468

```
467 Возвращает SystemInstanceIndex
```

<a id="sym-379131"></a>

## FNiagaraSystemInstance::SetSystemSignificanceIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 474 · function

```
void FNiagaraSystemInstance::SetSystemSignificanceIndex(int32 InIndex)
```

Выполняет присваивание SignificanceIndex из InIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 474–474

```
474 Записывает в SignificanceIndex значение InIndex
```

<a id="sym-379132"></a>

## FNiagaraSystemInstance::GetLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 477 · prototype

```
float FNiagaraSystemInstance::GetLODDistance()
```

[Разбор связанной реализации](symbols-0376.md#sym-375235)

Комментарий исходника

```
Calculates the distance to use for distance based LODing / culling.
```

<a id="sym-379133"></a>

## FNiagaraSystemInstance::GetMaxLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 478 · function

```
float FNiagaraSystemInstance::GetMaxLODDistance() const
```

AST · строки 478–478

```
478 Возвращает MaxLODDistance
```

<a id="sym-379134"></a>

## FNiagaraSystemInstance::OnSimulationDestroyed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 480 · prototype

```
void FNiagaraSystemInstance::OnSimulationDestroyed()
```

[Разбор связанной реализации](symbols-0376.md#sym-375255)

<a id="sym-379135"></a>

## FNiagaraSystemInstance::SetRandomSeedOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 482 · function

```
void FNiagaraSystemInstance::SetRandomSeedOffset(int32 Offset)
```

Выполняет присваивание RandomSeedOffset из Offset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 482–482

```
482 Записывает в RandomSeedOffset значение Offset
```

<a id="sym-379136"></a>

## FNiagaraSystemInstance::GetRandomSeedOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 483 · function

```
int32 FNiagaraSystemInstance::GetRandomSeedOffset() const
```

AST · строки 483–483

```
483 Возвращает RandomSeedOffset
```

<a id="sym-379137"></a>

## FNiagaraSystemInstance::GetSystemDIStageTickHandler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 485 · prototype

```
FNDIStageTickHandler * FNiagaraSystemInstance::GetSystemDIStageTickHandler(ENiagaraScriptUsage Usage)
```

[Разбор связанной реализации](symbols-0376.md#sym-375228)

<a id="sym-379138"></a>

## FNiagaraSystemInstance::DumpStalledInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 487 · prototype

```
void FNiagaraSystemInstance::DumpStalledInfo()
```

[Разбор связанной реализации](symbols-0376.md#sym-375249)

<a id="sym-379139"></a>

## FNiagaraSystemInstance::DestroyDataInterfaceInstanceData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 489 · prototype

```
void FNiagaraSystemInstance::DestroyDataInterfaceInstanceData()
```

[Разбор связанной реализации](symbols-0376.md#sym-375263)

<a id="sym-379140"></a>

## FNiagaraSystemInstance::InitEmitters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 492 · prototype

```
void FNiagaraSystemInstance::InitEmitters()
```

[Разбор связанной реализации](symbols-0376.md#sym-375244)

Комментарий исходника

```
Builds the emitter simulations.
```

<a id="sym-379141"></a>

## FNiagaraSystemInstance::ReInitInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 495 · prototype

```
void FNiagaraSystemInstance::ReInitInternal()
```

[Разбор связанной реализации](symbols-0376.md#sym-375209)

Комментарий исходника

```
Resets the System, emitter simulations, and renderers to initial conditions.
```

<a id="sym-379142"></a>

## FNiagaraSystemInstance::ResetInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 497 · prototype

```
void FNiagaraSystemInstance::ResetInternal(bool bResetSimulations)
```

[Разбор связанной реализации](symbols-0376.md#sym-375205)

Комментарий исходника

```
Resets for restart, assumes no change in emitter setup
```

<a id="sym-379143"></a>

## FNiagaraSystemInstance::ResetParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 500 · prototype

```
void FNiagaraSystemInstance::ResetParameters()
```

[Разбор связанной реализации](symbols-0376.md#sym-375210)

Комментарий исходника

```
Resets the parameter structs
```

<a id="sym-379144"></a>

## FNiagaraSystemInstance::InitDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 503 · prototype

```
void FNiagaraSystemInstance::InitDataInterfaces()
```

[Разбор связанной реализации](symbols-0376.md#sym-375229)

Комментарий исходника

```
Call PrepareForSImulation on each data source from the simulations and determine which need per-tick updates.
```

<a id="sym-379145"></a>

## FNiagaraSystemInstance::ResolveUserDataInterfaceBindings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 505 · prototype

```
void FNiagaraSystemInstance::ResolveUserDataInterfaceBindings()
```

[Разбор связанной реализации](symbols-0376.md#sym-375232)

<a id="sym-379146"></a>

## FNiagaraSystemInstance::GetFeatureLevel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 677 · function

```
ERHIFeatureLevel::Type FNiagaraSystemInstance::GetFeatureLevel() const
```

AST · строки 677–677

```
677 Возвращает FeatureLevel
```

<a id="sym-379147"></a>

## FNiagaraSystemInstance::FInstanceParameters::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 703 · function

```
void FNiagaraSystemInstance::FInstanceParameters::Init(int32 NumEmitters)
```

AST · строки 703–717

```
705 Записывает в ComponentTrans значение FTransform::Identity
706 Записывает в Velocity значение FVector::ZeroVector
707 Записывает в DeltaSeconds значение 0.0f
708 Записывает в TimeSeconds значение 0.0f
709 Записывает в RealTimeSeconds значение 0.0f
711 Записывает в WorldDeltaSeconds значение 0.0f
713 Записывает в EmitterCount значение 0
714 Записывает в NumAlive значение 0
716 Записывает в RequestedExecutionState значение ENiagaraExecutionState::Active
```

<a id="sym-379148"></a>

## FNiagaraSystemInstance::InitSystemState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 724 · prototype

```
void FNiagaraSystemInstance::InitSystemState()
```

[Разбор связанной реализации](symbols-0376.md#sym-375280)

<a id="sym-379149"></a>

## FNiagaraSystemInstance::TickSystemState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 725 · prototype

```
void FNiagaraSystemInstance::TickSystemState()
```

[Разбор связанной реализации](symbols-0376.md#sym-375281)

<a id="sym-379150"></a>

## FNiagaraSystemInstance::SetLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 734 · function

```
void FNiagaraSystemInstance::SetLODDistance(float InLODDistance,float InMaxLODDistance,bool bOverride)
```

AST · строки 734–740

```
736 Записывает в bLODDistanceIsOverridden значение bOverride
737 Записывает в bLODDistanceIsValid значение true
738 Записывает в LODDistance значение InLODDistance
739 Записывает в MaxLODDistance значение InMaxLODDistance
```

<a id="sym-379151"></a>

## FNiagaraSystemInstance::ClearLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstance.h, строка 742 · function

```
void FNiagaraSystemInstance::ClearLODDistance()
```

AST · строки 742–748

```
744 Записывает в bLODDistanceIsOverridden значение false
745 Записывает в bLODDistanceIsValid значение false
746 Записывает в LODDistance значение 0.0f
747 Записывает в MaxLODDistance значение 1.0f
```

<a id="sym-379152"></a>

## FNiagaraMaterialAndScale::FNiagaraMaterialAndScale

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 44 · prototype

```
FNiagaraMaterialAndScale::FNiagaraMaterialAndScale()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379153"></a>

## FNiagaraMaterialAndScale::FNiagaraMaterialAndScale

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 45 · function

```
FNiagaraMaterialAndScale::FNiagaraMaterialAndScale(UMaterialInterface * InMaterial,float InScale)
```

AST · строки 45–45

```
45 Инициализирует — : Material(InMaterial), Scale(InScale)
45 Пустое тело функции.
```

<a id="sym-379154"></a>

## FNiagaraSystemInstanceController::DECLARE_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 61 · prototype

```
FNiagaraSystemInstanceController::DECLARE_DELEGATE(FOnMaterialsUpdated)
```

Явное объявление · строки 61–61

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMaterialsUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-379155"></a>

## FNiagaraSystemInstanceController::FNiagaraSystemInstanceController

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 63 · prototype

```
FNiagaraSystemInstanceController::FNiagaraSystemInstanceController()
```

[Разбор связанной реализации](symbols-0376.md#sym-375282)

<a id="sym-379156"></a>

## FNiagaraSystemInstanceController::FNiagaraSystemInstanceController

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 64 · prototype

```
FNiagaraSystemInstanceController::FNiagaraSystemInstanceController(const FNiagaraSystemInstanceController &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-379157"></a>

## FNiagaraSystemInstanceController::~FNiagaraSystemInstanceController

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 65 · function

```
FNiagaraSystemInstanceController::~FNiagaraSystemInstanceController()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает Release()
```

<a id="sym-379158"></a>

## FNiagaraSystemInstanceController::Initialize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 68 · prototype

```
void FNiagaraSystemInstanceController::Initialize(UWorld & World,UNiagaraSystem & System,FNiagaraUserRedirectionParameterStore * OverrideParameters,USceneComponent * AttachComponent,ENiagaraTickBehavior TickBehavior,bool bPooled,int32 RandomSeedOffset,bool bForceSolo,int32 WarmupTickCount,float WarmupTickDelta)
```

[Разбор связанной реализации](symbols-0376.md#sym-375283)

Комментарий исходника

```
Initializes the controller with an instance of the provided system
```

<a id="sym-379159"></a>

## FNiagaraSystemInstanceController::Release

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 71 · prototype

```
void FNiagaraSystemInstanceController::Release()
```

[Разбор связанной реализации](symbols-0376.md#sym-375284)

Комментарий исходника

```
Deactivates the underlying system and queues it up for destruction. After calling, this interface is unusable unless you call Initialize again
```

<a id="sym-379160"></a>

## FNiagaraSystemInstanceController::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 73 · function

```
bool FNiagaraSystemInstanceController::IsValid() const
```

Возвращает результат SystemInstance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает SystemInstance.IsValid()
```

<a id="sym-379161"></a>

## FNiagaraSystemInstanceController::HasValidSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 74 · prototype

```
bool FNiagaraSystemInstanceController::HasValidSimulation() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375285)

<a id="sym-379162"></a>

## FNiagaraSystemInstanceController::CreateSystemRenderData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 77 · prototype

```
FNiagaraSystemRenderData * FNiagaraSystemInstanceController::CreateSystemRenderData(ERHIFeatureLevel::Type FeatureLevel) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375286)

Комментарий исходника

```
Render data operations
```

<a id="sym-379163"></a>

## FNiagaraSystemInstanceController::GenerateSetDynamicDataCommands

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 78 · prototype

```
void FNiagaraSystemInstanceController::GenerateSetDynamicDataCommands(FNiagaraSystemRenderData::FSetDynamicDataCommandList & Commands,FNiagaraSystemRenderData & RenderData,const FNiagaraSceneProxy & SceneProxy)
```

[Разбор связанной реализации](symbols-0376.md#sym-375287)

<a id="sym-379164"></a>

## FNiagaraSystemInstanceController::PostTickRenderers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 79 · prototype

```
void FNiagaraSystemInstanceController::PostTickRenderers(FNiagaraSystemRenderData & RenderData)
```

[Разбор связанной реализации](symbols-0376.md#sym-375288)

<a id="sym-379165"></a>

## FNiagaraSystemInstanceController::NotifyRenderersComplete

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 80 · prototype

```
void FNiagaraSystemInstanceController::NotifyRenderersComplete(FNiagaraSystemRenderData & RenderData)
```

[Разбор связанной реализации](symbols-0376.md#sym-375289)

<a id="sym-379166"></a>

## FNiagaraSystemInstanceController::GetSystemInstance_Unsafe

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 83 · function

```
FNiagaraSystemInstance * FNiagaraSystemInstanceController::GetSystemInstance_Unsafe() const
```

Возвращает результат SystemInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает SystemInstance.Get()
```

<a id="sym-379167"></a>

## FNiagaraSystemInstanceController::GetSystemSimulation_Unsafe

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 84 · function

```
FNiagaraSystemSimulationPtr FNiagaraSystemInstanceController::GetSystemSimulation_Unsafe() const
```

Возвращает результат SystemInstance->GetSystemSimulation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–84

```
84 Возвращает SystemInstance->GetSystemSimulation()
```

<a id="sym-379168"></a>

## FNiagaraSystemInstanceController::GetSoloSystemInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 87 · function

```
FNiagaraSystemInstance * FNiagaraSystemInstanceController::GetSoloSystemInstance() const
```

AST · строки 87–87

```
87 Возвращает ensure(IsValid() && SystemInstance->IsSolo()) ? SystemInstance.Get() : nullptr
```

<a id="sym-379169"></a>

## FNiagaraSystemInstanceController::GetSoloSystemSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 88 · function

```
FNiagaraSystemSimulationPtr FNiagaraSystemInstanceController::GetSoloSystemSimulation() const
```

AST · строки 88–88

```
88 Возвращает ensure(IsValid() && SystemInstance->IsSolo()) ? SystemInstance->GetSystemSimulation() : nullptr
```

<a id="sym-379170"></a>

## FNiagaraSystemInstanceController::GetSystemInstanceID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 90 · function

```
FNiagaraSystemInstanceID FNiagaraSystemInstanceController::GetSystemInstanceID() const
```

AST · строки 90–90

```
90 Вызывает ensure(IsValid())
90 Возвращает SystemInstance->GetId()
```

<a id="sym-379171"></a>

## FNiagaraSystemInstanceController::GetUsedMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 92 · prototype

```
void FNiagaraSystemInstanceController::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials)
```

[Разбор связанной реализации](symbols-0376.md#sym-375292)

<a id="sym-379172"></a>

## FNiagaraSystemInstanceController::GetMaterialOverride

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 93 · prototype

```
UMaterialInterface * FNiagaraSystemInstanceController::GetMaterialOverride(const UNiagaraRendererProperties * InProps,int32 InMaterialSubIndex) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375299)

<a id="sym-379173"></a>

## FNiagaraSystemInstanceController::SetOnMaterialsUpdated

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 94 · function

```
void FNiagaraSystemInstanceController::SetOnMaterialsUpdated(const FOnMaterialsUpdated & Delegate)
```

Выполняет присваивание OnMaterialsUpdatedDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–94

```
94 Записывает в OnMaterialsUpdatedDelegate значение Delegate
```

<a id="sym-379174"></a>

## FNiagaraSystemInstanceController::CollectPSOPrecacheData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 96 · prototype

```
void FNiagaraSystemInstanceController::CollectPSOPrecacheData(const FPSOPrecacheParams & BasePrecachePSOParams,FMaterialInterfacePSOPrecacheParamsList & List) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375290)

<a id="sym-379175"></a>

## FNiagaraSystemInstanceController::GetMaterialStreamingInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 98 · prototype

```
void FNiagaraSystemInstanceController::GetMaterialStreamingInfo(FNiagaraMaterialAndScaleArray & OutMaterialAndScales) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375294)

<a id="sym-379176"></a>

## FNiagaraSystemInstanceController::GetStreamingMeshInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 99 · prototype

```
void FNiagaraSystemInstanceController::GetStreamingMeshInfo(const FBoxSphereBounds & OwnerBounds,FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375297)

<a id="sym-379177"></a>

## FNiagaraSystemInstanceController::GetGpuComputeTickStage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 101 · prototype

```
ENiagaraGpuComputeTickStage::Type FNiagaraSystemInstanceController::GetGpuComputeTickStage() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375300)

<a id="sym-379178"></a>

## FNiagaraSystemInstanceController::DebugDump

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 104 · prototype

```
void FNiagaraSystemInstanceController::DebugDump(bool bFullDump)
```

[Разбор связанной реализации](symbols-0376.md#sym-375301)

Комментарий исходника

```
Dumps system instance state and info to the log (Used by fx.Niagara.DumpComponents commandlet)
```

<a id="sym-379179"></a>

## FNiagaraSystemInstanceController::GetTotalBytesUsed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 105 · prototype

```
SIZE_T FNiagaraSystemInstanceController::GetTotalBytesUsed() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375302)

<a id="sym-379180"></a>

## FNiagaraSystemInstanceController::NIAGARA_SYSTEM_INSTANCE_CONTROLLER_DEFFERED_METHOD

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 109 · function

```
Reset FNiagaraSystemInstanceController::NIAGARA_SYSTEM_INSTANCE_CONTROLLER_DEFFERED_METHOD(AdvanceSimulation)
```

Передаёт управление SystemInstance->OnPooledReuse с аргументами NewWorld. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 109–161

```
161 Вызывает SystemInstance->OnPooledReuse(NewWorld)
```

<a id="sym-379181"></a>

## FNiagaraSystemInstanceController::SetVariable_InternalUseOnly_Deferred

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 164 · prototype

```
void FNiagaraSystemInstanceController::SetVariable_InternalUseOnly_Deferred(const FNiagaraVariableBase & Variable,const FNiagaraVariant & Variant)
```

[Разбор связанной реализации](symbols-0376.md#sym-375307)

Комментарий исходника

```
Internal use only. DO NOT USE.
```

<a id="sym-379182"></a>

## FNiagaraSystemInstanceController::AddReferencedObjects

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 169 · prototype

```
void FNiagaraSystemInstanceController::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0376.md#sym-375303)

Комментарий исходника

```
~ FGCObject interface
```

<a id="sym-379183"></a>

## FNiagaraSystemInstanceController::GetReferencerName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 170 · function

```
FString FNiagaraSystemInstanceController::GetReferencerName() const
```

AST · строки 170–170

```
170 Возвращает "FNiagaraSystemInstanceController"
```

<a id="sym-379184"></a>

## FNiagaraSystemInstanceController::UpdateEmitterMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 172 · prototype

```
void FNiagaraSystemInstanceController::UpdateEmitterMaterials()
```

[Разбор связанной реализации](symbols-0376.md#sym-375304)

<a id="sym-379185"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 173 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,bool InValue)
```

[Разбор связанной реализации](symbols-0376.md#sym-375309)

<a id="sym-379186"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 174 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,int32 InValue)
```

[Разбор связанной реализации](symbols-0376.md#sym-375310)

<a id="sym-379187"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 175 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,float InValue)
```

[Разбор связанной реализации](symbols-0376.md#sym-375311)

<a id="sym-379188"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 176 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FVector2f InValue)
```

[Разбор связанной реализации](symbols-0376.md#sym-375312)

<a id="sym-379189"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 177 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FVector3f InValue)
```

[Разбор связанной реализации](symbols-0376.md#sym-375313)

<a id="sym-379190"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 178 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FVector InValue)
```

[Разбор связанной реализации](symbols-0376.md#sym-375314)

<a id="sym-379191"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 179 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FVector4f InValue)
```

[Разбор связанной реализации](symbols-0376.md#sym-375315)

<a id="sym-379192"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 180 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FLinearColor InValue)
```

[Разбор связанной реализации](symbols-0376.md#sym-375316)

<a id="sym-379193"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 181 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,FQuat4f InValue)
```

[Разбор связанной реализации](symbols-0376.md#sym-375317)

<a id="sym-379194"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 182 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,const FMatrix44f & InValue)
```

[Разбор связанной реализации](symbols-0376.md#sym-375318)

<a id="sym-379195"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 183 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,TWeakObjectPtr<UObject> Object)
```

[Разбор связанной реализации](symbols-0376.md#sym-375319)

<a id="sym-379196"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 184 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,TWeakObjectPtr<UMaterialInterface> Object)
```

[Разбор связанной реализации](symbols-0376.md#sym-375320)

<a id="sym-379197"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 185 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,TWeakObjectPtr<UStaticMesh> Object)
```

[Разбор связанной реализации](symbols-0376.md#sym-375321)

<a id="sym-379198"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 186 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,TWeakObjectPtr<UTexture> Texture)
```

[Разбор связанной реализации](symbols-0376.md#sym-375322)

<a id="sym-379199"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 187 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FName InVariableName,TWeakObjectPtr<UTextureRenderTarget> TextureRenderTarget)
```

[Разбор связанной реализации](symbols-0376.md#sym-375323)

<a id="sym-379200"></a>

## FNiagaraSystemInstanceController::SetVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 189 · prototype

```
void FNiagaraSystemInstanceController::SetVariable(FNiagaraVariableBase Variable,FNiagaraVariant Variant)
```

[Разбор связанной реализации](symbols-0376.md#sym-375308)

<a id="sym-379201"></a>

## FNiagaraSystemInstanceController::OnNeedsRendererRecache

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemInstanceController.h, строка 193 · function

```
NIAGARA_SYSTEM_INSTANCE_CONTROLLER_SHIM (SetRequestedExecutionState,)void FNiagaraSystemInstanceController::OnNeedsRendererRecache()
```

Выполняет присваивание bNeedsRendererRecache из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–193

```
193 Записывает в bNeedsRendererRecache значение true
```

<a id="sym-379202"></a>

## FNiagaraSystemRenderData::FSetDynamicDataCommand::FSetDynamicDataCommand

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 39 · function

```
FNiagaraSystemRenderData::FSetDynamicDataCommand::FSetDynamicDataCommand()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-379203"></a>

## FNiagaraSystemRenderData::FSetDynamicDataCommand::FSetDynamicDataCommand

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 40 · function

```
FNiagaraSystemRenderData::FSetDynamicDataCommand::FSetDynamicDataCommand(FNiagaraRenderer * InRenderer,FNiagaraDynamicDataBase * InDynamicData)
```

AST · строки 40–40

```
40 Инициализирует — : Renderer(InRenderer), DynamicData(InDynamicData)
40 Пустое тело функции.
```

<a id="sym-379204"></a>

## FNiagaraSystemRenderData::FSetDynamicDataCommand::Execute

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 41 · function

```
void FNiagaraSystemRenderData::FSetDynamicDataCommand::Execute() const
```

Передаёт управление Renderer->SetDynamicData_RenderThread с аргументами DynamicData. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает Renderer->SetDynamicData_RenderThread(DynamicData)
```

<a id="sym-379205"></a>

## FNiagaraSystemRenderData::ExecuteDynamicDataCommands_RenderThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 46 · prototype

```
void FNiagaraSystemRenderData::ExecuteDynamicDataCommands_RenderThread(const FSetDynamicDataCommandList & Commands)
```

[Разбор связанной реализации](symbols-0376.md#sym-375335)

<a id="sym-379206"></a>

## FNiagaraSystemRenderData::FNiagaraSystemRenderData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 49 · prototype

```
FNiagaraSystemRenderData::FNiagaraSystemRenderData(const FNiagaraSystemInstanceController & SystemInstanceController,const FNiagaraSystemInstance & SystemInstance,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-0376.md#sym-375336)

<a id="sym-379207"></a>

## FNiagaraSystemRenderData::FNiagaraSystemRenderData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 50 · prototype

```
FNiagaraSystemRenderData::FNiagaraSystemRenderData(const FNiagaraSystemRenderData &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-379208"></a>

## FNiagaraSystemRenderData::~FNiagaraSystemRenderData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 51 · prototype

```
FNiagaraSystemRenderData::~FNiagaraSystemRenderData()
```

[Разбор связанной реализации](symbols-0376.md#sym-375337)

<a id="sym-379209"></a>

## FNiagaraSystemRenderData::CreateRenderThreadResources

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 54 · prototype

```
void FNiagaraSystemRenderData::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0376.md#sym-375338)

Комментарий исходника

```
Called from the render thread to give renderers an opportunity to create resources needed for rendering.
```

<a id="sym-379210"></a>

## FNiagaraSystemRenderData::ReleaseRenderThreadResources

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 56 · prototype

```
void FNiagaraSystemRenderData::ReleaseRenderThreadResources()
```

[Разбор связанной реализации](symbols-0376.md#sym-375339)

Комментарий исходника

```
Called from the render thread to give renderers an opportunity to release their resources.
```

<a id="sym-379211"></a>

## FNiagaraSystemRenderData::DestroyRenderState_Concurrent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 58 · prototype

```
void FNiagaraSystemRenderData::DestroyRenderState_Concurrent()
```

[Разбор связанной реализации](symbols-0376.md#sym-375340)

Комментарий исходника

```
Gives the system's renderers an opportunity to free resources
```

<a id="sym-379212"></a>

## FNiagaraSystemRenderData::Destroy_RenderThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 60 · prototype

```
void FNiagaraSystemRenderData::Destroy_RenderThread()
```

[Разбор связанной реализации](symbols-0376.md#sym-375341)

Комментарий исходника

```
This must be called on the RenderThread before destruction to properly clean up resources without data race issues (i.e. from a scene proxy's destructor)
```

<a id="sym-379213"></a>

## FNiagaraSystemRenderData::GetViewRelevance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 63 · prototype

```
FPrimitiveViewRelevance FNiagaraSystemRenderData::GetViewRelevance(const FSceneView & View,const FNiagaraSceneProxy & SceneProxy) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375342)

Комментарий исходника

```
Gets the relevance of this NiagaraSystem for this view
```

<a id="sym-379214"></a>

## FNiagaraSystemRenderData::GetDynamicDataSize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 65 · prototype

```
uint32 FNiagaraSystemRenderData::GetDynamicDataSize() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375343)

Комментарий исходника

```
Gets the total size of dynamic data allocated
```

<a id="sym-379215"></a>

## FNiagaraSystemRenderData::GenerateSetDynamicDataCommands

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 67 · prototype

```
void FNiagaraSystemRenderData::GenerateSetDynamicDataCommands(FSetDynamicDataCommandList & Commands,const FNiagaraSceneProxy & SceneProxy,const FNiagaraSystemInstance * SystemInstance,TConstArrayView<FMaterialOverride> MaterialOverrides)
```

[Разбор связанной реализации](symbols-0376.md#sym-375344)

Комментарий исходника

```
Called at the end of the frame, before rendering when necessary to provide renderers with render thread data
```

<a id="sym-379216"></a>

## FNiagaraSystemRenderData::GetDynamicMeshElements

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 69 · prototype

```
void FNiagaraSystemRenderData::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector,const FNiagaraSceneProxy & SceneProxy)
```

[Разбор связанной реализации](symbols-0376.md#sym-375346)

Комментарий исходника

```
Gets the dynamic mesh elements from all renderers
```

<a id="sym-379217"></a>

## FNiagaraSystemRenderData::GetDynamicRayTracingInstances

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 71 · prototype

```
void FNiagaraSystemRenderData::GetDynamicRayTracingInstances(FRayTracingInstanceCollector & Collector,const FNiagaraSceneProxy & SceneProxy)
```

[Разбор связанной реализации](symbols-0376.md#sym-375347)

<a id="sym-379218"></a>

## FNiagaraSystemRenderData::GatherSimpleLights

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 73 · prototype

```
void FNiagaraSystemRenderData::GatherSimpleLights(FSimpleLightArray & OutParticleLights) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375348)

<a id="sym-379219"></a>

## FNiagaraSystemRenderData::PostTickRenderers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 75 · prototype

```
void FNiagaraSystemRenderData::PostTickRenderers(const FNiagaraSystemInstance & SystemInstance)
```

[Разбор связанной реализации](symbols-0376.md#sym-375353)

<a id="sym-379220"></a>

## FNiagaraSystemRenderData::OnSystemComplete

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 76 · prototype

```
void FNiagaraSystemRenderData::OnSystemComplete(const FNiagaraSystemInstance & SystemInstance)
```

[Разбор связанной реализации](symbols-0376.md#sym-375356)

<a id="sym-379221"></a>

## FNiagaraSystemRenderData::RecacheRenderers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 77 · prototype

```
void FNiagaraSystemRenderData::RecacheRenderers(const FNiagaraSystemInstance & SystemInstance,const FNiagaraSystemInstanceController & Controller)
```

[Разбор связанной реализации](symbols-0376.md#sym-375349)

<a id="sym-379222"></a>

## FNiagaraSystemRenderData::SetRenderingEnabled_GT

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 79 · prototype

```
void FNiagaraSystemRenderData::SetRenderingEnabled_GT(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0376.md#sym-375354)

<a id="sym-379223"></a>

## FNiagaraSystemRenderData::IsRenderingEnabled_GT

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 80 · function

```
bool FNiagaraSystemRenderData::IsRenderingEnabled_GT() const
```

AST · строки 80–80

```
80 Возвращает bRenderingEnabled_GT && EmitterRenderers_GT.Num() > 0
```

<a id="sym-379224"></a>

## FNiagaraSystemRenderData::IsRenderingEnabled_RT

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 81 · function

```
bool FNiagaraSystemRenderData::IsRenderingEnabled_RT() const
```

AST · строки 81–81

```
81 Возвращает bRenderingEnabled_RT && EmitterRenderers_RT.Num() > 0
```

<a id="sym-379225"></a>

## FNiagaraSystemRenderData::HasAnyMotionBlurEnabled

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 83 · function

```
bool FNiagaraSystemRenderData::HasAnyMotionBlurEnabled() const
```

AST · строки 83–83

```
83 Возвращает bAnyMotionBlurEnabled
```

<a id="sym-379226"></a>

## FNiagaraSystemRenderData::HasAnyHeterogeneousVolumesEnabled

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 84 · function

```
bool FNiagaraSystemRenderData::HasAnyHeterogeneousVolumesEnabled() const
```

AST · строки 84–84

```
84 Возвращает bAnyHeterogeneousVolumesEnabled
```

<a id="sym-379227"></a>

## FNiagaraSystemRenderData::GetNumRenderers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemRenderData.h, строка 86 · function

```
int32 FNiagaraSystemRenderData::GetNumRenderers() const
```

Возвращает результат RendererDrawOrder.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает RendererDrawOrder.Num()
```

<a id="sym-379228"></a>

## FNiagaraParameterStoreToDataSetBinding::FDataOffsets::FDataOffsets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 54 · function

```
FNiagaraParameterStoreToDataSetBinding::FDataOffsets::FDataOffsets(int32 InParamOffset,int32 InDataSetComponentOffset)
```

AST · строки 54–54

```
54 Инициализирует — : ParameterOffset(InParamOffset), DataSetComponentOffset(InDataSetComponentOffset)
54 Пустое тело функции.
```

<a id="sym-379229"></a>

## FNiagaraParameterStoreToDataSetBinding::FHalfDataOffsets::FHalfDataOffsets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 59 · function

```
FNiagaraParameterStoreToDataSetBinding::FHalfDataOffsets::FHalfDataOffsets(int32 InParamOffset,int32 InDataSetComponentOffset,bool InApplyAsFloat)
```

AST · строки 59–59

```
59 Инициализирует — : FDataOffsets(InParamOffset, InDataSetComponentOffset), ApplyAsFloat(InApplyAsFloat)
59 Пустое тело функции.
```

<a id="sym-379230"></a>

## FNiagaraParameterStoreToDataSetBinding::Empty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 66 · function

```
void FNiagaraParameterStoreToDataSetBinding::Empty()
```

AST · строки 66–71

```
68 Вызывает FloatOffsets.Empty()
69 Вызывает Int32Offsets.Empty()
70 Вызывает HalfOffsets.Empty()
```

<a id="sym-379231"></a>

## FNiagaraParameterStoreToDataSetBinding::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 73 · function

```
void FNiagaraParameterStoreToDataSetBinding::Init(FNiagaraDataSet & DataSet,const FNiagaraParameterStore & ParameterStore)
```

AST · строки 73–123

```
77 Объявляет — const auto& DataSetVariables = DataSet.GetVariables();
78 Объявляет — const auto& DataSetVariableLayouts = DataSet.GetVariableLayouts();
79 Цикл — for (int i=0; i < DataSetVariables.Num(); ++i)
81   Объявляет — const FNiagaraVariableBase& Var = DataSetVariables[i];
82   Объявляет — const int32* ParameterOffsetPtr = ParameterStore.FindParameterOffset(Var, true);
83   Если (ParameterOffsetPtr == nullptr)
85     Переходит к следующей итерации — continue;
88   Объявляет — const FNiagaraVariableLayoutInfo& Layout = DataSetVariableLayouts[i];
89   Объявляет — const int32 ParameterOffset = *ParameterOffsetPtr;
90   Цикл — for (uint32 CompIdx = 0; CompIdx < Layout.GetNumFloatComponents(); ++CompIdx)
92     Объявляет — const int32 ParamOffset = ParameterOffset + Layout.LayoutInfo.GetFloatComponentByteOffset(CompIdx);
93     Объявляет — const int32 DataSetOffset = Layout.GetFloatComponentStart() + CompIdx;
94     Вызывает FloatOffsets.Emplace(ParamOffset, DataSetOffset)
96   Цикл — for (uint32 CompIdx = 0; CompIdx < Layout.GetNumInt32Components(); ++CompIdx)
98     Объявляет — const int32 ParamOffset = ParameterOffset + Layout.LayoutInfo.GetInt32ComponentByteOffset(CompIdx);
99     Объявляет — const int32 DataSetOffset = Layout.GetInt32ComponentStart() + CompIdx;
100     Вызывает Int32Offsets.Emplace(ParamOffset, DataSetOffset)
102   Цикл — for (uint32 CompIdx = 0; CompIdx < Layout.GetNumHalfComponents(); ++CompIdx)
104     Объявляет — constexpr bool ParameterSetsSupportHalf = false;
106     Если (ParameterSetsSupportHalf)
108       Объявляет — const int32 ParamOffset = ParameterOffset + Layout.LayoutInfo.GetHalfComponentByteOffset(CompIdx);
109       Объявляет — const int32 DataSetOffset = Layout.GetHalfComponentStart() + CompIdx;
110       Вызывает HalfOffsets.Emplace(ParamOffset, DataSetOffset, !ParameterSetsSupportHalf)
112     Иначе
117       Объявляет — const int32 ParamOffset = ParameterOffset + sizeof(float) * Layout.LayoutInfo.GetHalfComponentByteOffset(CompIdx) / sizeof(FFloat16);
118       Объявляет — const int32 DataSetOffset = Layout.GetHalfComponentStart() + CompIdx;
119       Вызывает HalfOffsets.Emplace(ParamOffset, DataSetOffset, !ParameterSetsSupportHalf)
```

<a id="sym-379232"></a>

## FNiagaraParameterStoreToDataSetBinding::DataSetToParameterStore

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 125 · function

```
void FNiagaraParameterStoreToDataSetBinding::DataSetToParameterStore(FNiagaraParameterStore & ParameterStore,FNiagaraDataSet & DataSet,int32 DataSetInstanceIndex)
```

AST · строки 125–161

```
127 Ветка препроцессора — #if NIAGARA_NAN_CHECKING
128   Вызывает DataSet.CheckForNaNs()
131 Объявляет — FNiagaraDataBuffer* CurrBuffer = DataSet.GetCurrentData();
133 Перебор — for (const FDataOffsets& DataOffsets : FloatOffsets)
135   Объявляет — float* DataSetPtr = CurrBuffer->GetInstancePtrFloat(DataOffsets.DataSetComponentOffset, DataSetInstanceIndex);
136   Вызывает ParameterStore.SetParameterByOffset(DataOffsets.ParameterOffset, *DataSetPtr)
138 Перебор — for (const FDataOffsets& DataOffsets : Int32Offsets)
140   Объявляет — int32* DataSetPtr = CurrBuffer->GetInstancePtrInt32(DataOffsets.DataSetComponentOffset, DataSetInstanceIndex);
141   Вызывает ParameterStore.SetParameterByOffset(DataOffsets.ParameterOffset, *DataSetPtr)
143 Перебор — for (const FHalfDataOffsets& DataOffsets : HalfOffsets)
145   Объявляет — FFloat16* DataSetPtr = CurrBuffer->GetInstancePtrHalf(DataOffsets.DataSetComponentOffset, DataSetInstanceIndex);
146   Если (DataOffsets.ApplyAsFloat)
148     Вызывает ParameterStore.SetParameterByOffset(DataOffsets.ParameterOffset, DataSetPtr->GetFloat())
150   Иначе
152     Вызывает ParameterStore.SetParameterByOffset(DataOffsets.ParameterOffset, *DataSetPtr)
156 Ветка препроцессора — #if NIAGARA_NAN_CHECKING
157   Вызывает ParameterStore.CheckForNaNs()
160 Вызывает ParameterStore.OnParameterChange()
```

<a id="sym-379233"></a>

## FNiagaraParameterStoreToDataSetBinding::ParameterStoreToDataSet

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 163 · function

```
void FNiagaraParameterStoreToDataSetBinding::ParameterStoreToDataSet(const FNiagaraParameterStore & ParameterStore,FNiagaraDataSet & DataSet,int32 DataSetInstanceIndex)
```

AST · строки 163–203

```
165 Объявляет — FNiagaraDataBuffer& CurrBuffer = DataSet.GetDestinationDataChecked();
166 Объявляет — const uint8* ParameterData = ParameterStore.GetParameterDataArray().GetData();
168 Ветка препроцессора — #if NIAGARA_NAN_CHECKING
169   Вызывает ParameterStore.CheckForNaNs()
172 Перебор — for (const FDataOffsets& DataOffsets : FloatOffsets)
174   Объявляет — float* ParamPtr = (float*)(ParameterData + DataOffsets.ParameterOffset);
175   Объявляет — float* DataSetPtr = CurrBuffer.GetInstancePtrFloat(DataOffsets.DataSetComponentOffset, DataSetInstanceIndex);
176   Записывает в *DataSetPtr значение *ParamPtr
178 Перебор — for (const FDataOffsets& DataOffsets : Int32Offsets)
180   Объявляет — int32* ParamPtr = (int32*)(ParameterData + DataOffsets.ParameterOffset);
181   Объявляет — int32* DataSetPtr = CurrBuffer.GetInstancePtrInt32(DataOffsets.DataSetComponentOffset, DataSetInstanceIndex);
182   Записывает в *DataSetPtr значение *ParamPtr
184 Перебор — for (const FHalfDataOffsets& DataOffsets : HalfOffsets)
186   Объявляет — FFloat16* DataSetPtr = CurrBuffer.GetInstancePtrHalf(DataOffsets.DataSetComponentOffset, DataSetInstanceIndex);
188   Если (DataOffsets.ApplyAsFloat)
190     Объявляет — float* ParamPtr = (float*)(ParameterData + DataOffsets.ParameterOffset);
191     Записывает в *DataSetPtr значение *ParamPtr
193   Иначе
195     Объявляет — FFloat16* ParamPtr = (FFloat16*)(ParameterData + DataOffsets.ParameterOffset);
196     Записывает в *DataSetPtr значение *ParamPtr
200 Ветка препроцессора — #if NIAGARA_NAN_CHECKING
201   Вызывает DataSet.CheckForNaNs()
```

<a id="sym-379234"></a>

## FNiagaraConstantBufferToDataSetBinding::CopyToDataSets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 208 · prototype

```
void FNiagaraConstantBufferToDataSetBinding::CopyToDataSets(const FNiagaraSystemCompiledData & CompiledData,const FNiagaraSystemInstance & SystemInstance,FNiagaraDataSet & SpawnDataSet,FNiagaraDataSet & UpdateDataSet,int32 DataSetInstanceIndex)
```

[Разбор связанной реализации](symbols-0376.md#sym-375432)

<a id="sym-379235"></a>

## FNiagaraConstantBufferToDataSetBinding::ApplyOffsets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 216 · prototype

```
void FNiagaraConstantBufferToDataSetBinding::ApplyOffsets(const FNiagaraParameterDataSetBindingCollection & Offsets,const uint8 * SourceData,FNiagaraDataSet & DataSet,int32 DataSetInstanceIndex)
```

[Разбор связанной реализации](symbols-0376.md#sym-375433)

<a id="sym-379236"></a>

## FNiagaraSystemSimulationTickContext::FNiagaraSystemSimulationTickContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 222 · prototype

```
FNiagaraSystemSimulationTickContext::FNiagaraSystemSimulationTickContext(class FNiagaraSystemSimulation * InOwner,TArray<FNiagaraSystemInstance * > & InInstances,FNiagaraDataSet & InDataSet,float InDeltaSeconds,int32 InSpawnNum,bool bAllowAsync)
```

[Разбор связанной реализации](symbols-0376.md#sym-375391)

<a id="sym-379237"></a>

## FNiagaraSystemSimulationTickContext::IsRunningAsync

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 224 · function

```
bool FNiagaraSystemSimulationTickContext::IsRunningAsync() const
```

AST · строки 224–224

```
224 Возвращает bRunningAsync
```

<a id="sym-379238"></a>

## FNiagaraSystemSimulation::FNiagaraSystemSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 254 · prototype

```
FNiagaraSystemSimulation::FNiagaraSystemSimulation()
```

[Разбор связанной реализации](symbols-0376.md#sym-375392)

<a id="sym-379239"></a>

## FNiagaraSystemSimulation::~FNiagaraSystemSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 255 · prototype

```
FNiagaraSystemSimulation::~FNiagaraSystemSimulation()
```

[Разбор связанной реализации](symbols-0376.md#sym-375393)

<a id="sym-379240"></a>

## FNiagaraSystemSimulation::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 256 · prototype

```
bool FNiagaraSystemSimulation::Init(UNiagaraSystem * InSystem,UWorld * InWorld,bool bInIsSolo,ETickingGroup InTickGroup,const FNiagaraParameterCollectionResolver & ParameterCollectionResolver)
```

[Разбор связанной реализации](symbols-0376.md#sym-375394)

<a id="sym-379241"></a>

## FNiagaraSystemSimulation::Destroy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 257 · prototype

```
void FNiagaraSystemSimulation::Destroy()
```

[Разбор связанной реализации](symbols-0376.md#sym-375395)

<a id="sym-379242"></a>

## FNiagaraSystemSimulation::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 259 · function

```
bool FNiagaraSystemSimulation::IsValid() const
```

AST · строки 259–259

```
259 Возвращает bCanExecute && World != nullptr && ::IsValid(System)
```

<a id="sym-379243"></a>

## FNiagaraSystemSimulation::Tick_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 262 · prototype

```
void FNiagaraSystemSimulation::Tick_GameThread(float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0376.md#sym-375406)

Комментарий исходника

```
First phase of system sim tick. Must run on GameThread.
```

<a id="sym-379244"></a>

## FNiagaraSystemSimulation::Tick_Concurrent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 264 · prototype

```
void FNiagaraSystemSimulation::Tick_Concurrent(FNiagaraSystemSimulationTickContext & Context)
```

[Разбор связанной реализации](symbols-0376.md#sym-375419)

Комментарий исходника

```
Second phase of system sim tick that can run on any thread.
```

<a id="sym-379245"></a>

## FNiagaraSystemSimulation::MultiTick_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 267 · prototype

```
bool FNiagaraSystemSimulation::MultiTick_GameThread(int32 TicksToProcess,float DeltaSecondsPerTick,float MaxSimTime,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0376.md#sym-375407)

Комментарий исходника

```
Processes multiple ticks at once on the game thread.
```

<a id="sym-379246"></a>

## FNiagaraSystemSimulation::UpdateTickGroups_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 270 · prototype

```
void FNiagaraSystemSimulation::UpdateTickGroups_GameThread()
```

[Разбор связанной реализации](symbols-0376.md#sym-375409)

Комментарий исходника

```
Update TickGroups for pending instances and execute tick group promotions.
```

<a id="sym-379247"></a>

## FNiagaraSystemSimulation::Spawn_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 272 · prototype

```
void FNiagaraSystemSimulation::Spawn_GameThread(float DeltaSeconds,bool bPostActorTick)
```

[Разбор связанной реализации](symbols-0376.md#sym-375410)

Комментарий исходника

```
Spawn any pending instances, assumes that you have update tick groups ahead of time.
```

<a id="sym-379248"></a>

## FNiagaraSystemSimulation::Spawn_Concurrent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 274 · prototype

```
void FNiagaraSystemSimulation::Spawn_Concurrent(FNiagaraSystemSimulationTickContext & Context)
```

[Разбор связанной реализации](symbols-0376.md#sym-375411)

Комментарий исходника

```
Spawn any pending instances
```

<a id="sym-379249"></a>

## FNiagaraSystemSimulation::SimCacheTick_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 277 · prototype

```
void FNiagaraSystemSimulation::SimCacheTick_GameThread(UNiagaraSimCache * SimCache,float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0376.md#sym-375412)

Комментарий исходника

```
Game thread portion of sim cache tick.  Must run on GameThread.
```

<a id="sym-379250"></a>

## FNiagaraSystemSimulation::SimCacheTick_Concurrent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 279 · prototype

```
void FNiagaraSystemSimulation::SimCacheTick_Concurrent(UNiagaraSimCache * SimCache,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375415)

Комментарий исходника

```
Concurrent portion of sim cache tick, can run on any thread.
```

<a id="sym-379251"></a>

## FNiagaraSystemSimulation::WaitForConcurrentTickComplete

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 282 · prototype

```
void FNiagaraSystemSimulation::WaitForConcurrentTickComplete(bool bEnsureComplete=false)
```

[Разбор связанной реализации](symbols-0376.md#sym-375417)

Комментарий исходника

```
Wait for system simulation concurrent tick to complete.  If bEnsureComplete is true we will trigger an ensure if it is not complete.
```

<a id="sym-379252"></a>

## FNiagaraSystemSimulation::WaitForInstancesTickComplete

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 284 · prototype

```
void FNiagaraSystemSimulation::WaitForInstancesTickComplete(bool bEnsureComplete=false)
```

[Разбор связанной реализации](symbols-0376.md#sym-375418)

Комментарий исходника

```
Wait for system instances concurrent tick to complete.  If bEnsureComplete is true we will trigger an ensure if it is not complete.
```

<a id="sym-379253"></a>

## FNiagaraSystemSimulation::RemoveInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 286 · prototype

```
void FNiagaraSystemSimulation::RemoveInstance(FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0376.md#sym-375426)

<a id="sym-379254"></a>

## FNiagaraSystemSimulation::AddInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 287 · prototype

```
void FNiagaraSystemSimulation::AddInstance(FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0376.md#sym-375427)

<a id="sym-379255"></a>

## FNiagaraSystemSimulation::PauseInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 289 · prototype

```
void FNiagaraSystemSimulation::PauseInstance(FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0376.md#sym-375428)

<a id="sym-379256"></a>

## FNiagaraSystemSimulation::UnpauseInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 290 · prototype

```
void FNiagaraSystemSimulation::UnpauseInstance(FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0376.md#sym-375429)

<a id="sym-379257"></a>

## FNiagaraSystemSimulation::GetSystem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 292 · function

```
UNiagaraSystem * FNiagaraSystemSimulation::GetSystem() const
```

AST · строки 292–292

```
292 Возвращает System
```

<a id="sym-379258"></a>

## FNiagaraSystemSimulation::TransferInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 295 · prototype

```
void FNiagaraSystemSimulation::TransferInstance(FNiagaraSystemInstance * SystemInst)
```

[Разбор связанной реализации](symbols-0376.md#sym-375397)

Комментарий исходника

```
Transfers a system instance from the current simulation into this one.
```

<a id="sym-379259"></a>

## FNiagaraSystemSimulation::DumpInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 297 · prototype

```
void FNiagaraSystemSimulation::DumpInstance(const FNiagaraSystemInstance * Inst) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375398)

<a id="sym-379260"></a>

## FNiagaraSystemSimulation::DumpTickInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 300 · prototype

```
void FNiagaraSystemSimulation::DumpTickInfo(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0376.md#sym-375399)

Комментарий исходника

```
Dump information about all instances tick
```

<a id="sym-379261"></a>

## FNiagaraSystemSimulation::GetIsSolo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 302 · function

```
bool FNiagaraSystemSimulation::GetIsSolo() const
```

AST · строки 302–302

```
302 Возвращает bIsSolo
```

<a id="sym-379262"></a>

## FNiagaraSystemSimulation::GetSpawnExecutionContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 304 · function

```
FNiagaraScriptExecutionContextBase * FNiagaraSystemSimulation::GetSpawnExecutionContext()
```

Возвращает результат SpawnExecContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–304

```
304 Возвращает SpawnExecContext.Get()
```

<a id="sym-379263"></a>

## FNiagaraSystemSimulation::GetUpdateExecutionContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 305 · function

```
FNiagaraScriptExecutionContextBase * FNiagaraSystemSimulation::GetUpdateExecutionContext()
```

Возвращает результат UpdateExecContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает UpdateExecContext.Get()
```

<a id="sym-379264"></a>

## FNiagaraSystemSimulation::AddTickGroupPromotion

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 307 · prototype

```
void FNiagaraSystemSimulation::AddTickGroupPromotion(FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0376.md#sym-375400)

<a id="sym-379265"></a>

## FNiagaraSystemSimulation::RemoveFromInstanceList

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 309 · prototype

```
void FNiagaraSystemSimulation::RemoveFromInstanceList(FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0376.md#sym-375401)

<a id="sym-379266"></a>

## FNiagaraSystemSimulation::AddToInstanceList

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 310 · prototype

```
void FNiagaraSystemSimulation::AddToInstanceList(FNiagaraSystemInstance * Instance,ENiagaraSystemInstanceState InstanceState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375402)

<a id="sym-379267"></a>

## FNiagaraSystemSimulation::SetInstanceState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 311 · prototype

```
void FNiagaraSystemSimulation::SetInstanceState(FNiagaraSystemInstance * Instance,ENiagaraSystemInstanceState NewState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375403)

<a id="sym-379268"></a>

## FNiagaraSystemSimulation::GetCrashReporterTag

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 313 · prototype

```
const FString & FNiagaraSystemSimulation::GetCrashReporterTag() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375431)

<a id="sym-379269"></a>

## FNiagaraSystemSimulation::GetTickGroup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 315 · function

```
ETickingGroup FNiagaraSystemSimulation::GetTickGroup() const
```

AST · строки 315–315

```
315 Возвращает SystemTickGroup
```

<a id="sym-379270"></a>

## FNiagaraSystemSimulation::GetDispatchInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 317 · function

```
FNiagaraGpuComputeDispatchInterface * FNiagaraSystemSimulation::GetDispatchInterface() const
```

AST · строки 317–317

```
317 Возвращает DispatchInterface
```

<a id="sym-379271"></a>

## FNiagaraSystemSimulation::GetGPUTickHandlingMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 319 · prototype

```
ENiagaraGPUTickHandlingMode FNiagaraSystemSimulation::GetGPUTickHandlingMode() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375435)

<a id="sym-379272"></a>

## FNiagaraSystemSimulation::GetWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 321 · function

```
UWorld * FNiagaraSystemSimulation::GetWorld() const
```

AST · строки 321–321

```
321 Возвращает World
```

<a id="sym-379273"></a>

## FNiagaraSystemSimulation::GetTickInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 323 · function

```
const FNiagaraTickInfo & FNiagaraSystemSimulation::GetTickInfo()
```

Границы Ctags · строки 323–323

```
323 Возвращает TickInfo
```

<a id="sym-379274"></a>

## FNiagaraSystemSimulation::DumpStalledInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 326 · prototype

```
void FNiagaraSystemSimulation::DumpStalledInfo()
```

[Разбор связанной реализации](symbols-0376.md#sym-375416)

<a id="sym-379275"></a>

## FNiagaraSystemSimulation::SetupParameters_GameThread

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 329 · prototype

```
void FNiagaraSystemSimulation::SetupParameters_GameThread(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375420)

Комментарий исходника

```
Sets constant parameter values
```

<a id="sym-379276"></a>

## FNiagaraSystemSimulation::PrepareForSystemSimulate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 332 · prototype

```
void FNiagaraSystemSimulation::PrepareForSystemSimulate(FNiagaraSystemSimulationTickContext & Context)
```

[Разбор связанной реализации](symbols-0376.md#sym-375421)

Комментарий исходника

```
Does any prep work for system simulation such as pulling instance parameters into a dataset.
```

<a id="sym-379277"></a>

## FNiagaraSystemSimulation::SpawnSystemInstances

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 334 · prototype

```
void FNiagaraSystemSimulation::SpawnSystemInstances(FNiagaraSystemSimulationTickContext & Context)
```

[Разбор связанной реализации](symbols-0376.md#sym-375423)

Комментарий исходника

```
Runs the system spawn script for new system instances.
```

<a id="sym-379278"></a>

## FNiagaraSystemSimulation::UpdateSystemInstances

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 336 · prototype

```
void FNiagaraSystemSimulation::UpdateSystemInstances(FNiagaraSystemSimulationTickContext & Context)
```

[Разбор связанной реализации](symbols-0376.md#sym-375424)

Комментарий исходника

```
Runs the system update script.
```

<a id="sym-379279"></a>

## FNiagaraSystemSimulation::TransferSystemSimResults

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 338 · prototype

```
void FNiagaraSystemSimulation::TransferSystemSimResults(FNiagaraSystemSimulationTickContext & Context)
```

[Разбор связанной реализации](symbols-0376.md#sym-375425)

Комментарий исходника

```
Transfers the results of the system simulation into the emitter instances.
```

<a id="sym-379280"></a>

## FNiagaraSystemSimulation::BuildConstantBufferTable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 340 · prototype

```
void FNiagaraSystemSimulation::BuildConstantBufferTable(const FNiagaraGlobalParameters & GlobalParameters,TUniquePtr<FNiagaraScriptExecutionContextBase> & ExecContext,FScriptExecutionConstantBufferTable & ConstantBufferTable) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375434)

Комментарий исходника

```
Builds the constant buffer table for a given script execution
```

<a id="sym-379281"></a>

## FNiagaraSystemSimulation::AddSystemToTickBatch

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 345 · prototype

```
void FNiagaraSystemSimulation::AddSystemToTickBatch(FNiagaraSystemSimulationTickContext & Context,FNiagaraSystemInstance * Instance,bool bIsLastInstance)
```

[Разбор связанной реализации](symbols-0376.md#sym-375404)

<a id="sym-379282"></a>

## FNiagaraSystemSimulation::FlushTickBatch

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 346 · prototype

```
void FNiagaraSystemSimulation::FlushTickBatch(FNiagaraSystemSimulationTickContext & Context,bool bIsLastInstance)
```

[Разбор связанной реализации](symbols-0376.md#sym-375405)

<a id="sym-379283"></a>

## FNiagaraSystemSimulation::Tick_GameThread_Internal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 348 · prototype

```
void FNiagaraSystemSimulation::Tick_GameThread_Internal(float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0376.md#sym-375408)

<a id="sym-379284"></a>

## FNiagaraSystemSimulation::GetSystemInstances

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 350 · function

```
TArray<FNiagaraSystemInstance * > & FNiagaraSystemSimulation::GetSystemInstances(ENiagaraSystemInstanceState State)
```

Границы Ctags · строки 350–350

```
350 Вызывает check(State != ENiagaraSystemInstanceState::None)
350 Возвращает SystemInstancesPerState[int32(State)]
```

<a id="sym-379285"></a>

## FNiagaraSystemSimulation::InitParameterDataSetBindings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemSimulation.h, строка 423 · prototype

```
void FNiagaraSystemSimulation::InitParameterDataSetBindings(FNiagaraSystemInstance * SystemInst)
```

[Разбор связанной реализации](symbols-0376.md#sym-375430)

<a id="sym-379286"></a>

## FNiagaraSystemStaticBuffers::FNiagaraSystemStaticBuffers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemStaticBuffers.h, строка 16 · function

```
FNiagaraSystemStaticBuffers::FNiagaraSystemStaticBuffers()
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-379287"></a>

## FNiagaraSystemStaticBuffers::~FNiagaraSystemStaticBuffers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemStaticBuffers.h, строка 17 · prototype

```
FNiagaraSystemStaticBuffers::~FNiagaraSystemStaticBuffers()
```

[Разбор связанной реализации](symbols-0376.md#sym-375436)

<a id="sym-379288"></a>

## FNiagaraSystemStaticBuffers::FNiagaraSystemStaticBuffers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemStaticBuffers.h, строка 19 · prototype

```
FNiagaraSystemStaticBuffers::FNiagaraSystemStaticBuffers(const FNiagaraSystemStaticBuffers &)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-379289"></a>

## FNiagaraSystemStaticBuffers::FNiagaraSystemStaticBuffers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemStaticBuffers.h, строка 20 · prototype

```
FNiagaraSystemStaticBuffers::FNiagaraSystemStaticBuffers(FNiagaraSystemStaticBuffers &&)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-379290"></a>

## FNiagaraSystemStaticBuffers::operator =

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemStaticBuffers.h, строка 21 · prototype

```
FNiagaraSystemStaticBuffers & FNiagaraSystemStaticBuffers::operator =(const FNiagaraSystemStaticBuffers &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-379291"></a>

## FNiagaraSystemStaticBuffers::operator =

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemStaticBuffers.h, строка 22 · prototype

```
FNiagaraSystemStaticBuffers & FNiagaraSystemStaticBuffers::operator =(FNiagaraSystemStaticBuffers &&)
```

Явное объявление · строки 22–22

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-379292"></a>

## FNiagaraSystemStaticBuffers::Finalize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemStaticBuffers.h, строка 25 · prototype

```
void FNiagaraSystemStaticBuffers::Finalize()
```

[Разбор связанной реализации](symbols-0376.md#sym-375437)

Комментарий исходника

```
Called to finalize the data (done on load by the system)
```

<a id="sym-379293"></a>

## FNiagaraSystemStaticBuffers::AddCpuData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemStaticBuffers.h, строка 28 · prototype

```
uint32 FNiagaraSystemStaticBuffers::AddCpuData(TConstArrayView<float> InFloatData)
```

[Разбор связанной реализации](symbols-0376.md#sym-375439)

Комментарий исходника

```
Adds float data for Cpu access, returns the index into the buffer in elements
```

<a id="sym-379294"></a>

## FNiagaraSystemStaticBuffers::AddGpuData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemStaticBuffers.h, строка 30 · prototype

```
uint32 FNiagaraSystemStaticBuffers::AddGpuData(TConstArrayView<float> InFloatData)
```

[Разбор связанной реализации](symbols-0376.md#sym-375440)

Комментарий исходника

```
Adds float data for Gpu access, returns the index into the buffer in elements
```

<a id="sym-379295"></a>

## FNiagaraSystemStaticBuffers::GetCpuFloatBuffer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemStaticBuffers.h, строка 33 · function

```
TConstArrayView<float> FNiagaraSystemStaticBuffers::GetCpuFloatBuffer() const
```

Возвращает результат MakeArrayView с аргументами CpuFloatBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает MakeArrayView(CpuFloatBuffer)
```

<a id="sym-379296"></a>

## FNiagaraSystemStaticBuffers::GetGpuFloatBuffer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraSystemStaticBuffers.h, строка 36 · function

```
FRHIShaderResourceView * FNiagaraSystemStaticBuffers::GetGpuFloatBuffer() const
```

AST · строки 36–36

```
36 Вызывает check(IsInRenderingThread())
36 Возвращает GpuFloatBuffer.SRV
```

<a id="sym-379297"></a>

## FScriptToolkitUIContext::FScriptToolkitUIContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 11 · prototype

```
FScriptToolkitUIContext::FScriptToolkitUIContext()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379298"></a>

## FScriptToolkitUIContext::FScriptToolkitUIContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 13 · function

```
FScriptToolkitUIContext::FScriptToolkitUIContext(const FSimpleDelegate & InRefreshParameterPanelDelegate,const FSimpleDelegate & InRefreshParameterDefinitionsPanelDelegate,const FSimpleDelegate & InRefreshSelectionDetailsViewPanelDelegate)
```

AST · строки 13–20

```
17 Инициализирует — : RefreshParameterPanelDelegate(InRefreshParameterPanelDelegate) , RefreshParameterDefinitionsPanelDelegate(InRefreshParameterDefinitionsPanelDelegate) , RefreshSelectionDetailsViewPanelDelegate(InRefreshSelectionDetailsViewPanelDelegate)
20 Пустое тело функции.
```

<a id="sym-379299"></a>

## FScriptToolkitUIContext::RefreshParameterPanel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 22 · function

```
void FScriptToolkitUIContext::RefreshParameterPanel()
```

Передаёт управление RefreshParameterPanelDelegate.Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает RefreshParameterPanelDelegate.Execute()
```

<a id="sym-379300"></a>

## FScriptToolkitUIContext::RefreshParameterDefinitionsPanel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 23 · function

```
void FScriptToolkitUIContext::RefreshParameterDefinitionsPanel()
```

Передаёт управление RefreshParameterDefinitionsPanelDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает RefreshParameterDefinitionsPanelDelegate.ExecuteIfBound()
```

<a id="sym-379301"></a>

## FScriptToolkitUIContext::RefreshSelectionDetailsViewPanel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 24 · function

```
void FScriptToolkitUIContext::RefreshSelectionDetailsViewPanel()
```

Передаёт управление RefreshSelectionDetailsViewPanelDelegate.Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает RefreshSelectionDetailsViewPanelDelegate.Execute()
```

<a id="sym-379302"></a>

## FSystemToolkitUIContext::FSystemToolkitUIContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 36 · prototype

```
FSystemToolkitUIContext::FSystemToolkitUIContext()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379303"></a>

## FSystemToolkitUIContext::FSystemToolkitUIContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 38 · function

```
FSystemToolkitUIContext::FSystemToolkitUIContext(const FSimpleDelegate & InRefreshParameterPanelDelegate,const FSimpleDelegate & InRefreshParameterDefinitionsPanelDelegate)
```

AST · строки 38–43

```
41 Инициализирует — : RefreshParameterPanelDelegate(InRefreshParameterPanelDelegate) , RefreshParameterDefinitionsPanelDelegate(InRefreshParameterDefinitionsPanelDelegate)
43 Пустое тело функции.
```

<a id="sym-379304"></a>

## FSystemToolkitUIContext::RefreshParameterPanel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 45 · function

```
void FSystemToolkitUIContext::RefreshParameterPanel()
```

Передаёт управление RefreshParameterPanelDelegate.Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает RefreshParameterPanelDelegate.Execute()
```

<a id="sym-379305"></a>

## FSystemToolkitUIContext::RefreshParameterDefinitionsPanel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 46 · function

```
void FSystemToolkitUIContext::RefreshParameterDefinitionsPanel()
```

Передаёт управление RefreshParameterDefinitionsPanelDelegate.Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–46

```
46 Вызывает RefreshParameterDefinitionsPanelDelegate.Execute()
```

<a id="sym-379306"></a>

## FParameterDefinitionsToolkitUIContext::FParameterDefinitionsToolkitUIContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 57 · prototype

```
FParameterDefinitionsToolkitUIContext::FParameterDefinitionsToolkitUIContext()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379307"></a>

## FParameterDefinitionsToolkitUIContext::FParameterDefinitionsToolkitUIContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 59 · function

```
FParameterDefinitionsToolkitUIContext::FParameterDefinitionsToolkitUIContext(const FSimpleDelegate & InRefreshParameterPanelDelegate,const FSimpleDelegate & InRefreshSelectionDetailsViewPanelDelegate)
```

AST · строки 59–64

```
62 Инициализирует — : RefreshParameterPanelDelegate(InRefreshParameterPanelDelegate) , RefreshSelectionDetailsViewPanelDelegate(InRefreshSelectionDetailsViewPanelDelegate)
64 Пустое тело функции.
```

<a id="sym-379308"></a>

## FParameterDefinitionsToolkitUIContext::RefreshParameterPanel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 66 · function

```
void FParameterDefinitionsToolkitUIContext::RefreshParameterPanel()
```

Передаёт управление RefreshParameterPanelDelegate.Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает RefreshParameterPanelDelegate.Execute()
```

<a id="sym-379309"></a>

## FParameterDefinitionsToolkitUIContext::RefreshSelectionDetailsViewPanel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraToolkitCommon.h, строка 67 · function

```
void FParameterDefinitionsToolkitUIContext::RefreshSelectionDetailsViewPanel()
```

Передаёт управление RefreshSelectionDetailsViewPanelDelegate.Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает RefreshSelectionDetailsViewPanelDelegate.Execute()
```

<a id="sym-379310"></a>

## FNiagaraTypeRegistry::GetRegisteredTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 51 · prototype

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredTypes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375475)

<a id="sym-379311"></a>

## FNiagaraTypeRegistry::GetRegisteredUserVariableTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 52 · prototype

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredUserVariableTypes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375478)

<a id="sym-379312"></a>

## FNiagaraTypeRegistry::GetRegisteredSystemVariableTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 53 · prototype

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredSystemVariableTypes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375479)

<a id="sym-379313"></a>

## FNiagaraTypeRegistry::GetRegisteredEmitterVariableTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 54 · prototype

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredEmitterVariableTypes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375480)

<a id="sym-379314"></a>

## FNiagaraTypeRegistry::GetRegisteredParticleVariableTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 55 · prototype

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredParticleVariableTypes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375481)

<a id="sym-379315"></a>

## FNiagaraTypeRegistry::GetRegisteredParameterTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 56 · prototype

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredParameterTypes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375482)

<a id="sym-379316"></a>

## FNiagaraTypeRegistry::GetRegisteredPayloadTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 57 · prototype

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredPayloadTypes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375483)

<a id="sym-379317"></a>

## FNiagaraTypeRegistry::GetUserDefinedTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 58 · prototype

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetUserDefinedTypes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375484)

<a id="sym-379318"></a>

## FNiagaraTypeRegistry::GetNumericTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 59 · prototype

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetNumericTypes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375485)

<a id="sym-379319"></a>

## FNiagaraTypeRegistry::GetIndexTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 60 · prototype

```
TArray<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetIndexTypes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375486)

<a id="sym-379320"></a>

## FNiagaraTypeRegistry::GetRegisteredTypeByName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 62 · prototype

```
TOptional<FNiagaraTypeDefinition> FNiagaraTypeRegistry::GetRegisteredTypeByName(FName TypeName)
```

[Разбор связанной реализации](symbols-0376.md#sym-375487)

<a id="sym-379321"></a>

## FNiagaraTypeRegistry::GetDefaultDataInterfaceByName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 64 · prototype

```
UNiagaraDataInterfaceBase * FNiagaraTypeRegistry::GetDefaultDataInterfaceByName(const FString & DIClassName)
```

[Разбор связанной реализации](symbols-0376.md#sym-375460)

<a id="sym-379322"></a>

## FNiagaraTypeRegistry::ClearUserDefinedRegistry

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 66 · prototype

```
void FNiagaraTypeRegistry::ClearUserDefinedRegistry()
```

[Разбор связанной реализации](symbols-0376.md#sym-375490)

<a id="sym-379323"></a>

## FNiagaraTypeRegistry::Register

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 69 · prototype

```
void FNiagaraTypeRegistry::Register(const FNiagaraTypeDefinition & NewType,bool bCanBeParameter,bool bCanBePayload,bool bIsUserDefined)
```

[Разбор связанной реализации](symbols-0376.md#sym-375491)

<a id="sym-379324"></a>

## FNiagaraTypeRegistry::ProcessRegistryQueue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 71 · prototype

```
void FNiagaraTypeRegistry::ProcessRegistryQueue()
```

[Разбор связанной реализации](symbols-0376.md#sym-375492)

<a id="sym-379325"></a>

## FNiagaraTypeRegistry::Register

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 73 · prototype

```
void FNiagaraTypeRegistry::Register(const FNiagaraTypeDefinition & NewType,ENiagaraTypeRegistryFlags Flags)
```

[Разбор связанной реализации](symbols-0376.md#sym-375493)

<a id="sym-379326"></a>

## FNiagaraTypeRegistry::IsStaticPossible

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 75 · prototype

```
bool FNiagaraTypeRegistry::IsStaticPossible(const FNiagaraTypeDefinition & InSrc)
```

[Разбор связанной реализации](symbols-0376.md#sym-375494)

<a id="sym-379327"></a>

## FNiagaraTypeRegistry::RegisterStructConverter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 77 · prototype

```
void FNiagaraTypeRegistry::RegisterStructConverter(const FNiagaraTypeDefinition & SourceType,const FNiagaraLwcStructConverter & StructConverter)
```

[Разбор связанной реализации](symbols-0376.md#sym-375497)

<a id="sym-379328"></a>

## FNiagaraTypeRegistry::GetStructConverter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 79 · prototype

```
FNiagaraLwcStructConverter FNiagaraTypeRegistry::GetStructConverter(const FNiagaraTypeDefinition & SourceType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375498)

<a id="sym-379329"></a>

## FNiagaraTypeRegistry::GetTypeForStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 81 · prototype

```
FNiagaraTypeDefinition FNiagaraTypeRegistry::GetTypeForStruct(UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0376.md#sym-375499)

<a id="sym-379330"></a>

## FNiagaraTypeRegistry::InvalidateTypesByPath

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 82 · prototype

```
void FNiagaraTypeRegistry::InvalidateTypesByPath(const FString & AssetPath)
```

[Разбор связанной реализации](symbols-0376.md#sym-375470)

<a id="sym-379331"></a>

## FNiagaraTypeRegistry::InvalidateTypesByPaths

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 83 · prototype

```
void FNiagaraTypeRegistry::InvalidateTypesByPaths(TConstArrayView<FString> AssetPaths)
```

[Разбор связанной реализации](symbols-0376.md#sym-375471)

<a id="sym-379332"></a>

## FNiagaraTypeRegistry::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 86 · prototype

```
FNiagaraTypeRegistry & FNiagaraTypeRegistry::Get()
```

[Разбор связанной реализации](symbols-0376.md#sym-375465)

Комментарий исходника

```
LazySingleton interface
```

<a id="sym-379333"></a>

## FNiagaraTypeRegistry::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 87 · prototype

```
void FNiagaraTypeRegistry::Init()
```

[Разбор связанной реализации](symbols-0376.md#sym-375466)

<a id="sym-379334"></a>

## FNiagaraTypeRegistry::TearDown

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 88 · prototype

```
void FNiagaraTypeRegistry::TearDown()
```

[Разбор связанной реализации](symbols-0376.md#sym-375467)

<a id="sym-379335"></a>

## FNiagaraTypeRegistry::AddReferencedObjects

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 91 · prototype

```
void FNiagaraTypeRegistry::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0376.md#sym-375461)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-379336"></a>

## FNiagaraTypeRegistry::GetReferencerName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 92 · prototype

```
FString FNiagaraTypeRegistry::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375462)

<a id="sym-379337"></a>

## FNiagaraTypeRegistry::ForEachRegisteredType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 95 · function

```
void FNiagaraTypeRegistry::ForEachRegisteredType(TAction Func)
```

AST · строки 95–105

```
97 Объявляет — FNiagaraTypeRegistry& Registry = Get();
99 Объявляет — auto TrivialSelect = [](const FNiagaraTypeDefinition& TypeDef) -> bool { return true; };
104 Вызывает Registry.ForAllSelectedRegisteredTypes(TrivialSelect, Func)
```

<a id="sym-379338"></a>

## FNiagaraTypeRegistry::ForEachRegisteredType::__anonc83448190102

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 100 · function

```
bool FNiagaraTypeRegistry::ForEachRegisteredType::__anonc83448190102(const FNiagaraTypeDefinition& TypeDef)
```

Лямбда AST · строки 100–102

```
99 Захват лямбды — []
101 Возвращает true
```

<a id="sym-379339"></a>

## FNiagaraTypeRegistry::FSuspendPluginUnmounting::FSuspendPluginUnmounting

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 110 · function

```
UE_NODISCARD_CTOR FNiagaraTypeRegistry::FSuspendPluginUnmounting::FSuspendPluginUnmounting()
```

Передаёт управление SuspendPluginUnmount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает SuspendPluginUnmount()
```

<a id="sym-379340"></a>

## FNiagaraTypeRegistry::FSuspendPluginUnmounting::~FSuspendPluginUnmounting

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 111 · function

```
FNiagaraTypeRegistry::FSuspendPluginUnmounting::~FSuspendPluginUnmounting()
```

Передаёт управление ResumePluginUnmount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает ResumePluginUnmount()
```

<a id="sym-379341"></a>

## FNiagaraTypeRegistry::FNiagaraTypeRegistry

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 123 · prototype

```
FNiagaraTypeRegistry::FNiagaraTypeRegistry()
```

[Разбор связанной реализации](symbols-0376.md#sym-375463)

<a id="sym-379342"></a>

## FNiagaraTypeRegistry::~FNiagaraTypeRegistry

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 124 · prototype

```
FNiagaraTypeRegistry::~FNiagaraTypeRegistry()
```

[Разбор связанной реализации](symbols-0376.md#sym-375464)

<a id="sym-379343"></a>

## FNiagaraTypeRegistry::SuspendPluginUnmount

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 126 · prototype

```
void FNiagaraTypeRegistry::SuspendPluginUnmount()
```

[Разбор связанной реализации](symbols-0376.md#sym-375468)

<a id="sym-379344"></a>

## FNiagaraTypeRegistry::ResumePluginUnmount

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 127 · prototype

```
void FNiagaraTypeRegistry::ResumePluginUnmount()
```

[Разбор связанной реализации](symbols-0376.md#sym-375469)

<a id="sym-379345"></a>

## FNiagaraTypeRegistry::RegisterTypeInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 129 · prototype

```
int32 FNiagaraTypeRegistry::RegisterTypeInternal(const FNiagaraTypeDefinition & NewType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375472)

<a id="sym-379346"></a>

## FNiagaraTypeRegistry::GetRegisteredType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 130 · prototype

```
const FNiagaraTypeDefinition & FNiagaraTypeRegistry::GetRegisteredType(int32 TypeIndex) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375474)

<a id="sym-379347"></a>

## FNiagaraTypeRegistry::GetCachedRegisteredTypeIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 164 · prototype

```
bool FNiagaraTypeRegistry::GetCachedRegisteredTypeIndex(const FNiagaraTypeDefinition & Type,uint32 & OutTypeHash,int32 & OutIndex)
```

Комментарий исходника

```
helper method to go through the various caching methods for finding the
index into RegisteredTypes for the provided TypeDefinition
```

<a id="sym-379348"></a>

## FNiagaraTypeRegistry::CacheRegisteredTypeIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 167 · prototype

```
void FNiagaraTypeRegistry::CacheRegisteredTypeIndex(const FNiagaraTypeDefinition & Type,uint32 TypeHash,int32 Index)
```

Комментарий исходника

```
populates the cache on the TypeDefinition and TLS
```

<a id="sym-379349"></a>

## FNiagaraTypeRegistry::ForAllSelectedRegisteredTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 170 · function

```
void FNiagaraTypeRegistry::ForAllSelectedRegisteredTypes(TSelectAction Select,TAction Func) const
```

AST · строки 170–195

```
172 Объявляет — TArray<FNiagaraTypeDefinition> LocalCopy;
175 Объявляет — UE::TReadScopeLock Lock(RegisteredTypesLock);
176 Вызывает LocalCopy.Reserve(RegisteredTypes.Num())
177 Вызывает Algo::TransformIf(RegisteredTypes, LocalCopy, [Select](const TUniquePtr<FNiagaraTypeDefinition>& DefPtr) -> bool { return DefPtr.IsValid() && DefPtr->IsValid() && Select(*DefPtr); }, [](const TUniquePtr<FNiagaraTypeDefinition>& DefPtr) -> FNiagaraTypeDefinition { return *DefPtr; })
188 Перебор — for (const FNiagaraTypeDefinition& Type : LocalCopy)
190   Если (!Func(Type))
192     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-379350"></a>

## FNiagaraTypeRegistry::ForAllSelectedRegisteredTypes::__anonc83448190202

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 179 · function

```
bool FNiagaraTypeRegistry::ForAllSelectedRegisteredTypes::__anonc83448190202(const TUniquePtr<FNiagaraTypeDefinition>& DefPtr)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [Select]
180 Возвращает DefPtr.IsValid() && DefPtr->IsValid() && Select(*DefPtr)
```

<a id="sym-379351"></a>

## FNiagaraTypeRegistry::ForAllSelectedRegisteredTypes::__anonc83448190302

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 183 · function

```
FNiagaraTypeDefinition FNiagaraTypeRegistry::ForAllSelectedRegisteredTypes::__anonc83448190302(const TUniquePtr<FNiagaraTypeDefinition>& DefPtr)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — []
184 Возвращает *DefPtr
```

<a id="sym-379352"></a>

## FNiagaraTypeRegistryTLSProxy::FNiagaraTypeRegistryTLSProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 204 · prototype

```
FNiagaraTypeRegistryTLSProxy::FNiagaraTypeRegistryTLSProxy()
```

[Разбор связанной реализации](symbols-0376.md#sym-375458)

<a id="sym-379353"></a>

## FNiagaraTypeRegistryTLSProxy::~FNiagaraTypeRegistryTLSProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypeRegistry.h, строка 205 · prototype

```
FNiagaraTypeRegistryTLSProxy::~FNiagaraTypeRegistryTLSProxy()
```

[Разбор связанной реализации](symbols-0376.md#sym-375459)

<a id="sym-379354"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 19 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNiagara,Log,Verbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-379355"></a>

## FNiagaraFloat::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 33 · prototype

```
FNiagaraFloat::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379356"></a>

## FNiagaraInt32::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 42 · prototype

```
FNiagaraInt32::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379357"></a>

## FNiagaraBool::SetValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 59 · function

```
void FNiagaraBool::SetValue(bool bValue)
```

AST · строки 59–59

```
59 Записывает в Value значение bValue ? True : False
```

<a id="sym-379358"></a>

## FNiagaraBool::GetValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 60 · function

```
bool FNiagaraBool::GetValue() const
```

Результат определяет оператор != для левого операнда Value и правого операнда False.

AST · строки 60–60

```
60 Возвращает Value != False
```

<a id="sym-379359"></a>

## FNiagaraBool::SetRawValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 63 · function

```
void FNiagaraBool::SetRawValue(int32 RawValue)
```

Выполняет присваивание Value из RawValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в Value значение RawValue
```

<a id="sym-379360"></a>

## FNiagaraBool::GetRawValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 66 · function

```
int32 FNiagaraBool::GetRawValue() const
```

AST · строки 66–66

```
66 Возвращает Value
```

<a id="sym-379361"></a>

## FNiagaraBool::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 68 · function

```
bool FNiagaraBool::IsValid() const
```

AST · строки 68–68

```
68 Возвращает Value == True || Value == False
```

<a id="sym-379362"></a>

## FNiagaraBool::FNiagaraBool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 70 · function

```
FNiagaraBool::FNiagaraBool()
```

AST · строки 70–70

```
70 Инициализирует — : Value(False)
70 Пустое тело функции.
```

<a id="sym-379363"></a>

## FNiagaraBool::FNiagaraBool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 71 · function

```
FNiagaraBool::FNiagaraBool(bool bInValue)
```

AST · строки 71–71

```
71 Инициализирует — : Value(bInValue ? True : False)
71 Пустое тело функции.
```

<a id="sym-379364"></a>

## FNiagaraBool::operator bool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 72 · function

```
FNiagaraBool::operator bool() const
```

Возвращает результат GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–72

```
72 Возвращает GetValue()
```

<a id="sym-379365"></a>

## FNiagaraPosition::FNiagaraPosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 84 · function

```
GENERATED_USTRUCT_BODY () FNiagaraPosition::FNiagaraPosition()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-379366"></a>

## FNiagaraPosition::FNiagaraPosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 86 · function

```
FNiagaraPosition::FNiagaraPosition(EForceInit Init)
```

AST · строки 86–86

```
86 Инициализирует — : Super(Init)
86 Пустое тело функции.
```

<a id="sym-379367"></a>

## FNiagaraPosition::FNiagaraPosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 88 · function

```
FNiagaraPosition::FNiagaraPosition(const float & X,const float & Y,const float & Z)
```

AST · строки 88–88

```
88 Инициализирует — : Super(X, Y, Z)
88 Пустое тело функции.
```

<a id="sym-379368"></a>

## FNiagaraPosition::FNiagaraPosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 90 · function

```
FNiagaraPosition::FNiagaraPosition(const FVector3f & Other)
```

AST · строки 90–90

```
90 Инициализирует — : Super(Other)
90 Пустое тело функции.
```

<a id="sym-379369"></a>

## FNiagaraPosition::FNiagaraPosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 91 · function

```
FNiagaraPosition::FNiagaraPosition(const FVector & Other)
```

AST · строки 91–91

```
91 Инициализирует — : Super(Other)
91 Пустое тело функции.
```

<a id="sym-379370"></a>

## FNiagaraHalf::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 98 · prototype

```
FNiagaraHalf::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379371"></a>

## FNiagaraHalfVector2::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 107 · prototype

```
FNiagaraHalfVector2::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379372"></a>

## FNiagaraHalfVector3::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 119 · prototype

```
FNiagaraHalfVector3::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379373"></a>

## FNiagaraHalfVector4::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 134 · prototype

```
FNiagaraHalfVector4::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379374"></a>

## FNiagaraDouble::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 165 · prototype

```
FNiagaraDouble::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379375"></a>

## FNiagaraMatrix::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 174 · prototype

```
FNiagaraMatrix::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379376"></a>

## FNiagaraEmitterID::FNiagaraEmitterID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 194 · prototype

```
FNiagaraEmitterID::FNiagaraEmitterID()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379377"></a>

## FNiagaraEmitterID::FNiagaraEmitterID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 195 · function

```
FNiagaraEmitterID::FNiagaraEmitterID(int32 InID)
```

AST · строки 195–195

```
195 Инициализирует — : ID(InID)
195 Пустое тело функции.
```

<a id="sym-379378"></a>

## FNiagaraEmitterID::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 200 · function

```
bool FNiagaraEmitterID::operator ==(const FNiagaraEmitterID OtherID) const
```

Результат определяет оператор == для левого операнда ID и правого операнда OtherID.ID.

AST · строки 200–200

```
200 Возвращает ID == OtherID.ID
```

<a id="sym-379379"></a>

## FNiagaraEmitterID::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 201 · function

```
bool FNiagaraEmitterID::operator !=(const FNiagaraEmitterID OtherID) const
```

Результат определяет оператор != для левого операнда ID и правого операнда OtherID.ID.

AST · строки 201–201

```
201 Возвращает ID != OtherID.ID
```

<a id="sym-379380"></a>

## FNiagaraAssetVersion::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 207 · prototype

```
FNiagaraAssetVersion::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379381"></a>

## FNiagaraAssetVersion::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 225 · function

```
bool FNiagaraAssetVersion::operator ==(const FNiagaraAssetVersion & Other) const
```

Результат определяет оператор == для левого операнда VersionGuid и правого операнда Other.VersionGuid.

AST · строки 225–225

```
225 Возвращает VersionGuid == Other.VersionGuid
```

<a id="sym-379382"></a>

## FNiagaraAssetVersion::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 226 · function

```
bool FNiagaraAssetVersion::operator !=(const FNiagaraAssetVersion & Other) const
```

AST · строки 226–226

```
226 Возвращает !(*this == Other)
```

<a id="sym-379383"></a>

## FNiagaraAssetVersion::operator <

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 227 · function

```
bool FNiagaraAssetVersion::operator <(const FNiagaraAssetVersion & Other) const
```

AST · строки 227–227

```
227 Возвращает MajorVersion < Other.MajorVersion || (MajorVersion == Other.MajorVersion && MinorVersion < Other.MinorVersion)
```

<a id="sym-379384"></a>

## FNiagaraAssetVersion::operator <=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 228 · function

```
bool FNiagaraAssetVersion::operator <=(const FNiagaraAssetVersion & Other) const
```

AST · строки 228–228

```
228 Возвращает *this < Other || (MajorVersion == Other.MajorVersion && MinorVersion == Other.MinorVersion)
```

<a id="sym-379385"></a>

## FNiagaraAssetVersion::CreateStableVersionGuid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 230 · prototype

```
FGuid FNiagaraAssetVersion::CreateStableVersionGuid(UObject * Object)
```

[Разбор связанной реализации](symbols-0376.md#sym-375515)

<a id="sym-379386"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 232 · function

```
uint32 GetTypeHash(const FNiagaraAssetVersion & Version)
```

AST · строки 232–235

```
234 Возвращает HashCombine(GetTypeHash(Version.MajorVersion), GetTypeHash(Version.MinorVersion))
```

<a id="sym-379387"></a>

## FNiagaraLWCConverter::FNiagaraLWCConverter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 240 · prototype

```
FNiagaraLWCConverter::FNiagaraLWCConverter(FVector InSystemWorldPos=FVector::ZeroVector)
```

[Разбор связанной реализации](symbols-0376.md#sym-375516)

<a id="sym-379388"></a>

## FNiagaraLWCConverter::ConvertWorldToSimulationVector

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 242 · prototype

```
FVector3f FNiagaraLWCConverter::ConvertWorldToSimulationVector(FVector WorldPosition) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375517)

<a id="sym-379389"></a>

## FNiagaraLWCConverter::ConvertWorldToSimulationPosition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 243 · prototype

```
FNiagaraPosition FNiagaraLWCConverter::ConvertWorldToSimulationPosition(FVector WorldPosition) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375518)

<a id="sym-379390"></a>

## FNiagaraLWCConverter::ConvertSimulationPositionToWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 245 · prototype

```
FVector FNiagaraLWCConverter::ConvertSimulationPositionToWorld(FNiagaraPosition SimulationPosition) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375519)

<a id="sym-379391"></a>

## FNiagaraLWCConverter::ConvertSimulationVectorToWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 246 · prototype

```
FVector FNiagaraLWCConverter::ConvertSimulationVectorToWorld(FVector3f SimulationPosition) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375520)

<a id="sym-379392"></a>

## FNiagaraLWCConverter::ConvertWorldToSimulationMatrix

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 248 · prototype

```
FMatrix FNiagaraLWCConverter::ConvertWorldToSimulationMatrix(const FMatrix & Matrix) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375521)

<a id="sym-379393"></a>

## FNiagaraLWCConverter::ConvertSimulationToWorldMatrix

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 249 · prototype

```
FMatrix FNiagaraLWCConverter::ConvertSimulationToWorldMatrix(const FMatrix & Matrix) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375522)

<a id="sym-379394"></a>

## FNiagaraLWCConverter::ConvertWorldToSimulationTransform

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 251 · prototype

```
FTransform3f FNiagaraLWCConverter::ConvertWorldToSimulationTransform(const FTransform & Transform) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375523)

<a id="sym-379395"></a>

## FNiagaraLWCConverter::ConvertSimulationToWorldTransform

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 252 · prototype

```
FTransform FNiagaraLWCConverter::ConvertSimulationToWorldTransform(const FTransform3f & Transform) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375524)

<a id="sym-379396"></a>

## FNiagaraStructConversionStep::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 273 · prototype

```
FNiagaraStructConversionStep::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379397"></a>

## FNiagaraStructConversionStep::FNiagaraStructConversionStep

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 290 · prototype

```
FNiagaraStructConversionStep::FNiagaraStructConversionStep()
```

[Разбор связанной реализации](symbols-0376.md#sym-375525)

<a id="sym-379398"></a>

## FNiagaraStructConversionStep::FNiagaraStructConversionStep

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 291 · prototype

```
FNiagaraStructConversionStep::FNiagaraStructConversionStep(int32 InLWCBytes,int32 InLWCOffset,int32 InSimulationBytes,int32 InSimulationOffset,ENiagaraStructConversionType InConversionType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375526)

<a id="sym-379399"></a>

## FNiagaraStructConversionStep::CopyToSim

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 293 · prototype

```
void FNiagaraStructConversionStep::CopyToSim(const uint8 * LWCData,uint8 * SimulationData,int32 Count,int32 LWCStride,int32 SimulationStride) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375527)

<a id="sym-379400"></a>

## FNiagaraStructConversionStep::CopyFromSim

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 294 · prototype

```
void FNiagaraStructConversionStep::CopyFromSim(uint8 * LWCData,const uint8 * SimulationData,int32 Count,int32 LWCStride,int32 SimulationStride) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375528)

<a id="sym-379401"></a>

## FNiagaraStructConversionStep::CopyInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 297 · function

```
void FNiagaraStructConversionStep::CopyInternal(uint8 * DestinationData,int32 DestStride,int32 DestOffset,const uint8 * SourceData,int32 SourceStride,int32 SourceOffset,int32 Count) const
```

AST · строки 297–307

```
299 Цикл — for (int32 i = 0; i < Count; ++i)
301   Объявляет — TSrcType SrcValue;
302   Вызывает FMemory::Memcpy(&SrcValue, (SourceData + i * SourceStride) + SourceOffset, sizeof(TSrcType))
304   Объявляет — TDstType DstValue = TDstType(SrcValue);
305   Вызывает FMemory::Memcpy((DestinationData + i * DestStride) + DestOffset, &DstValue, sizeof(TDstType))
```

<a id="sym-379402"></a>

## FNiagaraLwcStructConverter::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 314 · prototype

```
FNiagaraLwcStructConverter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379403"></a>

## FNiagaraLwcStructConverter::ConvertDataToSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 316 · prototype

```
void FNiagaraLwcStructConverter::ConvertDataToSimulation(uint8 * DestinationData,const uint8 * SourceData,int32 Count=1) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375529)

<a id="sym-379404"></a>

## FNiagaraLwcStructConverter::ConvertDataFromSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 317 · prototype

```
void FNiagaraLwcStructConverter::ConvertDataFromSimulation(uint8 * DestinationData,const uint8 * SourceData,int32 Count=1) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375530)

<a id="sym-379405"></a>

## FNiagaraLwcStructConverter::AddConversionStep

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 319 · prototype

```
void FNiagaraLwcStructConverter::AddConversionStep(int32 InSourceBytes,int32 InSourceOffset,int32 InSimulationBytes,int32 InSimulationOffset,ENiagaraStructConversionType ConversionType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375531)

<a id="sym-379406"></a>

## FNiagaraLwcStructConverter::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 320 · function

```
bool FNiagaraLwcStructConverter::IsValid() const
```

AST · строки 320–320

```
320 Возвращает ConversionSteps.Num() > 0 && LWCSize > 0 && SWCSize > 0
```

<a id="sym-379407"></a>

## FNiagaraSpawnInfo::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 335 · prototype

```
FNiagaraSpawnInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379408"></a>

## FNiagaraSpawnInfo::FNiagaraSpawnInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 337 · prototype

```
FNiagaraSpawnInfo::FNiagaraSpawnInfo()
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379409"></a>

## FNiagaraSpawnInfo::FNiagaraSpawnInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 338 · function

```
FNiagaraSpawnInfo::FNiagaraSpawnInfo(int32 InCount,float InStartDt,float InIntervalDt,int32 InSpawnGroup)
```

AST · строки 338–341

```
339 Инициализирует — : Count(InCount), InterpStartDt(InStartDt), IntervalDt(InIntervalDt), SpawnGroup(InSpawnGroup)
340 Пустое тело функции.
```

<a id="sym-379410"></a>

## FNiagaraID::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 364 · prototype

```
FNiagaraID::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379411"></a>

## FNiagaraID::FNiagaraID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 380 · function

```
FNiagaraID::FNiagaraID()
```

AST · строки 380–380

```
380 Инициализирует — : Index(INDEX_NONE), AcquireTag(INDEX_NONE)
380 Пустое тело функции.
```

<a id="sym-379412"></a>

## FNiagaraID::FNiagaraID

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 381 · function

```
FNiagaraID::FNiagaraID(int32 InIndex,int32 InAcquireTag)
```

AST · строки 381–381

```
381 Инициализирует — : Index(InIndex), AcquireTag(InAcquireTag)
381 Пустое тело функции.
```

<a id="sym-379413"></a>

## FNiagaraID::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 383 · function

```
bool FNiagaraID::operator ==(const FNiagaraID & Other) const
```

AST · строки 383–383

```
383 Возвращает Index == Other.Index && AcquireTag == Other.AcquireTag
```

<a id="sym-379414"></a>

## FNiagaraID::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 384 · function

```
bool FNiagaraID::operator !=(const FNiagaraID & Other) const
```

AST · строки 384–384

```
384 Возвращает !(*this == Other)
```

<a id="sym-379415"></a>

## FNiagaraID::operator <

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 385 · function

```
bool FNiagaraID::operator <(const FNiagaraID & Other) const
```

AST · строки 385–385

```
385 Возвращает Index < Other.Index || (Index == Other.Index && AcquireTag < Other.AcquireTag)
```

<a id="sym-379416"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 387 · function

```
uint32 GetTypeHash(const FNiagaraID & ID)
```

AST · строки 387–390

```
389 Возвращает HashCombine(GetTypeHash(ID.Index), GetTypeHash(ID.AcquireTag))
```

<a id="sym-379417"></a>

## FNiagaraRandInfo::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 396 · prototype

```
FNiagaraRandInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379418"></a>

## FNiagaraTypeHelper::ToString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 426 · prototype

```
FString FNiagaraTypeHelper::ToString(const uint8 * ValueData,const UObject * StructOrEnum)
```

[Разбор связанной реализации](symbols-0376.md#sym-375532)

<a id="sym-379419"></a>

## FNiagaraTypeHelper::IsLWCStructure

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 427 · prototype

```
bool FNiagaraTypeHelper::IsLWCStructure(const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-0376.md#sym-375534)

<a id="sym-379420"></a>

## FNiagaraTypeHelper::IsConvertedSWCStructure

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 428 · prototype

```
bool FNiagaraTypeHelper::IsConvertedSWCStructure(const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-0376.md#sym-375535)

<a id="sym-379421"></a>

## FNiagaraTypeHelper::IsLWCType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 429 · prototype

```
bool FNiagaraTypeHelper::IsLWCType(const FNiagaraTypeDefinition & InType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375536)

<a id="sym-379422"></a>

## FNiagaraTypeHelper::FindNiagaraFriendlyTopLevelStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 430 · prototype

```
UScriptStruct * FNiagaraTypeHelper::FindNiagaraFriendlyTopLevelStruct(UScriptStruct * InStruct,ENiagaraStructConversion StructConversion)
```

[Разбор связанной реализации](symbols-0376.md#sym-375543)

<a id="sym-379423"></a>

## FNiagaraTypeHelper::IsNiagaraFriendlyTopLevelStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 431 · prototype

```
bool FNiagaraTypeHelper::IsNiagaraFriendlyTopLevelStruct(UScriptStruct * InStruct,ENiagaraStructConversion StructConversion)
```

[Разбор связанной реализации](symbols-0376.md#sym-375544)

<a id="sym-379424"></a>

## FNiagaraTypeHelper::GetSWCStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 432 · prototype

```
UScriptStruct * FNiagaraTypeHelper::GetSWCStruct(UScriptStruct * LWCStruct)
```

[Разбор связанной реализации](symbols-0376.md#sym-375538)

<a id="sym-379425"></a>

## FNiagaraTypeHelper::GetLWCStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 433 · prototype

```
UScriptStruct * FNiagaraTypeHelper::GetLWCStruct(UScriptStruct * LWCStruct)
```

[Разбор связанной реализации](symbols-0376.md#sym-375539)

<a id="sym-379426"></a>

## FNiagaraTypeHelper::GetSWCType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 434 · prototype

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSWCType(const FNiagaraTypeDefinition & InType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375540)

<a id="sym-379427"></a>

## FNiagaraTypeHelper::TickTypeRemap

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 435 · prototype

```
void FNiagaraTypeHelper::TickTypeRemap()
```

[Разбор связанной реализации](symbols-0376.md#sym-375537)

<a id="sym-379428"></a>

## FNiagaraTypeHelper::GetLWCType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 442 · prototype

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetLWCType(const FNiagaraTypeDefinition & InType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375541)

Комментарий исходника

```
Attempt to get the actual LWC type for a given type that would be used in the rest of the engine etc.
Used for cases where we actually need to store types in LWC format.
These cannot be properly serialized currently so must be constructed at runtime from their Niagara Simulation types.
```

<a id="sym-379429"></a>

## FNiagaraTypeHelper::GetVector2DDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 444 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeHelper::GetVector2DDef()
```

Границы Ctags · строки 444–444

```
444 Возвращает Vector2DDef
```

<a id="sym-379430"></a>

## FNiagaraTypeHelper::GetVectorDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 445 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeHelper::GetVectorDef()
```

Границы Ctags · строки 445–445

```
445 Возвращает VectorDef
```

<a id="sym-379431"></a>

## FNiagaraTypeHelper::GetVector4Def

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 446 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeHelper::GetVector4Def()
```

Границы Ctags · строки 446–446

```
446 Возвращает Vector4Def
```

<a id="sym-379432"></a>

## FNiagaraTypeHelper::GetQuatDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 447 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeHelper::GetQuatDef()
```

Границы Ctags · строки 447–447

```
447 Возвращает QuatDef
```

<a id="sym-379433"></a>

## FNiagaraTypeHelper::GetDoubleDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 448 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeHelper::GetDoubleDef()
```

Границы Ctags · строки 448–448

```
448 Возвращает DoubleDef
```

<a id="sym-379434"></a>

## FNiagaraTypeHelper::InitLWCTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 450 · prototype

```
void FNiagaraTypeHelper::InitLWCTypes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375542)

<a id="sym-379435"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 455 · prototype

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0380.md#sym-379651) · [вариант 2](symbols-0380.md#sym-379653) · [вариант 3](symbols-0380.md#sym-379655) · [вариант 4](symbols-0380.md#sym-379656) · [вариант 5](symbols-0380.md#sym-379657) · [вариант 6](symbols-0380.md#sym-379658) · [вариант 7](symbols-0380.md#sym-379659) · [вариант 8](symbols-0380.md#sym-379660) · [вариант 9](symbols-0380.md#sym-379661) · [вариант 10](symbols-0380.md#sym-379662) · [вариант 11](symbols-0380.md#sym-379663) · [вариант 12](symbols-0380.md#sym-379664) · [вариант 13](symbols-0380.md#sym-379665) · [вариант 14](symbols-0380.md#sym-379666)

<a id="sym-379436"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 457 · prototype

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0380.md#sym-379652) · [вариант 2](symbols-0380.md#sym-379654) · [вариант 3](symbols-0380.md#sym-379667) · [вариант 4](symbols-0380.md#sym-379668) · [вариант 5](symbols-0380.md#sym-379669) · [вариант 6](symbols-0380.md#sym-379670) · [вариант 7](symbols-0380.md#sym-379671) · [вариант 8](symbols-0380.md#sym-379672) · [вариант 9](symbols-0380.md#sym-379673) · [вариант 10](symbols-0380.md#sym-379674) · [вариант 11](symbols-0380.md#sym-379675) · [вариант 12](symbols-0380.md#sym-379676) · [вариант 13](symbols-0380.md#sym-379677) · [вариант 14](symbols-0380.md#sym-379678)

<a id="sym-379437"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 461 · prototype

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0380.md#sym-379651) · [вариант 2](symbols-0380.md#sym-379653) · [вариант 3](symbols-0380.md#sym-379655) · [вариант 4](symbols-0380.md#sym-379656) · [вариант 5](symbols-0380.md#sym-379657) · [вариант 6](symbols-0380.md#sym-379658) · [вариант 7](symbols-0380.md#sym-379659) · [вариант 8](symbols-0380.md#sym-379660) · [вариант 9](symbols-0380.md#sym-379661) · [вариант 10](symbols-0380.md#sym-379662) · [вариант 11](symbols-0380.md#sym-379663) · [вариант 12](symbols-0380.md#sym-379664) · [вариант 13](symbols-0380.md#sym-379665) · [вариант 14](symbols-0380.md#sym-379666)

Комментарий исходника

```
Special case for any enum types to access the correct TypeDefs.
```

<a id="sym-379438"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 463 · prototype

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0380.md#sym-379652) · [вариант 2](symbols-0380.md#sym-379654) · [вариант 3](symbols-0380.md#sym-379667) · [вариант 4](symbols-0380.md#sym-379668) · [вариант 5](symbols-0380.md#sym-379669) · [вариант 6](symbols-0380.md#sym-379670) · [вариант 7](symbols-0380.md#sym-379671) · [вариант 8](symbols-0380.md#sym-379672) · [вариант 9](symbols-0380.md#sym-379673) · [вариант 10](symbols-0380.md#sym-379674) · [вариант 11](symbols-0380.md#sym-379675) · [вариант 12](symbols-0380.md#sym-379676) · [вариант 13](symbols-0380.md#sym-379677) · [вариант 14](symbols-0380.md#sym-379678)

<a id="sym-379439"></a>

## FNiagaraTypeHelper::FRemapEntry::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 469 · function

```
UScriptStruct * FNiagaraTypeHelper::FRemapEntry::Get(UScriptStruct * InStruct) const
```

AST · строки 469–476

```
471 Ветка препроцессора — #if WITH_EDITORONLY_DATA
472   Возвращает SerialNumber == InStruct->FieldPathSerialNumber ? Struct.Get() : nullptr
473   Ветка препроцессора — #else
474     Возвращает Struct.Get()
```

<a id="sym-379440"></a>

## FNiagaraTypeLayoutInfo::GetNumFloatComponents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 518 · function

```
uint32 FNiagaraTypeLayoutInfo::GetNumFloatComponents() const
```

AST · строки 518–518

```
518 Возвращает NumFloatComponents
```

<a id="sym-379441"></a>

## FNiagaraTypeLayoutInfo::GetNumInt32Components

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 519 · function

```
uint32 FNiagaraTypeLayoutInfo::GetNumInt32Components() const
```

AST · строки 519–519

```
519 Возвращает NumInt32Components
```

<a id="sym-379442"></a>

## FNiagaraTypeLayoutInfo::GetNumHalfComponents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 520 · function

```
uint32 FNiagaraTypeLayoutInfo::GetNumHalfComponents() const
```

AST · строки 520–520

```
520 Возвращает NumHalfComponents
```

<a id="sym-379443"></a>

## FNiagaraTypeLayoutInfo::GetTotalComponents

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 521 · function

```
uint32 FNiagaraTypeLayoutInfo::GetTotalComponents() const
```

AST · строки 521–521

```
521 Возвращает GetNumFloatComponents() + GetNumInt32Components() + GetNumHalfComponents()
```

<a id="sym-379444"></a>

## FNiagaraTypeLayoutInfo::GetFloatComponentByteOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 523 · function

```
uint32 FNiagaraTypeLayoutInfo::GetFloatComponentByteOffset(int32 Component) const
```

AST · строки 523–523

```
523 Возвращает ComponentsOffsets[GetFloatArrayByteOffset() + Component]
```

<a id="sym-379445"></a>

## FNiagaraTypeLayoutInfo::GetFloatComponentRegisterOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 524 · function

```
uint32 FNiagaraTypeLayoutInfo::GetFloatComponentRegisterOffset(int32 Component) const
```

AST · строки 524–524

```
524 Возвращает ComponentsOffsets[GetFloatArrayRegisterOffset() + Component]
```

<a id="sym-379446"></a>

## FNiagaraTypeLayoutInfo::GetInt32ComponentByteOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 526 · function

```
uint32 FNiagaraTypeLayoutInfo::GetInt32ComponentByteOffset(int32 Component) const
```

AST · строки 526–526

```
526 Возвращает ComponentsOffsets[GetInt32ArrayByteOffset() + Component]
```

<a id="sym-379447"></a>

## FNiagaraTypeLayoutInfo::GetInt32ComponentRegisterOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 527 · function

```
uint32 FNiagaraTypeLayoutInfo::GetInt32ComponentRegisterOffset(int32 Component) const
```

AST · строки 527–527

```
527 Возвращает ComponentsOffsets[GetInt32ArrayRegisterOffset() + Component]
```

<a id="sym-379448"></a>

## FNiagaraTypeLayoutInfo::GetHalfComponentByteOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 529 · function

```
uint32 FNiagaraTypeLayoutInfo::GetHalfComponentByteOffset(int32 Component) const
```

AST · строки 529–529

```
529 Возвращает ComponentsOffsets[GetHalfArrayByteOffset() + Component]
```

<a id="sym-379449"></a>

## FNiagaraTypeLayoutInfo::GetHalfComponentRegisterOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 530 · function

```
uint32 FNiagaraTypeLayoutInfo::GetHalfComponentRegisterOffset(int32 Component) const
```

AST · строки 530–530

```
530 Возвращает ComponentsOffsets[GetHalfArrayRegisterOffset() + Component]
```

<a id="sym-379450"></a>

## FNiagaraTypeLayoutInfo::GenerateLayoutInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 532 · prototype

```
void FNiagaraTypeLayoutInfo::GenerateLayoutInfo(const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-0376.md#sym-375545)

<a id="sym-379451"></a>

## FNiagaraTypeLayoutInfo::GetFloatArrayByteOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 535 · function

```
int32 FNiagaraTypeLayoutInfo::GetFloatArrayByteOffset() const
```

AST · строки 535–535

```
535 Возвращает 0
```

<a id="sym-379452"></a>

## FNiagaraTypeLayoutInfo::GetFloatArrayRegisterOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 536 · function

```
int32 FNiagaraTypeLayoutInfo::GetFloatArrayRegisterOffset() const
```

AST · строки 536–536

```
536 Возвращает NumFloatComponents
```

<a id="sym-379453"></a>

## FNiagaraTypeLayoutInfo::GetInt32ArrayByteOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 538 · function

```
int32 FNiagaraTypeLayoutInfo::GetInt32ArrayByteOffset() const
```

AST · строки 538–538

```
538 Возвращает NumFloatComponents * 2
```

<a id="sym-379454"></a>

## FNiagaraTypeLayoutInfo::GetInt32ArrayRegisterOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 539 · function

```
int32 FNiagaraTypeLayoutInfo::GetInt32ArrayRegisterOffset() const
```

AST · строки 539–539

```
539 Возвращает (NumFloatComponents * 2) + NumInt32Components
```

<a id="sym-379455"></a>

## FNiagaraTypeLayoutInfo::GetHalfArrayByteOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 541 · function

```
int32 FNiagaraTypeLayoutInfo::GetHalfArrayByteOffset() const
```

AST · строки 541–541

```
541 Возвращает (NumFloatComponents * 2) + (NumInt32Components * 2)
```

<a id="sym-379456"></a>

## FNiagaraTypeLayoutInfo::GetHalfArrayRegisterOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 542 · function

```
int32 FNiagaraTypeLayoutInfo::GetHalfArrayRegisterOffset() const
```

AST · строки 542–542

```
542 Возвращает (NumFloatComponents * 2) + (NumInt32Components * 2) + NumHalfComponents
```

<a id="sym-379457"></a>

## FNiagaraTypeLayoutInfo::GenerateLayoutInfoInternal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 544 · prototype

```
void FNiagaraTypeLayoutInfo::GenerateLayoutInfoInternal(const UScriptStruct * Struct,int32 & FloatCount,int32 & Int32Count,int32 & HalfCount,bool bCountComponentsOnly,int32 BaseOffset=0)
```

[Разбор связанной реализации](symbols-0376.md#sym-375546)

<a id="sym-379458"></a>

## FNiagaraTypeDefinition::FNiagaraTypeDefinition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 692 · function

```
FNiagaraTypeDefinition::FNiagaraTypeDefinition(UObject * Object)
```

AST · строки 692–716

```
693 Инициализирует — : ClassStructOrEnum(Object) #if WITH_EDITORONLY_DATA , Struct_DEPRECATED(nullptr), Enum_DEPRECATED(nullptr)
698 Если (UClass* Class = Cast<UClass>(Object))
700   Записывает в *this значение FNiagaraTypeDefinition(Class)
702 Иначе
702   Если (UScriptStruct* Struct = Cast<UScriptStruct>(Object))
704     Записывает в *this значение FNiagaraTypeDefinition(Struct, EAllowUnfriendlyStruct::Deny)
706   Иначе
706     Если (UEnum* Enum = Cast<UEnum>(Object))
708       Записывает в *this значение FNiagaraTypeDefinition(Enum)
710     Иначе
712       Вызывает check(0)
715 Вызывает GeneratePathNameHash()
```

<a id="sym-379459"></a>

## FNiagaraTypeDefinition::FNiagaraTypeDefinition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 718 · function

```
FNiagaraTypeDefinition::FNiagaraTypeDefinition(UClass * ClassDef)
```

AST · строки 718–727

```
719 Инициализирует — : ClassStructOrEnum(ClassDef), UnderlyingType(UT_Class) #if WITH_EDITORONLY_DATA , Struct_DEPRECATED(nullptr), Enum_DEPRECATED(nullptr)
724 Вызывает checkSlow(ClassStructOrEnum != nullptr)
726 Вызывает GeneratePathNameHash()
```

<a id="sym-379460"></a>

## FNiagaraTypeDefinition::FNiagaraTypeDefinition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 729 · function

```
FNiagaraTypeDefinition::FNiagaraTypeDefinition(UEnum * EnumDef)
```

AST · строки 729–738

```
730 Инициализирует — : ClassStructOrEnum(EnumDef), UnderlyingType(UT_Enum) #if WITH_EDITORONLY_DATA , Struct_DEPRECATED(nullptr), Enum_DEPRECATED(nullptr)
735 Вызывает checkSlow(ClassStructOrEnum != nullptr)
737 Вызывает GeneratePathNameHash()
```

<a id="sym-379461"></a>

## FNiagaraTypeDefinition::FNiagaraTypeDefinition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 741 · function

```
FNiagaraTypeDefinition::FNiagaraTypeDefinition(UScriptStruct * StructDef,EAllowUnfriendlyStruct AllowUnfriendlyStruct)
```

AST · строки 741–751

```
742 Инициализирует — : ClassStructOrEnum(StructDef), UnderlyingType(UT_Struct) #if WITH_EDITORONLY_DATA , Struct_DEPRECATED(nullptr), Enum_DEPRECATED(nullptr)
747 Вызывает checkSlow(ClassStructOrEnum != nullptr)
748 Вызывает ensureAlwaysMsgf(AllowUnfriendlyStruct == EAllowUnfriendlyStruct::Allow || FNiagaraTypeHelper::IsNiagaraFriendlyTopLevelStruct(StructDef, ENiagaraStructConversion::UserFacing), TEXT("Struct(%s) is not supported."), *StructDef->GetName())
750 Вызывает GeneratePathNameHash()
```

<a id="sym-379462"></a>

## FNiagaraTypeDefinition::FNiagaraTypeDefinition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 753 · function

```
FNiagaraTypeDefinition::FNiagaraTypeDefinition(UScriptStruct * StructDef)
```

AST · строки 753–753

```
753 Инициализирует — : FNiagaraTypeDefinition(StructDef, EAllowUnfriendlyStruct::Deny)
753 Пустое тело функции.
```

<a id="sym-379463"></a>

## FNiagaraTypeDefinition::FNiagaraTypeDefinition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 755 · function

```
FNiagaraTypeDefinition::FNiagaraTypeDefinition(FProperty * Property,EAllowUnfriendlyStruct AllowUnfriendlyStruct)
```

AST с фрагментами · строки 755–766

```
757 Если (Property->IsA(FFloatProperty::StaticClass()))
757   Записывает в *this значение FNiagaraTypeDefinition::GetFloatDef()
758 Иначе
758   Если (Property->IsA(FUInt16Property::StaticClass()))
758     Записывает в *this значение FNiagaraTypeDefinition::GetHalfDef()
759   Иначе
759     Если (Property->IsA(FIntProperty::StaticClass()))
759       Записывает в *this значение FNiagaraTypeDefinition::GetIntDef()
760     Иначе
760       Если (Property->IsA(FBoolProperty::StaticClass()))
760         Записывает в *this значение FNiagaraTypeDefinition::GetBoolDef()
761       Иначе
761         Если (FStructProperty* StructProp = CastField<FStructProperty>(Property))
761           Записывает в *this значение FNiagaraTypeDefinition(StructProp->Struct, AllowUnfriendlyStruct)
762         Иначе
764           Вызывает checkf(0, TEXT("Invalid Type"))
```

<a id="sym-379464"></a>

## FNiagaraTypeDefinition::FNiagaraTypeDefinition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 769 · function

```
FNiagaraTypeDefinition::FNiagaraTypeDefinition()
```

AST · строки 769–774

```
770 Инициализирует — : ClassStructOrEnum(nullptr), UnderlyingType(UT_None) #if WITH_EDITORONLY_DATA , Struct_DEPRECATED(nullptr), Enum_DEPRECATED(nullptr)
774 Пустое тело функции.
```

<a id="sym-379465"></a>

## FNiagaraTypeDefinition::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 776 · function

```
bool FNiagaraTypeDefinition::operator !=(const FNiagaraTypeDefinition & Other) const
```

AST · строки 776–779

```
778 Возвращает !(*this == Other)
```

<a id="sym-379466"></a>

## FNiagaraTypeDefinition::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 781 · function

```
bool FNiagaraTypeDefinition::operator ==(const FNiagaraTypeDefinition & Other) const
```

AST · строки 781–784

```
783 Возвращает ClassStructOrEnum == Other.ClassStructOrEnum && UnderlyingType == Other.UnderlyingType && Flags == Other.Flags
```

<a id="sym-379467"></a>

## FNiagaraTypeDefinition::IsSameBaseDefinition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 786 · function

```
bool FNiagaraTypeDefinition::IsSameBaseDefinition(const FNiagaraTypeDefinition & Other) const
```

AST · строки 786–789

```
788 Возвращает ClassStructOrEnum == Other.ClassStructOrEnum && UnderlyingType == Other.UnderlyingType
```

<a id="sym-379468"></a>

## FNiagaraTypeDefinition::GetNameText

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 791 · function

```
FText FNiagaraTypeDefinition::GetNameText() const
```

AST с фрагментами · строки 791–848

```
793 Если (IsValid() == false)
795   Возвращает NSLOCTEXT("NiagaraTypeDefinition", "InvalidNameText", "Invalid (null type)")
798 Объявляет — FText NameText;
799 Ветка препроцессора — #if WITH_EDITOR
800   Если ( UnderlyingType != UT_Enum )
803     Если (*this == GetVec2Def())
805       Записывает в NameText значение FText::FromString("Vector 2D")
807     Иначе
807       Если (*this == GetVec3Def())
809         Записывает в NameText значение FText::FromString("Vector")
811       Иначе
811         Если (*this == GetVec4Def())
813           Записывает в NameText значение FText::FromString("Vector 4")
815         Иначе
815           Если (*this == GetQuatDef())
817             Записывает в NameText значение FText::FromString("Quat")
819           Иначе
819             Если (*this == FNiagaraTypeHelper::GetDoubleDef())
821               Записывает в NameText значение FText::FromString("float")
823             Иначе
825               Записывает в NameText значение GetStruct()->GetDisplayNameText()
828   Фрагмент с неоднозначным синтаксисом — else
831 Записывает в NameText значение FText::FromString(ClassStructOrEnum->GetName())
834 Если (Flags != 0)
836   Если (IsStatic())
838     Записывает в NameText значение FText::Format(NSLOCTEXT("NiagaraTypeDefinition", "FlagFormatNameText", "Static {0}"), NameText)
840   Иначе
842     Записывает в NameText значение FText::Format(NSLOCTEXT("NiagaraTypeDefinition", "UnknownNameText", "Unknown Flag Type {0}"), NameText)
846 Возвращает NameText
```

<a id="sym-379469"></a>

## FNiagaraTypeDefinition::GetFName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 850 · function

```
FName FNiagaraTypeDefinition::GetFName() const
```

AST · строки 850–857

```
852 Если ( IsValid() == false )
854   Возвращает FName()
856 Возвращает ClassStructOrEnum.GetFName()
```

<a id="sym-379470"></a>

## FNiagaraTypeDefinition::GetName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 859 · function

```
FString FNiagaraTypeDefinition::GetName() const
```

AST · строки 859–866

```
861 Если (IsValid() == false)
863   Возвращает TEXT("Invalid")
865 Возвращает ClassStructOrEnum.GetName()
```

<a id="sym-379471"></a>

## FNiagaraTypeDefinition::GetStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 868 · function

```
UStruct * FNiagaraTypeDefinition::GetStruct() const
```

AST · строки 868–871

```
870 Возвращает UnderlyingType == UT_Enum ? IntStruct : Cast<UStruct>(ClassStructOrEnum)
```

<a id="sym-379472"></a>

## FNiagaraTypeDefinition::GetScriptStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 873 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetScriptStruct() const
```

AST · строки 873–876

```
875 Возвращает Cast<UScriptStruct>(GetStruct())
```

<a id="sym-379473"></a>

## FNiagaraTypeDefinition::GetClass

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 879 · function

```
UClass * FNiagaraTypeDefinition::GetClass() const
```

AST · строки 879–882

```
881 Возвращает UnderlyingType == UT_Class ? CastChecked<UClass>(ClassStructOrEnum) : nullptr
```

<a id="sym-379474"></a>

## FNiagaraTypeDefinition::GetEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 884 · function

```
UEnum * FNiagaraTypeDefinition::GetEnum() const
```

AST · строки 884–887

```
886 Возвращает UnderlyingType == UT_Enum ? CastChecked<UEnum>(ClassStructOrEnum) : nullptr
```

<a id="sym-379475"></a>

## FNiagaraTypeDefinition::IsDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 889 · prototype

```
bool FNiagaraTypeDefinition::IsDataInterface() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373621)

<a id="sym-379476"></a>

## FNiagaraTypeDefinition::IsUObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 891 · function

```
bool FNiagaraTypeDefinition::IsUObject() const
```

AST · строки 891–895

```
893 Объявляет — const UStruct* ClassStruct = GetStruct();
894 Возвращает ClassStruct ? ClassStruct->IsChildOf<UObject>() : false
```

<a id="sym-379477"></a>

## FNiagaraTypeDefinition::IsEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 897 · function

```
bool FNiagaraTypeDefinition::IsEnum() const
```

Результат определяет оператор == для левого операнда UnderlyingType и правого операнда UT_Enum.

AST · строки 897–897

```
897 Возвращает UnderlyingType == UT_Enum
```

<a id="sym-379478"></a>

## FNiagaraTypeDefinition::IsStatic

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 899 · function

```
bool FNiagaraTypeDefinition::IsStatic() const
```

AST · строки 899–899

```
899 Возвращает (GetFlags() & TF_Static) != 0
```

<a id="sym-379479"></a>

## FNiagaraTypeDefinition::SetFlags

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 901 · function

```
void FNiagaraTypeDefinition::SetFlags(FTypeFlags InFlags)
```

Выполняет присваивание Flags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 901–904

```
903 Записывает в Flags значение InFlags
```

<a id="sym-379480"></a>

## FNiagaraTypeDefinition::GetFlags

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 906 · function

```
uint32 FNiagaraTypeDefinition::GetFlags() const
```

AST · строки 906–906

```
906 Возвращает Flags
```

<a id="sym-379481"></a>

## FNiagaraTypeDefinition::IsIndexWildcard

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 909 · function

```
bool FNiagaraTypeDefinition::IsIndexWildcard() const
```

AST · строки 909–909

```
909 Возвращает ClassStructOrEnum == FNiagaraTypeDefinition::GetWildcardStruct()
```

<a id="sym-379482"></a>

## FNiagaraTypeDefinition::ToStaticDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 911 · prototype

```
FNiagaraTypeDefinition FNiagaraTypeDefinition::ToStaticDef() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373625)

<a id="sym-379483"></a>

## FNiagaraTypeDefinition::RemoveStaticDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 912 · prototype

```
FNiagaraTypeDefinition FNiagaraTypeDefinition::RemoveStaticDef() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373626)

<a id="sym-379484"></a>

## FNiagaraTypeDefinition::GetSize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 914 · function

```
int32 FNiagaraTypeDefinition::GetSize() const
```

AST · строки 914–931

```
916 Если (Size == INDEX_NONE)
918   Вызывает checkfSlow(IsValid(), TEXT("Type definition is not valid."))
919   Если (ClassStructOrEnum == nullptr || GetClass())
921     Записывает в Size значение 0
923   Иначе
925     Объявляет — const int32 StructSize = CastChecked<UScriptStruct>(GetStruct())->GetStructureSize();
926     Вызывает ensure(StructSize <= TNumericLimits<int16>::Max())
927     Записывает в Size значение int16(StructSize)
930 Возвращает Size
```

<a id="sym-379485"></a>

## FNiagaraTypeDefinition::GetAlignment

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 933 · function

```
int32 FNiagaraTypeDefinition::GetAlignment() const
```

AST · строки 933–950

```
935 Если (Alignment == INDEX_NONE)
937   Вызывает checkfSlow(IsValid(), TEXT("Type definition is not valid."))
938   Если (ClassStructOrEnum == nullptr || GetClass())
940     Записывает в Alignment значение 0
942   Иначе
944     Объявляет — const int32 StructAlignment = CastChecked<UScriptStruct>(GetStruct())->GetMinAlignment();
945     Вызывает ensure(StructAlignment <= TNumericLimits<int16>::Max())
946     Записывает в Alignment значение int16(StructAlignment)
949 Возвращает Alignment
```

<a id="sym-379486"></a>

## FNiagaraTypeDefinition::IsFloatPrimitive

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 952 · function

```
bool FNiagaraTypeDefinition::IsFloatPrimitive() const
```

AST · строки 952–958

```
954 Возвращает ClassStructOrEnum == GetFloatStruct() || ClassStructOrEnum == GetVec2Struct() || ClassStructOrEnum == GetVec3Struct() || ClassStructOrEnum == GetVec4Struct() || ClassStructOrEnum == GetMatrix4Struct() || ClassStructOrEnum == GetColorStruct() || ClassStructOrEnum == GetQuatStruct() || ClassStructOrEnum == GetPositionStruct()
```

<a id="sym-379487"></a>

## FNiagaraTypeDefinition::IsIndexType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 960 · function

```
bool FNiagaraTypeDefinition::IsIndexType() const
```

AST · строки 960–963

```
962 Возвращает ClassStructOrEnum == GetIntStruct() || ClassStructOrEnum == GetBoolStruct() || IsEnum()
```

<a id="sym-379488"></a>

## FNiagaraTypeDefinition::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 964 · function

```
bool FNiagaraTypeDefinition::IsValid() const
```

Результат определяет оператор != для левого операнда ClassStructOrEnum и правого операнда nullptr.

AST · строки 964–967

```
966 Возвращает ClassStructOrEnum != nullptr
```

<a id="sym-379489"></a>

## FNiagaraTypeDefinition::Invalidate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 968 · function

```
void FNiagaraTypeDefinition::Invalidate()
```

AST · строки 968–972

```
970 Записывает в ClassStructOrEnum значение nullptr
971 Записывает в UnderlyingTypePathNameHash значение 0
```

<a id="sym-379490"></a>

## FNiagaraTypeDefinition::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 974 · prototype

```
bool FNiagaraTypeDefinition::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373624)

<a id="sym-379491"></a>

## FNiagaraTypeDefinition::IsInternalType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 977 · prototype

```
bool FNiagaraTypeDefinition::IsInternalType() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373627)

<a id="sym-379492"></a>

## FNiagaraTypeDefinition::Serialize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 992 · prototype

```
bool FNiagaraTypeDefinition::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0374.md#sym-373638)

<a id="sym-379493"></a>

## FNiagaraTypeDefinition::ImportTextItem

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 993 · prototype

```
bool FNiagaraTypeDefinition::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-0374.md#sym-373637)

<a id="sym-379494"></a>

## FNiagaraTypeDefinition::InvalidateCachedIndex

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1012 · prototype

```
void FNiagaraTypeDefinition::InvalidateCachedIndex(bool bInvalidate=true)
```

[Разбор связанной реализации](symbols-0374.md#sym-373636)

<a id="sym-379495"></a>

## FNiagaraTypeDefinition::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1023 · prototype

```
void FNiagaraTypeDefinition::Init()
```

[Разбор связанной реализации](symbols-0374.md#sym-373622)

<a id="sym-379496"></a>

## FNiagaraTypeDefinition::RecreateUserDefinedTypeRegistry

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1025 · prototype

```
void FNiagaraTypeDefinition::RecreateUserDefinedTypeRegistry()
```

[Разбор связанной реализации](symbols-0374.md#sym-373628)

<a id="sym-379497"></a>

## FNiagaraTypeDefinition::GetFloatDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1027 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetFloatDef()
```

Границы Ctags · строки 1027–1027

```
1027 Возвращает FloatDef
```

<a id="sym-379498"></a>

## FNiagaraTypeDefinition::GetBoolDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1028 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetBoolDef()
```

Границы Ctags · строки 1028–1028

```
1028 Возвращает BoolDef
```

<a id="sym-379499"></a>

## FNiagaraTypeDefinition::GetIntDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1029 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetIntDef()
```

Границы Ctags · строки 1029–1029

```
1029 Возвращает IntDef
```

<a id="sym-379500"></a>

## FNiagaraTypeDefinition::GetVec2Def

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1030 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetVec2Def()
```

Границы Ctags · строки 1030–1030

```
1030 Возвращает Vec2Def
```

<a id="sym-379501"></a>

## FNiagaraTypeDefinition::GetVec3Def

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1031 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetVec3Def()
```

Границы Ctags · строки 1031–1031

```
1031 Возвращает Vec3Def
```

<a id="sym-379502"></a>

## FNiagaraTypeDefinition::GetVec4Def

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1032 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetVec4Def()
```

Границы Ctags · строки 1032–1032

```
1032 Возвращает Vec4Def
```

<a id="sym-379503"></a>

## FNiagaraTypeDefinition::GetColorDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1033 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetColorDef()
```

Границы Ctags · строки 1033–1033

```
1033 Возвращает ColorDef
```

<a id="sym-379504"></a>

## FNiagaraTypeDefinition::GetPositionDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1034 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetPositionDef()
```

Границы Ctags · строки 1034–1034

```
1034 Возвращает PositionDef
```

<a id="sym-379505"></a>

## FNiagaraTypeDefinition::GetQuatDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1035 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetQuatDef()
```

Границы Ctags · строки 1035–1035

```
1035 Возвращает QuatDef
```

<a id="sym-379506"></a>

## FNiagaraTypeDefinition::GetMatrix4Def

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1036 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetMatrix4Def()
```

Границы Ctags · строки 1036–1036

```
1036 Возвращает Matrix4Def
```

<a id="sym-379507"></a>

## FNiagaraTypeDefinition::GetGenericNumericDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1037 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetGenericNumericDef()
```

Границы Ctags · строки 1037–1037

```
1037 Возвращает NumericDef
```

<a id="sym-379508"></a>

## FNiagaraTypeDefinition::GetParameterMapDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1038 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetParameterMapDef()
```

Границы Ctags · строки 1038–1038

```
1038 Возвращает ParameterMapDef
```

<a id="sym-379509"></a>

## FNiagaraTypeDefinition::GetIDDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1039 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetIDDef()
```

Границы Ctags · строки 1039–1039

```
1039 Возвращает IDDef
```

<a id="sym-379510"></a>

## FNiagaraTypeDefinition::GetRandInfoDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1040 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetRandInfoDef()
```

Границы Ctags · строки 1040–1040

```
1040 Возвращает RandInfoDef
```

<a id="sym-379511"></a>

## FNiagaraTypeDefinition::GetUObjectDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1041 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetUObjectDef()
```

Границы Ctags · строки 1041–1041

```
1041 Возвращает UObjectDef
```

<a id="sym-379512"></a>

## FNiagaraTypeDefinition::GetUMaterialDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1042 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetUMaterialDef()
```

Границы Ctags · строки 1042–1042

```
1042 Возвращает UMaterialDef
```

<a id="sym-379513"></a>

## FNiagaraTypeDefinition::GetUStaticMeshDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1043 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetUStaticMeshDef()
```

Границы Ctags · строки 1043–1043

```
1043 Возвращает UStaticMeshDef
```

<a id="sym-379514"></a>

## FNiagaraTypeDefinition::GetUTextureDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1044 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetUTextureDef()
```

Границы Ctags · строки 1044–1044

```
1044 Возвращает UTextureDef
```

<a id="sym-379515"></a>

## FNiagaraTypeDefinition::GetUTextureRenderTargetDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1045 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetUTextureRenderTargetDef()
```

Границы Ctags · строки 1045–1045

```
1045 Возвращает UTextureRenderTargetDef
```

<a id="sym-379516"></a>

## FNiagaraTypeDefinition::GetSimCacheClassDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1046 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetSimCacheClassDef()
```

Границы Ctags · строки 1046–1046

```
1046 Возвращает USimCacheClassDef
```

<a id="sym-379517"></a>

## FNiagaraTypeDefinition::GetWildcardDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1047 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetWildcardDef()
```

Границы Ctags · строки 1047–1047

```
1047 Возвращает WildcardDef
```

<a id="sym-379518"></a>

## FNiagaraTypeDefinition::GetHalfDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1048 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetHalfDef()
```

Границы Ctags · строки 1048–1048

```
1048 Возвращает HalfDef
```

<a id="sym-379519"></a>

## FNiagaraTypeDefinition::GetHalfVec2Def

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1049 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetHalfVec2Def()
```

Границы Ctags · строки 1049–1049

```
1049 Возвращает HalfVec2Def
```

<a id="sym-379520"></a>

## FNiagaraTypeDefinition::GetHalfVec3Def

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1050 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetHalfVec3Def()
```

Границы Ctags · строки 1050–1050

```
1050 Возвращает HalfVec3Def
```

<a id="sym-379521"></a>

## FNiagaraTypeDefinition::GetHalfVec4Def

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1051 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetHalfVec4Def()
```

Границы Ctags · строки 1051–1051

```
1051 Возвращает HalfVec4Def
```

<a id="sym-379522"></a>

## FNiagaraTypeDefinition::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1054 · prototype

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::Get()
```

[Разбор связанной реализации](symbols-0380.md#sym-379563)

<a id="sym-379523"></a>

## FNiagaraTypeDefinition::GetFloatStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1056 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetFloatStruct()
```

AST · строки 1056–1056

```
1056 Возвращает FloatStruct
```

<a id="sym-379524"></a>

## FNiagaraTypeDefinition::GetBoolStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1057 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetBoolStruct()
```

AST · строки 1057–1057

```
1057 Возвращает BoolStruct
```

<a id="sym-379525"></a>

## FNiagaraTypeDefinition::GetIntStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1058 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetIntStruct()
```

AST · строки 1058–1058

```
1058 Возвращает IntStruct
```

<a id="sym-379526"></a>

## FNiagaraTypeDefinition::GetVec2Struct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1059 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetVec2Struct()
```

AST · строки 1059–1059

```
1059 Возвращает Vec2Struct
```

<a id="sym-379527"></a>

## FNiagaraTypeDefinition::GetVec3Struct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1060 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetVec3Struct()
```

AST · строки 1060–1060

```
1060 Возвращает Vec3Struct
```

<a id="sym-379528"></a>

## FNiagaraTypeDefinition::GetVec4Struct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1061 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetVec4Struct()
```

AST · строки 1061–1061

```
1061 Возвращает Vec4Struct
```

<a id="sym-379529"></a>

## FNiagaraTypeDefinition::GetColorStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1062 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetColorStruct()
```

AST · строки 1062–1062

```
1062 Возвращает ColorStruct
```

<a id="sym-379530"></a>

## FNiagaraTypeDefinition::GetPositionStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1063 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetPositionStruct()
```

AST · строки 1063–1063

```
1063 Возвращает PositionStruct
```

<a id="sym-379531"></a>

## FNiagaraTypeDefinition::GetQuatStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1064 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetQuatStruct()
```

AST · строки 1064–1064

```
1064 Возвращает QuatStruct
```

<a id="sym-379532"></a>

## FNiagaraTypeDefinition::GetMatrix4Struct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1065 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetMatrix4Struct()
```

AST · строки 1065–1065

```
1065 Возвращает Matrix4Struct
```

<a id="sym-379533"></a>

## FNiagaraTypeDefinition::GetGenericNumericStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1066 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetGenericNumericStruct()
```

AST · строки 1066–1066

```
1066 Возвращает NumericStruct
```

<a id="sym-379534"></a>

## FNiagaraTypeDefinition::GetWildcardStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1067 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetWildcardStruct()
```

AST · строки 1067–1067

```
1067 Возвращает WildcardStruct
```

<a id="sym-379535"></a>

## FNiagaraTypeDefinition::GetParameterMapStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1068 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetParameterMapStruct()
```

AST · строки 1068–1068

```
1068 Возвращает ParameterMapStruct
```

<a id="sym-379536"></a>

## FNiagaraTypeDefinition::GetIDStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1069 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetIDStruct()
```

AST · строки 1069–1069

```
1069 Возвращает IDStruct
```

<a id="sym-379537"></a>

## FNiagaraTypeDefinition::GetRandInfoStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1070 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetRandInfoStruct()
```

AST · строки 1070–1070

```
1070 Возвращает RandInfoStruct
```

<a id="sym-379538"></a>

## FNiagaraTypeDefinition::GetHalfStruct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1072 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetHalfStruct()
```

AST · строки 1072–1072

```
1072 Возвращает HalfStruct
```

<a id="sym-379539"></a>

## FNiagaraTypeDefinition::GetHalfVec2Struct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1073 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetHalfVec2Struct()
```

AST · строки 1073–1073

```
1073 Возвращает HalfVec2Struct
```

<a id="sym-379540"></a>

## FNiagaraTypeDefinition::GetHalfVec3Struct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1074 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetHalfVec3Struct()
```

AST · строки 1074–1074

```
1074 Возвращает HalfVec3Struct
```

<a id="sym-379541"></a>

## FNiagaraTypeDefinition::GetHalfVec4Struct

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1075 · function

```
UScriptStruct * FNiagaraTypeDefinition::GetHalfVec4Struct()
```

AST · строки 1075–1075

```
1075 Возвращает HalfVec4Struct
```

<a id="sym-379542"></a>

## FNiagaraTypeDefinition::GetExecutionStateEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1077 · function

```
UEnum * FNiagaraTypeDefinition::GetExecutionStateEnum()
```

AST · строки 1077–1077

```
1077 Возвращает ExecutionStateEnum
```

<a id="sym-379543"></a>

## FNiagaraTypeDefinition::GetCoordinateSpaceEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1078 · function

```
UEnum * FNiagaraTypeDefinition::GetCoordinateSpaceEnum()
```

AST · строки 1078–1078

```
1078 Возвращает CoordinateSpaceEnum
```

<a id="sym-379544"></a>

## FNiagaraTypeDefinition::GetOrientationAxisEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1079 · function

```
UEnum * FNiagaraTypeDefinition::GetOrientationAxisEnum()
```

AST · строки 1079–1079

```
1079 Возвращает OrientationAxisEnum
```

<a id="sym-379545"></a>

## FNiagaraTypeDefinition::GetExecutionStateSouceEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1080 · function

```
UEnum * FNiagaraTypeDefinition::GetExecutionStateSouceEnum()
```

AST · строки 1080–1080

```
1080 Возвращает ExecutionStateSourceEnum
```

<a id="sym-379546"></a>

## FNiagaraTypeDefinition::GetSimulationTargetEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1081 · function

```
UEnum * FNiagaraTypeDefinition::GetSimulationTargetEnum()
```

AST · строки 1081–1081

```
1081 Возвращает SimulationTargetEnum
```

<a id="sym-379547"></a>

## FNiagaraTypeDefinition::GetScriptUsageEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1082 · function

```
UEnum * FNiagaraTypeDefinition::GetScriptUsageEnum()
```

AST · строки 1082–1082

```
1082 Возвращает ScriptUsageEnum
```

<a id="sym-379548"></a>

## FNiagaraTypeDefinition::GetScriptContextEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1083 · function

```
UEnum * FNiagaraTypeDefinition::GetScriptContextEnum()
```

AST · строки 1083–1083

```
1083 Возвращает ScriptContextEnum
```

<a id="sym-379549"></a>

## FNiagaraTypeDefinition::GetParameterPanelCategoryEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1084 · function

```
UEnum * FNiagaraTypeDefinition::GetParameterPanelCategoryEnum()
```

AST · строки 1084–1084

```
1084 Возвращает ParameterPanelCategoryEnum
```

<a id="sym-379550"></a>

## FNiagaraTypeDefinition::GetFunctionDebugStateEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1085 · function

```
UEnum * FNiagaraTypeDefinition::GetFunctionDebugStateEnum()
```

AST · строки 1085–1085

```
1085 Возвращает FunctionDebugStateEnum
```

<a id="sym-379551"></a>

## FNiagaraTypeDefinition::GetParameterScopeEnum

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1087 · function

```
UEnum * FNiagaraTypeDefinition::GetParameterScopeEnum()
```

AST · строки 1087–1087

```
1087 Возвращает ParameterScopeEnum
```

<a id="sym-379552"></a>

## FNiagaraTypeDefinition::GetCollisionEventDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1089 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::GetCollisionEventDef()
```

Границы Ctags · строки 1089–1089

```
1089 Возвращает CollisionEventDef
```

<a id="sym-379553"></a>

## FNiagaraTypeDefinition::IsScalarDefinition

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1091 · prototype

```
bool FNiagaraTypeDefinition::IsScalarDefinition(const FNiagaraTypeDefinition & Type)
```

[Разбор связанной реализации](symbols-0374.md#sym-373631)

<a id="sym-379554"></a>

## FNiagaraTypeDefinition::ToString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1093 · function

```
FString FNiagaraTypeDefinition::ToString(const uint8 * ValueData) const
```

AST · строки 1093–1101

```
1095 Вызывает checkf(IsValid(), TEXT("Type definition is not valid."))
1096 Если (ValueData == nullptr)
1098   Возвращает TEXT("(null)")
1100 Возвращает FNiagaraTypeHelper::ToString(ValueData, ClassStructOrEnum)
```

<a id="sym-379555"></a>

## FNiagaraTypeDefinition::TypesAreAssignable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1104 · prototype

```
bool FNiagaraTypeDefinition::TypesAreAssignable(const FNiagaraTypeDefinition & InputPinType,const FNiagaraTypeDefinition & OutputPinType,bool bAllowLossyLWCConversions=false)
```

[Разбор связанной реализации](symbols-0374.md#sym-373632)

Комментарий исходника

```
Evaluates if two pin types are compatible for assignment.  Note that the assignment being evaluated is InputPinType = OutputPinType
```

<a id="sym-379556"></a>

## FNiagaraTypeDefinition::IsLossyConversion

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1105 · prototype

```
bool FNiagaraTypeDefinition::IsLossyConversion(const FNiagaraTypeDefinition & FromType,const FNiagaraTypeDefinition & ToType)
```

[Разбор связанной реализации](symbols-0374.md#sym-373633)

<a id="sym-379557"></a>

## FNiagaraTypeDefinition::GetNumericOutputType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1106 · prototype

```
FNiagaraTypeDefinition FNiagaraTypeDefinition::GetNumericOutputType(TConstArrayView<FNiagaraTypeDefinition> TypeDefinintions,ENiagaraNumericOutputTypeSelectionMode SelectionMode)
```

[Разбор связанной реализации](symbols-0374.md#sym-373634)

<a id="sym-379558"></a>

## FNiagaraTypeDefinition::GetNumericTypes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1108 · function

```
const TArray<FNiagaraTypeDefinition> & FNiagaraTypeDefinition::GetNumericTypes()
```

Границы Ctags · строки 1108–1108

```
1108 Возвращает OrderedNumericTypes
```

<a id="sym-379559"></a>

## FNiagaraTypeDefinition::IsValidNumericInput

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1109 · prototype

```
bool FNiagaraTypeDefinition::IsValidNumericInput(const FNiagaraTypeDefinition & TypeDef)
```

[Разбор связанной реализации](symbols-0374.md#sym-373623)

<a id="sym-379560"></a>

## FNiagaraTypeDefinition::GeneratePathNameHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1193 · prototype

```
void FNiagaraTypeDefinition::GeneratePathNameHash()
```

[Разбор связанной реализации](symbols-0374.md#sym-373639)

<a id="sym-379561"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1195 · function

```
uint32 GetTypeHash(const FNiagaraTypeDefinition & Type)
```

AST · строки 1195–1198

```
1197 Возвращает HashCombine(HashCombine(Type.UnderlyingTypePathNameHash, GetTypeHash(Type.UnderlyingType)), GetTypeHash(Type.GetFlags()))
```

<a id="sym-379562"></a>

## GetPersistentTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1200 · function

```
uint32 GetPersistentTypeHash(const FNiagaraTypeDefinition & Type)
```

AST · строки 1200–1204

```
1202 Объявляет — const FString PathName = GetPathNameSafe(Type.ClassStructOrEnum);
1203 Возвращает HashCombine(HashCombine(GetTypeHash(PathName), GetTypeHash(Type.UnderlyingType)), GetTypeHash(Type.GetFlags()))
```

<a id="sym-379563"></a>

## FNiagaraTypeDefinition::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1220 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinition::Get()
```

Границы Ctags · строки 1220–1235

```
1222 Если (std::is_same_v<T, float>)
1222   Возвращает GetFloatDef()
1223 Иначе
1223   Если (std::is_same_v<T, FVector2f>)
1223     Возвращает GetVec2Def()
1224   Иначе
1224     Если (std::is_same_v<T, FVector3f>)
1224       Возвращает GetVec3Def()
1225     Иначе
1225       Если (std::is_same_v<T, FNiagaraPosition>)
1225         Возвращает GetPositionDef()
1226       Иначе
1226         Если (std::is_same_v<T, FVector4f>)
1226           Возвращает GetVec4Def()
1227         Иначе
1227           Если (std::is_same_v<T, int32>)
1227             Возвращает GetIntDef()
1228           Иначе
1228             Если (std::is_same_v<T, FNiagaraBool>)
1228               Возвращает GetBoolDef()
1229             Иначе
1229               Если (std::is_same_v<T, FQuat4f>)
1229                 Возвращает GetQuatDef()
1230               Иначе
1230                 Если (std::is_same_v<T, FMatrix44f>)
1230                   Возвращает GetMatrix4Def()
1231                 Иначе
1231                   Если (std::is_same_v<T, FLinearColor>)
1231                     Возвращает GetColorDef()
1232                   Иначе
1232                     Если (std::is_same_v<T, FNiagaraID>)
1232                       Возвращает GetIDDef()
1233                     Иначе
1233                       Если (std::is_same_v<T, FNiagaraRandInfo>)
1233                         Возвращает GetRandInfoDef()
1234                       Иначе
1234                         Операция — static_assert(sizeof(T) == 0, "Unsupported type");
```

<a id="sym-379564"></a>

## FNiagaraTypeDefinitionHandle::FNiagaraTypeDefinitionHandle

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1244 · function

```
GENERATED_USTRUCT_BODY () FNiagaraTypeDefinitionHandle::FNiagaraTypeDefinitionHandle()
```

AST · строки 1244–1244

```
1244 Инициализирует — : RegisteredTypeIndex(INDEX_NONE)
1244 Пустое тело функции.
```

<a id="sym-379565"></a>

## FNiagaraTypeDefinitionHandle::FNiagaraTypeDefinitionHandle

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1245 · function

```
FNiagaraTypeDefinitionHandle::FNiagaraTypeDefinitionHandle(const FNiagaraTypeDefinition & Type)
```

AST · строки 1245–1245

```
1245 Инициализирует — : RegisteredTypeIndex(Register(Type))
1245 Пустое тело функции.
```

<a id="sym-379566"></a>

## FNiagaraTypeDefinitionHandle::operator *

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1247 · function

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinitionHandle::operator *() const
```

Возвращает результат Resolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1247–1247

```
1247 Возвращает Resolve()
```

<a id="sym-379567"></a>

## FNiagaraTypeDefinitionHandle::operator ->

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1248 · function

```
const FNiagaraTypeDefinition * FNiagaraTypeDefinitionHandle::operator ->() const
```

AST · строки 1248–1248

```
1248 Возвращает &Resolve()
```

<a id="sym-379568"></a>

## FNiagaraTypeDefinitionHandle::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1250 · function

```
bool FNiagaraTypeDefinitionHandle::operator ==(const FNiagaraTypeDefinitionHandle & Other) const
```

Результат определяет оператор == для левого операнда RegisteredTypeIndex и правого операнда Other.RegisteredTypeIndex.

AST · строки 1250–1253

```
1252 Возвращает RegisteredTypeIndex == Other.RegisteredTypeIndex
```

<a id="sym-379569"></a>

## FNiagaraTypeDefinitionHandle::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1254 · function

```
bool FNiagaraTypeDefinitionHandle::operator !=(const FNiagaraTypeDefinitionHandle & Other) const
```

Результат определяет оператор != для левого операнда RegisteredTypeIndex и правого операнда Other.RegisteredTypeIndex.

AST · строки 1254–1257

```
1256 Возвращает RegisteredTypeIndex != Other.RegisteredTypeIndex
```

<a id="sym-379570"></a>

## FNiagaraTypeDefinitionHandle::IsSameBase

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1259 · function

```
bool FNiagaraTypeDefinitionHandle::IsSameBase(const FNiagaraTypeDefinition & Other) const
```

AST · строки 1259–1262

```
1261 Возвращает Resolve().IsSameBaseDefinition(Other)
```

<a id="sym-379571"></a>

## FNiagaraTypeDefinitionHandle::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1264 · function

```
bool FNiagaraTypeDefinitionHandle::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

AST · строки 1264–1267

```
1266 Возвращает Resolve().AppendCompileHash(InVisitor)
```

<a id="sym-379572"></a>

## FNiagaraTypeDefinitionHandle::Resolve

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1272 · prototype

```
const FNiagaraTypeDefinition & FNiagaraTypeDefinitionHandle::Resolve() const
```

[Разбор связанной реализации](symbols-0374.md#sym-373643)

<a id="sym-379573"></a>

## FNiagaraTypeDefinitionHandle::Register

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1273 · prototype

```
int32 FNiagaraTypeDefinitionHandle::Register(const FNiagaraTypeDefinition & TypeDef) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373644)

<a id="sym-379574"></a>

## FNiagaraVariableBase::FNiagaraVariableBase

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1285 · function

```
GENERATED_USTRUCT_BODY () FNiagaraVariableBase::FNiagaraVariableBase()
```

AST · строки 1285–1291

```
1286 Инициализирует — : Name(NAME_None) , TypeDefHandle(FNiagaraTypeDefinition::GetVec4Def()) #if WITH_EDITORONLY_DATA , TypeDef_DEPRECATED(FNiagaraTypeDefinition::GetVec4Def())
1291 Пустое тело функции.
```

<a id="sym-379575"></a>

## FNiagaraVariableBase::FNiagaraVariableBase

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1293 · function

```
FNiagaraVariableBase::FNiagaraVariableBase(const FNiagaraTypeDefinition & InType,const FName & InName)
```

AST · строки 1293–1299

```
1294 Инициализирует — : Name(InName) , TypeDefHandle(InType) #if WITH_EDITORONLY_DATA , TypeDef_DEPRECATED(InType)
1299 Пустое тело функции.
```

<a id="sym-379576"></a>

## FNiagaraVariableBase::FNiagaraVariableBase

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1301 · function

```
FNiagaraVariableBase::FNiagaraVariableBase(const FNiagaraVariableCommonReference & VariableRef)
```

AST · строки 1301–1304

```
1302 Инициализирует — : Name(VariableRef.Name) , TypeDefHandle(FNiagaraTypeDefinition(VariableRef.UnderlyingType))
1304 Пустое тело функции.
```

<a id="sym-379577"></a>

## FNiagaraVariableBase::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1307 · function

```
bool FNiagaraVariableBase::operator ==(const FNiagaraVariableBase & Other) const
```

AST · строки 1307–1310

```
1309 Возвращает Name == Other.Name && TypeDefHandle == Other.TypeDefHandle
```

<a id="sym-379578"></a>

## FNiagaraVariableBase::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1313 · function

```
bool FNiagaraVariableBase::operator !=(const FNiagaraVariableBase & Other) const
```

AST · строки 1313–1316

```
1315 Возвращает !(*this == Other)
```

<a id="sym-379579"></a>

## FNiagaraVariableBase::IsEquivalent

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1319 · function

```
bool FNiagaraVariableBase::IsEquivalent(const FNiagaraVariableBase & Other,bool bAllowAssignableTypes=true) const
```

AST · строки 1319–1322

```
1321 Возвращает Name == Other.Name && (TypeDefHandle == Other.TypeDefHandle || (bAllowAssignableTypes && FNiagaraTypeDefinition::TypesAreAssignable(*TypeDefHandle, *Other.TypeDefHandle)))
```

<a id="sym-379580"></a>

## FNiagaraVariableBase::SetName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1324 · function

```
void FNiagaraVariableBase::SetName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1324–1327

```
1326 Записывает в Name значение InName
```

<a id="sym-379581"></a>

## FNiagaraVariableBase::GetName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1328 · function

```
const FName & FNiagaraVariableBase::GetName() const
```

Границы Ctags · строки 1328–1331

```
1330 Возвращает Name
```

<a id="sym-379582"></a>

## FNiagaraVariableBase::SetNamespacedName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1333 · prototype

```
void FNiagaraVariableBase::SetNamespacedName(const FString & InNamespace,FName InVariableName)
```

[Разбор связанной реализации](symbols-0376.md#sym-375502)

<a id="sym-379583"></a>

## FNiagaraVariableBase::SetType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1335 · function

```
void FNiagaraVariableBase::SetType(const FNiagaraTypeDefinition & InTypeDef)
```

AST · строки 1335–1338

```
1337 Записывает в TypeDefHandle значение FNiagaraTypeDefinitionHandle(InTypeDef)
```

<a id="sym-379584"></a>

## FNiagaraVariableBase::GetType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1339 · function

```
const FNiagaraTypeDefinition & FNiagaraVariableBase::GetType() const
```

Границы Ctags · строки 1339–1342

```
1341 Возвращает *TypeDefHandle
```

<a id="sym-379585"></a>

## FNiagaraVariableBase::IsDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1344 · function

```
bool FNiagaraVariableBase::IsDataInterface() const
```

AST · строки 1344–1344

```
1344 Возвращает GetType().IsDataInterface()
```

<a id="sym-379586"></a>

## FNiagaraVariableBase::IsUObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1345 · function

```
bool FNiagaraVariableBase::IsUObject() const
```

AST · строки 1345–1345

```
1345 Возвращает GetType().IsUObject()
```

<a id="sym-379587"></a>

## FNiagaraVariableBase::GetSizeInBytes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1347 · function

```
int32 FNiagaraVariableBase::GetSizeInBytes() const
```

Возвращает результат TypeDefHandle->GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1347–1350

```
1349 Возвращает TypeDefHandle->GetSize()
```

<a id="sym-379588"></a>

## FNiagaraVariableBase::GetAlignment

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1352 · function

```
int32 FNiagaraVariableBase::GetAlignment() const
```

Возвращает результат TypeDefHandle->GetAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1352–1355

```
1354 Возвращает TypeDefHandle->GetAlignment()
```

<a id="sym-379589"></a>

## FNiagaraVariableBase::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1357 · function

```
bool FNiagaraVariableBase::IsValid() const
```

AST · строки 1357–1360

```
1359 Возвращает Name != NAME_None && TypeDefHandle->IsValid()
```

<a id="sym-379590"></a>

## FNiagaraVariableBase::RemoveRootNamespace

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1367 · prototype

```
bool FNiagaraVariableBase::RemoveRootNamespace(const FStringView & ExpectedNamespace)
```

[Разбор связанной реализации](symbols-0376.md#sym-375503)

Комментарий исходника

```
Removes the root namespace from the variable if it matches the expected namespace.
i.e. MyNamespace.VarName would become VarName but Other.MyNamespace.VarName would not be modified.
For more complex namespace manipulation refer to FNiagaraUtilities::ResolveAliases
```

<a id="sym-379591"></a>

## FNiagaraVariableBase::ReplaceRootNamespace

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1374 · prototype

```
bool FNiagaraVariableBase::ReplaceRootNamespace(const FStringView & ExpectedNamespace,const FStringView & NewNamespace)
```

[Разбор связанной реализации](symbols-0376.md#sym-375504)

Комментарий исходника

```
Replaces the root namespace from the variable if it matches the expected namespace with the NewNamespace.
i.e. Prev.VarName would become Next.VarName but Other.Prev.VarName would not be modified.
For more complex namespace manipulation refer to FNiagaraUtilities::ResolveAliases
```

<a id="sym-379592"></a>

## FNiagaraVariableBase::IsInNameSpace

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1376 · function

```
bool FNiagaraVariableBase::IsInNameSpace(const FStringView & Namespace,FName VariableName)
```

AST · строки 1376–1390

```
1378 Объявляет — FNameBuilder NameString;
1379 Вызывает VariableName.ToString(NameString)
1381 Объявляет — FStringView NameStringView = NameString.ToView();
1382 Если (Namespace.Len() > 1 && Namespace[Namespace.Len() - 1] == '.')
1384   Возвращает (NameStringView.Len() > Namespace.Len()) && NameStringView.StartsWith(Namespace)
1386 Иначе
1388   Возвращает (NameStringView.Len() > Namespace.Len() + 1) && (NameStringView[Namespace.Len()] == '.') && NameStringView.StartsWith(Namespace)
```

<a id="sym-379593"></a>

## FNiagaraVariableBase::IsInNameSpace

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1392 · function

```
bool FNiagaraVariableBase::IsInNameSpace(const FStringView & Namespace) const
```

Возвращает результат IsInNameSpace с аргументами Namespace, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1392–1395

```
1394 Возвращает IsInNameSpace(Namespace, Name)
```

<a id="sym-379594"></a>

## FNiagaraVariableBase::IsInNameSpace

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1399 · function

```
bool FNiagaraVariableBase::IsInNameSpace(const FName & Namespace) const
```

AST · строки 1399–1404

```
1401 Объявляет — FNameBuilder NamespaceString;
1402 Вызывает Namespace.ToString(NamespaceString)
1403 Возвращает IsInNameSpace(NamespaceString.ToView())
```

<a id="sym-379595"></a>

## FNiagaraVariableBase::IsInExternalNamespace

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1411 · prototype

```
bool FNiagaraVariableBase::IsInExternalNamespace() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375505)

Комментарий исходника

```
Check to see if this is an external variable or not.
An external variable is defined as one that is not contained within the Niagara system, i.e. a user or parameter collection parameter.
```

<a id="sym-379596"></a>

## FNiagaraVariableBase::Serialize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1413 · prototype

```
bool FNiagaraVariableBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0374.md#sym-373646)

<a id="sym-379597"></a>

## FNiagaraVariableBase::PostSerialize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1415 · prototype

```
void FNiagaraVariableBase::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0374.md#sym-373647)

<a id="sym-379598"></a>

## FNiagaraVariableBase::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1417 · prototype

```
bool FNiagaraVariableBase::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0376.md#sym-375506)

<a id="sym-379599"></a>

## FNiagaraVariableBase::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1419 · prototype

```
bool FNiagaraVariableBase::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373648)

<a id="sym-379600"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1435 · function

```
uint32 GetTypeHash(const FNiagaraVariableBase & Var)
```

AST · строки 1435–1438

```
1437 Возвращает HashCombine(GetTypeHash(Var.GetType()), GetTypeHash(Var.GetName()))
```

<a id="sym-379601"></a>

## GetPersistentTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1440 · function

```
uint32 GetPersistentTypeHash(const FNiagaraVariableBase & Var)
```

AST · строки 1440–1443

```
1442 Возвращает HashCombine(GetPersistentTypeHash(Var.GetType()), GetTypeHash(Var.GetName().ToString()))
```

<a id="sym-379602"></a>

## FNiagaraVariable::FNiagaraVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1464 · function

```
GENERATED_USTRUCT_BODY () FNiagaraVariable::FNiagaraVariable()
```

AST · строки 1464–1466

```
1465 Пустое тело функции.
```

<a id="sym-379603"></a>

## FNiagaraVariable::FNiagaraVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1468 · function

```
FNiagaraVariable::FNiagaraVariable(const FNiagaraVariableBase & Other)
```

AST · строки 1468–1471

```
1469 Инициализирует — : FNiagaraVariableBase(Other)
1470 Пустое тело функции.
```

<a id="sym-379604"></a>

## FNiagaraVariable::FNiagaraVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1473 · function

```
FNiagaraVariable::FNiagaraVariable(const FNiagaraTypeDefinition & InType,const FName & InName)
```

AST · строки 1473–1476

```
1474 Инициализирует — : FNiagaraVariableBase(InType, InName)
1475 Пустое тело функции.
```

<a id="sym-379605"></a>

## FNiagaraVariable::HoldsSameData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1479 · function

```
bool FNiagaraVariable::HoldsSameData(const FNiagaraVariable & Other) const
```

AST · строки 1479–1488

```
1481 Если (TypeDefHandle != Other.TypeDefHandle)
1482   Возвращает false
1484 Если (!IsDataAllocated() && !Other.IsDataAllocated())
1485   Возвращает true
1487 Возвращает IsDataAllocated() && Other.IsDataAllocated() && VarData.Num() == Other.VarData.Num() && FMemory::Memcmp(VarData.GetData(), Other.VarData.GetData(), VarData.Num()) == 0
```

<a id="sym-379606"></a>

## FNiagaraVariable::AllocateData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1491 · function

```
void FNiagaraVariable::AllocateData()
```

AST · строки 1491–1497

```
1493 Если (VarData.Num() != TypeDefHandle->GetSize())
1495   Вызывает VarData.SetNumZeroed(TypeDefHandle->GetSize())
```

<a id="sym-379607"></a>

## FNiagaraVariable::IsDataAllocated

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1499 · function

```
bool FNiagaraVariable::IsDataAllocated() const
```

AST · строки 1499–1502

```
1501 Возвращает VarData.Num() > 0 && VarData.Num() == TypeDefHandle->GetSize()
```

<a id="sym-379608"></a>

## FNiagaraVariable::CopyTo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1504 · function

```
void FNiagaraVariable::CopyTo(uint8 * Dest) const
```

AST · строки 1504–1509

```
1506 Вызывает check(TypeDefHandle->GetSize() == VarData.Num())
1507 Вызывает check(IsDataAllocated())
1508 Вызывает FMemory::Memcpy(Dest, VarData.GetData(), VarData.Num())
```

<a id="sym-379609"></a>

## FNiagaraVariable::SetValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1512 · function

```
void FNiagaraVariable::SetValue(const T & Data)
```

AST · строки 1512–1517

```
1514 Вызывает check(sizeof(T) == TypeDefHandle->GetSize())
1515 Вызывает AllocateData()
1516 Вызывает FMemory::Memcpy(VarData.GetData(), &Data, VarData.Num())
```

<a id="sym-379610"></a>

## FNiagaraVariable::GetValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1520 · function

```
T FNiagaraVariable::GetValue() const
```

AST · строки 1520–1527

```
1522 Вызывает check(sizeof(T) == TypeDefHandle->GetSize())
1523 Вызывает check(IsDataAllocated())
1524 Объявляет — T Value;
1525 Вызывает FMemory::Memcpy(&Value, GetData(), TypeDefHandle->GetSize())
1526 Возвращает Value
```

<a id="sym-379611"></a>

## FNiagaraVariable::SetData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1529 · function

```
void FNiagaraVariable::SetData(const uint8 * Data)
```

AST · строки 1529–1534

```
1531 Вызывает check(Data)
1532 Вызывает AllocateData()
1533 Вызывает FMemory::Memcpy(VarData.GetData(), Data, VarData.Num())
```

<a id="sym-379612"></a>

## FNiagaraVariable::GetData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1536 · function

```
const uint8 * FNiagaraVariable::GetData() const
```

Возвращает результат VarData.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1536–1539

```
1538 Возвращает VarData.GetData()
```

<a id="sym-379613"></a>

## FNiagaraVariable::GetData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1541 · function

```
uint8 * FNiagaraVariable::GetData()
```

Возвращает результат VarData.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1541–1544

```
1543 Возвращает VarData.GetData()
```

<a id="sym-379614"></a>

## FNiagaraVariable::ClearData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1546 · function

```
void FNiagaraVariable::ClearData()
```

Передаёт управление VarData.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1546–1549

```
1548 Вызывает VarData.Empty()
```

<a id="sym-379615"></a>

## FNiagaraVariable::GetAllocatedSizeInBytes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1551 · function

```
int32 FNiagaraVariable::GetAllocatedSizeInBytes() const
```

Возвращает результат VarData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1551–1554

```
1553 Возвращает VarData.Num()
```

<a id="sym-379616"></a>

## FNiagaraVariable::ToString

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1556 · function

```
FString FNiagaraVariable::ToString() const
```

AST · строки 1556–1562

```
1558 Объявляет — FString Ret = Name.ToString() + TEXT("(");
1559 Обновляет Ret операцией += с TypeDefHandle->ToString(VarData.GetData())
1560 Обновляет Ret операцией += с TEXT(")")
1561 Возвращает Ret
```

<a id="sym-379617"></a>

## FNiagaraVariable::SearchArrayForPartialNameMatch

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1564 · function

```
int32 FNiagaraVariable::SearchArrayForPartialNameMatch(const TArray<FNiagaraVariable> & Variables,const FName & VariableName)
```

AST · строки 1564–1600

```
1566 Объявляет — FNameBuilder VarNameBuilder(VariableName);
1567 Объявляет — FStringView VarNameView(VarNameBuilder);
1569 Объявляет — int32 BestMatchLength = INDEX_NONE;
1570 Объявляет — int32 BestMatchIdx = INDEX_NONE;
1572 Объявляет — const int32 VarNameLength = VarNameView.Len();
1574 Цикл — for (int32 i = 0; i < Variables.Num(); i++)
1576   Объявляет — const FNiagaraVariable& TestVar = Variables[i];
1577   Объявляет — FNameBuilder TestVarNameBuilder(TestVar.GetName());
1578   Объявляет — FStringView TestVarNameView(TestVarNameBuilder);
1580   Если (VarNameView.Equals(TestVarNameView))
1582     Возвращает i
1584   Иначе
1586     Объявляет — const int32 TestVarNameLength = TestVarNameView.Len();
1588     Если (VarNameLength > TestVarNameLength && (BestMatchLength == INDEX_NONE || TestVarNameLength > BestMatchLength))
1590       Если (VarNameView.StartsWith(TestVarNameView) && VarNameView[TestVarNameLength] == TCHAR('.'))
1592         Записывает в BestMatchIdx значение i
1593         Записывает в BestMatchLength значение TestVarNameLength
1599 Возвращает BestMatchIdx
```

<a id="sym-379618"></a>

## FNiagaraVariable::Serialize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1602 · prototype

```
bool FNiagaraVariable::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0374.md#sym-373649)

<a id="sym-379619"></a>

## FNiagaraVariable::PostSerialize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1604 · prototype

```
void FNiagaraVariable::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0374.md#sym-373650)

<a id="sym-379620"></a>

## FNiagaraVariable::ConvertFromBaseArray

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1607 · function

```
void FNiagaraVariable::ConvertFromBaseArray(TConstArrayView<FNiagaraVariableBase> FromVariables,TArray<FNiagaraVariable> & ToVariables)
```

AST · строки 1607–1614

```
1609 Вызывает ToVariables.Reserve(ToVariables.Num() + FromVariables.Num())
1610 Перебор — for (const FNiagaraVariableBase& BaseVar : FromVariables)
1612   Вызывает ToVariables.Emplace(BaseVar)
```

<a id="sym-379621"></a>

## FNiagaraVariable::ConvertToBaseArray

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1616 · function

```
void FNiagaraVariable::ConvertToBaseArray(TConstArrayView<FNiagaraVariable> FromVariables,TArray<FNiagaraVariableBase> & ToVariables)
```

AST · строки 1616–1623

```
1618 Вызывает ToVariables.Reserve(ToVariables.Num() + FromVariables.Num())
1619 Перебор — for (const FNiagaraVariableBase& BaseVar : FromVariables)
1621   Вызывает ToVariables.Emplace(BaseVar)
```

<a id="sym-379622"></a>

## FNiagaraVariableMatch::FNiagaraVariableMatch

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1634 · function

```
FNiagaraVariableMatch::FNiagaraVariableMatch(const FNiagaraTypeDefinition & InType,const FName & InName)
```

AST · строки 1634–1637

```
1635 Инициализирует — : VariableBase(InType, InName)
1636 Пустое тело функции.
```

<a id="sym-379623"></a>

## FNiagaraVariableMatch::operator ()

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1639 · function

```
bool FNiagaraVariableMatch::operator ()(const FNiagaraVariableBase & Other) const
```

Результат определяет оператор == для левого операнда Other и правого операнда VariableBase.

AST · строки 1639–1642

```
1641 Возвращает Other == VariableBase
```

<a id="sym-379624"></a>

## FNiagaraVariable::GetValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1662 · function

```
bool FNiagaraVariable::GetValue() const
```

Границы Ctags · строки 1662–1668

```
1664 Вызывает check(TypeDefHandle.IsSameBase(FNiagaraTypeDefinition::GetBoolDef()))
1665 Вызывает check(IsDataAllocated())
1666 Объявляет — FNiagaraBool* BoolStruct = (FNiagaraBool*)GetData();
1667 Возвращает BoolStruct->GetValue()
```

<a id="sym-379625"></a>

## FNiagaraVariable::SetValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1671 · function

```
void FNiagaraVariable::SetValue(const bool & Data)
```

Границы Ctags · строки 1671–1677

```
1673 Вызывает check(TypeDefHandle.IsSameBase(FNiagaraTypeDefinition::GetBoolDef()))
1674 Вызывает AllocateData()
1675 Объявляет — FNiagaraBool* BoolStruct = (FNiagaraBool*)GetData();
1676 Вызывает BoolStruct->SetValue(Data)
```

<a id="sym-379626"></a>

## FNiagaraGlobalParameters::GetVariables

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1687 · prototype

```
const TArray<FNiagaraVariable> & FNiagaraGlobalParameters::GetVariables()
```

[Разбор связанной реализации](symbols-0374.md#sym-373654)

<a id="sym-379627"></a>

## FNiagaraGlobalParameters::GetStructHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1688 · prototype

```
FSHAHash FNiagaraGlobalParameters::GetStructHash()
```

[Разбор связанной реализации](symbols-0374.md#sym-373655)

<a id="sym-379628"></a>

## FNiagaraSystemParameters::GetVariables

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1708 · prototype

```
const TArray<FNiagaraVariable> & FNiagaraSystemParameters::GetVariables()
```

[Разбор связанной реализации](symbols-0374.md#sym-373656)

<a id="sym-379629"></a>

## FNiagaraSystemParameters::GetStructHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1709 · prototype

```
FSHAHash FNiagaraSystemParameters::GetStructHash()
```

[Разбор связанной реализации](symbols-0374.md#sym-373657)

<a id="sym-379630"></a>

## FNiagaraOwnerParameters::GetVariables

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1739 · prototype

```
const TArray<FNiagaraVariable> & FNiagaraOwnerParameters::GetVariables()
```

[Разбор связанной реализации](symbols-0374.md#sym-373658)

<a id="sym-379631"></a>

## FNiagaraOwnerParameters::GetStructHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1740 · prototype

```
FSHAHash FNiagaraOwnerParameters::GetStructHash()
```

[Разбор связанной реализации](symbols-0374.md#sym-373659)

<a id="sym-379632"></a>

## FNiagaraEmitterParameters::GetVariables

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1771 · prototype

```
const TArray<FNiagaraVariable> & FNiagaraEmitterParameters::GetVariables()
```

[Разбор связанной реализации](symbols-0374.md#sym-373660)

<a id="sym-379633"></a>

## FNiagaraEmitterParameters::GetStructHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1772 · prototype

```
FSHAHash FNiagaraEmitterParameters::GetStructHash()
```

[Разбор связанной реализации](symbols-0374.md#sym-373661)

<a id="sym-379634"></a>

## FVersionedNiagaraEmitter::FVersionedNiagaraEmitter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1802 · function

```
GENERATED_USTRUCT_BODY () FVersionedNiagaraEmitter::FVersionedNiagaraEmitter()
```

AST · строки 1802–1802

```
1802 Пустое тело функции.
```

<a id="sym-379635"></a>

## FVersionedNiagaraEmitter::FVersionedNiagaraEmitter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1803 · function

```
FVersionedNiagaraEmitter::FVersionedNiagaraEmitter(UNiagaraEmitter * InEmitter,const FGuid & InVersion)
```

AST · строки 1803–1805

```
1804 Инициализирует — : Emitter(InEmitter), Version(InVersion)
1805 Пустое тело функции.
```

<a id="sym-379636"></a>

## FVersionedNiagaraEmitter::GetEmitterData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1807 · prototype

```
FVersionedNiagaraEmitterData * FVersionedNiagaraEmitter::GetEmitterData() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375507)

<a id="sym-379637"></a>

## FVersionedNiagaraEmitter::ToWeakPtr

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1808 · prototype

```
FVersionedNiagaraEmitterWeakPtr FVersionedNiagaraEmitter::ToWeakPtr() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375508)

<a id="sym-379638"></a>

## FVersionedNiagaraEmitter::ToBase

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1809 · prototype

```
FVersionedNiagaraEmitterBase FVersionedNiagaraEmitter::ToBase() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375509)

<a id="sym-379639"></a>

## FVersionedNiagaraEmitter::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1817 · function

```
bool FVersionedNiagaraEmitter::operator ==(const FVersionedNiagaraEmitter & Other) const
```

AST · строки 1817–1820

```
1819 Возвращает Emitter == Other.Emitter && Version == Other.Version
```

<a id="sym-379640"></a>

## FVersionedNiagaraEmitter::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1822 · function

```
bool FVersionedNiagaraEmitter::operator !=(const FVersionedNiagaraEmitter & Other) const
```

AST · строки 1822–1825

```
1824 Возвращает !(*this == Other)
```

<a id="sym-379641"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1827 · function

```
uint32 GetTypeHash(const FVersionedNiagaraEmitter & Item)
```

AST · строки 1827–1830

```
1829 Возвращает GetTypeHash(Item.Emitter) + GetTypeHash(Item.Version)
```

<a id="sym-379642"></a>

## FVersionedNiagaraEmitterWeakPtr::FVersionedNiagaraEmitterWeakPtr

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1835 · function

```
FVersionedNiagaraEmitterWeakPtr::FVersionedNiagaraEmitterWeakPtr()
```

AST · строки 1835–1835

```
1835 Инициализирует — : Emitter(nullptr)
1835 Пустое тело функции.
```

<a id="sym-379643"></a>

## FVersionedNiagaraEmitterWeakPtr::FVersionedNiagaraEmitterWeakPtr

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1836 · prototype

```
FVersionedNiagaraEmitterWeakPtr::FVersionedNiagaraEmitterWeakPtr(UNiagaraEmitter * InEmitter,const FGuid & InVersion)
```

[Разбор связанной реализации](symbols-0376.md#sym-375510)

<a id="sym-379644"></a>

## FVersionedNiagaraEmitterWeakPtr::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1838 · prototype

```
bool FVersionedNiagaraEmitterWeakPtr::IsValid() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375511)

<a id="sym-379645"></a>

## FVersionedNiagaraEmitterWeakPtr::ResolveWeakPtr

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1839 · prototype

```
FVersionedNiagaraEmitter FVersionedNiagaraEmitterWeakPtr::ResolveWeakPtr() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375512)

<a id="sym-379646"></a>

## FVersionedNiagaraEmitterWeakPtr::GetEmitterData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1840 · prototype

```
FVersionedNiagaraEmitterData * FVersionedNiagaraEmitterWeakPtr::GetEmitterData() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375513)

<a id="sym-379647"></a>

## FVersionedNiagaraEmitterWeakPtr::ToWeakBase

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1841 · prototype

```
FVersionedNiagaraEmitterBaseWeakPtr FVersionedNiagaraEmitterWeakPtr::ToWeakBase() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375514)

<a id="sym-379648"></a>

## FVersionedNiagaraEmitterWeakPtr::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1843 · function

```
bool FVersionedNiagaraEmitterWeakPtr::operator ==(const FVersionedNiagaraEmitterWeakPtr & Other) const
```

AST · строки 1843–1846

```
1845 Возвращает Emitter == Other.Emitter && Version == Other.Version
```

<a id="sym-379649"></a>

## FVersionedNiagaraEmitterWeakPtr::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1848 · function

```
bool FVersionedNiagaraEmitterWeakPtr::operator !=(const FVersionedNiagaraEmitterWeakPtr & Other) const
```

AST · строки 1848–1851

```
1850 Возвращает !(*this == Other)
```

<a id="sym-379650"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1856 · function

```
uint32 GetTypeHash(const FVersionedNiagaraEmitterWeakPtr & Item)
```

Возвращает результат GetTypeHash с аргументами Item.Emitter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1856–1859

```
1858 Возвращает GetTypeHash(Item.Emitter)
```

<a id="sym-379651"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1866 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

AST · строки 1866–1866

```
1866 Возвращает FNiagaraTypeDefinition(StaticStruct<T>())
```

<a id="sym-379652"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1869 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

AST · строки 1869–1869

```
1869 Возвращает FNiagaraTypeDefinition(StaticStruct<T>())
```

<a id="sym-379653"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1873 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

AST · строки 1873–1876

```
1875 Возвращает FNiagaraTypeDefinition(StaticEnum<T>())
```

<a id="sym-379654"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1879 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

AST · строки 1879–1882

```
1881 Возвращает FNiagaraTypeDefinition(StaticEnum<T>())
```

<a id="sym-379655"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1884 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetBoolDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1884–1884

```
1884 Возвращает FNiagaraTypeDefinition::GetBoolDef()
```

<a id="sym-379656"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1885 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetBoolDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1885–1885

```
1885 Возвращает FNiagaraTypeDefinition::GetBoolDef()
```

<a id="sym-379657"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1886 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetIntDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1886–1886

```
1886 Возвращает FNiagaraTypeDefinition::GetIntDef()
```

<a id="sym-379658"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1887 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeHelper::GetDoubleDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1887–1887

```
1887 Возвращает FNiagaraTypeHelper::GetDoubleDef()
```

<a id="sym-379659"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1888 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeHelper::GetDoubleDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1888–1888

```
1888 Возвращает FNiagaraTypeHelper::GetDoubleDef()
```

<a id="sym-379660"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1889 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeHelper::GetVector2DDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1889–1889

```
1889 Возвращает FNiagaraTypeHelper::GetVector2DDef()
```

<a id="sym-379661"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1890 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeHelper::GetVectorDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1890–1890

```
1890 Возвращает FNiagaraTypeHelper::GetVectorDef()
```

<a id="sym-379662"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1891 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeHelper::GetVector4Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1891–1891

```
1891 Возвращает FNiagaraTypeHelper::GetVector4Def()
```

<a id="sym-379663"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1892 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeHelper::GetQuatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1892–1892

```
1892 Возвращает FNiagaraTypeHelper::GetQuatDef()
```

<a id="sym-379664"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1893 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetPositionDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1893–1893

```
1893 Возвращает FNiagaraTypeDefinition::GetPositionDef()
```

<a id="sym-379665"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1894 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetColorDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1894–1894

```
1894 Возвращает FNiagaraTypeDefinition::GetColorDef()
```

<a id="sym-379666"></a>

## FNiagaraTypeHelper::GetTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1895 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetIDDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1895–1895

```
1895 Возвращает FNiagaraTypeDefinition::GetIDDef()
```

<a id="sym-379667"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1898 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetBoolDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1898–1898

```
1898 Возвращает FNiagaraTypeDefinition::GetBoolDef()
```

<a id="sym-379668"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1899 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetBoolDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1899–1899

```
1899 Возвращает FNiagaraTypeDefinition::GetBoolDef()
```

<a id="sym-379669"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1900 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetIntDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1900–1900

```
1900 Возвращает FNiagaraTypeDefinition::GetIntDef()
```

<a id="sym-379670"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1901 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetFloatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1901–1901

```
1901 Возвращает FNiagaraTypeDefinition::GetFloatDef()
```

<a id="sym-379671"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1902 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetFloatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1902–1902

```
1902 Возвращает FNiagaraTypeDefinition::GetFloatDef()
```

<a id="sym-379672"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1903 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetVec2Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1903–1903

```
1903 Возвращает FNiagaraTypeDefinition::GetVec2Def()
```

<a id="sym-379673"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1904 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetVec3Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1904–1904

```
1904 Возвращает FNiagaraTypeDefinition::GetVec3Def()
```

<a id="sym-379674"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1905 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetVec4Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1905–1905

```
1905 Возвращает FNiagaraTypeDefinition::GetVec4Def()
```

<a id="sym-379675"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1906 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetQuatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1906–1906

```
1906 Возвращает FNiagaraTypeDefinition::GetQuatDef()
```

<a id="sym-379676"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1907 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetVec3Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1907–1907

```
1907 Возвращает FNiagaraTypeDefinition::GetVec3Def()
```

<a id="sym-379677"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1908 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetColorDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1908–1908

```
1908 Возвращает FNiagaraTypeDefinition::GetColorDef()
```

<a id="sym-379678"></a>

## FNiagaraTypeHelper::GetSimTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraTypes.h, строка 1909 · function

```
FNiagaraTypeDefinition FNiagaraTypeHelper::GetSimTypeDef()
```

Возвращает результат FNiagaraTypeDefinition::GetIDDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1909–1909

```
1909 Возвращает FNiagaraTypeDefinition::GetIDDef()
```

<a id="sym-379679"></a>

## FNiagaraUserRedirectionParameterStore::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 16 · prototype

```
FNiagaraUserRedirectionParameterStore::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379680"></a>

## FNiagaraUserRedirectionParameterStore::FNiagaraUserRedirectionParameterStore

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 19 · prototype

```
FNiagaraUserRedirectionParameterStore::FNiagaraUserRedirectionParameterStore(const FNiagaraParameterStore & Other)
```

[Разбор связанной реализации](symbols-0376.md#sym-375548)

<a id="sym-379681"></a>

## FNiagaraUserRedirectionParameterStore::operator =

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 20 · prototype

```
FNiagaraUserRedirectionParameterStore & FNiagaraUserRedirectionParameterStore::operator =(const FNiagaraParameterStore & Other)
```

[Разбор связанной реализации](symbols-0376.md#sym-375549)

<a id="sym-379682"></a>

## FNiagaraUserRedirectionParameterStore::~FNiagaraUserRedirectionParameterStore

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 22 · prototype

```
FNiagaraUserRedirectionParameterStore::~FNiagaraUserRedirectionParameterStore()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379683"></a>

## FNiagaraUserRedirectionParameterStore::RecreateRedirections

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 24 · prototype

```
void FNiagaraUserRedirectionParameterStore::RecreateRedirections()
```

[Разбор связанной реализации](symbols-0376.md#sym-375553)

<a id="sym-379684"></a>

## FNiagaraUserRedirectionParameterStore::RedirectUserVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 29 · prototype

```
bool FNiagaraUserRedirectionParameterStore::RedirectUserVariable(FNiagaraVariableBase & UserVar) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375554)

Комментарий исходника

```
If necessary it will replace the supplied variable with the fully qualified namespace (User.) appropriate for a user variable.
Will return false if the variable wasn't able to be converted into a valid user namespaced variable.
```

<a id="sym-379685"></a>

## FNiagaraUserRedirectionParameterStore::GetUserParameters

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 32 · function

```
void FNiagaraUserRedirectionParameterStore::GetUserParameters(TArray<FNiagaraVariable> & OutParameters) const
```

Возвращает результат UserParameterRedirects.GenerateKeyArray с аргументами OutParameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает UserParameterRedirects.GenerateKeyArray(OutParameters)
```

<a id="sym-379686"></a>

## FNiagaraUserRedirectionParameterStore::FindParameterOffset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 35 · function

```
const int32 * FNiagaraUserRedirectionParameterStore::FindParameterOffset(const FNiagaraVariableBase & Parameter,bool IgnoreType=false) const
```

AST · строки 35–53

```
37 Если (IgnoreType)
39   Цикл — for (auto it = UserParameterRedirects.CreateConstIterator(); it; ++it)
41     Если (it->Key.GetName() == Parameter.GetName())
43       Возвращает FNiagaraParameterStore::FindParameterOffset(it->Value)
46   Возвращает FNiagaraParameterStore::FindParameterOffset(Parameter, IgnoreType)
48 Иначе
50   Объявляет — const FNiagaraVariable* Redirection = UserParameterRedirects.Find(Parameter);
51   Возвращает FNiagaraParameterStore::FindParameterOffset(Redirection ? *Redirection : Parameter)
```

<a id="sym-379687"></a>

## FNiagaraUserRedirectionParameterStore::FindParameterVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 55 · function

```
const FNiagaraVariableWithOffset * FNiagaraUserRedirectionParameterStore::FindParameterVariable(const FNiagaraVariable & Parameter,bool IgnoreType=false) const
```

AST · строки 55–73

```
57 Если (IgnoreType)
59   Цикл — for (auto it = UserParameterRedirects.CreateConstIterator(); it; ++it)
61     Если (it->Key.GetName() == Parameter.GetName())
63       Возвращает FNiagaraParameterStore::FindParameterVariable(it->Value)
66   Возвращает FNiagaraParameterStore::FindParameterVariable(Parameter, IgnoreType)
68 Иначе
70   Объявляет — const FNiagaraVariable* Redirection = UserParameterRedirects.Find(Parameter);
71   Возвращает FNiagaraParameterStore::FindParameterVariable(Redirection ? *Redirection : Parameter)
```

<a id="sym-379688"></a>

## FNiagaraUserRedirectionParameterStore::AddParameter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 75 · prototype

```
bool FNiagaraUserRedirectionParameterStore::AddParameter(const FNiagaraVariable & Param,bool bInitialize=true,bool bTriggerRebind=true,int32 * OutOffset=nullptr)
```

[Разбор связанной реализации](symbols-0376.md#sym-375555)

<a id="sym-379689"></a>

## FNiagaraUserRedirectionParameterStore::RemoveParameter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 76 · prototype

```
bool FNiagaraUserRedirectionParameterStore::RemoveParameter(const FNiagaraVariableBase & InVar)
```

[Разбор связанной реализации](symbols-0376.md#sym-375557)

<a id="sym-379690"></a>

## FNiagaraUserRedirectionParameterStore::InitFromSource

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 77 · prototype

```
void FNiagaraUserRedirectionParameterStore::InitFromSource(const FNiagaraParameterStore * SrcStore,bool bNotifyAsDirty)
```

[Разбор связанной реализации](symbols-0376.md#sym-375558)

<a id="sym-379691"></a>

## FNiagaraUserRedirectionParameterStore::Empty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 78 · prototype

```
void FNiagaraUserRedirectionParameterStore::Empty(bool bClearBindings=true)
```

[Разбор связанной реализации](symbols-0376.md#sym-375559)

<a id="sym-379692"></a>

## FNiagaraUserRedirectionParameterStore::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 79 · prototype

```
void FNiagaraUserRedirectionParameterStore::Reset(bool bClearBindings=true)
```

[Разбор связанной реализации](symbols-0376.md#sym-375560)

<a id="sym-379693"></a>

## FNiagaraUserRedirectionParameterStore::SetPositionParameterValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 80 · prototype

```
bool FNiagaraUserRedirectionParameterStore::SetPositionParameterValue(const FVector & InValue,const FName & ParamName,bool bAdd=false)
```

[Разбор связанной реализации](symbols-0376.md#sym-375561)

<a id="sym-379694"></a>

## FNiagaraUserRedirectionParameterStore::GetPositionParameterValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 81 · prototype

```
const FVector * FNiagaraUserRedirectionParameterStore::GetPositionParameterValue(const FName & ParamName) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375562)

<a id="sym-379695"></a>

## FNiagaraUserRedirectionParameterStore::ConvertParameterType

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 84 · prototype

```
void FNiagaraUserRedirectionParameterStore::ConvertParameterType(const FNiagaraVariable & ExistingParam,const FNiagaraTypeDefinition & NewType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375563)

<a id="sym-379696"></a>

## FNiagaraUserRedirectionParameterStore::SanityCheckData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 87 · prototype

```
void FNiagaraUserRedirectionParameterStore::SanityCheckData(bool bInitInterfaces=true)
```

[Разбор связанной реализации](symbols-0376.md#sym-375556)

<a id="sym-379697"></a>

## FNiagaraUserRedirectionParameterStore::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 91 · prototype

```
bool FNiagaraUserRedirectionParameterStore::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0376.md#sym-375564)

Комментарий исходника

```
Used to upgrade a serialized FNiagaraParameterStore property to our own struct
```

<a id="sym-379698"></a>

## FNiagaraUserRedirectionParameterStore::MakeUserVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 94 · prototype

```
void FNiagaraUserRedirectionParameterStore::MakeUserVariable(FNiagaraVariableBase & InVar)
```

[Разбор связанной реализации](symbols-0376.md#sym-375551)

Комментарий исходника

```
Turn the input NiagaraVariable into the User namespaced version if needed, independent of whether or not it is in a redirection table.
```

<a id="sym-379699"></a>

## FNiagaraUserRedirectionParameterStore::IsUserParameter

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 95 · prototype

```
bool FNiagaraUserRedirectionParameterStore::IsUserParameter(const FNiagaraVariableBase & InVar)
```

[Разбор связанной реализации](symbols-0376.md#sym-375550)

<a id="sym-379700"></a>

## FNiagaraUserRedirectionParameterStore::GetUserRedirection

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraUserRedirectionParameterStore.h, строка 102 · prototype

```
FNiagaraVariable FNiagaraUserRedirectionParameterStore::GetUserRedirection(const FNiagaraVariable & InVar) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375552)

<a id="sym-379701"></a>

## FNiagaraInputConditionMetadata::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 17 · prototype

```
FNiagaraInputConditionMetadata::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379702"></a>

## FNiagaraInputParameterCustomization::MakeFromProperty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 172 · prototype

```
FNiagaraInputParameterCustomization FNiagaraInputParameterCustomization::MakeFromProperty(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0376.md#sym-375594)

Комментарий исходника

```
Maps existing property tags as best it can to a customization object
```

<a id="sym-379703"></a>

## FNiagaraVariableMetaData::FNiagaraVariableMetaData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 218 · function

```
GENERATED_USTRUCT_BODY () FNiagaraVariableMetaData::FNiagaraVariableMetaData()
```

AST · строки 218–229

```
219 Инициализирует — : bAdvancedDisplay(false) , bDisplayInOverviewStack(false) , InlineParameterSortPriority(0) , bOverrideColor(false) , InlineParameterColorOverride(FLinearColor(ForceInit)) , bEnableBoolOverride(false) , bInlineEditConditionToggle(false) , bIsStaticSwitch_DEPRECATED(false) , StaticSwitchDefaultValue_DEPRECATED(0) , EditorSortPriority_DEPRECATED(0)
229 Пустое тело функции.
```

<a id="sym-379704"></a>

## FNiagaraVariableMetaData::GetIsStaticSwitch_DEPRECATED

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 287 · function

```
bool FNiagaraVariableMetaData::GetIsStaticSwitch_DEPRECATED() const
```

AST · строки 287–287

```
287 Возвращает bIsStaticSwitch_DEPRECATED
```

<a id="sym-379705"></a>

## FNiagaraVariableMetaData::GetStaticSwitchDefaultValue_DEPRECATED

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 289 · function

```
int32 FNiagaraVariableMetaData::GetStaticSwitchDefaultValue_DEPRECATED() const
```

AST · строки 289–289

```
289 Возвращает StaticSwitchDefaultValue_DEPRECATED
```

<a id="sym-379706"></a>

## FNiagaraVariableMetaData::GetEditorSortPriority_DEPRECATED

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 291 · function

```
int32 FNiagaraVariableMetaData::GetEditorSortPriority_DEPRECATED() const
```

AST · строки 291–291

```
291 Возвращает EditorSortPriority_DEPRECATED
```

<a id="sym-379707"></a>

## FNiagaraVariableMetaData::GetCategoryName_DEPRECATED

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 293 · function

```
FText FNiagaraVariableMetaData::GetCategoryName_DEPRECATED() const
```

AST · строки 293–293

```
293 Возвращает CategoryName_DEPRECATED
```

<a id="sym-379708"></a>

## FNiagaraVariableMetaData::GetParentAttribute_DEPRECATED

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 295 · function

```
FName FNiagaraVariableMetaData::GetParentAttribute_DEPRECATED() const
```

AST · строки 295–295

```
295 Возвращает ParentAttribute_DEPRECATED
```

<a id="sym-379709"></a>

## FNiagaraVariableMetaData::CopyUserEditableMetaData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 298 · prototype

```
void FNiagaraVariableMetaData::CopyUserEditableMetaData(const FNiagaraVariableMetaData & OtherMetaData)
```

[Разбор связанной реализации](symbols-0376.md#sym-375595)

Комментарий исходника

```
Copies all the properties that are marked as editable for the user (e.g. EditAnywhere).
```

<a id="sym-379710"></a>

## FNiagaraVariableMetaData::GetVariableGuid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 300 · function

```
FGuid FNiagaraVariableMetaData::GetVariableGuid() const
```

AST · строки 300–300

```
300 Возвращает VariableGuid
```

<a id="sym-379711"></a>

## FNiagaraVariableMetaData::SetVariableGuid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 303 · function

```
void FNiagaraVariableMetaData::SetVariableGuid(const FGuid & InVariableGuid)
```

Выполняет присваивание VariableGuid из InVariableGuid. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 303–303

```
303 Записывает в VariableGuid значение InVariableGuid
```

<a id="sym-379712"></a>

## FNiagaraVariableMetaData::CreateNewGuid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariableMetaData.h, строка 304 · function

```
void FNiagaraVariableMetaData::CreateNewGuid()
```

AST · строки 304–304

```
304 Записывает в VariableGuid значение FGuid::NewGuid()
```

<a id="sym-379713"></a>

## FNiagaraVariant::FNiagaraVariant

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 27 · prototype

```
FNiagaraVariant::FNiagaraVariant()
```

[Разбор связанной реализации](symbols-0376.md#sym-375596)

<a id="sym-379714"></a>

## FNiagaraVariant::FNiagaraVariant

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 29 · prototype

```
FNiagaraVariant::FNiagaraVariant(const FNiagaraVariant &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379715"></a>

## FNiagaraVariant::operator =

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 30 · prototype

```
FNiagaraVariant & FNiagaraVariant::operator =(const FNiagaraVariant &)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-379716"></a>

## FNiagaraVariant::FNiagaraVariant

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 31 · prototype

```
FNiagaraVariant::FNiagaraVariant(UNiagaraDataInterface * InDataInterface)
```

[Разбор связанной реализации](symbols-0376.md#sym-375598)

<a id="sym-379717"></a>

## FNiagaraVariant::FNiagaraVariant

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 32 · prototype

```
FNiagaraVariant::FNiagaraVariant(TObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-0376.md#sym-375597)

<a id="sym-379718"></a>

## FNiagaraVariant::FNiagaraVariant

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 33 · prototype

```
FNiagaraVariant::FNiagaraVariant(const TArray<uint8> & InBytes)
```

[Разбор связанной реализации](symbols-0376.md#sym-375599)

<a id="sym-379719"></a>

## FNiagaraVariant::FNiagaraVariant

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 34 · prototype

```
FNiagaraVariant::FNiagaraVariant(const void * InBytes,int32 Size)
```

[Разбор связанной реализации](symbols-0376.md#sym-375600)

<a id="sym-379720"></a>

## FNiagaraVariant::Reset

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 36 · prototype

```
void FNiagaraVariant::Reset()
```

[Разбор связанной реализации](symbols-0376.md#sym-375602)

<a id="sym-379721"></a>

## FNiagaraVariant::GetUObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 38 · prototype

```
TObjectPtr<UObject> FNiagaraVariant::GetUObject() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375603)

<a id="sym-379722"></a>

## FNiagaraVariant::SetUObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 39 · prototype

```
void FNiagaraVariant::SetUObject(TObjectPtr<UObject> InObject)
```

[Разбор связанной реализации](symbols-0376.md#sym-375604)

<a id="sym-379723"></a>

## FNiagaraVariant::GetDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 41 · prototype

```
UNiagaraDataInterface * FNiagaraVariant::GetDataInterface() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375605)

<a id="sym-379724"></a>

## FNiagaraVariant::SetDataInterface

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 42 · prototype

```
void FNiagaraVariant::SetDataInterface(UNiagaraDataInterface * InDataInterface)
```

[Разбор связанной реализации](symbols-0376.md#sym-375606)

<a id="sym-379725"></a>

## FNiagaraVariant::AllocateBytes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 44 · prototype

```
void FNiagaraVariant::AllocateBytes(int32 InCount)
```

[Разбор связанной реализации](symbols-0376.md#sym-375607)

<a id="sym-379726"></a>

## FNiagaraVariant::SetBytes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 45 · prototype

```
void FNiagaraVariant::SetBytes(const uint8 * InBytes,int32 InCount)
```

[Разбор связанной реализации](symbols-0376.md#sym-375608)

<a id="sym-379727"></a>

## FNiagaraVariant::GetBytes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 46 · prototype

```
uint8 * FNiagaraVariant::GetBytes() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375609)

<a id="sym-379728"></a>

## FNiagaraVariant::GetNumBytes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 47 · prototype

```
int32 FNiagaraVariant::GetNumBytes() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375610)

<a id="sym-379729"></a>

## FNiagaraVariant::GetBytesValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 49 · prototype

```
T FNiagaraVariant::GetBytesValue(const FNiagaraTypeDefinition & Type) const
```

[Разбор связанной реализации](symbols-0380.md#sym-379737)

<a id="sym-379730"></a>

## FNiagaraVariant::SetBytesValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 50 · prototype

```
void FNiagaraVariant::SetBytesValue(const FNiagaraTypeDefinition & Type,const T & Value)
```

[Разбор связанной реализации](symbols-0380.md#sym-379738)

<a id="sym-379731"></a>

## FNiagaraVariant::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 52 · prototype

```
bool FNiagaraVariant::IsValid(const FNiagaraTypeDefinition & Type) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375601)

<a id="sym-379732"></a>

## FNiagaraVariant::IsValid

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 54 · function

```
bool FNiagaraVariant::IsValid() const
```

Результат определяет оператор != для левого операнда CurrentMode и правого операнда ENiagaraVariantMode::None.

AST · строки 54–54

```
54 Возвращает CurrentMode != ENiagaraVariantMode::None
```

<a id="sym-379733"></a>

## FNiagaraVariant::GetMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 55 · function

```
ENiagaraVariantMode FNiagaraVariant::GetMode() const
```

AST · строки 55–55

```
55 Возвращает CurrentMode
```

<a id="sym-379734"></a>

## FNiagaraVariant::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 57 · prototype

```
bool FNiagaraVariant::operator ==(const FNiagaraVariant & Other) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375611)

<a id="sym-379735"></a>

## FNiagaraVariant::operator !=

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 58 · prototype

```
bool FNiagaraVariant::operator !=(const FNiagaraVariant & Other) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375612)

<a id="sym-379736"></a>

## FNiagaraVariant::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 60 · prototype

```
bool FNiagaraVariant::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375613)

<a id="sym-379737"></a>

## FNiagaraVariant::GetBytesValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 76 · function

```
T FNiagaraVariant::GetBytesValue(const FNiagaraTypeDefinition & Type) const
```

AST · строки 76–86

```
78 Если (IsValid(Type))
80   Вызывает check(sizeof(T) == Type.GetSize())
81   Объявляет — T Value;
82   Вызывает FMemory::Memcpy(&Value, Bytes.GetData(), sizeof(T))
83   Возвращает Value
85 Возвращает T()
```

<a id="sym-379738"></a>

## FNiagaraVariant::SetBytesValue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVariant.h, строка 88 · function

```
void FNiagaraVariant::SetBytesValue(const FNiagaraTypeDefinition & Type,const T & Value)
```

AST · строки 88–93

```
90 Вызывает check(sizeof(T) == Type.GetSize())
91 Вызывает AllocateBytes(sizeof(T))
92 Вызывает FMemory::Memcpy(Bytes.GetData(), &Value, sizeof(T))
```

<a id="sym-379739"></a>

## UNiagaraVersionUpgradeBase::ConvertScript

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVersionUpgradeBase.h, строка 28 · function

```
bool UNiagaraVersionUpgradeBase::ConvertScript(const NiagaraVersionUpgrade::ScriptInputs & OldInputs,NiagaraVersionUpgrade::ScriptInputs & NewInputs,FText & OutMessage)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 28–28

```
28 Возвращает true
```

<a id="sym-379740"></a>

## UNiagaraVolumeRendererProperties::UNiagaraVolumeRendererProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 39 · prototype

```
UNiagaraVolumeRendererProperties::UNiagaraVolumeRendererProperties()
```

[Разбор связанной реализации](symbols-0376.md#sym-375645)

<a id="sym-379741"></a>

## UNiagaraVolumeRendererProperties::PostLoad

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 42 · prototype

```
void UNiagaraVolumeRendererProperties::PostLoad()
```

[Разбор связанной реализации](symbols-0376.md#sym-375646)

Комментарий исходника

```
UObject Interface
```

<a id="sym-379742"></a>

## UNiagaraVolumeRendererProperties::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 43 · prototype

```
void UNiagaraVolumeRendererProperties::PostInitProperties()
```

[Разбор связанной реализации](symbols-0376.md#sym-375647)

<a id="sym-379743"></a>

## UNiagaraVolumeRendererProperties::Serialize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 44 · prototype

```
void UNiagaraVolumeRendererProperties::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0376.md#sym-375648)

<a id="sym-379744"></a>

## UNiagaraVolumeRendererProperties::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 46 · prototype

```
void UNiagaraVolumeRendererProperties::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0376.md#sym-375649)

<a id="sym-379745"></a>

## UNiagaraVolumeRendererProperties::InitCDOPropertiesAfterModuleStartup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 50 · prototype

```
void UNiagaraVolumeRendererProperties::InitCDOPropertiesAfterModuleStartup()
```

[Разбор связанной реализации](symbols-0376.md#sym-375650)

<a id="sym-379746"></a>

## UNiagaraVolumeRendererProperties::CreateEmitterRenderer

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 53 · prototype

```
FNiagaraRenderer * UNiagaraVolumeRendererProperties::CreateEmitterRenderer(ERHIFeatureLevel::Type FeatureLevel,const FNiagaraEmitterInstance * Emitter,const FNiagaraSystemInstanceController & InController)
```

[Разбор связанной реализации](symbols-0376.md#sym-375651)

Комментарий исходника

```
~ UNiagaraRendererProperties interface
```

<a id="sym-379747"></a>

## UNiagaraVolumeRendererProperties::CreateBoundsCalculator

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 54 · prototype

```
class:FNiagaraBoundsCalculator * UNiagaraVolumeRendererProperties::CreateBoundsCalculator()
```

[Разбор связанной реализации](symbols-0376.md#sym-375652)

<a id="sym-379748"></a>

## UNiagaraVolumeRendererProperties::GetUsedMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 55 · prototype

```
void UNiagaraVolumeRendererProperties::GetUsedMaterials(const FNiagaraEmitterInstance * InEmitter,TArray<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375653)

<a id="sym-379749"></a>

## UNiagaraVolumeRendererProperties::IsSimTargetSupported

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 56 · function

```
bool UNiagaraVolumeRendererProperties::IsSimTargetSupported(ENiagaraSimTarget InSimTarget) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-379750"></a>

## UNiagaraVolumeRendererProperties::GetOptionalAttributes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 58 · prototype

```
const TArray<FNiagaraVariable> & UNiagaraVolumeRendererProperties::GetOptionalAttributes()
```

[Разбор связанной реализации](symbols-0376.md#sym-375657)

<a id="sym-379751"></a>

## UNiagaraVolumeRendererProperties::GetRendererTooltipWidgets

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 59 · prototype

```
void UNiagaraVolumeRendererProperties::GetRendererTooltipWidgets(const FNiagaraEmitterInstance * InEmitter,TArray<TSharedPtr<SWidget>> & OutWidgets,TSharedPtr<FAssetThumbnailPool> InThumbnailPool) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375658)

<a id="sym-379752"></a>

## UNiagaraVolumeRendererProperties::GetRendererFeedback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 60 · prototype

```
void UNiagaraVolumeRendererProperties::GetRendererFeedback(const FVersionedNiagaraEmitter & InEmitter,TArray<FNiagaraRendererFeedback> & OutErrors,TArray<FNiagaraRendererFeedback> & OutWarnings,TArray<FNiagaraRendererFeedback> & OutInfo) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375659)

<a id="sym-379753"></a>

## UNiagaraVolumeRendererProperties::GetBoundAttributes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 61 · prototype

```
TArray<FNiagaraVariable> UNiagaraVolumeRendererProperties::GetBoundAttributes() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375660)

<a id="sym-379754"></a>

## UNiagaraVolumeRendererProperties::RenameVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 62 · prototype

```
void UNiagaraVolumeRendererProperties::RenameVariable(const FNiagaraVariableBase & OldVariable,const FNiagaraVariableBase & NewVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

[Разбор связанной реализации](symbols-0376.md#sym-375661)

<a id="sym-379755"></a>

## UNiagaraVolumeRendererProperties::RemoveVariable

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 63 · prototype

```
void UNiagaraVolumeRendererProperties::RemoveVariable(const FNiagaraVariableBase & OldVariable,const FVersionedNiagaraEmitterBase & InEmitter)
```

[Разбор связанной реализации](symbols-0376.md#sym-375662)

<a id="sym-379756"></a>

## UNiagaraVolumeRendererProperties::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 65 · prototype

```
void UNiagaraVolumeRendererProperties::CacheFromCompiledData(const FNiagaraDataSetCompiledData * CompiledData)
```

[Разбор связанной реализации](symbols-0376.md#sym-375654)

<a id="sym-379757"></a>

## UNiagaraVolumeRendererProperties::UpdateSourceModeDerivates

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 66 · prototype

```
void UNiagaraVolumeRendererProperties::UpdateSourceModeDerivates(ENiagaraRendererSourceDataMode InSourceMode,bool bFromPropertyEdit=false)
```

[Разбор связанной реализации](symbols-0376.md#sym-375655)

<a id="sym-379758"></a>

## UNiagaraVolumeRendererProperties::GetCurrentSourceMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 67 · function

```
ENiagaraRendererSourceDataMode UNiagaraVolumeRendererProperties::GetCurrentSourceMode() const
```

AST · строки 67–67

```
67 Возвращает SourceMode
```

<a id="sym-379759"></a>

## UNiagaraVolumeRendererProperties::PopulateRequiredBindings

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 68 · prototype

```
bool UNiagaraVolumeRendererProperties::PopulateRequiredBindings(FNiagaraParameterStore & InParameterStore)
```

[Разбор связанной реализации](symbols-0376.md#sym-375656)

<a id="sym-379760"></a>

## UNiagaraVolumeRendererProperties::NeedsMIDsForMaterials

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 69 · function

```
bool UNiagaraVolumeRendererProperties::NeedsMIDsForMaterials() const
```

Возвращает результат MaterialParameters.HasAnyBindings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает MaterialParameters.HasAnyBindings()
```

<a id="sym-379761"></a>

## UNiagaraVolumeRendererProperties::UseHeterogeneousVolumes

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 70 · function

```
bool UNiagaraVolumeRendererProperties::UseHeterogeneousVolumes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-379762"></a>

## UNiagaraVolumeRendererProperties::UpdateMICs

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 73 · prototype

```
void UNiagaraVolumeRendererProperties::UpdateMICs()
```

[Разбор связанной реализации](symbols-0376.md#sym-375663)

<a id="sym-379763"></a>

## UNiagaraVolumeRendererProperties::GetDefaultVolumeRotation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 75 · function

```
FQuat4f UNiagaraVolumeRendererProperties::GetDefaultVolumeRotation()
```

AST · строки 75–75

```
75 Возвращает FQuat4f::Identity
```

<a id="sym-379764"></a>

## UNiagaraVolumeRendererProperties::GetDefaultVolumeScale

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 76 · function

```
FVector3f UNiagaraVolumeRendererProperties::GetDefaultVolumeScale()
```

Возвращает результат FVector3f с аргументами 1.0f, 1.0f, 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает FVector3f(1.0f, 1.0f, 1.0f)
```

<a id="sym-379765"></a>

## UNiagaraVolumeRendererProperties::GetDefaultVolumeResolutionMaxAxis

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 77 · function

```
int32 UNiagaraVolumeRendererProperties::GetDefaultVolumeResolutionMaxAxis()
```

AST · строки 77–77

```
77 Возвращает 0
```

<a id="sym-379766"></a>

## UNiagaraVolumeRendererProperties::GetDefaultVolumeWorldSpaceSize

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 78 · function

```
FVector3f UNiagaraVolumeRendererProperties::GetDefaultVolumeWorldSpaceSize()
```

AST · строки 78–78

```
78 Возвращает FVector3f::ZeroVector
```

<a id="sym-379767"></a>

## UNiagaraVolumeRendererProperties::GetDefaultStepFactor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 79 · function

```
float UNiagaraVolumeRendererProperties::GetDefaultStepFactor()
```

AST · строки 79–79

```
79 Возвращает 1.0f
```

<a id="sym-379768"></a>

## UNiagaraVolumeRendererProperties::GetDefaultShadowStepFactor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 80 · function

```
float UNiagaraVolumeRendererProperties::GetDefaultShadowStepFactor()
```

AST · строки 80–80

```
80 Возвращает 2.0f
```

<a id="sym-379769"></a>

## UNiagaraVolumeRendererProperties::GetDefaultShadowBiasFactor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 81 · function

```
float UNiagaraVolumeRendererProperties::GetDefaultShadowBiasFactor()
```

AST · строки 81–81

```
81 Возвращает 0.5f
```

<a id="sym-379770"></a>

## UNiagaraVolumeRendererProperties::GetDefaultLightingDownsampleFactor

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraVolumeRendererProperties.h, строка 82 · function

```
float UNiagaraVolumeRendererProperties::GetDefaultLightingDownsampleFactor()
```

AST · строки 82–82

```
82 Возвращает 2.0f
```

<a id="sym-379771"></a>

## FNiagaraWorldManagerTickFunction::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 50 · prototype

```
FNiagaraWorldManagerTickFunction::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-379772"></a>

## FNiagaraWorldManagerTickFunction::DiagnosticMessage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 54 · prototype

```
FString FNiagaraWorldManagerTickFunction::DiagnosticMessage()
```

[Разбор связанной реализации](symbols-0376.md#sym-375676)

<a id="sym-379773"></a>

## FNiagaraWorldManagerTickFunction::DiagnosticContext

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 55 · prototype

```
FName FNiagaraWorldManagerTickFunction::DiagnosticContext(bool bDetailed)
```

[Разбор связанной реализации](symbols-0376.md#sym-375677)

<a id="sym-379774"></a>

## FNiagaraCachedViewInfo::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 91 · prototype

```
void FNiagaraCachedViewInfo::Init(const FWorldCachedViewInfo & WorldViewInfo)
```

[Разбор связанной реализации](symbols-0376.md#sym-375786)

<a id="sym-379775"></a>

## FNiagaraWorldManager::FNiagaraWorldManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 101 · prototype

```
FNiagaraWorldManager::FNiagaraWorldManager()
```

[Разбор связанной реализации](symbols-0376.md#sym-375680)

<a id="sym-379776"></a>

## FNiagaraWorldManager::Init

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 104 · prototype

```
void FNiagaraWorldManager::Init(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0376.md#sym-375681)

<a id="sym-379777"></a>

## FNiagaraWorldManager::OnPostWorldInit

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 106 · prototype

```
void FNiagaraWorldManager::OnPostWorldInit()
```

[Разбор связанной реализации](symbols-0376.md#sym-375682)

<a id="sym-379778"></a>

## FNiagaraWorldManager::Get

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 108 · prototype

```
FNiagaraWorldManager * FNiagaraWorldManager::Get(const UWorld * World)
```

[Разбор связанной реализации](symbols-0376.md#sym-375684)

<a id="sym-379779"></a>

## FNiagaraWorldManager::OnStartup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 109 · prototype

```
void FNiagaraWorldManager::OnStartup()
```

[Разбор связанной реализации](symbols-0376.md#sym-375685)

<a id="sym-379780"></a>

## FNiagaraWorldManager::OnShutdown

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 110 · prototype

```
void FNiagaraWorldManager::OnShutdown()
```

[Разбор связанной реализации](symbols-0376.md#sym-375688)

<a id="sym-379781"></a>

## FNiagaraWorldManager::OnComputeDispatchInterfaceDestroyed

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 113 · prototype

```
void FNiagaraWorldManager::OnComputeDispatchInterfaceDestroyed(class FNiagaraGpuComputeDispatchInterface * InComputeDispatchInterface)
```

[Разбор связанной реализации](symbols-0376.md#sym-375723)

Комментарий исходника

```
Gamethread callback to cleanup references to the given ComputeDispatchInterface before it gets deleted on the renderthread.
```

<a id="sym-379782"></a>

## FNiagaraWorldManager::DestroyAllSystemSimulations

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 115 · prototype

```
void FNiagaraWorldManager::DestroyAllSystemSimulations(class UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0376.md#sym-375724)

<a id="sym-379783"></a>

## FNiagaraWorldManager::AddReferencedObjects

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 118 · prototype

```
void FNiagaraWorldManager::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0376.md#sym-375689)

Комментарий исходника

```
~ GCObject Interface
```

<a id="sym-379784"></a>

## FNiagaraWorldManager::GetReferencerName

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 119 · prototype

```
FString FNiagaraWorldManager::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375690)

<a id="sym-379785"></a>

## FNiagaraWorldManager::TickParameterCollections

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 123 · prototype

```
void FNiagaraWorldManager::TickParameterCollections()
```

[Разбор связанной реализации](symbols-0376.md#sym-375692)

<a id="sym-379786"></a>

## FNiagaraWorldManager::GetParameterCollection

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 125 · prototype

```
UNiagaraParameterCollectionInstance * FNiagaraWorldManager::GetParameterCollection(UNiagaraParameterCollection * Collection)
```

[Разбор связанной реализации](symbols-0376.md#sym-375693)

<a id="sym-379787"></a>

## FNiagaraWorldManager::CleanupParameterCollections

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 126 · prototype

```
void FNiagaraWorldManager::CleanupParameterCollections()
```

[Разбор связанной реализации](symbols-0376.md#sym-375694)

<a id="sym-379788"></a>

## FNiagaraWorldManager::GetSystemSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 128 · prototype

```
FNiagaraSystemSimulationRef FNiagaraWorldManager::GetSystemSimulation(ETickingGroup TickGroup,UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0376.md#sym-375695)

<a id="sym-379789"></a>

## FNiagaraWorldManager::DestroySystemSimulation

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 129 · prototype

```
void FNiagaraWorldManager::DestroySystemSimulation(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0376.md#sym-375696)

<a id="sym-379790"></a>

## FNiagaraWorldManager::DestroySystemInstance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 130 · prototype

```
void FNiagaraWorldManager::DestroySystemInstance(FNiagaraSystemInstancePtr & InPtr)
```

[Разбор связанной реализации](symbols-0376.md#sym-375697)

<a id="sym-379791"></a>

## FNiagaraWorldManager::OnSystemPostChange

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 133 · prototype

```
void FNiagaraWorldManager::OnSystemPostChange(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0376.md#sym-375698)

<a id="sym-379792"></a>

## FNiagaraWorldManager::MarkSimulationForPostActorWork

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 136 · prototype

```
void FNiagaraWorldManager::MarkSimulationForPostActorWork(FNiagaraSystemSimulation * SystemSimulation)
```

[Разбор связанной реализации](symbols-0376.md#sym-375741)

<a id="sym-379793"></a>

## FNiagaraWorldManager::MarkSimulationsForEndOfFrameWait

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 137 · prototype

```
void FNiagaraWorldManager::MarkSimulationsForEndOfFrameWait(FNiagaraSystemSimulation * SystemSimulation)
```

[Разбор связанной реализации](symbols-0376.md#sym-375743)

<a id="sym-379794"></a>

## FNiagaraWorldManager::TickStart

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 140 · prototype

```
void FNiagaraWorldManager::TickStart(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375734)

Комментарий исходника

```
Called at the very beginning of world ticking, even when paused.
```

<a id="sym-379795"></a>

## FNiagaraWorldManager::TickEnd

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 143 · prototype

```
void FNiagaraWorldManager::TickEnd(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375736)

Комментарий исходника

```
Called at the very end of world ticking, even when paused.
```

<a id="sym-379796"></a>

## FNiagaraWorldManager::Tick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 145 · prototype

```
void FNiagaraWorldManager::Tick(ENiagaraWorldManagerTickPass TickPass,ETickingGroup TickGroup,float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0376.md#sym-375746)

<a id="sym-379797"></a>

## FNiagaraWorldManager::ExecutePreTickWork

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 147 · prototype

```
void FNiagaraWorldManager::ExecutePreTickWork(ETickingGroup TickGroup,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375747)

<a id="sym-379798"></a>

## FNiagaraWorldManager::ExecuteSimulations

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 148 · prototype

```
void FNiagaraWorldManager::ExecuteSimulations(ENiagaraWorldManagerTickPass TickPass,ETickingGroup TickGroup,float DeltaSeconds,const FGraphEventRef & MyCompletionGraphEvent)
```

[Разбор связанной реализации](symbols-0376.md#sym-375748)

<a id="sym-379799"></a>

## FNiagaraWorldManager::ExecutePostTickWork

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 149 · prototype

```
void FNiagaraWorldManager::ExecutePostTickWork(ETickingGroup TickGroup,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375749)

<a id="sym-379800"></a>

## FNiagaraWorldManager::PreActorTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 152 · prototype

```
void FNiagaraWorldManager::PreActorTick(ELevelTick InLevelTick,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375737)

<a id="sym-379801"></a>

## FNiagaraWorldManager::PostActorTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 155 · prototype

```
void FNiagaraWorldManager::PostActorTick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375738)

Комментарий исходника

```
Called after all actor tick groups are complete.
```

<a id="sym-379802"></a>

## FNiagaraWorldManager::PreSendAllEndOfFrameUpdates

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 158 · prototype

```
void FNiagaraWorldManager::PreSendAllEndOfFrameUpdates()
```

[Разбор связанной реализации](symbols-0376.md#sym-375740)

Комментарий исходника

```
Called before we run end of frame updates, allows us to wait on async work.
```

<a id="sym-379803"></a>

## FNiagaraWorldManager::OnWorldBeginTearDown

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 160 · prototype

```
void FNiagaraWorldManager::OnWorldBeginTearDown()
```

[Разбор связанной реализации](symbols-0376.md#sym-375701)

<a id="sym-379804"></a>

## FNiagaraWorldManager::OnWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 161 · prototype

```
void FNiagaraWorldManager::OnWorldCleanup(bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0376.md#sym-375702)

<a id="sym-379805"></a>

## FNiagaraWorldManager::OnPostWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 162 · prototype

```
void FNiagaraWorldManager::OnPostWorldCleanup(bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0376.md#sym-375703)

<a id="sym-379806"></a>

## FNiagaraWorldManager::LegacyOnWorldBeginTearDown

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 165 · prototype

```
void FNiagaraWorldManager::LegacyOnWorldBeginTearDown()
```

[Разбор связанной реализации](symbols-0376.md#sym-375704)

Комментарий исходника

```
TODO: Remove - UE-347574
```

<a id="sym-379807"></a>

## FNiagaraWorldManager::LegacyOnWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 166 · prototype

```
void FNiagaraWorldManager::LegacyOnWorldCleanup(bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0376.md#sym-375705)

<a id="sym-379808"></a>

## FNiagaraWorldManager::LegacyOnPostWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 167 · prototype

```
void FNiagaraWorldManager::LegacyOnPostWorldCleanup(bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0376.md#sym-375706)

<a id="sym-379809"></a>

## FNiagaraWorldManager::PreGarbageCollect

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 169 · prototype

```
void FNiagaraWorldManager::PreGarbageCollect()
```

[Разбор связанной реализации](symbols-0376.md#sym-375707)

<a id="sym-379810"></a>

## FNiagaraWorldManager::PostReachabilityAnalysis

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 170 · prototype

```
void FNiagaraWorldManager::PostReachabilityAnalysis()
```

[Разбор связанной реализации](symbols-0376.md#sym-375708)

<a id="sym-379811"></a>

## FNiagaraWorldManager::PostGarbageCollect

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 171 · prototype

```
void FNiagaraWorldManager::PostGarbageCollect()
```

[Разбор связанной реализации](symbols-0376.md#sym-375709)

<a id="sym-379812"></a>

## FNiagaraWorldManager::PreGarbageCollectBeginDestroy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 172 · prototype

```
void FNiagaraWorldManager::PreGarbageCollectBeginDestroy()
```

[Разбор связанной реализации](symbols-0376.md#sym-375710)

<a id="sym-379813"></a>

## FNiagaraWorldManager::RefreshOwnerAllowsScalability

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 173 · prototype

```
void FNiagaraWorldManager::RefreshOwnerAllowsScalability()
```

[Разбор связанной реализации](symbols-0376.md#sym-375711)

<a id="sym-379814"></a>

## FNiagaraWorldManager::ReadGeneratedData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 176 · function

```
const T & FNiagaraWorldManager::ReadGeneratedData()
```

Границы Ctags · строки 176–179

```
178 Возвращает EditGeneratedData<T>()
```

<a id="sym-379815"></a>

## FNiagaraWorldManager::EditGeneratedData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 182 · function

```
T & FNiagaraWorldManager::EditGeneratedData()
```

Границы Ctags · строки 182–191

```
184 Объявляет — const FNDI_GeneratedData::TypeHash Hash = T::GetTypeHash();
185 Объявляет — const auto* ExistingValue = DIGeneratedData.Find(Hash);
186 Если (ExistingValue == nullptr)
188   Записывает в ExistingValue значение &DIGeneratedData.Emplace(Hash, new T())
190 Возвращает static_cast<T&>(**ExistingValue)
```

<a id="sym-379816"></a>

## FNiagaraWorldManager::GetCachedViewInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 193 · function

```
TArrayView<const FNiagaraCachedViewInfo> FNiagaraWorldManager::GetCachedViewInfo() const
```

Возвращает результат MakeArrayView с аргументами CachedViewInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает MakeArrayView(CachedViewInfo)
```

<a id="sym-379817"></a>

## FNiagaraWorldManager::GetLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 196 · prototype

```
FVector::FReal FNiagaraWorldManager::GetLODDistance(FVector Location) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375752)

Комментарий исходника

```
Returns the distance to the nearest viewpoint to the give location. Used for a distance on which to base LODs.
```

<a id="sym-379818"></a>

## FNiagaraWorldManager::GetLODDistance

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 197 · prototype

```
FVector::FReal FNiagaraWorldManager::GetLODDistance(FVector Location,TConstArrayView<FVector> ViewPoints) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375753)

<a id="sym-379819"></a>

## FNiagaraWorldManager::GetComponentPool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 199 · function

```
UNiagaraComponentPool * FNiagaraWorldManager::GetComponentPool()
```

AST · строки 199–199

```
199 Возвращает ComponentPool
```

<a id="sym-379820"></a>

## FNiagaraWorldManager::UpdateScalabilityManagers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 201 · prototype

```
void FNiagaraWorldManager::UpdateScalabilityManagers(float DeltaSeconds,bool bNewSpawnsOnly)
```

[Разбор связанной реализации](symbols-0376.md#sym-375754)

<a id="sym-379821"></a>

## FNiagaraWorldManager::DumpDetails

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 204 · prototype

```
void FNiagaraWorldManager::DumpDetails(FOutputDevice & Ar,bool bDetailed)
```

[Разбор связанной реализации](symbols-0376.md#sym-375750)

Комментарий исходника

```
Dump details about what's inside the world manager
```

<a id="sym-379822"></a>

## FNiagaraWorldManager::GetWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 206 · prototype

```
UWorld * FNiagaraWorldManager::GetWorld()
```

[Разбор связанной реализации](symbols-0376.md#sym-375751)

<a id="sym-379823"></a>

## FNiagaraWorldManager::GetWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 207 · function

```
UWorld * FNiagaraWorldManager::GetWorld() const
```

AST · строки 207–207

```
207 Возвращает World
```

<a id="sym-379824"></a>

## FNiagaraWorldManager::RegisterWithScalabilityManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 211 · prototype

```
void FNiagaraWorldManager::RegisterWithScalabilityManager(UNiagaraComponent * Component,UNiagaraEffectType * EffectType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375755)

<a id="sym-379825"></a>

## FNiagaraWorldManager::UnregisterWithScalabilityManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 212 · prototype

```
void FNiagaraWorldManager::UnregisterWithScalabilityManager(UNiagaraComponent * Component,UNiagaraEffectType * EffectType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375756)

<a id="sym-379826"></a>

## FNiagaraWorldManager::ShouldPreCull

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 215 · prototype

```
bool FNiagaraWorldManager::ShouldPreCull(UNiagaraSystem * System,UNiagaraComponent * Component)
```

[Разбор связанной реализации](symbols-0376.md#sym-375757)

Комментарий исходника

```
Should we cull an instance of this system at the passed location before it's even been spawned?
```

<a id="sym-379827"></a>

## FNiagaraWorldManager::ShouldPreCull

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 216 · prototype

```
bool FNiagaraWorldManager::ShouldPreCull(UNiagaraSystem * System,FVector Location)
```

[Разбор связанной реализации](symbols-0376.md#sym-375758)

<a id="sym-379828"></a>

## FNiagaraWorldManager::CalculateScalabilityState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 218 · prototype

```
void FNiagaraWorldManager::CalculateScalabilityState(UNiagaraSystem * System,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,UNiagaraEffectType * EffectType,UNiagaraComponent * Component,bool bIsPreCull,float WorstGlobalBudgetUse,FNiagaraScalabilityState & OutState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375760)

<a id="sym-379829"></a>

## FNiagaraWorldManager::CalculateScalabilityState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 219 · prototype

```
void FNiagaraWorldManager::CalculateScalabilityState(UNiagaraSystem * System,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,UNiagaraEffectType * EffectType,FVector Location,bool bIsPreCull,float WorstGlobalBudgetUse,FNiagaraScalabilityState & OutState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375759)

<a id="sym-379830"></a>

## FNiagaraWorldManager::SortedSignificanceCull

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 221 · prototype

```
void FNiagaraWorldManager::SortedSignificanceCull(UNiagaraEffectType * EffectType,UNiagaraComponent * Component,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,float Significance,int32 & EffectTypeInstCount,uint16 & SystemInstCount,FNiagaraScalabilityState & OutState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375762)

<a id="sym-379831"></a>

## FNiagaraWorldManager::DumpScalabilityState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 224 · prototype

```
void FNiagaraWorldManager::DumpScalabilityState()
```

[Разбор связанной реализации](symbols-0376.md#sym-375784)

<a id="sym-379832"></a>

## FNiagaraWorldManager::DestroyCullProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 227 · prototype

```
void FNiagaraWorldManager::DestroyCullProxy(UNiagaraSystem * System)
```

Реализация для этой записи пока не установлена.

<a id="sym-379833"></a>

## FNiagaraWorldManager::GetCullProxy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 228 · prototype

```
class:UNiagaraCullProxyComponent * FNiagaraWorldManager::GetCullProxy(UNiagaraComponent * Component)
```

[Разбор связанной реализации](symbols-0376.md#sym-375691)

<a id="sym-379834"></a>

## FNiagaraWorldManager::ForAllSystemSimulations

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 231 · prototype

```
void FNiagaraWorldManager::ForAllSystemSimulations(TAction Func)
```

[Разбор связанной реализации](symbols-0380.md#sym-379898)

<a id="sym-379835"></a>

## FNiagaraWorldManager::ForAllWorldManagers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 234 · prototype

```
void FNiagaraWorldManager::ForAllWorldManagers(TAction Func)
```

[Разбор связанной реализации](symbols-0380.md#sym-379899)

<a id="sym-379836"></a>

## FNiagaraWorldManager::PrimePoolForAllWorlds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 236 · prototype

```
void FNiagaraWorldManager::PrimePoolForAllWorlds(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0376.md#sym-375773)

<a id="sym-379837"></a>

## FNiagaraWorldManager::PrimePoolForAllSystems

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 237 · prototype

```
void FNiagaraWorldManager::PrimePoolForAllSystems()
```

[Разбор связанной реализации](symbols-0376.md#sym-375774)

<a id="sym-379838"></a>

## FNiagaraWorldManager::PrimePool

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 238 · prototype

```
void FNiagaraWorldManager::PrimePool(UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0376.md#sym-375775)

<a id="sym-379839"></a>

## FNiagaraWorldManager::RequestInvalidateCachedSystemScalabilityDataForAllWorlds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 240 · prototype

```
void FNiagaraWorldManager::RequestInvalidateCachedSystemScalabilityDataForAllWorlds()
```

[Разбор связанной реализации](symbols-0376.md#sym-375769)

<a id="sym-379840"></a>

## FNiagaraWorldManager::SetTickGroupPriority

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 242 · prototype

```
void FNiagaraWorldManager::SetTickGroupPriority(const int32 NiagaraTickGroupIndex,const bool bHighPriority)
```

[Разбор связанной реализации](symbols-0376.md#sym-375783)

<a id="sym-379841"></a>

## FNiagaraWorldManager::InvalidateCachedSystemScalabilityDataForAllWorlds

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 245 · prototype

```
void FNiagaraWorldManager::InvalidateCachedSystemScalabilityDataForAllWorlds()
```

[Разбор связанной реализации](symbols-0376.md#sym-375770)

<a id="sym-379842"></a>

## FNiagaraWorldManager::InvalidateCachedSystemScalabilityData

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 246 · prototype

```
void FNiagaraWorldManager::InvalidateCachedSystemScalabilityData()
```

[Разбор связанной реализации](symbols-0376.md#sym-375771)

<a id="sym-379843"></a>

## FNiagaraWorldManager::HasActiveWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 248 · prototype

```
bool FNiagaraWorldManager::HasActiveWorld() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375772)

<a id="sym-379844"></a>

## FNiagaraWorldManager::CleanupTransientObjectsAndManagers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 250 · prototype

```
void FNiagaraWorldManager::CleanupTransientObjectsAndManagers()
```

[Разбор связанной реализации](symbols-0376.md#sym-375700)

<a id="sym-379845"></a>

## FNiagaraWorldManager::SetDebugPlaybackMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 253 · function

```
void FNiagaraWorldManager::SetDebugPlaybackMode(ENiagaraDebugPlaybackMode Mode)
```

Выполняет присваивание RequestedDebugPlaybackMode из Mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–253

```
253 Записывает в RequestedDebugPlaybackMode значение Mode
```

<a id="sym-379846"></a>

## FNiagaraWorldManager::GetDebugPlaybackMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 254 · function

```
ENiagaraDebugPlaybackMode FNiagaraWorldManager::GetDebugPlaybackMode() const
```

AST · строки 254–254

```
254 Возвращает DebugPlaybackMode
```

<a id="sym-379847"></a>

## FNiagaraWorldManager::SetDebugPlaybackRate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 256 · function

```
void FNiagaraWorldManager::SetDebugPlaybackRate(float Rate)
```

AST · строки 256–256

```
256 Записывает в DebugPlaybackRate значение FMath::Clamp(Rate, KINDA_SMALL_NUMBER, 10.0f)
```

<a id="sym-379848"></a>

## FNiagaraWorldManager::GetDebugPlaybackRate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 257 · function

```
float FNiagaraWorldManager::GetDebugPlaybackRate() const
```

AST · строки 257–257

```
257 Возвращает DebugPlaybackRate
```

<a id="sym-379849"></a>

## FNiagaraWorldManager::GetNiagaraDebugHud

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 260 · function

```
class:FNiagaraDebugHud * FNiagaraWorldManager::GetNiagaraDebugHud()
```

Возвращает результат NiagaraDebugHud.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает NiagaraDebugHud.Get()
```

<a id="sym-379850"></a>

## FNiagaraWorldManager::AddDebugHUDMessage

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 261 · prototype

```
void FNiagaraWorldManager::AddDebugHUDMessage(FName Key,const FNiagaraDebugMessage & Message)
```

[Разбор связанной реализации](symbols-0376.md#sym-375776)

<a id="sym-379851"></a>

## FNiagaraWorldManager::GetSystemScalabilityKillCounts

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 262 · function

```
FNiagaraSystemScalabilityKillCounts & FNiagaraWorldManager::GetSystemScalabilityKillCounts(UNiagaraSystem * System)
```

Возвращает результат SystemScalabilityKillCounts.FindOrAdd с аргументами System. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 262–262

```
262 Возвращает SystemScalabilityKillCounts.FindOrAdd(System)
```

<a id="sym-379852"></a>

## FNiagaraWorldManager::GetSystemScalabilityKillCounts

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 263 · function

```
const TMap<TWeakObjectPtr<UNiagaraSystem>,FNiagaraSystemScalabilityKillCounts> & FNiagaraWorldManager::GetSystemScalabilityKillCounts() const
```

Границы Ctags · строки 263–263

```
263 Возвращает SystemScalabilityKillCounts
```

<a id="sym-379853"></a>

## FNiagaraWorldManager::GetDeferredMethodQueue

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 266 · function

```
class:FNiagaraDeferredMethodQueue & FNiagaraWorldManager::GetDeferredMethodQueue()
```

Границы Ctags · строки 266–266

```
266 Возвращает DeferredMethods
```

<a id="sym-379854"></a>

## FNiagaraWorldManager::FlushComputeAndDeferredQueues

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 271 · prototype

```
void FNiagaraWorldManager::FlushComputeAndDeferredQueues(bool bWaitForGPU)
```

[Разбор связанной реализации](symbols-0376.md#sym-375777)

Комментарий исходника

```
Flush the compute simulation queue and any deferred actions.
```

<a id="sym-379855"></a>

## FNiagaraWorldManager::EnqueueGlobalDeferredCallback

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 277 · prototype

```
void FNiagaraWorldManager::EnqueueGlobalDeferredCallback(TFunction<void ()> && Callback)
```

[Разбор связанной реализации](symbols-0376.md#sym-375778)

Комментарий исходника

```
This is a threadsafe queue which will execute on the game thread.
The queue is flushed at the start of each tick group & pre / post actor tick.
```

<a id="sym-379856"></a>

## FNiagaraWorldManager::ObjectPoolGetOrCreate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 286 · prototype

```
UObject * FNiagaraWorldManager::ObjectPoolGetOrCreate(UClass * Class,bool & bIsExistingObject)
```

[Разбор связанной реализации](symbols-0376.md#sym-375779)

Комментарий исходника

```
Will create a new object or return one from the pool.
Existing objects will not be unregistered / reset / sanitized, they come out exactly as they were put into the pool.
You must hold a valid reference to the object or it will be GCed.
New objects are outered to the world managers world.
EXPERIMENTAL: This API is intended for internal use currently, it is subject to change
```

<a id="sym-379857"></a>

## FNiagaraWorldManager::ObjectPoolGetOrCreate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 287 · prototype

```
UObject * FNiagaraWorldManager::ObjectPoolGetOrCreate(UClass * Class)
```

[Разбор связанной реализации](symbols-0376.md#sym-375780)

<a id="sym-379858"></a>

## FNiagaraWorldManager::ObjectPoolReturn

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 294 · prototype

```
void FNiagaraWorldManager::ObjectPoolReturn(UObject * Obj)
```

[Разбор связанной реализации](symbols-0376.md#sym-375781)

Комментарий исходника

```
Returns an object to the pool
You are expected to do any unregistering of the component and ensuring no references are held.
EXPERIMENTAL: This API is intended for internal use currently, it is subject to change
```

<a id="sym-379859"></a>

## FNiagaraWorldManager::ObjectPoolGetOrCreate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 297 · function

```
T * FNiagaraWorldManager::ObjectPoolGetOrCreate()
```

AST · строки 297–297

```
297 Возвращает CastChecked<T>(ObjectPoolGetOrCreate(T::StaticClass()))
```

<a id="sym-379860"></a>

## FNiagaraWorldManager::ObjectPoolGetOrCreate

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 299 · function

```
T * FNiagaraWorldManager::ObjectPoolGetOrCreate(bool & bIsExistingObject)
```

AST · строки 299–299

```
299 Возвращает CastChecked<T>(ObjectPoolGetOrCreate(T::StaticClass(), bIsExistingObject))
```

<a id="sym-379861"></a>

## FNiagaraWorldManager::AddReferencedObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 305 · function

```
void FNiagaraWorldManager::AddReferencedObject(UObject * InObject)
```

AST · строки 305–305

```
305 Вызывает check(!ReferencedObjects.Contains(InObject))
305 Вызывает ReferencedObjects.Add(InObject)
```

<a id="sym-379862"></a>

## FNiagaraWorldManager::RemoveReferencedObject

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 310 · function

```
void FNiagaraWorldManager::RemoveReferencedObject(UObject * InObject)
```

AST · строки 310–310

```
310 Вызывает check(ReferencedObjects.Contains(InObject))
310 Вызывает ReferencedObjects.RemoveSwap(InObject)
```

<a id="sym-379863"></a>

## FNiagaraWorldManager::IsComponentLocalPlayerLinked

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 313 · prototype

```
bool FNiagaraWorldManager::IsComponentLocalPlayerLinked(const USceneComponent * Component)
```

[Разбор связанной реализации](symbols-0376.md#sym-375782)

Комментарий исходника

```
Is this component in anyway linked to the local player.
```

<a id="sym-379864"></a>

## FNiagaraWorldManager::OnRefreshOwnerAllowsScalability

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 315 · prototype

```
void FNiagaraWorldManager::OnRefreshOwnerAllowsScalability()
```

[Разбор связанной реализации](symbols-0376.md#sym-375733)

<a id="sym-379865"></a>

## FNiagaraWorldManager::SetScalabilityCullingMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 317 · prototype

```
void FNiagaraWorldManager::SetScalabilityCullingMode(ENiagaraScalabilityCullingMode NewMode)
```

[Разбор связанной реализации](symbols-0376.md#sym-375678)

<a id="sym-379866"></a>

## FNiagaraWorldManager::GetScalabilityCullingMode

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 318 · function

```
ENiagaraScalabilityCullingMode FNiagaraWorldManager::GetScalabilityCullingMode()
```

AST · строки 318–318

```
318 Возвращает ScalabilityCullingMode
```

<a id="sym-379867"></a>

## FNiagaraWorldManager::GetOrCreateDataManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 321 · prototype

```
T & FNiagaraWorldManager::GetOrCreateDataManager()
```

[Разбор связанной реализации](symbols-0376.md#sym-375787)

<a id="sym-379868"></a>

## FNiagaraWorldManager::GetDataChannelManager

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 323 · function

```
FNiagaraDataChannelManager & FNiagaraWorldManager::GetDataChannelManager()
```

Границы Ctags · строки 323–323

```
323 Возвращает *DataChannelManager
```

<a id="sym-379869"></a>

## FNiagaraWorldManager::InitDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 324 · prototype

```
void FNiagaraWorldManager::InitDataChannel(const UNiagaraDataChannel * Channel,bool bForce)
```

[Разбор связанной реализации](symbols-0376.md#sym-375712)

<a id="sym-379870"></a>

## FNiagaraWorldManager::RemoveDataChannel

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 325 · prototype

```
void FNiagaraWorldManager::RemoveDataChannel(const UNiagaraDataChannel * Channel)
```

[Разбор связанной реализации](symbols-0376.md#sym-375713)

<a id="sym-379871"></a>

## FNiagaraWorldManager::FindDataChannelHandler

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 326 · prototype

```
UNiagaraDataChannelHandler * FNiagaraWorldManager::FindDataChannelHandler(const UNiagaraDataChannel * Channel)
```

[Разбор связанной реализации](symbols-0376.md#sym-375714)

<a id="sym-379872"></a>

## FNiagaraWorldManager::WaitForAsyncWork

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 329 · prototype

```
void FNiagaraWorldManager::WaitForAsyncWork()
```

[Разбор связанной реализации](symbols-0376.md#sym-375715)

Комментарий исходника

```
Waits for all currently in flight async work to be completed.
```

<a id="sym-379873"></a>

## FNiagaraWorldManager::UseTickPasses

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 331 · function

```
bool FNiagaraWorldManager::UseTickPasses() const
```

AST · строки 331–331

```
331 Возвращает bUseTickPasses
```

<a id="sym-379874"></a>

## FNiagaraWorldManager::OnWorldInit

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 335 · prototype

```
void FNiagaraWorldManager::OnWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-0376.md#sym-375717)

Комментарий исходника

```
Callback function registered with global world delegates to instantiate world manager when a game world is created
```

<a id="sym-379875"></a>

## FNiagaraWorldManager::OnPostWorldInit

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 338 · prototype

```
void FNiagaraWorldManager::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues IVS)
```

[Разбор связанной реализации](symbols-0376.md#sym-375718)

Комментарий исходника

```
Callback function registered with global world delegates to instantiate world manager after a game world is initialized
```

<a id="sym-379876"></a>

## FNiagaraWorldManager::OnWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 341 · prototype

```
void FNiagaraWorldManager::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0376.md#sym-375719)

Комментарий исходника

```
Callback function registered with global world delegates to cleanup world manager contents
```

<a id="sym-379877"></a>

## FNiagaraWorldManager::OnPostWorldCleanup

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 344 · prototype

```
void FNiagaraWorldManager::OnPostWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0376.md#sym-375720)

Комментарий исходника

```
Callback function registered with global world delegates to cleanup world manager contentx
```

<a id="sym-379878"></a>

## FNiagaraWorldManager::OnPreWorldFinishDestroy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 347 · prototype

```
void FNiagaraWorldManager::OnPreWorldFinishDestroy(UWorld * World)
```

[Разбор связанной реализации](symbols-0376.md#sym-375721)

Комментарий исходника

```
Callback function registered with global world delegates to cleanup world manager when a game world is destroyed
```

<a id="sym-379879"></a>

## FNiagaraWorldManager::OnWorldBeginTearDown

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 350 · prototype

```
void FNiagaraWorldManager::OnWorldBeginTearDown(UWorld * World)
```

[Разбор связанной реализации](symbols-0376.md#sym-375722)

Комментарий исходника

```
Called when the world begins to be torn down for example by level streaming.
```

<a id="sym-379880"></a>

## FNiagaraWorldManager::OnWorldPreActorTick

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 352 · prototype

```
void FNiagaraWorldManager::OnWorldPreActorTick(UWorld * InWorld,ELevelTick InLevelTick,float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375728)

<a id="sym-379881"></a>

## FNiagaraWorldManager::TickWorldStart

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 355 · prototype

```
void FNiagaraWorldManager::TickWorldStart(UWorld * World,ELevelTick TickType,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375725)

Комментарий исходника

```
Callback for when a world tick is begun.
```

<a id="sym-379882"></a>

## FNiagaraWorldManager::TickWorldEnd

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 358 · prototype

```
void FNiagaraWorldManager::TickWorldEnd(UWorld * World,ELevelTick TickType,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375726)

Комментарий исходника

```
Callback for when a world tick is ended.
```

<a id="sym-379883"></a>

## FNiagaraWorldManager::TickWorld

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 361 · prototype

```
void FNiagaraWorldManager::TickWorld(UWorld * World,ELevelTick TickType,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375727)

Комментарий исходника

```
Callback for when a world is ticked.
```

<a id="sym-379884"></a>

## FNiagaraWorldManager::OnPreGarbageCollect

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 364 · prototype

```
void FNiagaraWorldManager::OnPreGarbageCollect()
```

[Разбор связанной реализации](symbols-0376.md#sym-375729)

Комментарий исходника

```
Callback to handle any pre GC processing needed.
```

<a id="sym-379885"></a>

## FNiagaraWorldManager::OnPostReachabilityAnalysis

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 367 · prototype

```
void FNiagaraWorldManager::OnPostReachabilityAnalysis()
```

[Разбор связанной реализации](symbols-0376.md#sym-375730)

Комментарий исходника

```
Callback post reachability
```

<a id="sym-379886"></a>

## FNiagaraWorldManager::OnPostGarbageCollect

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 370 · prototype

```
void FNiagaraWorldManager::OnPostGarbageCollect()
```

[Разбор связанной реализации](symbols-0376.md#sym-375731)

Комментарий исходника

```
Callback to handle any post GC processing needed.
```

<a id="sym-379887"></a>

## FNiagaraWorldManager::OnPreGarbageCollectBeginDestroy

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 373 · prototype

```
void FNiagaraWorldManager::OnPreGarbageCollectBeginDestroy()
```

[Разбор связанной реализации](symbols-0376.md#sym-375732)

Комментарий исходника

```
Callback to handle any pre GC processing needed.
```

<a id="sym-379888"></a>

## FNiagaraWorldManager::PrepareCachedViewInfo

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 376 · prototype

```
bool FNiagaraWorldManager::PrepareCachedViewInfo(const APlayerController * PlayerController,FNiagaraCachedViewInfo & OutViewInfo)
```

[Разбор связанной реализации](symbols-0376.md#sym-375745)

Комментарий исходника

```
Calculates ViewInfo data for player
```

<a id="sym-379889"></a>

## FNiagaraWorldManager::OnComputeDispatchInterfaceDestroyed_Internal

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 379 · prototype

```
void FNiagaraWorldManager::OnComputeDispatchInterfaceDestroyed_Internal(class FNiagaraGpuComputeDispatchInterface * InComputeDispatchInterface)
```

[Разбор связанной реализации](symbols-0376.md#sym-375699)

Комментарий исходника

```
Gamethread callback to cleanup references to the given ComputeDispatchInterface before it gets deleted on the renderthread.
```

<a id="sym-379890"></a>

## FNiagaraWorldManager::CanPreCull

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 381 · prototype

```
bool FNiagaraWorldManager::CanPreCull(UNiagaraEffectType * EffectType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375761)

<a id="sym-379891"></a>

## FNiagaraWorldManager::DistanceCull

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 383 · prototype

```
void FNiagaraWorldManager::DistanceCull(UNiagaraEffectType * EffectType,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,FVector Location,FNiagaraScalabilityState & OutState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375766)

<a id="sym-379892"></a>

## FNiagaraWorldManager::DistanceCull

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 384 · prototype

```
void FNiagaraWorldManager::DistanceCull(UNiagaraEffectType * EffectType,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,UNiagaraComponent * Component,FNiagaraScalabilityState & OutState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375765)

<a id="sym-379893"></a>

## FNiagaraWorldManager::ViewBasedCulling

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 385 · prototype

```
void FNiagaraWorldManager::ViewBasedCulling(UNiagaraEffectType * EffectType,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,FSphere BoundingSphere,float ComponentTimeSinceRendered,bool bIsPrecull,FNiagaraScalabilityState & OutState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375763)

<a id="sym-379894"></a>

## FNiagaraWorldManager::InstanceCountCull

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 386 · prototype

```
void FNiagaraWorldManager::InstanceCountCull(UNiagaraEffectType * EffectType,UNiagaraSystem * System,const FNiagaraSystemScalabilitySettings & ScalabilitySettings,FNiagaraScalabilityState & OutState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375764)

<a id="sym-379895"></a>

## FNiagaraWorldManager::GlobalBudgetCull

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 387 · prototype

```
void FNiagaraWorldManager::GlobalBudgetCull(const FNiagaraSystemScalabilitySettings & ScalabilitySettings,float WorstGlobalBudgetUse,FNiagaraScalabilityState & OutState)
```

[Разбор связанной реализации](symbols-0376.md#sym-375767)

<a id="sym-379896"></a>

## FNiagaraWorldManager::GetScalabilityState

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 390 · prototype

```
bool FNiagaraWorldManager::GetScalabilityState(UNiagaraComponent * Component,FNiagaraScalabilityState & OutState) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375768)

Комментарий исходника

```
Returns scalability state if one exists, this function is not designed for runtime performance and for debugging only
```

<a id="sym-379897"></a>

## FNiagaraWorldManager::HandleCSVStats

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 392 · prototype

```
void FNiagaraWorldManager::HandleCSVStats(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0376.md#sym-375739)

<a id="sym-379898"></a>

## FNiagaraWorldManager::ForAllSystemSimulations

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 497 · function

```
void FNiagaraWorldManager::ForAllSystemSimulations(TAction Func)
```

AST · строки 497–509

```
499 Цикл — for (int TG = 0; TG < NiagaraNumTickGroups; ++TG)
501   Цикл — for (int iTickPass = 0; iTickPass < int(ENiagaraWorldManagerTickPass::Num); ++iTickPass)
503     Перебор — for (TPair<UNiagaraSystem*, FNiagaraSystemSimulationRef>& SimPair : SystemSimulations[TG][iTickPass])
505       Вызывает Func(SimPair.Value.Get())
```

<a id="sym-379899"></a>

## FNiagaraWorldManager::ForAllWorldManagers

Plugins/FX/Niagara/Source/Niagara/Public/NiagaraWorldManager.h, строка 512 · function

```
void FNiagaraWorldManager::ForAllWorldManagers(TAction Func)
```

AST · строки 512–521

```
514 Перебор — for (auto& Pair : WorldManagers)
516   Если (Pair.Value)
518     Вызывает Func(*Pair.Value)
```

<a id="sym-379900"></a>

## FNiagaraDistributionBase::~FNiagaraDistributionBase

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 86 · prototype

```
FNiagaraDistributionBase::~FNiagaraDistributionBase()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379901"></a>

## FNiagaraDistributionBase::IsArray

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 109 · function

```
bool FNiagaraDistributionBase::IsArray() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда ENiagaraDistributionMode::Array.

AST · строки 109–109

```
109 Возвращает Mode == ENiagaraDistributionMode::Array
```

<a id="sym-379902"></a>

## FNiagaraDistributionBase::IsBinding

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 110 · function

```
bool FNiagaraDistributionBase::IsBinding() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда ENiagaraDistributionMode::Binding.

AST · строки 110–110

```
110 Возвращает Mode == ENiagaraDistributionMode::Binding
```

<a id="sym-379903"></a>

## FNiagaraDistributionBase::IsExpression

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 111 · function

```
bool FNiagaraDistributionBase::IsExpression() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда ENiagaraDistributionMode::Expression.

AST · строки 111–111

```
111 Возвращает Mode == ENiagaraDistributionMode::Expression
```

<a id="sym-379904"></a>

## FNiagaraDistributionBase::IsConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 112 · function

```
bool FNiagaraDistributionBase::IsConstant() const
```

AST · строки 112–112

```
112 Возвращает Mode == ENiagaraDistributionMode::UniformConstant || Mode == ENiagaraDistributionMode::NonUniformConstant
```

<a id="sym-379905"></a>

## FNiagaraDistributionBase::IsUniform

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 113 · function

```
bool FNiagaraDistributionBase::IsUniform() const
```

AST · строки 113–113

```
113 Возвращает Mode == ENiagaraDistributionMode::UniformConstant || Mode == ENiagaraDistributionMode::UniformRange
```

<a id="sym-379906"></a>

## FNiagaraDistributionBase::IsCurve

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 114 · function

```
bool FNiagaraDistributionBase::IsCurve() const
```

AST · строки 114–114

```
114 Возвращает Mode == ENiagaraDistributionMode::UniformCurve || Mode == ENiagaraDistributionMode::NonUniformCurve
```

<a id="sym-379907"></a>

## FNiagaraDistributionBase::IsGradient

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 115 · function

```
bool FNiagaraDistributionBase::IsGradient() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда ENiagaraDistributionMode::ColorGradient.

AST · строки 115–115

```
115 Возвращает Mode == ENiagaraDistributionMode::ColorGradient
```

<a id="sym-379908"></a>

## FNiagaraDistributionBase::IsRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 116 · function

```
bool FNiagaraDistributionBase::IsRange() const
```

AST · строки 116–116

```
116 Возвращает Mode == ENiagaraDistributionMode::UniformRange || Mode == ENiagaraDistributionMode::NonUniformRange
```

<a id="sym-379909"></a>

## FNiagaraDistributionBase::GetInterpolationMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 118 · function

```
ENiagaraDistributionInterpolationMode FNiagaraDistributionBase::GetInterpolationMode() const
```

Возвращает результат ENiagaraDistributionInterpolationMode с аргументами InterpolationMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает ENiagaraDistributionInterpolationMode(InterpolationMode)
```

<a id="sym-379910"></a>

## FNiagaraDistributionBase::GetAddressMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 119 · function

```
ENiagaraDistributionAddressMode FNiagaraDistributionBase::GetAddressMode() const
```

Возвращает результат ENiagaraDistributionAddressMode с аргументами AddressMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–119

```
119 Возвращает ENiagaraDistributionAddressMode(AddressMode)
```

<a id="sym-379911"></a>

## FNiagaraDistributionBase::GetLookupValueMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 120 · function

```
uint8 FNiagaraDistributionBase::GetLookupValueMode() const
```

AST · строки 120–120

```
120 Возвращает LookupValueMode
```

<a id="sym-379912"></a>

## FNiagaraDistributionBase::SetInterpolationMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 123 · function

```
void FNiagaraDistributionBase::SetInterpolationMode(ENiagaraDistributionInterpolationMode InMode)
```

AST · строки 123–123

```
123 Вызывает check(uint8(InMode) >= 0 && uint8(InMode) <= 1)
123 Записывает в InterpolationMode значение uint8(InMode)
```

<a id="sym-379913"></a>

## FNiagaraDistributionBase::SetAddressMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 124 · function

```
void FNiagaraDistributionBase::SetAddressMode(ENiagaraDistributionAddressMode InMode)
```

AST · строки 124–124

```
124 Вызывает check(uint8(InMode) >= 0 && uint8(InMode) <= 1)
124 Записывает в AddressMode значение uint8(InMode)
```

<a id="sym-379914"></a>

## FNiagaraDistributionBase::SetLookupValueMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 125 · function

```
void FNiagaraDistributionBase::SetLookupValueMode(uint8 InMode)
```

Выполняет присваивание LookupValueMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в LookupValueMode значение InMode
```

<a id="sym-379915"></a>

## FNiagaraDistributionBase::operator ==

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 136 · prototype

```
bool FNiagaraDistributionBase::operator ==(const FNiagaraDistributionBase & Other) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376133)

<a id="sym-379916"></a>

## FNiagaraDistributionBase::ForEachParameterBinding

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 138 · prototype

```
void FNiagaraDistributionBase::ForEachParameterBinding(TFunction<void (const FNiagaraVariableBase &)> Delegate) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376134)

<a id="sym-379917"></a>

## FNiagaraDistributionBase::ForEachParameterBinding

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 139 · prototype

```
void FNiagaraDistributionBase::ForEachParameterBinding(const UStruct * ObjectStruct,const void * Object,TFunction<void (const FNiagaraVariableBase &)> Delegate)
```

[Разбор связанной реализации](symbols-0377.md#sym-376135)

<a id="sym-379918"></a>

## FNiagaraDistributionBase::ForEachParameterBinding

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 140 · prototype

```
void FNiagaraDistributionBase::ForEachParameterBinding(const UObject * InObject,TFunction<void (const FNiagaraVariableBase &)> Delegate)
```

[Разбор связанной реализации](symbols-0377.md#sym-376136)

<a id="sym-379919"></a>

## FNiagaraDistributionBase::AllowDistributionMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 142 · prototype

```
bool FNiagaraDistributionBase::AllowDistributionMode(ENiagaraDistributionMode Mode,const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376137)

<a id="sym-379920"></a>

## FNiagaraDistributionBase::InternalAllowRangeDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 144 · prototype

```
bool FNiagaraDistributionBase::InternalAllowRangeDistribution(ENiagaraDistributionMode Mode,const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376138)

<a id="sym-379921"></a>

## FNiagaraDistributionBase::InternalAllowCurveDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 145 · prototype

```
bool FNiagaraDistributionBase::InternalAllowCurveDistribution(ENiagaraDistributionMode Mode,const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376139)

<a id="sym-379922"></a>

## FNiagaraDistributionBase::AllowAddressMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 148 · prototype

```
bool FNiagaraDistributionBase::AllowAddressMode(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376140)

<a id="sym-379923"></a>

## FNiagaraDistributionBase::AllowInterpolationMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 149 · prototype

```
bool FNiagaraDistributionBase::AllowInterpolationMode(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376141)

<a id="sym-379924"></a>

## FNiagaraDistributionBase::AllowLookupValueMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 150 · prototype

```
bool FNiagaraDistributionBase::AllowLookupValueMode(const FProperty * Property) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376142)

<a id="sym-379925"></a>

## FNiagaraDistributionBase::DisplayAsColor

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 152 · function

```
bool FNiagaraDistributionBase::DisplayAsColor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 152–152

```
152 Возвращает false
```

<a id="sym-379926"></a>

## FNiagaraDistributionBase::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 153 · function

```
int32 FNiagaraDistributionBase::GetBaseNumberOfChannels() const
```

AST · строки 153–153

```
153 Возвращает 0
```

<a id="sym-379927"></a>

## FNiagaraDistributionBase::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 154 · function

```
void FNiagaraDistributionBase::UpdateValuesFromDistribution()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-379928"></a>

## FNiagaraDistributionBase::UpdateTimeRangeFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 155 · function

```
void FNiagaraDistributionBase::UpdateTimeRangeFromDistribution(ENiagaraDistributionTimeRangeMode TimeRangeMode,const FVector2f & CustomTimeRange=FVector2f::ZeroVector)
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-379929"></a>

## FNiagaraDistributionBase::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 157 · function

```
FNiagaraTypeDefinition FNiagaraDistributionBase::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает FNiagaraTypeDefinition()
```

<a id="sym-379930"></a>

## FNiagaraDistributionBase::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 159 · prototype

```
void FNiagaraDistributionBase::PostEditChangeProperty(UObject * OwnerObject,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0377.md#sym-376148)

<a id="sym-379931"></a>

## FNiagaraDistributionBase::GetLookupValueModeEnum

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 161 · prototype

```
const UEnum * FNiagaraDistributionBase::GetLookupValueModeEnum(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0377.md#sym-376143)

<a id="sym-379932"></a>

## FNiagaraDistributionBase::ForEachDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 163 · prototype

```
void FNiagaraDistributionBase::ForEachDistribution(const UStruct * ObjectStruct,const void * Object,TFunction<void (const FNiagaraDistributionBase &)> Delegate)
```

[Разбор связанной реализации](symbols-0377.md#sym-376144)

<a id="sym-379933"></a>

## FNiagaraDistributionBase::ForEachDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 164 · prototype

```
void FNiagaraDistributionBase::ForEachDistribution(const UStruct * ObjectStruct,void * Object,TFunction<void (FNiagaraDistributionBase &)> Delegate)
```

[Разбор связанной реализации](symbols-0377.md#sym-376145)

<a id="sym-379934"></a>

## FNiagaraDistributionBase::ForEachDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 166 · prototype

```
void FNiagaraDistributionBase::ForEachDistribution(const UObject * InObject,TFunction<void (const FNiagaraDistributionBase &)> Delegate)
```

[Разбор связанной реализации](symbols-0377.md#sym-376146)

<a id="sym-379935"></a>

## FNiagaraDistributionBase::ForEachDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 167 · prototype

```
void FNiagaraDistributionBase::ForEachDistribution(UObject * InObject,TFunction<void (FNiagaraDistributionBase &)> Delegate)
```

[Разбор связанной реализации](symbols-0377.md#sym-376147)

<a id="sym-379936"></a>

## FNiagaraDistributionRangeInt::FNiagaraDistributionRangeInt

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 176 · prototype

```
FNiagaraDistributionRangeInt::FNiagaraDistributionRangeInt()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379937"></a>

## FNiagaraDistributionRangeInt::FNiagaraDistributionRangeInt

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 177 · function

```
FNiagaraDistributionRangeInt::FNiagaraDistributionRangeInt(int32 ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 177–177

```
177 Вызывает InitConstant(ConstantValue)
```

<a id="sym-379938"></a>

## FNiagaraDistributionRangeInt::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 179 · function

```
int32 FNiagaraDistributionRangeInt::GetDefaultValue()
```

AST · строки 179–179

```
179 Возвращает 0
```

<a id="sym-379939"></a>

## FNiagaraDistributionRangeInt::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 196 · prototype

```
void FNiagaraDistributionRangeInt::InitConstant(int32 Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376101)

<a id="sym-379940"></a>

## FNiagaraDistributionRangeInt::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 197 · prototype

```
FNiagaraStatelessRangeInt FNiagaraDistributionRangeInt::CalculateRange(const int32 Default=GetDefaultValue ()) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376102)

<a id="sym-379941"></a>

## FNiagaraDistributionRangeInt::IsArray

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 199 · function

```
bool FNiagaraDistributionRangeInt::IsArray() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда ENiagaraDistributionMode::Array.

AST · строки 199–199

```
199 Возвращает Mode == ENiagaraDistributionMode::Array
```

<a id="sym-379942"></a>

## FNiagaraDistributionRangeInt::IsBinding

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 200 · function

```
bool FNiagaraDistributionRangeInt::IsBinding() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда ENiagaraDistributionMode::Binding.

AST · строки 200–200

```
200 Возвращает Mode == ENiagaraDistributionMode::Binding
```

<a id="sym-379943"></a>

## FNiagaraDistributionRangeInt::IsExpression

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 201 · function

```
bool FNiagaraDistributionRangeInt::IsExpression() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда ENiagaraDistributionMode::Expression.

AST · строки 201–201

```
201 Возвращает Mode == ENiagaraDistributionMode::Expression
```

<a id="sym-379944"></a>

## FNiagaraDistributionRangeInt::IsConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 202 · function

```
bool FNiagaraDistributionRangeInt::IsConstant() const
```

AST · строки 202–202

```
202 Возвращает Mode == ENiagaraDistributionMode::UniformConstant || Mode == ENiagaraDistributionMode::NonUniformConstant
```

<a id="sym-379945"></a>

## FNiagaraDistributionRangeInt::IsUniform

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 203 · function

```
bool FNiagaraDistributionRangeInt::IsUniform() const
```

AST · строки 203–203

```
203 Возвращает Mode == ENiagaraDistributionMode::UniformConstant || Mode == ENiagaraDistributionMode::UniformRange
```

<a id="sym-379946"></a>

## FNiagaraDistributionRangeInt::IsCurve

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 204 · function

```
bool FNiagaraDistributionRangeInt::IsCurve() const
```

AST · строки 204–204

```
204 Возвращает Mode == ENiagaraDistributionMode::UniformCurve || Mode == ENiagaraDistributionMode::NonUniformCurve
```

<a id="sym-379947"></a>

## FNiagaraDistributionRangeInt::IsGradient

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 205 · function

```
bool FNiagaraDistributionRangeInt::IsGradient() const
```

Результат определяет оператор == для левого операнда Mode и правого операнда ENiagaraDistributionMode::ColorGradient.

AST · строки 205–205

```
205 Возвращает Mode == ENiagaraDistributionMode::ColorGradient
```

<a id="sym-379948"></a>

## FNiagaraDistributionRangeInt::IsRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 206 · function

```
bool FNiagaraDistributionRangeInt::IsRange() const
```

AST · строки 206–206

```
206 Возвращает Mode == ENiagaraDistributionMode::UniformRange || Mode == ENiagaraDistributionMode::NonUniformRange
```

<a id="sym-379949"></a>

## FNiagaraDistributionRangeInt::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 209 · function

```
FNiagaraTypeDefinition FNiagaraDistributionRangeInt::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetIntDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–209

```
209 Возвращает FNiagaraTypeDefinition::GetIntDef()
```

<a id="sym-379950"></a>

## FNiagaraDistributionRangeFloat::FNiagaraDistributionRangeFloat

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 218 · prototype

```
FNiagaraDistributionRangeFloat::FNiagaraDistributionRangeFloat()
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379951"></a>

## FNiagaraDistributionRangeFloat::FNiagaraDistributionRangeFloat

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 219 · function

```
FNiagaraDistributionRangeFloat::FNiagaraDistributionRangeFloat(float ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 219–219

```
219 Вызывает InitConstant(ConstantValue)
```

<a id="sym-379952"></a>

## FNiagaraDistributionRangeFloat::FNiagaraDistributionRangeFloat

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 220 · function

```
FNiagaraDistributionRangeFloat::FNiagaraDistributionRangeFloat(float MinValue,float MaxValue)
```

Передаёт управление InitRange с аргументами MinValue, MaxValue. Сам вызов записан как отдельная инструкция.

AST · строки 220–220

```
220 Вызывает InitRange(MinValue, MaxValue)
```

<a id="sym-379953"></a>

## FNiagaraDistributionRangeFloat::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 222 · function

```
float FNiagaraDistributionRangeFloat::GetDefaultValue()
```

AST · строки 222–222

```
222 Возвращает 0.0f
```

<a id="sym-379954"></a>

## FNiagaraDistributionRangeFloat::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 230 · prototype

```
void FNiagaraDistributionRangeFloat::InitConstant(float Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376103)

<a id="sym-379955"></a>

## FNiagaraDistributionRangeFloat::InitRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 231 · prototype

```
void FNiagaraDistributionRangeFloat::InitRange(float MinValue,float MaxValue)
```

[Разбор связанной реализации](symbols-0377.md#sym-376104)

<a id="sym-379956"></a>

## FNiagaraDistributionRangeFloat::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 232 · prototype

```
FNiagaraStatelessRangeFloat FNiagaraDistributionRangeFloat::CalculateRange(const float Default=GetDefaultValue ()) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376105)

<a id="sym-379957"></a>

## FNiagaraDistributionRangeFloat::AllowDistributionMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 235 · function

```
bool FNiagaraDistributionRangeFloat::AllowDistributionMode(ENiagaraDistributionMode InMode,const FProperty * Property) const
```

Возвращает результат InternalAllowRangeDistribution с аргументами InMode, Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–235

```
235 Возвращает InternalAllowRangeDistribution(InMode, Property)
```

<a id="sym-379958"></a>

## FNiagaraDistributionRangeFloat::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 236 · function

```
int32 FNiagaraDistributionRangeFloat::GetBaseNumberOfChannels() const
```

AST · строки 236–236

```
236 Возвращает 1
```

<a id="sym-379959"></a>

## FNiagaraDistributionRangeFloat::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 237 · prototype

```
void FNiagaraDistributionRangeFloat::UpdateValuesFromDistribution()
```

[Разбор связанной реализации](symbols-0377.md#sym-376149)

<a id="sym-379960"></a>

## FNiagaraDistributionRangeFloat::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 238 · function

```
FNiagaraTypeDefinition FNiagaraDistributionRangeFloat::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetFloatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает FNiagaraTypeDefinition::GetFloatDef()
```

<a id="sym-379961"></a>

## FNiagaraDistributionRangeFloat::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 240 · prototype

```
bool FNiagaraDistributionRangeFloat::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0377.md#sym-376187)

<a id="sym-379962"></a>

## FNiagaraDistributionRangeVector2::FNiagaraDistributionRangeVector2

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 248 · prototype

```
FNiagaraDistributionRangeVector2::FNiagaraDistributionRangeVector2()
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379963"></a>

## FNiagaraDistributionRangeVector2::FNiagaraDistributionRangeVector2

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 249 · function

```
FNiagaraDistributionRangeVector2::FNiagaraDistributionRangeVector2(const FVector2f & ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 249–249

```
249 Вызывает InitConstant(ConstantValue)
```

<a id="sym-379964"></a>

## FNiagaraDistributionRangeVector2::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 251 · function

```
FVector2f FNiagaraDistributionRangeVector2::GetDefaultValue()
```

AST · строки 251–251

```
251 Возвращает FVector2f::ZeroVector
```

<a id="sym-379965"></a>

## FNiagaraDistributionRangeVector2::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 259 · prototype

```
void FNiagaraDistributionRangeVector2::InitConstant(const FVector2f & Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376106)

<a id="sym-379966"></a>

## FNiagaraDistributionRangeVector2::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 260 · prototype

```
FNiagaraStatelessRangeVector2 FNiagaraDistributionRangeVector2::CalculateRange(const FVector2f & Default=GetDefaultValue ()) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376107)

<a id="sym-379967"></a>

## FNiagaraDistributionRangeVector2::AllowDistributionMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 263 · function

```
bool FNiagaraDistributionRangeVector2::AllowDistributionMode(ENiagaraDistributionMode InMode,const FProperty * Property) const
```

Возвращает результат InternalAllowRangeDistribution с аргументами InMode, Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–263

```
263 Возвращает InternalAllowRangeDistribution(InMode, Property)
```

<a id="sym-379968"></a>

## FNiagaraDistributionRangeVector2::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 264 · function

```
int32 FNiagaraDistributionRangeVector2::GetBaseNumberOfChannels() const
```

AST · строки 264–264

```
264 Возвращает 2
```

<a id="sym-379969"></a>

## FNiagaraDistributionRangeVector2::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 265 · prototype

```
void FNiagaraDistributionRangeVector2::UpdateValuesFromDistribution()
```

[Разбор связанной реализации](symbols-0377.md#sym-376152)

<a id="sym-379970"></a>

## FNiagaraDistributionRangeVector2::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 266 · function

```
FNiagaraTypeDefinition FNiagaraDistributionRangeVector2::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetVec2Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 266–266

```
266 Возвращает FNiagaraTypeDefinition::GetVec2Def()
```

<a id="sym-379971"></a>

## FNiagaraDistributionRangeVector2::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 268 · prototype

```
bool FNiagaraDistributionRangeVector2::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0377.md#sym-376188)

<a id="sym-379972"></a>

## FNiagaraDistributionRangeVector3::FNiagaraDistributionRangeVector3

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 276 · prototype

```
FNiagaraDistributionRangeVector3::FNiagaraDistributionRangeVector3()
```

Явное объявление · строки 276–276

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379973"></a>

## FNiagaraDistributionRangeVector3::FNiagaraDistributionRangeVector3

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 277 · function

```
FNiagaraDistributionRangeVector3::FNiagaraDistributionRangeVector3(const FVector3f & ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 277–277

```
277 Вызывает InitConstant(ConstantValue)
```

<a id="sym-379974"></a>

## FNiagaraDistributionRangeVector3::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 279 · function

```
FVector3f FNiagaraDistributionRangeVector3::GetDefaultValue()
```

AST · строки 279–279

```
279 Возвращает FVector3f::ZeroVector
```

<a id="sym-379975"></a>

## FNiagaraDistributionRangeVector3::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 287 · prototype

```
void FNiagaraDistributionRangeVector3::InitConstant(const FVector3f & Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376108)

<a id="sym-379976"></a>

## FNiagaraDistributionRangeVector3::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 288 · prototype

```
FNiagaraStatelessRangeVector3 FNiagaraDistributionRangeVector3::CalculateRange(const FVector3f & Default=GetDefaultValue ()) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376109)

<a id="sym-379977"></a>

## FNiagaraDistributionRangeVector3::AllowDistributionMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 291 · function

```
bool FNiagaraDistributionRangeVector3::AllowDistributionMode(ENiagaraDistributionMode InMode,const FProperty * Property) const
```

Возвращает результат InternalAllowRangeDistribution с аргументами InMode, Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает InternalAllowRangeDistribution(InMode, Property)
```

<a id="sym-379978"></a>

## FNiagaraDistributionRangeVector3::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 292 · function

```
int32 FNiagaraDistributionRangeVector3::GetBaseNumberOfChannels() const
```

AST · строки 292–292

```
292 Возвращает 3
```

<a id="sym-379979"></a>

## FNiagaraDistributionRangeVector3::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 293 · prototype

```
void FNiagaraDistributionRangeVector3::UpdateValuesFromDistribution()
```

[Разбор связанной реализации](symbols-0377.md#sym-376155)

<a id="sym-379980"></a>

## FNiagaraDistributionRangeVector3::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 294 · function

```
FNiagaraTypeDefinition FNiagaraDistributionRangeVector3::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetVec3Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает FNiagaraTypeDefinition::GetVec3Def()
```

<a id="sym-379981"></a>

## FNiagaraDistributionRangeVector3::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 296 · prototype

```
bool FNiagaraDistributionRangeVector3::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0377.md#sym-376189)

<a id="sym-379982"></a>

## FNiagaraDistributionRangeColor::FNiagaraDistributionRangeColor

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 304 · prototype

```
FNiagaraDistributionRangeColor::FNiagaraDistributionRangeColor()
```

Явное объявление · строки 304–304

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-379983"></a>

## FNiagaraDistributionRangeColor::FNiagaraDistributionRangeColor

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 305 · function

```
FNiagaraDistributionRangeColor::FNiagaraDistributionRangeColor(const FLinearColor & ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 305–305

```
305 Вызывает InitConstant(ConstantValue)
```

<a id="sym-379984"></a>

## FNiagaraDistributionRangeColor::GetDefaultValue

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 307 · function

```
FLinearColor FNiagaraDistributionRangeColor::GetDefaultValue()
```

AST · строки 307–307

```
307 Возвращает FLinearColor::White
```

<a id="sym-379985"></a>

## FNiagaraDistributionRangeColor::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 315 · prototype

```
void FNiagaraDistributionRangeColor::InitConstant(const FLinearColor & Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376110)

<a id="sym-379986"></a>

## FNiagaraDistributionRangeColor::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 316 · prototype

```
FNiagaraStatelessRangeColor FNiagaraDistributionRangeColor::CalculateRange(const FLinearColor & Default=GetDefaultValue ()) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376111)

<a id="sym-379987"></a>

## FNiagaraDistributionRangeColor::AllowDistributionMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 319 · function

```
bool FNiagaraDistributionRangeColor::AllowDistributionMode(ENiagaraDistributionMode InMode,const FProperty * Property) const
```

Возвращает результат InternalAllowRangeDistribution с аргументами InMode, Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–319

```
319 Возвращает InternalAllowRangeDistribution(InMode, Property)
```

<a id="sym-379988"></a>

## FNiagaraDistributionRangeColor::DisplayAsColor

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 320 · function

```
bool FNiagaraDistributionRangeColor::DisplayAsColor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 320–320

```
320 Возвращает true
```

<a id="sym-379989"></a>

## FNiagaraDistributionRangeColor::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 321 · function

```
int32 FNiagaraDistributionRangeColor::GetBaseNumberOfChannels() const
```

AST · строки 321–321

```
321 Возвращает 4
```

<a id="sym-379990"></a>

## FNiagaraDistributionRangeColor::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 322 · prototype

```
void FNiagaraDistributionRangeColor::UpdateValuesFromDistribution()
```

[Разбор связанной реализации](symbols-0377.md#sym-376158)

<a id="sym-379991"></a>

## FNiagaraDistributionRangeColor::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 323 · function

```
FNiagaraTypeDefinition FNiagaraDistributionRangeColor::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetColorDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–323

```
323 Возвращает FNiagaraTypeDefinition::GetColorDef()
```

<a id="sym-379992"></a>

## FNiagaraDistributionRangeRotator::FNiagaraDistributionRangeRotator

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 332 · function

```
FNiagaraDistributionRangeRotator::FNiagaraDistributionRangeRotator()
```

Передаёт управление InitConstant с аргументами FRotator3f::ZeroRotator. Сам вызов записан как отдельная инструкция.

AST · строки 332–332

```
332 Вызывает InitConstant(FRotator3f::ZeroRotator)
```

<a id="sym-379993"></a>

## FNiagaraDistributionRangeRotator::FNiagaraDistributionRangeRotator

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 333 · function

```
FNiagaraDistributionRangeRotator::FNiagaraDistributionRangeRotator(const FRotator3f & ConstantValue)
```

Передаёт управление InitConstant с аргументами ConstantValue. Сам вызов записан как отдельная инструкция.

AST · строки 333–333

```
333 Вызывает InitConstant(ConstantValue)
```

<a id="sym-379994"></a>

## FNiagaraDistributionRangeRotator::InitConstant

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 341 · prototype

```
void FNiagaraDistributionRangeRotator::InitConstant(const FRotator3f & Value)
```

[Разбор связанной реализации](symbols-0377.md#sym-376112)

<a id="sym-379995"></a>

## FNiagaraDistributionRangeRotator::CalculateRange

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 342 · prototype

```
FNiagaraStatelessRangeRotator FNiagaraDistributionRangeRotator::CalculateRange(const FRotator3f & Default=FRotator3f::ZeroRotator) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376113)

<a id="sym-379996"></a>

## FNiagaraDistributionRangeRotator::AllowDistributionMode

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 345 · function

```
bool FNiagaraDistributionRangeRotator::AllowDistributionMode(ENiagaraDistributionMode InMode,const FProperty * Property) const
```

Возвращает результат InternalAllowRangeDistribution с аргументами InMode, Property. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает InternalAllowRangeDistribution(InMode, Property)
```

<a id="sym-379997"></a>

## FNiagaraDistributionRangeRotator::GetBaseNumberOfChannels

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 346 · function

```
int32 FNiagaraDistributionRangeRotator::GetBaseNumberOfChannels() const
```

AST · строки 346–346

```
346 Возвращает 3
```

<a id="sym-379998"></a>

## FNiagaraDistributionRangeRotator::UpdateValuesFromDistribution

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 347 · prototype

```
void FNiagaraDistributionRangeRotator::UpdateValuesFromDistribution()
```

[Разбор связанной реализации](symbols-0377.md#sym-376161)

<a id="sym-379999"></a>

## FNiagaraDistributionRangeRotator::GetBindingTypeDef

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 348 · function

```
FNiagaraTypeDefinition FNiagaraDistributionRangeRotator::GetBindingTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetQuatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–348

```
348 Возвращает FNiagaraTypeDefinition::GetQuatDef()
```

<a id="sym-380000"></a>

## FNiagaraDistributionRangeRotator::SerializeFromMismatchedTag

Plugins/FX/Niagara/Source/Niagara/Public/Stateless/NiagaraStatelessDistribution.h, строка 350 · prototype

```
bool FNiagaraDistributionRangeRotator::SerializeFromMismatchedTag(const struct FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0377.md#sym-376190)

