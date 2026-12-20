# Записи 366001–367000

[По модулям](README.md) · [Предыдущий том](symbols-0366.md) · [Следующий том](symbols-0368.md)

<a id="sym-366001"></a>

## UNiagaraSystem::GetEmitterHandles

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 314 · prototype

```
const TArray<FNiagaraEmitterHandle> & UNiagaraSystem::GetEmitterHandles() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375043)

<a id="sym-366002"></a>

## UNiagaraSystem::GetScalabilityOverrides

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 316 · function

```
FNiagaraSystemScalabilityOverrides & UNiagaraSystem::GetScalabilityOverrides()
```

Границы Ctags · строки 316–316

```
316 Возвращает SystemScalabilityOverrides
```

<a id="sym-366003"></a>

## UNiagaraSystem::IsValidInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 319 · prototype

```
bool UNiagaraSystem::IsValidInternal() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375079)

<a id="sym-366004"></a>

## UNiagaraSystem::FixupPositionUserParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 322 · prototype

```
void UNiagaraSystem::FixupPositionUserParameters()
```

[Разбор связанной реализации](symbols-0376.md#sym-375144)

<a id="sym-366005"></a>

## UNiagaraSystem::IsValid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 327 · function

```
bool UNiagaraSystem::IsValid() const
```

AST · строки 327–327

```
327 Возвращает FPlatformProperties::RequiresCookedData() ? bIsValidCached : IsValidInternal()
```

<a id="sym-366006"></a>

## UNiagaraSystem::AddEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 332 · prototype

```
FNiagaraEmitterHandle UNiagaraSystem::AddEmitterHandle(UNiagaraEmitter & SourceEmitter,FName EmitterName,FGuid EmitterVersion)
```

[Разбор связанной реализации](symbols-0376.md#sym-375084)

Комментарий исходника

```
Adds a new emitter handle to this System.  The new handle exposes an Instance value which is a copy of the
original asset.
```

<a id="sym-366007"></a>

## UNiagaraSystem::AddEmitterHandleDirect

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 335 · prototype

```
void UNiagaraSystem::AddEmitterHandleDirect(FNiagaraEmitterHandle & EmitterHandleToAdd)
```

[Разбор связанной реализации](symbols-0376.md#sym-375085)

Комментарий исходника

```
Adds a new emitter handle to this system without copying the original asset. This should only be used for temporary systems and never for live assets.
```

<a id="sym-366008"></a>

## UNiagaraSystem::DuplicateEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 339 · prototype

```
FNiagaraEmitterHandle UNiagaraSystem::DuplicateEmitterHandle(const FNiagaraEmitterHandle & EmitterHandleToDuplicate,FName EmitterName)
```

[Разбор связанной реализации](symbols-0376.md#sym-375086)

Комментарий исходника

```
Duplicates an existing emitter handle and adds it to the System.  The new handle will reference the same source asset,
but will have a copy of the duplicated Instance value.
```

<a id="sym-366009"></a>

## UNiagaraSystem::RemoveEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 342 · prototype

```
void UNiagaraSystem::RemoveEmitterHandle(const FNiagaraEmitterHandle & EmitterHandleToDelete)
```

[Разбор связанной реализации](symbols-0376.md#sym-375087)

Комментарий исходника

```
Removes the provided emitter handle.
```

<a id="sym-366010"></a>

## UNiagaraSystem::RemoveEmitterHandlesById

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 345 · prototype

```
void UNiagaraSystem::RemoveEmitterHandlesById(const TSet<FGuid> & HandlesToRemove)
```

[Разбор связанной реализации](symbols-0376.md#sym-375089)

Комментарий исходника

```
Removes the emitter handles which have an Id in the supplied set.
```

<a id="sym-366011"></a>

## UNiagaraSystem::GetEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 350 · function

```
FNiagaraEmitterHandle & UNiagaraSystem::GetEmitterHandle(int Idx)
```

Границы Ctags · строки 350–354

```
352 Вызывает check(Idx < EmitterHandles.Num())
353 Возвращает EmitterHandles[Idx]
```

<a id="sym-366012"></a>

## UNiagaraSystem::GetEmitterHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 356 · function

```
const FNiagaraEmitterHandle & UNiagaraSystem::GetEmitterHandle(int Idx) const
```

Границы Ctags · строки 356–360

```
358 Вызывает check(Idx < EmitterHandles.Num())
359 Возвращает EmitterHandles[Idx]
```

<a id="sym-366013"></a>

## UNiagaraSystem::GetNumEmitters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 362 · function

```
int UNiagaraSystem::GetNumEmitters() const
```

Возвращает результат EmitterHandles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает EmitterHandles.Num()
```

<a id="sym-366014"></a>

## UNiagaraSystem::GetExposedParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 368 · function

```
const FNiagaraUserRedirectionParameterStore & UNiagaraSystem::GetExposedParameters() const
```

Границы Ctags · строки 368–368

```
368 Возвращает ExposedParameters
```

<a id="sym-366015"></a>

## UNiagaraSystem::GetExposedParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 369 · function

```
FNiagaraUserRedirectionParameterStore & UNiagaraSystem::GetExposedParameters()
```

Границы Ctags · строки 369–369

```
369 Возвращает ExposedParameters
```

<a id="sym-366016"></a>

## UNiagaraSystem::GetSystemSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 372 · prototype

```
UNiagaraScript * UNiagaraSystem::GetSystemSpawnScript()
```

[Разбор связанной реализации](symbols-0376.md#sym-375090)

Комментарий исходника

```
Gets the System script which is used to populate the System parameters and parameter bindings.
```

<a id="sym-366017"></a>

## UNiagaraSystem::GetSystemUpdateScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 373 · prototype

```
UNiagaraScript * UNiagaraSystem::GetSystemUpdateScript()
```

[Разбор связанной реализации](symbols-0376.md#sym-375091)

<a id="sym-366018"></a>

## UNiagaraSystem::GetSystemSpawnScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 374 · prototype

```
const UNiagaraScript * UNiagaraSystem::GetSystemSpawnScript() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375092)

<a id="sym-366019"></a>

## UNiagaraSystem::GetSystemUpdateScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 375 · prototype

```
const UNiagaraScript * UNiagaraSystem::GetSystemUpdateScript() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375093)

<a id="sym-366020"></a>

## UNiagaraSystem::GetMaxDeltaTime

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 377 · function

```
TOptional<float> UNiagaraSystem::GetMaxDeltaTime() const
```

AST · строки 377–377

```
377 Возвращает MaxDeltaTime
```

<a id="sym-366021"></a>

## UNiagaraSystem::GetSystemExecutionStateAccessor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 378 · function

```
const FNiagaraDataSetAccessor<ENiagaraExecutionState> & UNiagaraSystem::GetSystemExecutionStateAccessor() const
```

Границы Ctags · строки 378–378

```
378 Возвращает SystemExecutionStateAccessor
```

<a id="sym-366022"></a>

## UNiagaraSystem::GetEmitterExecutionStateAccessors

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 379 · function

```
TConstArrayView<FNiagaraDataSetAccessor<ENiagaraExecutionState>> UNiagaraSystem::GetEmitterExecutionStateAccessors() const
```

Возвращает результат MakeArrayView с аргументами EmitterExecutionStateAccessors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает MakeArrayView(EmitterExecutionStateAccessors)
```

<a id="sym-366023"></a>

## UNiagaraSystem::GetEmitterSpawnInfoAccessors

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 380 · function

```
TConstArrayView<FNiagaraDataSetAccessor<FNiagaraSpawnInfo>> UNiagaraSystem::GetEmitterSpawnInfoAccessors(int32 EmitterIndex) const
```

Возвращает результат MakeArrayView с аргументами EmitterSpawnInfoAccessors[EmitterIndex]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 380–380

```
380 Возвращает MakeArrayView(EmitterSpawnInfoAccessors[EmitterIndex])
```

<a id="sym-366024"></a>

## UNiagaraSystem::ForEachScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 385 · prototype

```
void UNiagaraSystem::ForEachScript(TAction Func) const
```

[Разбор связанной реализации](symbols-0367.md#sym-366189)

Комментарий исходника

```
Performs the passed action for all scripts in this system.
Include NiagaraSystemImpl.h to be able to call this function
```

<a id="sym-366025"></a>

## UNiagaraSystem::ForEachScriptWithRuntimeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 390 · prototype

```
void UNiagaraSystem::ForEachScriptWithRuntimeData(TAction Func) const
```

[Разбор связанной реализации](symbols-0367.md#sym-366192)

Комментарий исходника

```
Performs the passed action for all scripts in this system and provides the script runtime data.
Include NiagaraSystemImpl.h to be able to call this function
```

<a id="sym-366026"></a>

## UNiagaraSystem::ForEachScriptWithOwningContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 395 · prototype

```
void UNiagaraSystem::ForEachScriptWithOwningContext(TAction Func) const
```

[Разбор связанной реализации](symbols-0367.md#sym-366190)

Комментарий исходника

```
Performs the passed action for all scripts in this system and provides the owning system and emitter handle.
Include NiagaraSystemImpl.h to be able to call this function
```

<a id="sym-366027"></a>

## UNiagaraSystem::ForEachPlatformSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 400 · prototype

```
void UNiagaraSystem::ForEachPlatformSet(TAction Func)
```

[Разбор связанной реализации](symbols-0367.md#sym-366194)

Комментарий исходника

```
Performs the passed action for all FNiagaraPlatformSets used by this system. Some may not be owned by this system.
Include NiagaraSystemImpl.h to be able to call this function
```

<a id="sym-366028"></a>

## UNiagaraSystem::AllowScalabilityForLocalPlayerFX

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 402 · prototype

```
bool UNiagaraSystem::AllowScalabilityForLocalPlayerFX() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375044)

<a id="sym-366029"></a>

## UNiagaraSystem::PrecacheAssetPSOs

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 404 · prototype

```
void UNiagaraSystem::PrecacheAssetPSOs()
```

[Разбор связанной реализации](symbols-0376.md#sym-375036)

<a id="sym-366030"></a>

## UNiagaraSystem::IsReadyToRunInternal

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 407 · prototype

```
bool UNiagaraSystem::IsReadyToRunInternal() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375045)

<a id="sym-366031"></a>

## UNiagaraSystem::IsReadyToRun

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 410 · prototype

```
bool UNiagaraSystem::IsReadyToRun() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375046)

<a id="sym-366032"></a>

## UNiagaraSystem::NeedsWarmup

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 412 · function

```
bool UNiagaraSystem::NeedsWarmup() const
```

AST · строки 412–412

```
412 Возвращает WarmupTickCount > 0 && WarmupTickDelta > SMALL_NUMBER
```

<a id="sym-366033"></a>

## UNiagaraSystem::GetWarmupTime

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 413 · function

```
float UNiagaraSystem::GetWarmupTime() const
```

AST · строки 413–413

```
413 Возвращает WarmupTime
```

<a id="sym-366034"></a>

## UNiagaraSystem::GetWarmupTickCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 414 · function

```
int32 UNiagaraSystem::GetWarmupTickCount() const
```

AST · строки 414–414

```
414 Возвращает WarmupTickCount
```

<a id="sym-366035"></a>

## UNiagaraSystem::GetWarmupTickDelta

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 415 · function

```
float UNiagaraSystem::GetWarmupTickDelta() const
```

AST · строки 415–415

```
415 Возвращает WarmupTickDelta
```

<a id="sym-366036"></a>

## UNiagaraSystem::HasFixedTickDelta

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 417 · function

```
bool UNiagaraSystem::HasFixedTickDelta() const
```

AST · строки 417–417

```
417 Возвращает bFixedTickDelta
```

<a id="sym-366037"></a>

## UNiagaraSystem::GetFixedTickDeltaTime

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 418 · function

```
float UNiagaraSystem::GetFixedTickDeltaTime() const
```

AST · строки 418–418

```
418 Возвращает FixedTickDeltaTime
```

<a id="sym-366038"></a>

## UNiagaraSystem::GetAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 419 · prototype

```
void UNiagaraSystem::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375048)

<a id="sym-366039"></a>

## UNiagaraSystem::GetAssetRegistryTags

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 421 · prototype

```
void UNiagaraSystem::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375047)

<a id="sym-366040"></a>

## UNiagaraSystem::NeedsDeterminism

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 423 · function

```
bool UNiagaraSystem::NeedsDeterminism() const
```

AST · строки 423–423

```
423 Возвращает bDeterminism
```

<a id="sym-366041"></a>

## UNiagaraSystem::GetRandomSeed

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 424 · function

```
int32 UNiagaraSystem::GetRandomSeed() const
```

AST · строки 424–424

```
424 Возвращает RandomSeed
```

<a id="sym-366042"></a>

## UNiagaraSystem::SetWarmupTime

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 426 · prototype

```
void UNiagaraSystem::SetWarmupTime(float InWarmupTime)
```

[Разбор связанной реализации](symbols-0376.md#sym-375025)

<a id="sym-366043"></a>

## UNiagaraSystem::SetWarmupTickDelta

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 427 · prototype

```
void UNiagaraSystem::SetWarmupTickDelta(float InWarmupTickDelta)
```

[Разбор связанной реализации](symbols-0376.md#sym-375026)

<a id="sym-366044"></a>

## UNiagaraSystem::ResolveWarmupTickCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 428 · prototype

```
void UNiagaraSystem::ResolveWarmupTickCount()
```

[Разбор связанной реализации](symbols-0376.md#sym-375027)

<a id="sym-366045"></a>

## UNiagaraSystem::GetStatData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 431 · function

```
FNiagaraStatDatabase & UNiagaraSystem::GetStatData()
```

Границы Ctags · строки 431–431

```
431 Возвращает StatDatabase
```

<a id="sym-366046"></a>

## UNiagaraSystem::GetAssetRegistryTagMetadata

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 435 · prototype

```
void UNiagaraSystem::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375050)

<a id="sym-366047"></a>

## UNiagaraSystem::HasOutstandingCompilationRequests

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 438 · prototype

```
bool UNiagaraSystem::HasOutstandingCompilationRequests(bool bIncludingGPUShaders=false) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375051)

Комментарий исходника

```
Are there any pending compile requests?
```

<a id="sym-366048"></a>

## UNiagaraSystem::CompileRequestsShouldBlockGC

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 440 · prototype

```
bool UNiagaraSystem::CompileRequestsShouldBlockGC() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375052)

<a id="sym-366049"></a>

## UNiagaraSystem::ReferencesInstanceEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 443 · prototype

```
bool UNiagaraSystem::ReferencesInstanceEmitter(const FVersionedNiagaraEmitter & Emitter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375041)

Комментарий исходника

```
Determines if this system has the supplied emitter as an editable and simulating emitter instance.
```

<a id="sym-366050"></a>

## UNiagaraSystem::RequestCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 446 · prototype

```
bool UNiagaraSystem::RequestCompile(bool bForce,FNiagaraSystemUpdateContext * OptionalUpdateContext=nullptr,const ITargetPlatform * TargetPlatform=nullptr)
```

[Разбор связанной реализации](symbols-0376.md#sym-375121)

Комментарий исходника

```
Request that any dirty scripts referenced by this system be compiled.
```

<a id="sym-366051"></a>

## UNiagaraSystem::PollForCompilationComplete

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 449 · prototype

```
bool UNiagaraSystem::PollForCompilationComplete(bool bFlushRequestCompile=true)
```

[Разбор связанной реализации](symbols-0376.md#sym-375108)

Комментарий исходника

```
If we have a pending compile request, is it done with yet?
```

<a id="sym-366052"></a>

## UNiagaraSystem::WaitForCompilationComplete

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 452 · prototype

```
void UNiagaraSystem::WaitForCompilationComplete(bool bIncludingGPUShaders=false,bool bShowProgress=true)
```

[Разбор связанной реализации](symbols-0376.md#sym-375104)

Комментарий исходника

```
Blocks until all active compile jobs have finished
```

<a id="sym-366053"></a>

## UNiagaraSystem::WaitForCompilationComplete_SkipPendingOnDemand

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 455 · prototype

```
void UNiagaraSystem::WaitForCompilationComplete_SkipPendingOnDemand(bool bIncludingGPUShaders=false,bool bShowProgress=true)
```

[Разбор связанной реализации](symbols-0376.md#sym-375105)

Комментарий исходника

```
Blocks until all active compile jobs have finished but does not flush any requests that were deferred from loading.
```

<a id="sym-366054"></a>

## UNiagaraSystem::KillAllActiveCompilations

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 458 · prototype

```
void UNiagaraSystem::KillAllActiveCompilations()
```

[Разбор связанной реализации](symbols-0376.md#sym-375096)

Комментарий исходника

```
Tries to abort all running shader compilations
```

<a id="sym-366055"></a>

## UNiagaraSystem::InvalidateActiveCompiles

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 461 · prototype

```
void UNiagaraSystem::InvalidateActiveCompiles()
```

[Разбор связанной реализации](symbols-0376.md#sym-375106)

Комментарий исходника

```
Invalidates any active compilation requests which will ignore their results.
```

<a id="sym-366056"></a>

## UNiagaraSystem::HasActiveCompilations

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 464 · prototype

```
bool UNiagaraSystem::HasActiveCompilations() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375107)

Комментарий исходника

```
Returns true if there are any active compilations.
```

<a id="sym-366057"></a>

## UNiagaraSystem::OnSystemCompiled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 467 · prototype

```
FOnSystemCompiled & UNiagaraSystem::OnSystemCompiled()
```

[Разбор связанной реализации](symbols-0376.md#sym-375099)

Комментарий исходника

```
Delegate called when the system's dependencies have all been compiled.
```

<a id="sym-366058"></a>

## UNiagaraSystem::OnSystemPostEditChange

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 470 · prototype

```
FOnSystemPostEditChange & UNiagaraSystem::OnSystemPostEditChange()
```

[Разбор связанной реализации](symbols-0376.md#sym-375100)

Комментарий исходника

```
Delegate called on PostEditChange.
```

<a id="sym-366059"></a>

## UNiagaraSystem::OnScalabilityChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 473 · prototype

```
FOnScalabilityChanged & UNiagaraSystem::OnScalabilityChanged()
```

[Разбор связанной реализации](symbols-0376.md#sym-375101)

Комментарий исходника

```
Delegate called on effect type or effect type value change
```

<a id="sym-366060"></a>

## UNiagaraSystem::GetEditorData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 476 · prototype

```
UNiagaraEditorDataBase * UNiagaraSystem::GetEditorData()
```

[Разбор связанной реализации](symbols-0376.md#sym-375038)

Комментарий исходника

```
Gets editor specific data stored with this system.
```

<a id="sym-366061"></a>

## UNiagaraSystem::GetEditorParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 479 · prototype

```
UNiagaraEditorParametersAdapterBase * UNiagaraSystem::GetEditorParameters()
```

[Разбор связанной реализации](symbols-0376.md#sym-375040)

Комментарий исходника

```
Gets editor specific parameters stored with this system
```

<a id="sym-366062"></a>

## UNiagaraSystem::GetEditorData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 482 · prototype

```
const UNiagaraEditorDataBase * UNiagaraSystem::GetEditorData() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375039)

Комментарий исходника

```
Gets editor specific data stored with this system.
```

<a id="sym-366063"></a>

## UNiagaraSystem::GetIsolateEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 526 · prototype

```
bool UNiagaraSystem::GetIsolateEnabled() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375097)

<a id="sym-366064"></a>

## UNiagaraSystem::SetIsolateEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 527 · prototype

```
void UNiagaraSystem::SetIsolateEnabled(bool bIsolate)
```

[Разбор связанной реализации](symbols-0376.md#sym-375098)

<a id="sym-366065"></a>

## UNiagaraSystem::UpdateSystemAfterLoad

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 536 · prototype

```
void UNiagaraSystem::UpdateSystemAfterLoad()
```

[Разбор связанной реализации](symbols-0376.md#sym-375010)

<a id="sym-366066"></a>

## UNiagaraSystem::EnsureFullyLoaded

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 537 · prototype

```
void UNiagaraSystem::EnsureFullyLoaded() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375080)

<a id="sym-366067"></a>

## UNiagaraSystem::IsLooping

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 539 · prototype

```
bool UNiagaraSystem::IsLooping() const
```

[Разбор связанной реализации](symbols-0375.md#sym-374999)

<a id="sym-366068"></a>

## UNiagaraSystem::GetEmitterCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 541 · function

```
const TArray<TSharedRef<const FNiagaraEmitterCompiledData>> & UNiagaraSystem::GetEmitterCompiledData() const
```

Границы Ctags · строки 541–541

```
541 Возвращает EmitterCompiledData
```

<a id="sym-366069"></a>

## UNiagaraSystem::GetTargetCompiledScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 544 · function

```
const UNiagaraScript * UNiagaraSystem::GetTargetCompiledScript(const FGuid & EmitterHandleId,ENiagaraScriptUsage ScriptUsage,const FGuid & ScriptUsageId) const
```

AST · строки 544–547

```
546 Возвращает GetTargetCompiledScript(FNiagaraScriptDataKey(EmitterHandleId, ScriptUsage, ScriptUsageId))
```

<a id="sym-366070"></a>

## UNiagaraSystem::GetTargetCompiledScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 550 · prototype

```
UNiagaraScript * UNiagaraSystem::GetTargetCompiledScript(const FNiagaraScriptDataKey & ScriptDataKey) const
```

[Разбор связанной реализации](symbols-0375.md#sym-375000)

Комментарий исходника

```
Gets the script that will have the compiled data for the supplied script data key.
```

<a id="sym-366071"></a>

## UNiagaraSystem::GetSystemCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 552 · function

```
const FNiagaraSystemCompiledData & UNiagaraSystem::GetSystemCompiledData() const
```

Границы Ctags · строки 552–552

```
552 Возвращает SystemCompiledData
```

<a id="sym-366072"></a>

## UNiagaraSystem::GetScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 554 · function

```
TSharedPtr<const FNiagaraScriptRuntimeData> UNiagaraSystem::GetScriptRuntimeData(const FNiagaraEmitterHandle * EmitterHandle,const UNiagaraScript & Script) const
```

AST · строки 554–557

```
556 Возвращает GetScriptRuntimeData(FNiagaraScriptDataKey(EmitterHandle, Script))
```

<a id="sym-366073"></a>

## UNiagaraSystem::GetScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 559 · function

```
TSharedPtr<const FNiagaraScriptRuntimeData> UNiagaraSystem::GetScriptRuntimeData(const FGuid & EmitterHandleId,ENiagaraScriptUsage ScriptUsage,const FGuid & ScriptUsageId) const
```

AST · строки 559–562

```
561 Возвращает GetScriptRuntimeData(FNiagaraScriptDataKey(EmitterHandleId, ScriptUsage, ScriptUsageId))
```

<a id="sym-366074"></a>

## UNiagaraSystem::GetScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 564 · prototype

```
TSharedPtr<const FNiagaraScriptRuntimeData> UNiagaraSystem::GetScriptRuntimeData(const FNiagaraScriptDataKey & ScriptDataKey) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375002)

<a id="sym-366075"></a>

## UNiagaraSystem::FEditorRuntimeCompiledDataHandleDeleter::FEditorRuntimeCompiledDataHandleDeleter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 570 · prototype

```
UNiagaraSystem::FEditorRuntimeCompiledDataHandleDeleter::FEditorRuntimeCompiledDataHandleDeleter(const UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0376.md#sym-375003)

<a id="sym-366076"></a>

## UNiagaraSystem::FEditorRuntimeCompiledDataHandleDeleter::operator ()

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 572 · prototype

```
void UNiagaraSystem::FEditorRuntimeCompiledDataHandleDeleter::operator ()(FNiagaraScriptRuntimeCompiledDataHandle * ObjectToDelete) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375004)

<a id="sym-366077"></a>

## UNiagaraSystem::NotifyScriptRuntimeCompiledDataHandleDeleted

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 577 · prototype

```
void UNiagaraSystem::NotifyScriptRuntimeCompiledDataHandleDeleted(const FObjectKey & OwnerEditorReferenceKey,const FNiagaraScriptDataKey & OwnerScriptDataKey) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375005)

<a id="sym-366078"></a>

## UNiagaraSystem::CreateScriptRuntimeCompiledDataHandle

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 580 · prototype

```
TSharedPtr<const FNiagaraScriptRuntimeCompiledDataHandle> UNiagaraSystem::CreateScriptRuntimeCompiledDataHandle(const FNiagaraScriptDataKey & ScriptDataKey) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375007)

<a id="sym-366079"></a>

## UNiagaraSystem::UsesCollection

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 583 · prototype

```
bool UNiagaraSystem::UsesCollection(const UNiagaraParameterCollection * Collection) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375008)

<a id="sym-366080"></a>

## UNiagaraSystem::SupportsLargeWorldCoordinates

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 585 · function

```
bool UNiagaraSystem::SupportsLargeWorldCoordinates() const
```

AST · строки 585–585

```
585 Возвращает bSupportLargeWorldCoordinates && bLwcEnabledSettingCached
```

<a id="sym-366081"></a>

## UNiagaraSystem::GetLargeWorldCoordinateTileUpdateMode

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 586 · prototype

```
ENiagaraLwcTileUpdateMode UNiagaraSystem::GetLargeWorldCoordinateTileUpdateMode() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375009)

<a id="sym-366082"></a>

## UNiagaraSystem::IsInitialOwnerVelocityFromActor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 588 · function

```
bool UNiagaraSystem::IsInitialOwnerVelocityFromActor() const
```

AST · строки 588–588

```
588 Возвращает bInitialOwnerVelocityFromActor
```

<a id="sym-366083"></a>

## UNiagaraSystem::ReportAnalyticsData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 591 · prototype

```
void UNiagaraSystem::ReportAnalyticsData(bool bIsCooking)
```

[Разбор связанной реализации](symbols-0376.md#sym-375014)

<a id="sym-366084"></a>

## UNiagaraSystem::UsesEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 592 · prototype

```
bool UNiagaraSystem::UsesEmitter(UNiagaraEmitterBase * Emitter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375017)

<a id="sym-366085"></a>

## UNiagaraSystem::UsesEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 593 · prototype

```
bool UNiagaraSystem::UsesEmitter(const FVersionedNiagaraEmitter & VersionedEmitter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375018)

<a id="sym-366086"></a>

## UNiagaraSystem::UsesEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 594 · prototype

```
bool UNiagaraSystem::UsesEmitter(const FVersionedNiagaraEmitterBase & VersionedEmitter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375019)

<a id="sym-366087"></a>

## UNiagaraSystem::UsesScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 595 · prototype

```
bool UNiagaraSystem::UsesScript(const UNiagaraScript * Script) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375013)

<a id="sym-366088"></a>

## UNiagaraSystem::ForceGraphToRecompileOnNextCheck

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 596 · prototype

```
void UNiagaraSystem::ForceGraphToRecompileOnNextCheck()
```

[Разбор связанной реализации](symbols-0376.md#sym-375102)

<a id="sym-366089"></a>

## UNiagaraSystem::SetCompileForEdit

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 597 · prototype

```
void UNiagaraSystem::SetCompileForEdit(bool bNewCompileForEdit)
```

[Разбор связанной реализации](symbols-0376.md#sym-375103)

<a id="sym-366090"></a>

## UNiagaraSystem::GetCompileForEdit

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 598 · function

```
bool UNiagaraSystem::GetCompileForEdit() const
```

AST · строки 598–598

```
598 Возвращает bCompileForEdit
```

<a id="sym-366091"></a>

## UNiagaraSystem::RequestCompileForEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 600 · prototype

```
void UNiagaraSystem::RequestCompileForEmitter(const FVersionedNiagaraEmitter & InEmitter)
```

[Разбор связанной реализации](symbols-0376.md#sym-375020)

<a id="sym-366092"></a>

## UNiagaraSystem::RecomputeExecutionOrderForEmitter

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 601 · prototype

```
void UNiagaraSystem::RecomputeExecutionOrderForEmitter(const FVersionedNiagaraEmitter & InEmitter)
```

[Разбор связанной реализации](symbols-0376.md#sym-375021)

<a id="sym-366093"></a>

## UNiagaraSystem::RecomputeExecutionOrderForDataInterface

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 602 · prototype

```
void UNiagaraSystem::RecomputeExecutionOrderForDataInterface(class UNiagaraDataInterface * DataInterface)
```

[Разбор связанной реализации](symbols-0376.md#sym-375022)

<a id="sym-366094"></a>

## UNiagaraSystem::ShouldUseRapidIterationParameters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 604 · function

```
bool UNiagaraSystem::ShouldUseRapidIterationParameters() const
```

AST · строки 604–604

```
604 Возвращает bCompileForEdit ? !bBakeOutRapidIteration : !bBakeOutRapidIterationOnCook
```

<a id="sym-366095"></a>

## UNiagaraSystem::ShouldTrimAttributes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 605 · function

```
bool UNiagaraSystem::ShouldTrimAttributes() const
```

Выбирает возвращаемое выражение по условию bCompileForEdit. При истинном условии вычисляется bTrimAttributes, при ложном — bTrimAttributesOnCook.

AST · строки 605–605

```
605 Возвращает bCompileForEdit ? bTrimAttributes : bTrimAttributesOnCook
```

<a id="sym-366096"></a>

## UNiagaraSystem::ShouldIgnoreParticleReadsForAttributeTrim

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 606 · function

```
bool UNiagaraSystem::ShouldIgnoreParticleReadsForAttributeTrim() const
```

AST · строки 606–606

```
606 Возвращает bIgnoreParticleReadsForAttributeTrim
```

<a id="sym-366097"></a>

## UNiagaraSystem::ShouldDisableDebugSwitches

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 607 · function

```
bool UNiagaraSystem::ShouldDisableDebugSwitches() const
```

Выбирает возвращаемое выражение по условию bCompileForEdit. При истинном условии вычисляется bDisableDebugSwitches, при ложном — bDisableDebugSwitchesOnCook.

AST · строки 607–607

```
607 Возвращает bCompileForEdit ? bDisableDebugSwitches : bDisableDebugSwitchesOnCook
```

<a id="sym-366098"></a>

## UNiagaraSystem::ShouldCompressAttributes

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 608 · function

```
bool UNiagaraSystem::ShouldCompressAttributes() const
```

AST · строки 608–608

```
608 Возвращает bCompressAttributes
```

<a id="sym-366099"></a>

## UNiagaraSystem::SetBakeOutRapidIterationOnCook

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 610 · function

```
void UNiagaraSystem::SetBakeOutRapidIterationOnCook(bool bBakeOut)
```

AST · строки 610–610

```
610 Записывает в bBakeOutRapidIteration значение bBakeOut
610 Записывает в bBakeOutRapidIterationOnCook значение bBakeOut
```

<a id="sym-366100"></a>

## UNiagaraSystem::SetTrimAttributesOnCook

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 611 · function

```
void UNiagaraSystem::SetTrimAttributesOnCook(bool bTrim)
```

AST · строки 611–611

```
611 Записывает в bTrimAttributes значение bTrim
611 Записывает в bTrimAttributesOnCook значение bTrim
```

<a id="sym-366101"></a>

## UNiagaraSystem::GetPerformanceStateScopeMode

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 614 · prototype

```
ENiagaraPerformanceStateScopeMode UNiagaraSystem::GetPerformanceStateScopeMode() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375023)

Комментарий исходника

```
Returns information on the availability of performance stat scopes
```

<a id="sym-366102"></a>

## UNiagaraSystem::NeedsRequestCompile

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 617 · function

```
bool UNiagaraSystem::NeedsRequestCompile() const
```

Результат определяет оператор != для левого операнда RequestCompileStatus и правого операнда ERequestCompileStatus::None.

AST · строки 617–617

```
617 Возвращает RequestCompileStatus != ERequestCompileStatus::None
```

<a id="sym-366103"></a>

## UNiagaraSystem::ComputeEmitterPriority

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 763 · prototype

```
bool UNiagaraSystem::ComputeEmitterPriority(int32 EmitterIdx,TArray<int32,TInlineAllocator<32>> & EmitterPriorities,const TBitArray<TInlineAllocator<32>> & EmitterDependencyGraph)
```

[Разбор связанной реализации](symbols-0376.md#sym-375053)

Комментарий исходника

```
Computes emitter priorities based on the dependency information.
```

<a id="sym-366104"></a>

## UNiagaraSystem::FindDataInterfaceDependencies

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 766 · prototype

```
void UNiagaraSystem::FindDataInterfaceDependencies(const FGuid & EmitterHandleId,const UNiagaraScript * Script,TArray<FVersionedNiagaraEmitter> & Dependencies)
```

[Разбор связанной реализации](symbols-0376.md#sym-375055)

Комментарий исходника

```
Queries all the data interfaces in the array for emitter dependencies.
```

<a id="sym-366105"></a>

## UNiagaraSystem::FindEventDependencies

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 769 · prototype

```
void UNiagaraSystem::FindEventDependencies(FVersionedNiagaraEmitterData * EmitterData,TArray<FVersionedNiagaraEmitter> & Dependencies)
```

[Разбор связанной реализации](symbols-0376.md#sym-375054)

Комментарий исходника

```
Looks at all the event handlers in the emitter to determine which other emitters it depends on.
```

<a id="sym-366106"></a>

## UNiagaraSystem::ComputeEmittersExecutionOrder

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 772 · prototype

```
void UNiagaraSystem::ComputeEmittersExecutionOrder()
```

[Разбор связанной реализации](symbols-0376.md#sym-375056)

Комментарий исходника

```
Computes the order in which the emitters in the Emitters array will be ticked and stores the results in EmitterExecutionOrder.
```

<a id="sym-366107"></a>

## UNiagaraSystem::ComputeRenderersDrawOrder

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 775 · prototype

```
void UNiagaraSystem::ComputeRenderersDrawOrder()
```

[Разбор связанной реализации](symbols-0376.md#sym-375060)

Комментарий исходника

```
Computes the order in which renderers will render
```

<a id="sym-366108"></a>

## UNiagaraSystem::CacheFromCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 778 · prototype

```
void UNiagaraSystem::CacheFromCompiledData()
```

[Разбор связанной реализации](symbols-0376.md#sym-375064)

Комментарий исходника

```
Cache data & accessors from the compiled data, allows us to avoid per instance.
```

<a id="sym-366109"></a>

## UNiagaraSystem::GetEmitterExecutionOrder

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 780 · function

```
TConstArrayView<FNiagaraEmitterExecutionIndex> UNiagaraSystem::GetEmitterExecutionOrder() const
```

Возвращает результат MakeArrayView с аргументами EmitterExecutionOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 780–780

```
780 Возвращает MakeArrayView(EmitterExecutionOrder)
```

<a id="sym-366110"></a>

## UNiagaraSystem::GetRendererPostTickOrder

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 781 · function

```
TConstArrayView<FNiagaraRendererExecutionIndex> UNiagaraSystem::GetRendererPostTickOrder() const
```

Возвращает результат MakeArrayView с аргументами RendererPostTickOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 781–781

```
781 Возвращает MakeArrayView(RendererPostTickOrder)
```

<a id="sym-366111"></a>

## UNiagaraSystem::GetRendererCompletionOrder

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 782 · function

```
TConstArrayView<FNiagaraRendererExecutionIndex> UNiagaraSystem::GetRendererCompletionOrder() const
```

Возвращает результат MakeArrayView с аргументами RendererCompletionOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 782–782

```
782 Возвращает MakeArrayView(RendererCompletionOrder)
```

<a id="sym-366112"></a>

## UNiagaraSystem::GetRendererDrawOrder

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 784 · function

```
TConstArrayView<int32> UNiagaraSystem::GetRendererDrawOrder() const
```

Возвращает результат MakeArrayView с аргументами RendererDrawOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 784–784

```
784 Возвращает MakeArrayView(RendererDrawOrder)
```

<a id="sym-366113"></a>

## UNiagaraSystem::GetParameterCollectionOverride

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 789 · function

```
UNiagaraParameterCollectionInstance * UNiagaraSystem::GetParameterCollectionOverride(UNiagaraParameterCollection * Collection)
```

AST · строки 789–798

```
791 Объявляет — auto* Found = ParameterCollectionOverrides.FindByPredicate( [&](const UNiagaraParameterCollectionInstance* CheckInst) { return CheckInst && Collection == CheckInst->Collection; });
797 Возвращает Found ? *Found : nullptr
```

<a id="sym-366114"></a>

## UNiagaraSystem::GetParameterCollectionOverride::__anon0ca21f720102

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 793 · function

```
UNiagaraSystem::GetParameterCollectionOverride::__anon0ca21f720102(const UNiagaraParameterCollectionInstance* CheckInst)
```

Лямбда AST · строки 793–795

```
792 Захват лямбды — [&]
794 Возвращает CheckInst && Collection == CheckInst->Collection
```

<a id="sym-366115"></a>

## UNiagaraSystem::HasDIsWithPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 818 · function

```
bool UNiagaraSystem::HasDIsWithPostSimulateTick() const
```

AST · строки 818–818

```
818 Возвращает bHasDIsWithPostSimulateTick
```

<a id="sym-366116"></a>

## UNiagaraSystem::AllDIsPostSimulateCanOverlapFrames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 819 · function

```
bool UNiagaraSystem::AllDIsPostSimulateCanOverlapFrames() const
```

AST · строки 819–819

```
819 Возвращает bAllDIsPostSimulateCanOverlapFrames
```

<a id="sym-366117"></a>

## UNiagaraSystem::AsyncWorkCanOverlapTickGroups

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 820 · function

```
bool UNiagaraSystem::AsyncWorkCanOverlapTickGroups() const
```

AST · строки 820–820

```
820 Возвращает bAllDIsPostStageCanOverlapTickGroups
```

<a id="sym-366118"></a>

## UNiagaraSystem::HasAnyGPUEmitters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 821 · function

```
bool UNiagaraSystem::HasAnyGPUEmitters() const
```

AST · строки 821–821

```
821 Возвращает bHasAnyGPUEmitters
```

<a id="sym-366119"></a>

## UNiagaraSystem::NeedsGPUContextInitForDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 822 · function

```
bool UNiagaraSystem::NeedsGPUContextInitForDataInterfaces() const
```

AST · строки 822–822

```
822 Возвращает bNeedsGPUContextInitForDataInterfaces
```

<a id="sym-366120"></a>

## UNiagaraSystem::GetFixedBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 824 · prototype

```
FBox UNiagaraSystem::GetFixedBounds() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375066)

<a id="sym-366121"></a>

## UNiagaraSystem::SetFixedBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 825 · function

```
void UNiagaraSystem::SetFixedBounds(const FBox & Box)
```

Выполняет присваивание FixedBounds из Box. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 825–825

```
825 Записывает в FixedBounds значение Box
```

<a id="sym-366122"></a>

## UNiagaraSystem::GetInitialStreamingBounds

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 827 · function

```
FBox UNiagaraSystem::GetInitialStreamingBounds() const
```

AST · строки 827–827

```
827 Возвращает bUseInitialStreamingBounds ? InitialStreamingBounds : FBox()
```

<a id="sym-366123"></a>

## UNiagaraSystem::SetEffectType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 830 · prototype

```
void UNiagaraSystem::SetEffectType(UNiagaraEffectType * EffectType)
```

[Разбор связанной реализации](symbols-0376.md#sym-375134)

<a id="sym-366124"></a>

## UNiagaraSystem::GetSystemScalabilityOverrides

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 832 · function

```
FNiagaraSystemScalabilityOverrides & UNiagaraSystem::GetSystemScalabilityOverrides()
```

Границы Ctags · строки 832–832

```
832 Возвращает SystemScalabilityOverrides
```

<a id="sym-366125"></a>

## UNiagaraSystem::GetOverrideScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 833 · function

```
bool UNiagaraSystem::GetOverrideScalabilitySettings() const
```

AST · строки 833–833

```
833 Возвращает bOverrideScalabilitySettings
```

<a id="sym-366126"></a>

## UNiagaraSystem::SetOverrideScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 834 · function

```
void UNiagaraSystem::SetOverrideScalabilitySettings(bool bOverride)
```

Выполняет присваивание bOverrideScalabilitySettings из bOverride. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 834–834

```
834 Записывает в bOverrideScalabilitySettings значение bOverride
```

<a id="sym-366127"></a>

## UNiagaraSystem::GatherStaticVariables

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 836 · prototype

```
void UNiagaraSystem::GatherStaticVariables(TArray<FNiagaraVariable> & OutVars,TArray<FNiagaraVariable> & OutEmitterVars) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375135)

<a id="sym-366128"></a>

## UNiagaraSystem::GetEffectType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 838 · prototype

```
UNiagaraEffectType * UNiagaraSystem::GetEffectType() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375131)

<a id="sym-366129"></a>

## UNiagaraSystem::GetScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 839 · function

```
const FNiagaraSystemScalabilitySettings & UNiagaraSystem::GetScalabilitySettings() const
```

Границы Ctags · строки 839–839

```
839 Возвращает CurrentScalabilitySettings
```

<a id="sym-366130"></a>

## UNiagaraSystem::GetCurrentOverrideSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 840 · prototype

```
const FNiagaraSystemScalabilityOverride & UNiagaraSystem::GetCurrentOverrideSettings() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375132)

<a id="sym-366131"></a>

## UNiagaraSystem::NeedsSortedSignificanceCull

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 841 · function

```
bool UNiagaraSystem::NeedsSortedSignificanceCull() const
```

AST · строки 841–841

```
841 Возвращает bNeedsSortedSignificanceCull
```

<a id="sym-366132"></a>

## UNiagaraSystem::GetReadinessSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 843 · prototype

```
const FNiagaraReadinessSettings & UNiagaraSystem::GetReadinessSettings() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375133)

<a id="sym-366133"></a>

## UNiagaraSystem::GetHighestEmitterImportance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 844 · function

```
ENiagaraEmitterImportance UNiagaraSystem::GetHighestEmitterImportance() const
```

AST · строки 844–844

```
844 Возвращает MaxEmitterImportance
```

<a id="sym-366134"></a>

## UNiagaraSystem::GetMaxInstanceCounts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 846 · prototype

```
void UNiagaraSystem::GetMaxInstanceCounts(int32 & OutSystemInstanceMax,int32 & OutFXTypeInstanceMax,bool bBudgetAdjusted) const
```

[Разбор связанной реализации](symbols-0367.md#sym-366188)

<a id="sym-366135"></a>

## UNiagaraSystem::GetScalabilityPlatformSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 848 · function

```
FNiagaraPlatformSet & UNiagaraSystem::GetScalabilityPlatformSet()
```

Границы Ctags · строки 848–848

```
848 Возвращает Platforms
```

<a id="sym-366136"></a>

## UNiagaraSystem::GetScalabilityPlatformSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 849 · function

```
const FNiagaraPlatformSet & UNiagaraSystem::GetScalabilityPlatformSet() const
```

Границы Ctags · строки 849–849

```
849 Возвращает Platforms
```

<a id="sym-366137"></a>

## UNiagaraSystem::IsAllowedByScalability

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 852 · prototype

```
bool UNiagaraSystem::IsAllowedByScalability() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375139)

Комментарий исходника

```
Returns true if this emitter's platform filter allows it on this platform and quality level.
```

<a id="sym-366138"></a>

## UNiagaraSystem::UpdateScalability

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 854 · prototype

```
void UNiagaraSystem::UpdateScalability()
```

[Разбор связанной реализации](symbols-0376.md#sym-375140)

<a id="sym-366139"></a>

## UNiagaraSystem::GetCullProxyMode

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 856 · prototype

```
ENiagaraCullProxyMode UNiagaraSystem::GetCullProxyMode() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375141)

<a id="sym-366140"></a>

## UNiagaraSystem::GetStatID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 862 · prototype

```
TStatId UNiagaraSystem::GetStatID(bool bGameThread,bool bConcurrent) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375127)

<a id="sym-366141"></a>

## UNiagaraSystem::AddToInstanceCountStat

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 863 · prototype

```
void UNiagaraSystem::AddToInstanceCountStat(int32 NumInstances,bool bSolo) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375128)

<a id="sym-366142"></a>

## UNiagaraSystem::GetCrashReporterTag

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 865 · prototype

```
const FString & UNiagaraSystem::GetCrashReporterTag() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375142)

<a id="sym-366143"></a>

## UNiagaraSystem::CanObtainEmitterAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 866 · prototype

```
bool UNiagaraSystem::CanObtainEmitterAttribute(const FNiagaraVariableBase & InVarWithUniqueNameNamespace,FNiagaraTypeDefinition & OutBoundType) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375081)

<a id="sym-366144"></a>

## UNiagaraSystem::CanObtainSystemAttribute

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 867 · prototype

```
bool UNiagaraSystem::CanObtainSystemAttribute(const FNiagaraVariableBase & InVar,FNiagaraTypeDefinition & OutBoundType) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375082)

<a id="sym-366145"></a>

## UNiagaraSystem::CanObtainUserVariable

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 868 · prototype

```
bool UNiagaraSystem::CanObtainUserVariable(const FNiagaraVariableBase & InVar) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375083)

<a id="sym-366146"></a>

## UNiagaraSystem::GetMessageStore

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 871 · function

```
FNiagaraMessageStore & UNiagaraSystem::GetMessageStore()
```

Границы Ctags · строки 871–871

```
871 Возвращает MessageStore
```

<a id="sym-366147"></a>

## UNiagaraSystem::GetAssetGuid

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 872 · function

```
const FGuid & UNiagaraSystem::GetAssetGuid() const
```

Границы Ctags · строки 872–872

```
872 Возвращает AssetGuid
```

<a id="sym-366148"></a>

## UNiagaraSystem::RegisterActiveInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 875 · prototype

```
void UNiagaraSystem::RegisterActiveInstance()
```

[Разбор связанной реализации](symbols-0367.md#sym-366186)

<a id="sym-366149"></a>

## UNiagaraSystem::UnregisterActiveInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 876 · prototype

```
void UNiagaraSystem::UnregisterActiveInstance()
```

[Разбор связанной реализации](symbols-0367.md#sym-366187)

<a id="sym-366150"></a>

## UNiagaraSystem::GetActiveInstancesCount

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 877 · function

```
int32 & UNiagaraSystem::GetActiveInstancesCount()
```

Границы Ctags · строки 877–877

```
877 Возвращает ActiveInstances
```

<a id="sym-366151"></a>

## UNiagaraSystem::GetBakerSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 880 · prototype

```
UNiagaraBakerSettings * UNiagaraSystem::GetBakerSettings()
```

[Разбор связанной реализации](symbols-0376.md#sym-375149)

<a id="sym-366152"></a>

## UNiagaraSystem::GetBakerGeneratedSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 881 · function

```
const UNiagaraBakerSettings * UNiagaraSystem::GetBakerGeneratedSettings() const
```

AST · строки 881–881

```
881 Возвращает BakerGeneratedSettings
```

<a id="sym-366153"></a>

## UNiagaraSystem::SetBakerGeneratedSettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 882 · prototype

```
void UNiagaraSystem::SetBakerGeneratedSettings(UNiagaraBakerSettings * Settings)
```

[Разбор связанной реализации](symbols-0376.md#sym-375150)

<a id="sym-366154"></a>

## UNiagaraSystem::GetCachedTraversalData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 885 · prototype

```
const TSharedPtr<FNiagaraGraphCachedDataBase,ESPMode::ThreadSafe> & UNiagaraSystem::GetCachedTraversalData() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375119)

Комментарий исходника

```
Get the cached parameter map traversal for this emitter.
```

<a id="sym-366155"></a>

## UNiagaraSystem::InvalidateCachedData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 886 · prototype

```
void UNiagaraSystem::InvalidateCachedData()
```

[Разбор связанной реализации](symbols-0376.md#sym-375120)

<a id="sym-366156"></a>

## UNiagaraSystem::GraphSourceChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 887 · prototype

```
void UNiagaraSystem::GraphSourceChanged()
```

[Разбор связанной реализации](symbols-0376.md#sym-375012)

<a id="sym-366157"></a>

## UNiagaraSystem::ResetToEmptySystem

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 890 · prototype

```
void UNiagaraSystem::ResetToEmptySystem()
```

[Разбор связанной реализации](symbols-0376.md#sym-375125)

Комментарий исходника

```
Resets internal data leaving it in a state which would have minimal cost to exist in headless builds (servers)
```

<a id="sym-366158"></a>

## UNiagaraSystem::OnCompiledDataInterfaceChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 893 · prototype

```
void UNiagaraSystem::OnCompiledDataInterfaceChanged()
```

[Разбор связанной реализации](symbols-0376.md#sym-375077)

Комментарий исходника

```
Updates any post compile data based upon data interfaces.
```

<a id="sym-366159"></a>

## UNiagaraSystem::OnCompiledUObjectChanged

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 896 · prototype

```
void UNiagaraSystem::OnCompiledUObjectChanged()
```

[Разбор связанной реализации](symbols-0376.md#sym-375078)

Комментарий исходника

```
Updates the system post UObject change.
```

<a id="sym-366160"></a>

## UNiagaraSystem::PrepareRapidIterationParametersForCompilation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 899 · prototype

```
void UNiagaraSystem::PrepareRapidIterationParametersForCompilation()
```

[Разбор связанной реализации](symbols-0376.md#sym-375118)

Комментарий исходника

```
Updates the rapid iteration parameters for all scripts referenced by the system.
```

<a id="sym-366161"></a>

## UNiagaraSystem::AllowValidation

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 901 · function

```
bool UNiagaraSystem::AllowValidation() const
```

AST · строки 901–901

```
901 Возвращает bAllowValidation
```

<a id="sym-366162"></a>

## UNiagaraSystem::GetSystemStateData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 905 · prototype

```
const FNiagaraSystemStateData & UNiagaraSystem::GetSystemStateData() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375094)

Комментарий исходника

```
Access the code system state data.
```

<a id="sym-366163"></a>

## UNiagaraSystem::GetSystemStateModeString

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 908 · prototype

```
const TCHAR * UNiagaraSystem::GetSystemStateModeString() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375095)

Комментарий исходника

```
Used for debug HUD / viewport to convey what mode we are running in
```

<a id="sym-366164"></a>

## UNiagaraSystem::QueryCompileComplete

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 918 · prototype

```
bool UNiagaraSystem::QueryCompileComplete(bool bWait)
```

[Разбор связанной реализации](symbols-0376.md#sym-375113)

Комментарий исходника

```
Since the shader compilation is done in another process, this is used to check if the result for any ongoing compilations is done.
  If bWait is true then this *blocks* the game thread (and ui) until all shader compilations are finished.
Results from the compilation will be applied to the system unless there's already another compilation queued up
```

<a id="sym-366165"></a>

## UNiagaraSystem::BroadcastOnSystemCompiled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 920 · prototype

```
void UNiagaraSystem::BroadcastOnSystemCompiled()
```

[Разбор связанной реализации](symbols-0376.md#sym-375114)

<a id="sym-366166"></a>

## UNiagaraSystem::EvaluateCompileResultDependencies

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 922 · prototype

```
void UNiagaraSystem::EvaluateCompileResultDependencies() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375109)

<a id="sym-366167"></a>

## UNiagaraSystem::InitEmitterCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 924 · prototype

```
void UNiagaraSystem::InitEmitterCompiledData()
```

[Разбор связанной реализации](symbols-0376.md#sym-375122)

<a id="sym-366168"></a>

## UNiagaraSystem::InitSystemCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 926 · prototype

```
void UNiagaraSystem::InitSystemCompiledData()
```

[Разбор связанной реализации](symbols-0376.md#sym-375123)

<a id="sym-366169"></a>

## UNiagaraSystem::InitEmitterVariableAliasNames

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 929 · prototype

```
void UNiagaraSystem::InitEmitterVariableAliasNames(FNiagaraEmitterCompiledData & EmitterCompiledDataToInit,const UNiagaraEmitter * InAssociatedEmitter)
```

[Разбор связанной реализации](symbols-0376.md#sym-375115)

Комментарий исходника

```
Helper for filling in precomputed variable names per emitter. Converts an emitter parameter "Emitter.XXXX" into it's real parameter name.
```

<a id="sym-366170"></a>

## UNiagaraSystem::GetEmitterVariableAliasName

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 932 · prototype

```
const FName UNiagaraSystem::GetEmitterVariableAliasName(const FNiagaraVariableBase & InEmitterVar,const UNiagaraEmitter * InEmitter) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375116)

Комментарий исходника

```
Helper for generating aliased FNiagaraVariable names for the Emitter they are associated with.
```

<a id="sym-366171"></a>

## UNiagaraSystem::InitEmitterDataSetCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 935 · prototype

```
void UNiagaraSystem::InitEmitterDataSetCompiledData(FNiagaraDataSetCompiledData & DataSetToInit,const FNiagaraEmitterHandle & InAssociatedEmitterHandle)
```

[Разбор связанной реализации](symbols-0376.md#sym-375117)

Комментарий исходника

```
Helper for filling in attribute datasets per emitter.
```

<a id="sym-366172"></a>

## UNiagaraSystem::InitScriptCompiledData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 937 · prototype

```
void UNiagaraSystem::InitScriptCompiledData()
```

[Разбор связанной реализации](symbols-0376.md#sym-375067)

<a id="sym-366173"></a>

## UNiagaraSystem::InvalidateScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 939 · prototype

```
void UNiagaraSystem::InvalidateScriptRuntimeData()
```

[Разбор связанной реализации](symbols-0376.md#sym-375069)

<a id="sym-366174"></a>

## UNiagaraSystem::PreSaveScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 941 · prototype

```
void UNiagaraSystem::PreSaveScriptRuntimeData(FObjectPreSaveContext ObjectSaveContext)
```

[Разбор связанной реализации](symbols-0376.md#sym-375070)

<a id="sym-366175"></a>

## UNiagaraSystem::ResolveRequiresScripts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 945 · prototype

```
void UNiagaraSystem::ResolveRequiresScripts()
```

[Разбор связанной реализации](symbols-0376.md#sym-375136)

<a id="sym-366176"></a>

## UNiagaraSystem::ResolveScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 946 · prototype

```
void UNiagaraSystem::ResolveScalabilitySettings()
```

[Разбор связанной реализации](symbols-0376.md#sym-375137)

<a id="sym-366177"></a>

## UNiagaraSystem::UpdatePostCompileDIInfo

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 947 · prototype

```
void UNiagaraSystem::UpdatePostCompileDIInfo()
```

[Разбор связанной реализации](symbols-0376.md#sym-375072)

<a id="sym-366178"></a>

## UNiagaraSystem::UpdateDITickFlags

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 948 · prototype

```
void UNiagaraSystem::UpdateDITickFlags()
```

[Разбор связанной реализации](symbols-0376.md#sym-375073)

<a id="sym-366179"></a>

## UNiagaraSystem::UpdateHasGPUEmitters

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 949 · prototype

```
void UNiagaraSystem::UpdateHasGPUEmitters()
```

[Разбор связанной реализации](symbols-0376.md#sym-375075)

<a id="sym-366180"></a>

## UNiagaraSystem::PostLoadScriptRuntimeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 951 · prototype

```
void UNiagaraSystem::PostLoadScriptRuntimeData()
```

[Разбор связанной реализации](symbols-0376.md#sym-375076)

<a id="sym-366181"></a>

## UNiagaraSystem::AllowCullingForLocalPlayers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 1148 · function

```
bool UNiagaraSystem::AllowCullingForLocalPlayers() const
```

AST · строки 1148–1148

```
1148 Возвращает bAllowCullingForLocalPlayers
```

<a id="sym-366182"></a>

## UNiagaraSystem::GetStaticBuffers

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 1150 · function

```
const FNiagaraSystemStaticBuffers * UNiagaraSystem::GetStaticBuffers() const
```

Возвращает результат StaticBuffers.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1150–1150

```
1150 Возвращает StaticBuffers.Get()
```

<a id="sym-366183"></a>

## UNiagaraSystem::UpdateStatID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 1153 · prototype

```
void UNiagaraSystem::UpdateStatID() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375129)

<a id="sym-366184"></a>

## UNiagaraSystem::GenerateStatID

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 1154 · prototype

```
void UNiagaraSystem::GenerateStatID() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375130)

<a id="sym-366185"></a>

## UNiagaraSystem::FStaticBuffersDeletor::operator ()

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 1209 · prototype

```
void UNiagaraSystem::FStaticBuffersDeletor::operator ()(FNiagaraSystemStaticBuffers * Ptr) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374981)

<a id="sym-366186"></a>

## UNiagaraSystem::RegisterActiveInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 1218 · function

```
void UNiagaraSystem::RegisterActiveInstance()
```

AST · строки 1218–1221

```
1220 Операция — ++ActiveInstances
```

<a id="sym-366187"></a>

## UNiagaraSystem::UnregisterActiveInstance

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 1223 · function

```
void UNiagaraSystem::UnregisterActiveInstance()
```

AST · строки 1223–1226

```
1225 Операция — --ActiveInstances
```

<a id="sym-366188"></a>

## UNiagaraSystem::GetMaxInstanceCounts

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystem.h, строка 1229 · function

```
void UNiagaraSystem::GetMaxInstanceCounts(int32 & OutSystemInstanceMax,int32 & OutFXTypeInstanceMax,bool bBudgetAdjusted) const
```

AST · строки 1229–1249

```
1231 Записывает в OutSystemInstanceMax значение CurrentScalabilitySettings.MaxSystemInstances
1232 Записывает в OutFXTypeInstanceMax значение CurrentScalabilitySettings.MaxInstances
1234 Если (bBudgetAdjusted && (CurrentScalabilitySettings.BudgetScaling.bScaleMaxInstanceCountByGlobalBudgetUse || CurrentScalabilitySettings.BudgetScaling.bScaleSystemInstanceCountByGlobalBudgetUse))
1236   Объявляет — float Usage = FFXBudget::GetWorstAdjustedUsage();
1238   Если (CurrentScalabilitySettings.bCullMaxInstanceCount && CurrentScalabilitySettings.BudgetScaling.bScaleMaxInstanceCountByGlobalBudgetUse)
1240     Объявляет — const float Scale = CurrentScalabilitySettings.BudgetScaling.MaxInstanceCountScaleByGlobalBudgetUse.Evaluate(Usage);
1241     Записывает в OutFXTypeInstanceMax значение int32(float(OutFXTypeInstanceMax) * Scale)
1243   Если (CurrentScalabilitySettings.bCullPerSystemMaxInstanceCount && CurrentScalabilitySettings.BudgetScaling.bScaleSystemInstanceCountByGlobalBudgetUse)
1245     Объявляет — const float Scale = CurrentScalabilitySettings.BudgetScaling.MaxSystemInstanceCountScaleByGlobalBudgetUse.Evaluate(Usage);
1246     Записывает в OutSystemInstanceMax значение int32(float(OutSystemInstanceMax) * Scale)
```

<a id="sym-366189"></a>

## UNiagaraSystem::ForEachScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystemImpl.h, строка 15 · function

```
void UNiagaraSystem::ForEachScript(TAction Func) const
```

AST · строки 15–30

```
17 Вызывает Func(SystemSpawnScript)
18 Вызывает Func(SystemUpdateScript)
20 Перебор — for (const FNiagaraEmitterHandle& Handle : EmitterHandles)
22   Если (Handle.GetIsEnabled())
24     Если (FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData())
26       Вызывает EmitterData->ForEachScript(Func)
```

<a id="sym-366190"></a>

## UNiagaraSystem::ForEachScriptWithOwningContext

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystemImpl.h, строка 33 · function

```
void UNiagaraSystem::ForEachScriptWithOwningContext(TAction Func) const
```

AST · строки 33–48

```
35 Вызывает Func(this, nullptr, SystemSpawnScript)
36 Вызывает Func(this, nullptr, SystemUpdateScript)
38 Перебор — for (const FNiagaraEmitterHandle& Handle : EmitterHandles)
40   Если (Handle.GetIsEnabled())
42     Если (FVersionedNiagaraEmitterData* EmitterData = Handle.GetEmitterData())
44       Вызывает EmitterData->ForEachScript([this, &Handle, &Func](UNiagaraScript* Script) { Func(this, &Handle, Script); })
```

<a id="sym-366191"></a>

## UNiagaraSystem::ForEachScriptWithOwningContext::__anon063d88240102

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystemImpl.h, строка 44 · function

```
UNiagaraSystem::ForEachScriptWithOwningContext::__anon063d88240102(UNiagaraScript* Script)
```

Лямбда AST · строки 44–44

```
44 Захват лямбды — [this, &Handle, &Func]
44 Вызывает Func(this, &Handle, Script)
```

<a id="sym-366192"></a>

## UNiagaraSystem::ForEachScriptWithRuntimeData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystemImpl.h, строка 51 · function

```
void UNiagaraSystem::ForEachScriptWithRuntimeData(TAction Func) const
```

AST · строки 51–69

```
53 Объявляет — auto RuntimeDataFunc = [&Func](const UNiagaraSystem* OwningSystem, const FNiagaraEmitterHandle* OwningEmitterHandle, UNiagaraScript* Script) { if (Script == nullptr) { return; } FGuid EmitterHandleId = OwningEmitterHandle != nullptr ? OwningEmitterHandle->GetId() : FGuid(); const FNiagaraScriptRuntimeData* ScriptRuntimeData = OwningSystem->GetScriptRuntimeData(OwningEmitterHandle, *Script).Get(); if (ScriptRuntimeData != nullptr) { Func(Script, ScriptRuntimeData); } };
68 Вызывает ForEachScriptWithOwningContext(RuntimeDataFunc)
```

<a id="sym-366193"></a>

## UNiagaraSystem::ForEachScriptWithRuntimeData::__anon063d88240202

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystemImpl.h, строка 54 · function

```
UNiagaraSystem::ForEachScriptWithRuntimeData::__anon063d88240202(const UNiagaraSystem* OwningSystem, const FNiagaraEmitterHandle* OwningEmitterHandle, UNiagaraScript* Script)
```

Лямбда AST · строки 54–66

```
53 Захват лямбды — [&Func]
55 Если (Script == nullptr)
57   Завершает вызов без значения
60 Объявляет — FGuid EmitterHandleId = OwningEmitterHandle != nullptr ? OwningEmitterHandle->GetId() : FGuid();
61 Объявляет — const FNiagaraScriptRuntimeData* ScriptRuntimeData = OwningSystem->GetScriptRuntimeData(OwningEmitterHandle, *Script).Get();
62 Если (ScriptRuntimeData != nullptr)
64   Вызывает Func(Script, ScriptRuntimeData)
```

<a id="sym-366194"></a>

## UNiagaraSystem::ForEachPlatformSet

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystemImpl.h, строка 73 · function

```
void UNiagaraSystem::ForEachPlatformSet(TAction Func)
```

AST · строки 73–119

```
76 Перебор — for (FNiagaraSystemScalabilityOverride& Override : SystemScalabilityOverrides.Overrides)
78   Вызывает Func(Override.Platforms)
82 Перебор — for (UNiagaraDataInterface* DI : GetExposedParameters().GetDataInterfaces())
84   Если (UNiagaraDataInterfacePlatformSet* PlatformSetDI = Cast<UNiagaraDataInterfacePlatformSet>(DI))
86     Вызывает Func(PlatformSetDI->Platforms)
91 Объявляет — auto HandleScript = [this,Func](UNiagaraScript* NiagaraScript) { if (NiagaraScript) { const FNiagaraScriptRuntimeData* ScriptRuntimeData = GetScriptRuntimeData(nullptr, *NiagaraScript).Get(); if (ScriptRuntimeData != nullptr) { for (const FNiagaraScriptResolvedDataInterfaceInfo& DataInterfaceInfo : ScriptRuntimeData->GetResolvedDataInterfaces()) { if (UNiagaraDataInterfacePlatformSet* PlatformSetDI = Cast<UNiagaraDataInterfacePlatformSet>(DataInterfaceInfo.ResolvedDataInterface)) { Func(PlatformSetDI->Platforms); } } } } };
108 Вызывает HandleScript(SystemSpawnScript)
109 Вызывает HandleScript(SystemUpdateScript)
112 Перебор — for (FNiagaraEmitterHandle& Handle : EmitterHandles)
114   Если (FVersionedNiagaraEmitterData* Emitter = Handle.GetEmitterData())
116     Вызывает Emitter->ForEachPlatformSet(*this, Handle.GetId(), Func)
```

<a id="sym-366195"></a>

## UNiagaraSystem::ForEachPlatformSet::__anon063d88240302

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraSystemImpl.h, строка 92 · function

```
UNiagaraSystem::ForEachPlatformSet::__anon063d88240302(UNiagaraScript* NiagaraScript)
```

Лямбда AST · строки 92–107

```
91 Захват лямбды — [this,Func]
93 Если (NiagaraScript)
95   Объявляет — const FNiagaraScriptRuntimeData* ScriptRuntimeData = GetScriptRuntimeData(nullptr, *NiagaraScript).Get();
96   Если (ScriptRuntimeData != nullptr)
98     Перебор — for (const FNiagaraScriptResolvedDataInterfaceInfo& DataInterfaceInfo : ScriptRuntimeData->GetResolvedDataInterfaces())
100       Если (UNiagaraDataInterfacePlatformSet* PlatformSetDI = Cast<UNiagaraDataInterfacePlatformSet>(DataInterfaceInfo.ResolvedDataInterface))
102         Вызывает Func(PlatformSetDI->Platforms)
```

<a id="sym-366196"></a>

## DECLARE_DELEGATE

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraValidationRule.h, строка 23 · prototype

```
DECLARE_DELEGATE(FNiagaraValidationFixDelegate)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FNiagaraValidationFixDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-366197"></a>

## FNiagaraValidationFix::FNiagaraValidationFix

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraValidationRule.h, строка 28 · function

```
FNiagaraValidationFix::FNiagaraValidationFix()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-366198"></a>

## FNiagaraValidationFix::FNiagaraValidationFix

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraValidationRule.h, строка 29 · function

```
FNiagaraValidationFix::FNiagaraValidationFix(FText InDescription,FNiagaraValidationFixDelegate InFixDelegate)
```

AST · строки 29–33

```
30 Инициализирует — : Description(InDescription) , FixDelegate(InFixDelegate)
32 Пустое тело функции.
```

<a id="sym-366199"></a>

## FNiagaraValidationResult::FNiagaraValidationResult

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraValidationRule.h, строка 41 · function

```
FNiagaraValidationResult::FNiagaraValidationResult()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-366200"></a>

## FNiagaraValidationResult::FNiagaraValidationResult

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraValidationRule.h, строка 42 · function

```
FNiagaraValidationResult::FNiagaraValidationResult(ENiagaraValidationSeverity InSeverity,FText InSummaryText,FText InDescription,TWeakObjectPtr<UObject> InSourceObject)
```

AST · строки 42–43

```
43 Инициализирует — : Severity(InSeverity), SummaryText(InSummaryText), Description(InDescription), SourceObject(InSourceObject)
43 Пустое тело функции.
```

<a id="sym-366201"></a>

## UNiagaraValidationRule::IsEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraValidationRule.h, строка 73 · function

```
bool UNiagaraValidationRule::IsEnabled() const
```

AST · строки 73–73

```
73 Возвращает bIsConfigDisabled == false && GetClass()->HasAnyClassFlags(CLASS_Deprecated) == false
```

<a id="sym-366202"></a>

## UNiagaraValidationRule::CheckValidity

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraValidationRule.h, строка 75 · prototype

```
void UNiagaraValidationRule::CheckValidity(const FNiagaraValidationContext & Context,TArray<FNiagaraValidationResult> & OutResults) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375593)

<a id="sym-366203"></a>

## UNiagaraValidationRuleSet::HasAnyRules

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraValidationRuleSet.h, строка 16 · function

```
bool UNiagaraValidationRuleSet::HasAnyRules() const
```

AST · строки 16–19

```
18 Возвращает ValidationRules.ContainsByPredicate([](UNiagaraValidationRule* Rule) { return Rule && Rule->IsEnabled(); })
```

<a id="sym-366204"></a>

## UNiagaraValidationRuleSet::HasAnyRules::__anondde5bbdc0102

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraValidationRuleSet.h, строка 18 · function

```
UNiagaraValidationRuleSet::HasAnyRules::__anondde5bbdc0102(UNiagaraValidationRule* Rule)
```

Лямбда AST · строки 18–18

```
18 Захват лямбды — []
18 Возвращает Rule && Rule->IsEnabled()
```

<a id="sym-366205"></a>

## FNiagaraVersionDataAccessor::~FNiagaraVersionDataAccessor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 12 · prototype

```
FNiagaraVersionDataAccessor::~FNiagaraVersionDataAccessor()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366206"></a>

## FNiagaraVersionDataAccessor::GetObjectVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 14 · prototype

```
FNiagaraAssetVersion & FNiagaraVersionDataAccessor::GetObjectVersion()
```

[Разбор связанной реализации](symbols-0376.md#sym-375621)

<a id="sym-366207"></a>

## FNiagaraVersionDataAccessor::GetVersionChangeDescription

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 15 · prototype

```
FText & FNiagaraVersionDataAccessor::GetVersionChangeDescription()
```

[Разбор связанной реализации](symbols-0376.md#sym-375622)

<a id="sym-366208"></a>

## FNiagaraVersionDataAccessor::IsDeprecated

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 16 · prototype

```
bool & FNiagaraVersionDataAccessor::IsDeprecated()
```

[Разбор связанной реализации](symbols-0376.md#sym-375623)

<a id="sym-366209"></a>

## FNiagaraVersionDataAccessor::GetDeprecationMessage

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 17 · prototype

```
FText & FNiagaraVersionDataAccessor::GetDeprecationMessage()
```

[Разбор связанной реализации](symbols-0376.md#sym-375624)

<a id="sym-366210"></a>

## FNiagaraVersionDataAccessor::GetUpdateScriptExecutionType

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 18 · prototype

```
ENiagaraPythonUpdateScriptReference & FNiagaraVersionDataAccessor::GetUpdateScriptExecutionType()
```

[Разбор связанной реализации](symbols-0376.md#sym-375625)

<a id="sym-366211"></a>

## FNiagaraVersionDataAccessor::GetPythonUpdateScript

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 19 · prototype

```
FString & FNiagaraVersionDataAccessor::GetPythonUpdateScript()
```

[Разбор связанной реализации](symbols-0376.md#sym-375626)

<a id="sym-366212"></a>

## FNiagaraVersionDataAccessor::GetScriptAsset

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 20 · prototype

```
FFilePath & FNiagaraVersionDataAccessor::GetScriptAsset()
```

[Разбор связанной реализации](symbols-0376.md#sym-375627)

<a id="sym-366213"></a>

## FNiagaraVersionDataAccessor::GetUpdateUtilityClass

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 21 · prototype

```
TSubclassOf<UNiagaraVersionUpgradeBase> & FNiagaraVersionDataAccessor::GetUpdateUtilityClass()
```

[Разбор связанной реализации](symbols-0376.md#sym-375628)

<a id="sym-366214"></a>

## FNiagaraVersionedObject::~FNiagaraVersionedObject

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 27 · prototype

```
FNiagaraVersionedObject::~FNiagaraVersionedObject()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366215"></a>

## FNiagaraVersionedObject::GetAllAvailableVersions

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 30 · prototype

```
TArray<FNiagaraAssetVersion> FNiagaraVersionedObject::GetAllAvailableVersions() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375629)

Комментарий исходника

```
Returns all available versions for this object.
```

<a id="sym-366216"></a>

## FNiagaraVersionedObject::GetVersionDataAccessor

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 33 · prototype

```
TSharedPtr<FNiagaraVersionDataAccessor> FNiagaraVersionedObject::GetVersionDataAccessor(const FGuid & Version)
```

[Разбор связанной реализации](symbols-0376.md#sym-375630)

<a id="sym-366217"></a>

## FNiagaraVersionedObject::IsVersioningEnabled

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 36 · prototype

```
bool FNiagaraVersionedObject::IsVersioningEnabled() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375631)

Комментарий исходника

```
If true then this script asset uses active version control to track changes.
```

<a id="sym-366218"></a>

## FNiagaraVersionedObject::GetExposedVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 39 · prototype

```
FNiagaraAssetVersion FNiagaraVersionedObject::GetExposedVersion() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375632)

Комментарий исходника

```
Returns the version of the exposed version data (i.e. the version used when adding a module to the stack)
```

<a id="sym-366219"></a>

## FNiagaraVersionedObject::FindVersionData

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 42 · prototype

```
FNiagaraAssetVersion const * FNiagaraVersionedObject::FindVersionData(const FGuid & VersionGuid) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375633)

Комментарий исходника

```
Returns the version data for the given guid, if it exists. Otherwise returns nullptr.
```

<a id="sym-366220"></a>

## FNiagaraVersionedObject::AddNewVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 45 · prototype

```
FGuid FNiagaraVersionedObject::AddNewVersion(int32 MajorVersion,int32 MinorVersion)
```

[Разбор связанной реализации](symbols-0376.md#sym-375634)

Комментарий исходника

```
Creates a new data entry for the given version number. The version must be > 1.0 and must not collide with an already existing version. The data will be a copy of the previous minor version.
```

<a id="sym-366221"></a>

## FNiagaraVersionedObject::DeleteVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 48 · prototype

```
void FNiagaraVersionedObject::DeleteVersion(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0376.md#sym-375635)

Комментарий исходника

```
Deletes the version data for an existing version. The exposed version cannot be deleted and will result in an error. Does nothing if the guid does not exist in the object's version data.
```

<a id="sym-366222"></a>

## FNiagaraVersionedObject::ExposeVersion

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 51 · prototype

```
void FNiagaraVersionedObject::ExposeVersion(const FGuid & VersionGuid)
```

[Разбор связанной реализации](symbols-0376.md#sym-375636)

Комментарий исходника

```
Changes the exposed version. Does nothing if the guid does not exist in the object's version data.
```

<a id="sym-366223"></a>

## FNiagaraVersionedObject::EnableVersioning

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 54 · prototype

```
void FNiagaraVersionedObject::EnableVersioning()
```

[Разбор связанной реализации](symbols-0376.md#sym-375637)

Комментарий исходника

```
Enables versioning for this object.
```

<a id="sym-366224"></a>

## FNiagaraVersionedObject::DisableVersioning

Plugins/FX/Niagara/Source/Niagara/Classes/NiagaraVersionedObject.h, строка 57 · prototype

```
void FNiagaraVersionedObject::DisableVersioning(const FGuid & VersionGuidToUse)
```

[Разбор связанной реализации](symbols-0376.md#sym-375638)

Комментарий исходника

```
Disables versioning and keeps only the data from the given version guid. Note that this breaks ALL references from existing assets and should only be used when creating a copy of an object, as the effect is very destructive.
```

<a id="sym-366225"></a>

## UVolumeCache::InitData

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 43 · prototype

```
void UVolumeCache::InitData()
```

[Разбор связанной реализации](symbols-0377.md#sym-376385)

<a id="sym-366226"></a>

## UVolumeCache::LoadFile

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 45 · prototype

```
bool UVolumeCache::LoadFile(int frame)
```

[Разбор связанной реализации](symbols-0377.md#sym-376389)

<a id="sym-366227"></a>

## UVolumeCache::UnloadFile

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 46 · prototype

```
bool UVolumeCache::UnloadFile(int frame)
```

[Разбор связанной реализации](symbols-0377.md#sym-376390)

<a id="sym-366228"></a>

## UVolumeCache::LoadRange

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 47 · prototype

```
bool UVolumeCache::LoadRange()
```

[Разбор связанной реализации](symbols-0377.md#sym-376386)

<a id="sym-366229"></a>

## UVolumeCache::UnloadAll

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 48 · prototype

```
void UVolumeCache::UnloadAll()
```

[Разбор связанной реализации](symbols-0377.md#sym-376387)

<a id="sym-366230"></a>

## UVolumeCache::GetAssetPath

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 49 · prototype

```
FString UVolumeCache::GetAssetPath(int frame)
```

[Разбор связанной реализации](symbols-0377.md#sym-376388)

<a id="sym-366231"></a>

## UVolumeCache::GetData

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 51 · function

```
TSharedPtr<FVolumeCacheData> UVolumeCache::GetData()
```

AST · строки 51–51

```
51 Возвращает CachedVolumeFiles
```

<a id="sym-366232"></a>

## FVolumeCacheData::FVolumeCacheData

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 63 · function

```
FVolumeCacheData::FVolumeCacheData()
```

AST · строки 63–63

```
63 Инициализирует — : DenseResolution(-1, -1, -1)
63 Пустое тело функции.
```

<a id="sym-366233"></a>

## FVolumeCacheData::~FVolumeCacheData

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 64 · prototype

```
FVolumeCacheData::~FVolumeCacheData()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366234"></a>

## FVolumeCacheData::GetAssetPath

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 66 · prototype

```
FString FVolumeCacheData::GetAssetPath(FString PathFormat,int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0377.md#sym-376391)

<a id="sym-366235"></a>

## FVolumeCacheData::GetDenseResolution

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 68 · function

```
FIntVector FVolumeCacheData::GetDenseResolution()
```

AST · строки 68–68

```
68 Возвращает DenseResolution
```

<a id="sym-366236"></a>

## FVolumeCacheData::Init

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 70 · prototype

```
void FVolumeCacheData::Init(FIntVector Resolution)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-366237"></a>

## FVolumeCacheData::LoadFile

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 71 · prototype

```
bool FVolumeCacheData::LoadFile(FString Path,int frame)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-366238"></a>

## FVolumeCacheData::UnloadFile

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 72 · prototype

```
bool FVolumeCacheData::UnloadFile(int frame)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-366239"></a>

## FVolumeCacheData::LoadRange

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 73 · prototype

```
bool FVolumeCacheData::LoadRange(FString Path,int Start,int End)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-366240"></a>

## FVolumeCacheData::UnloadAll

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 74 · prototype

```
void FVolumeCacheData::UnloadAll()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-366241"></a>

## FVolumeCacheData::Fill3DTexture_RenderThread

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 75 · prototype

```
bool FVolumeCacheData::Fill3DTexture_RenderThread(int frame,FTextureRHIRef TextureToFill,FRHICommandListImmediate & RHICmdList)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-366242"></a>

## FVolumeCacheData::Fill3DTexture

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 76 · prototype

```
bool FVolumeCacheData::Fill3DTexture(int frame,FTextureRHIRef TextureToFill)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-366243"></a>

## OpenVDBTools::WriteImageDataToOpenVDBFile

Plugins/FX/Niagara/Source/Niagara/Classes/VolumeCache.h, строка 85 · prototype

```
bool OpenVDBTools::WriteImageDataToOpenVDBFile(FStringView FilePath,FIntVector ImageSize,TArrayView<FFloat16Color> ImageData,bool UseFloatGrids=false)
```

[Разбор связанной реализации](symbols-0377.md#sym-376400)

<a id="sym-366244"></a>

## UNDIRenderTargetSimCacheData::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 39 · prototype

```
void UNDIRenderTargetSimCacheData::BeginDestroy()
```

[Разбор связанной реализации](symbols-0368.md#sym-367550)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-366245"></a>

## UNDIRenderTargetSimCacheData::Serialize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 40 · prototype

```
void UNDIRenderTargetSimCacheData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0368.md#sym-367551)

<a id="sym-366246"></a>

## UNDIRenderTargetSimCacheData::IsValidFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 42 · function

```
bool UNDIRenderTargetSimCacheData::IsValidFrame(int32 FrameIndex) const
```

Возвращает результат Frames.IsValidIndex с аргументами FrameIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает Frames.IsValidIndex(FrameIndex)
```

<a id="sym-366247"></a>

## UNDIRenderTargetSimCacheData::HasPixelData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 43 · function

```
bool UNDIRenderTargetSimCacheData::HasPixelData(int32 FrameIndex) const
```

AST · строки 43–43

```
43 Возвращает Frames.IsValidIndex(FrameIndex) && Frames[FrameIndex].CompressedSize > 0
```

<a id="sym-366248"></a>

## UNDIRenderTargetSimCacheData::GetTextureSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 44 · function

```
FIntVector UNDIRenderTargetSimCacheData::GetTextureSize(int32 FrameIndex) const
```

AST · строки 44–44

```
44 Вызывает check(Frames.IsValidIndex(FrameIndex))
44 Возвращает Frames[FrameIndex].Size
```

<a id="sym-366249"></a>

## UNDIRenderTargetSimCacheData::GetTextureFormat

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 45 · function

```
EPixelFormat UNDIRenderTargetSimCacheData::GetTextureFormat(int32 FrameIndex) const
```

AST · строки 45–45

```
45 Вызывает check(Frames.IsValidIndex(FrameIndex))
45 Возвращает Frames[FrameIndex].Format
```

<a id="sym-366250"></a>

## UNDIRenderTargetSimCacheData::GetCompressedSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 46 · function

```
int32 UNDIRenderTargetSimCacheData::GetCompressedSize(int32 FrameIndex) const
```

AST · строки 46–46

```
46 Вызывает check(Frames.IsValidIndex(FrameIndex))
46 Возвращает Frames[FrameIndex].CompressedSize
```

<a id="sym-366251"></a>

## UNDIRenderTargetSimCacheData::GetUncompressedSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 47 · function

```
int32 UNDIRenderTargetSimCacheData::GetUncompressedSize(int32 FrameIndex) const
```

AST · строки 47–47

```
47 Вызывает check(Frames.IsValidIndex(FrameIndex))
47 Возвращает Frames[FrameIndex].UncompressedSize
```

<a id="sym-366252"></a>

## UNDIRenderTargetSimCacheData::CompareFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 49 · prototype

```
bool UNDIRenderTargetSimCacheData::CompareFrame(const UNDIRenderTargetSimCacheData * Other,int32 FrameIndex,TOptional<float> Tolerance,FString & OutErrors) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367552)

<a id="sym-366253"></a>

## UNDIRenderTargetSimCacheData::FrameToJson

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 51 · prototype

```
TSharedPtr<FJsonObject> UNDIRenderTargetSimCacheData::FrameToJson(int FrameIndex,TOptional<FString> TargetFolder,TOptional<FString> FilenamePrefix) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367553)

<a id="sym-366254"></a>

## UNDIRenderTargetSimCacheData::GetPixelData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 54 · prototype

```
TArray<uint8> UNDIRenderTargetSimCacheData::GetPixelData(int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367554)

Комментарий исходника

```
Get a copy of the uncompressed pixel data
```

<a id="sym-366255"></a>

## UNDIRenderTargetSimCacheData::GetPixelData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 58 · prototype

```
void UNDIRenderTargetSimCacheData::GetPixelData(int32 FrameIndex,uint8 * DestPixelData,int32 DestRowPitch,int32 DestSlicePitch) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367555)

Комментарий исходника

```
Copy the pixel data into the provided buffer
Note:  you must have allocated the appropriate space
```

<a id="sym-366256"></a>

## UNDIRenderTargetSimCacheData::ReleasePixelData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 61 · prototype

```
void UNDIRenderTargetSimCacheData::ReleasePixelData(int32 FrameIndex)
```

[Разбор связанной реализации](symbols-0368.md#sym-367556)

Комментарий исходника

```
Release the bulk data copy we are holding onto
```

<a id="sym-366257"></a>

## UNDIRenderTargetSimCacheData::ReleaseAllPixelData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 64 · prototype

```
void UNDIRenderTargetSimCacheData::ReleaseAllPixelData()
```

[Разбор связанной реализации](symbols-0368.md#sym-367557)

Комментарий исходника

```
Release all of the bulk data copies
```

<a id="sym-366258"></a>

## UNDIRenderTargetSimCacheData::SetPixelData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NDIRenderTargetSimCacheData.h, строка 67 · prototype

```
void UNDIRenderTargetSimCacheData::SetPixelData(int32 FrameIndex,FIntVector Size,EPixelFormat Format,TArrayView<uint8> PixelData)
```

[Разбор связанной реализации](symbols-0368.md#sym-367558)

Комментарий исходника

```
Set pixel data for the given frame
```

<a id="sym-366259"></a>

## UNiagaraDataInterfaceActorComponent::SHADER_PARAMETER

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 40 · prototype

```
FShaderParameters, UNiagaraDataInterfaceActorComponent::SHADER_PARAMETER(uint32,Valid)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-366260"></a>

## UNiagaraDataInterfaceActorComponent::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 69 · prototype

```
void UNiagaraDataInterfaceActorComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0368.md#sym-367564)

Комментарий исходника

```
UObject Interface
```

<a id="sym-366261"></a>

## UNiagaraDataInterfaceActorComponent::ResolveComponent

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 72 · prototype

```
class:UActorComponent * UNiagaraDataInterfaceActorComponent::ResolveComponent(FNiagaraSystemInstance * SystemInstance,const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367565)

<a id="sym-366262"></a>

## UNiagaraDataInterfaceActorComponent::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 75 · function

```
bool UNiagaraDataInterfaceActorComponent::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-366263"></a>

## UNiagaraDataInterfaceActorComponent::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 77 · prototype

```
void UNiagaraDataInterfaceActorComponent::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0368.md#sym-367567)

<a id="sym-366264"></a>

## UNiagaraDataInterfaceActorComponent::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 79 · prototype

```
bool UNiagaraDataInterfaceActorComponent::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367568)

<a id="sym-366265"></a>

## UNiagaraDataInterfaceActorComponent::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 80 · prototype

```
void UNiagaraDataInterfaceActorComponent::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367569)

<a id="sym-366266"></a>

## UNiagaraDataInterfaceActorComponent::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 81 · prototype

```
bool UNiagaraDataInterfaceActorComponent::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367570)

<a id="sym-366267"></a>

## UNiagaraDataInterfaceActorComponent::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 82 · prototype

```
bool UNiagaraDataInterfaceActorComponent::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0368.md#sym-367571)

<a id="sym-366268"></a>

## UNiagaraDataInterfaceActorComponent::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 84 · prototype

```
void UNiagaraDataInterfaceActorComponent::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367572)

<a id="sym-366269"></a>

## UNiagaraDataInterfaceActorComponent::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 85 · prototype

```
void UNiagaraDataInterfaceActorComponent::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367573)

<a id="sym-366270"></a>

## UNiagaraDataInterfaceActorComponent::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 87 · prototype

```
bool UNiagaraDataInterfaceActorComponent::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367574)

<a id="sym-366271"></a>

## UNiagaraDataInterfaceActorComponent::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 88 · prototype

```
void UNiagaraDataInterfaceActorComponent::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367575)

<a id="sym-366272"></a>

## UNiagaraDataInterfaceActorComponent::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 89 · prototype

```
int32 UNiagaraDataInterfaceActorComponent::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367577)

<a id="sym-366273"></a>

## UNiagaraDataInterfaceActorComponent::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 90 · prototype

```
bool UNiagaraDataInterfaceActorComponent::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0368.md#sym-367578)

<a id="sym-366274"></a>

## UNiagaraDataInterfaceActorComponent::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 92 · prototype

```
void UNiagaraDataInterfaceActorComponent::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367579)

<a id="sym-366275"></a>

## UNiagaraDataInterfaceActorComponent::HasTickGroupPrereqs

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 94 · function

```
bool UNiagaraDataInterfaceActorComponent::HasTickGroupPrereqs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-366276"></a>

## UNiagaraDataInterfaceActorComponent::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 95 · prototype

```
ETickingGroup UNiagaraDataInterfaceActorComponent::CalculateTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367580)

<a id="sym-366277"></a>

## UNiagaraDataInterfaceActorComponent::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 97 · prototype

```
bool UNiagaraDataInterfaceActorComponent::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367581)

<a id="sym-366278"></a>

## UNiagaraDataInterfaceActorComponent::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 98 · prototype

```
bool UNiagaraDataInterfaceActorComponent::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367582)

<a id="sym-366279"></a>

## UNiagaraDataInterfaceActorComponent::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 100 · function

```
bool UNiagaraDataInterfaceActorComponent::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-366280"></a>

## UNiagaraDataInterfaceActorComponent::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 105 · prototype

```
void UNiagaraDataInterfaceActorComponent::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367566)

<a id="sym-366281"></a>

## UNiagaraDataInterfaceActorComponent::VMGetMatrix

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 109 · prototype

```
void UNiagaraDataInterfaceActorComponent::VMGetMatrix(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367583)

<a id="sym-366282"></a>

## UNiagaraDataInterfaceActorComponent::VMGetTransform

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 110 · prototype

```
void UNiagaraDataInterfaceActorComponent::VMGetTransform(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367584)

<a id="sym-366283"></a>

## UNiagaraDataInterfaceActorComponent::VMGetPhysicsVelocity

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceActorComponent.h, строка 111 · prototype

```
void UNiagaraDataInterfaceActorComponent::VMGetPhysicsVelocity(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367585)

<a id="sym-366284"></a>

## FNDIDistributionIntArrayEntry::operator ==

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 24 · function

```
bool FNDIDistributionIntArrayEntry::operator ==(const FNDIDistributionIntArrayEntry & Other) const
```

AST · строки 24–29

```
26 Возвращает Value == Other.Value && FMath::IsNearlyEqual(Weight, Other.Weight)
```

<a id="sym-366285"></a>

## UNiagaraDataInterfaceArrayDistributionInt::UNiagaraDataInterfaceArrayDistributionInt

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 46 · prototype

```
UNiagaraDataInterfaceArrayDistributionInt::UNiagaraDataInterfaceArrayDistributionInt(FObjectInitializer const & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0368.md#sym-367595)

<a id="sym-366286"></a>

## UNiagaraDataInterfaceArrayDistributionInt::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 49 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::PostInitProperties()
```

[Разбор связанной реализации](symbols-0368.md#sym-367596)

Комментарий исходника

```
UObject Interface
```

<a id="sym-366287"></a>

## UNiagaraDataInterfaceArrayDistributionInt::PostLoad

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 50 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::PostLoad()
```

[Разбор связанной реализации](symbols-0368.md#sym-367597)

<a id="sym-366288"></a>

## UNiagaraDataInterfaceArrayDistributionInt::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 52 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0368.md#sym-367598)

<a id="sym-366289"></a>

## UNiagaraDataInterfaceArrayDistributionInt::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 57 · function

```
bool UNiagaraDataInterfaceArrayDistributionInt::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-366290"></a>

## UNiagaraDataInterfaceArrayDistributionInt::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 59 · prototype

```
bool UNiagaraDataInterfaceArrayDistributionInt::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367599)

<a id="sym-366291"></a>

## UNiagaraDataInterfaceArrayDistributionInt::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 60 · prototype

```
bool UNiagaraDataInterfaceArrayDistributionInt::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367600)

<a id="sym-366292"></a>

## UNiagaraDataInterfaceArrayDistributionInt::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 64 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367601)

<a id="sym-366293"></a>

## UNiagaraDataInterfaceArrayDistributionInt::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 67 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0368.md#sym-367602)

<a id="sym-366294"></a>

## UNiagaraDataInterfaceArrayDistributionInt::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 69 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367603)

<a id="sym-366295"></a>

## UNiagaraDataInterfaceArrayDistributionInt::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 70 · prototype

```
bool UNiagaraDataInterfaceArrayDistributionInt::GetFunctionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367604)

<a id="sym-366296"></a>

## UNiagaraDataInterfaceArrayDistributionInt::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 71 · prototype

```
bool UNiagaraDataInterfaceArrayDistributionInt::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367605)

<a id="sym-366297"></a>

## UNiagaraDataInterfaceArrayDistributionInt::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 73 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367606)

<a id="sym-366298"></a>

## UNiagaraDataInterfaceArrayDistributionInt::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 74 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367607)

<a id="sym-366299"></a>

## UNiagaraDataInterfaceArrayDistributionInt::SetNiagaraArrayDistributionInt

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 78 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::SetNiagaraArrayDistributionInt(UNiagaraComponent * NiagaraComponent,FName OverrideName,const TArray<FNDIDistributionIntArrayEntry> & ArrayData)
```

[Разбор связанной реализации](symbols-0368.md#sym-367618)

<a id="sym-366300"></a>

## UNiagaraDataInterfaceArrayDistributionInt::BuildTableData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 81 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::BuildTableData()
```

[Разбор связанной реализации](symbols-0368.md#sym-367608)

<a id="sym-366301"></a>

## UNiagaraDataInterfaceArrayDistributionInt::GetBuiltTableLength

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 83 · prototype

```
int32 UNiagaraDataInterfaceArrayDistributionInt::GetBuiltTableLength() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367611)

<a id="sym-366302"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMLength

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 85 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::VMLength(FVectorVMExternalFunctionContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367612)

<a id="sym-366303"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMIsValidIndex

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 86 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::VMIsValidIndex(FVectorVMExternalFunctionContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367613)

<a id="sym-366304"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMGetLastIndex

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 87 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::VMGetLastIndex(FVectorVMExternalFunctionContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367614)

<a id="sym-366305"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMGet

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 88 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::VMGet(FVectorVMExternalFunctionContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367615)

<a id="sym-366306"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMGetProbAlias

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 89 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::VMGetProbAlias(FVectorVMExternalFunctionContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367616)

<a id="sym-366307"></a>

## UNiagaraDataInterfaceArrayDistributionInt::VMGetRandomValue

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayDistributionInt.h, строка 90 · prototype

```
void UNiagaraDataInterfaceArrayDistributionInt::VMGetRandomValue(FVectorVMExternalFunctionContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367617)

<a id="sym-366308"></a>

## UNiagaraDataInterfaceArrayMesh::NDIARRAY_GENERATE_BODY

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 21 · prototype

```
UNiagaraDataInterfaceArrayMesh::NDIARRAY_GENERATE_BODY(UNiagaraDataInterfaceArrayMesh,FNiagaraMeshRendererMeshPropertiesBase,MeshData)
```

[Одноимённые определения макроса](macros.md#macro-1577)

<a id="sym-366309"></a>

## UNiagaraDataInterfaceArrayMesh::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 26 · prototype

```
void UNiagaraDataInterfaceArrayMesh::BeginDestroy()
```

[Разбор связанной реализации](symbols-0368.md#sym-367626)

<a id="sym-366310"></a>

## UNiagaraDataInterfaceArrayMesh::PreEditChange

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 27 · prototype

```
void UNiagaraDataInterfaceArrayMesh::PreEditChange(class FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-0368.md#sym-367627)

<a id="sym-366311"></a>

## UNiagaraDataInterfaceArrayMesh::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 28 · prototype

```
void UNiagaraDataInterfaceArrayMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0368.md#sym-367628)

<a id="sym-366312"></a>

## UNiagaraDataInterfaceArrayMesh::OnMeshChanged

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 33 · prototype

```
void UNiagaraDataInterfaceArrayMesh::OnMeshChanged()
```

[Разбор связанной реализации](symbols-0368.md#sym-367629)

<a id="sym-366313"></a>

## UNiagaraDataInterfaceArrayMesh::OnMeshPostBuild

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 34 · prototype

```
void UNiagaraDataInterfaceArrayMesh::OnMeshPostBuild(UStaticMesh *)
```

[Разбор связанной реализации](symbols-0368.md#sym-367630)

<a id="sym-366314"></a>

## UNiagaraDataInterfaceArrayMesh::OnAssetReimported

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 35 · prototype

```
void UNiagaraDataInterfaceArrayMesh::OnAssetReimported(UObject * Object)
```

[Разбор связанной реализации](symbols-0368.md#sym-367631)

<a id="sym-366315"></a>

## UNiagaraDataInterfaceArrayMesh::AddMeshChangedDelegates

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 37 · prototype

```
void UNiagaraDataInterfaceArrayMesh::AddMeshChangedDelegates()
```

[Разбор связанной реализации](symbols-0368.md#sym-367632)

<a id="sym-366316"></a>

## UNiagaraDataInterfaceArrayMesh::RemoveMeshChangedDelegates

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 38 · prototype

```
void UNiagaraDataInterfaceArrayMesh::RemoveMeshChangedDelegates()
```

[Разбор связанной реализации](symbols-0368.md#sym-367633)

<a id="sym-366317"></a>

## UNiagaraDataInterfaceArrayMesh::ForEachMesh

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 42 · prototype

```
void UNiagaraDataInterfaceArrayMesh::ForEachMesh(FNiagaraSystemInstance * SystemInstance,TFunction<void (int32)> NumMeshesDelegate,TFunction<void (const FNiagaraMeshRendererMeshProperties &)> IterateDelegate) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367634)

Комментарий исходника

```
INiagaraRenderableMeshArrayInterface Interface Begin
```

<a id="sym-366318"></a>

## UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMesh

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 46 · prototype

```
void UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMesh(UNiagaraComponent * NiagaraComponent,FName OverrideName,const TArray<FNiagaraMeshRendererMeshPropertiesBase> & ArrayData)
```

[Разбор связанной реализации](symbols-0368.md#sym-367635)

<a id="sym-366319"></a>

## UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMeshSM

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceArrayMesh.h, строка 49 · prototype

```
void UNiagaraDataInterfaceArrayMesh::SetNiagaraArrayMeshSM(UNiagaraComponent * NiagaraComponent,FName OverrideName,const TArray<UStaticMesh * > & ArrayData)
```

[Разбор связанной реализации](symbols-0368.md#sym-367637)

<a id="sym-366320"></a>

## FNDIDataChannelFunctionInfo::operator ==

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 54 · prototype

```
bool FNDIDataChannelFunctionInfo::operator ==(const FNDIDataChannelFunctionInfo & Other) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367710)

<a id="sym-366321"></a>

## FNDIDataChannelFunctionInfo::operator !=

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 55 · function

```
bool FNDIDataChannelFunctionInfo::operator !=(const FNDIDataChannelFunctionInfo & Other) const
```

AST · строки 55–55

```
55 Возвращает !operator==(Other)
```

<a id="sym-366322"></a>

## FNDIDataChannelFunctionInfo::CheckHashConflict

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 56 · prototype

```
bool FNDIDataChannelFunctionInfo::CheckHashConflict(const FNDIDataChannelFunctionInfo & Other) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367711)

<a id="sym-366323"></a>

## GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 59 · prototype

```
uint32 GetTypeHash(const FNDIDataChannelFunctionInfo & FuncInfo)
```

[Разбор связанной реализации](symbols-0368.md#sym-367709)

<a id="sym-366324"></a>

## FNDIDataChannelRegisterBinding::FNDIDataChannelRegisterBinding

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 66 · function

```
FNDIDataChannelRegisterBinding::FNDIDataChannelRegisterBinding(uint32 InFunctionRegisterIndex,uint32 InDataSetRegisterIndex,ENiagaraBaseTypes InDataType)
```

AST · строки 66–73

```
67 Инициализирует — : DataSetRegisterIndex(InDataSetRegisterIndex) , FunctionRegisterIndex(InFunctionRegisterIndex) , DataType((uint32)InDataType)
71 Вызывает check(FunctionRegisterIndex <= (1u << RegisterBits) - 1)
72 Вызывает check((uint32)InDataType <= (1u << DataTypeBits) - 1)
```

<a id="sym-366325"></a>

## FNDIDataChannelRegisterBinding::GetDataSetRegisterIndex

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 75 · function

```
uint32 FNDIDataChannelRegisterBinding::GetDataSetRegisterIndex() const
```

AST · строки 75–75

```
75 Возвращает DataSetRegisterIndex
```

<a id="sym-366326"></a>

## FNDIDataChannelRegisterBinding::GetFunctionRegisterIndex

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 76 · function

```
uint32 FNDIDataChannelRegisterBinding::GetFunctionRegisterIndex() const
```

AST · строки 76–76

```
76 Возвращает FunctionRegisterIndex
```

<a id="sym-366327"></a>

## FNDIDataChannelRegisterBinding::GetDataType

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 77 · function

```
ENiagaraBaseTypes FNDIDataChannelRegisterBinding::GetDataType() const
```

AST · строки 77–77

```
77 Возвращает (ENiagaraBaseTypes)DataType
```

<a id="sym-366328"></a>

## FNDIDataChannel_FunctionToDataSetBinding::FNDIDataChannel_FunctionToDataSetBinding

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 103 · prototype

```
FNDIDataChannel_FunctionToDataSetBinding::FNDIDataChannel_FunctionToDataSetBinding(const FNDIDataChannelFunctionInfo & FunctionInfo,const FNiagaraDataSetCompiledData & DataSetLayout,TArray<FNiagaraVariableBase> & OutMissingParams)
```

[Разбор связанной реализации](symbols-0368.md#sym-367706)

<a id="sym-366329"></a>

## FNDIDataChannel_FunctionToDataSetBinding::IsValid

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 105 · function

```
bool FNDIDataChannel_FunctionToDataSetBinding::IsValid() const
```

Результат определяет оператор != для левого операнда DataSetLayoutHash и правого операнда 0.

AST · строки 105–105

```
105 Возвращает DataSetLayoutHash != 0
```

<a id="sym-366330"></a>

## FNDIDataChannel_FunctionToDataSetBinding::GenVMBindings

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 106 · prototype

```
void FNDIDataChannel_FunctionToDataSetBinding::GenVMBindings(const FNiagaraVariableBase & Var,const UStruct * Struct,uint32 & FuncFloatRegister,uint32 & FuncIntRegister,uint32 & FuncHalfRegister,uint32 & DataSetFloatRegister,uint32 & DataSetIntRegister,uint32 & DataSetHalfRegister)
```

[Разбор связанной реализации](symbols-0368.md#sym-367708)

<a id="sym-366331"></a>

## FNDIDataChannelLayoutManager::Get

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 131 · prototype

```
FNDIDataChannelLayoutManager & FNDIDataChannelLayoutManager::Get()
```

[Разбор связанной реализации](symbols-0368.md#sym-367712)

Комментарий исходника

```
TLazySingleton interface
```

<a id="sym-366332"></a>

## FNDIDataChannelLayoutManager::TearDown

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 132 · prototype

```
void FNDIDataChannelLayoutManager::TearDown()
```

[Разбор связанной реализации](symbols-0368.md#sym-367713)

<a id="sym-366333"></a>

## FNDIDataChannelLayoutManager::Reset

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 134 · prototype

```
void FNDIDataChannelLayoutManager::Reset()
```

[Разбор связанной реализации](symbols-0368.md#sym-367714)

<a id="sym-366334"></a>

## FNDIDataChannelLayoutManager::GetLayoutKey

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 137 · function

```
uint32 FNDIDataChannelLayoutManager::GetLayoutKey(const FNDIDataChannelFunctionInfo & FunctionInfo,const FNiagaraDataSetCompiledData & DataSetLayout) const
```

AST · строки 137–140

```
139 Возвращает HashCombine(GetTypeHash(FunctionInfo), DataSetLayout.GetLayoutHash())
```

<a id="sym-366335"></a>

## FNDIDataChannelLayoutManager::GetLayoutInfo

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 145 · prototype

```
FNDIDataChannel_FuncToDataSetBindingPtr FNDIDataChannelLayoutManager::GetLayoutInfo(const FNDIDataChannelFunctionInfo & FunctionInfo,const FNiagaraDataSetCompiledData & DataSetLayout,TArray<FNiagaraVariableBase> & OutMissingParams)
```

[Разбор связанной реализации](symbols-0368.md#sym-367715)

Комментарий исходника

```
Retrieves, or generates, the layout information that maps from the given function to the data in the given dataset.
```

<a id="sym-366336"></a>

## FNDIDataChannelCompiledData::Init

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 167 · prototype

```
bool FNDIDataChannelCompiledData::Init(const UNiagaraSystem * System,UNiagaraDataInterface * OwnerDI)
```

[Разбор связанной реализации](symbols-0368.md#sym-367719)

Комментарий исходника

```
Initializes function bindings and binds if there is a valid DataSetCompiledData.
```

<a id="sym-366337"></a>

## FNDIDataChannelCompiledData::FindFunctionInfoIndex

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 169 · prototype

```
int32 FNDIDataChannelCompiledData::FindFunctionInfoIndex(FName Name,const TArray<FNiagaraVariableBase> & VariadicInputs,const TArray<FNiagaraVariableBase> & VariadicOutputs) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367720)

<a id="sym-366338"></a>

## FNDIDataChannelCompiledData::GetFunctionInfo

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 171 · function

```
const TArray<FNDIDataChannelFunctionInfo> & FNDIDataChannelCompiledData::GetFunctionInfo() const
```

Границы Ctags · строки 171–171

```
171 Возвращает FunctionInfo
```

<a id="sym-366339"></a>

## FNDIDataChannelCompiledData::GetGPUScriptParameterInfos

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 172 · function

```
const TMap<FNiagaraCompileHash,FNDIDataChannel_GPUScriptParameterAccessInfo> & FNDIDataChannelCompiledData::GetGPUScriptParameterInfos() const
```

Границы Ctags · строки 172–172

```
172 Возвращает GPUScriptParameterInfos
```

<a id="sym-366340"></a>

## FNDIDataChannelCompiledData::UsedByCPU

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 174 · function

```
bool FNDIDataChannelCompiledData::UsedByCPU() const
```

AST · строки 174–174

```
174 Возвращает bUsedByCPU
```

<a id="sym-366341"></a>

## FNDIDataChannelCompiledData::UsedByGPU

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 175 · function

```
bool FNDIDataChannelCompiledData::UsedByGPU() const
```

AST · строки 175–175

```
175 Возвращает bUsedByGPU
```

<a id="sym-366342"></a>

## FNDIDataChannelCompiledData::NeedSpawnDataTable

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 176 · function

```
bool FNDIDataChannelCompiledData::NeedSpawnDataTable() const
```

AST · строки 176–176

```
176 Возвращает bNeedsSpawnDataTable
```

<a id="sym-366343"></a>

## FNDIDataChannelCompiledData::SpawnsParticles

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 177 · function

```
bool FNDIDataChannelCompiledData::SpawnsParticles() const
```

AST · строки 177–177

```
177 Возвращает bSpawnsParticles
```

<a id="sym-366344"></a>

## FNDIDataChannelCompiledData::CallsWriteFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 178 · function

```
bool FNDIDataChannelCompiledData::CallsWriteFunction() const
```

AST · строки 178–178

```
178 Возвращает bCallsWrite
```

<a id="sym-366345"></a>

## FNDIDataChannelCompiledData::GetTotalParams

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 179 · function

```
int32 FNDIDataChannelCompiledData::GetTotalParams() const
```

AST · строки 179–179

```
179 Возвращает TotalParams
```

<a id="sym-366346"></a>

## FNDIDataChannelCompiledData::GatherAccessInfo

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 218 · prototype

```
void FNDIDataChannelCompiledData::GatherAccessInfo(const UNiagaraSystem * System,UNiagaraDataInterface * Owner)
```

[Разбор связанной реализации](symbols-0368.md#sym-367716)

Комментарий исходника

```
Iterates over all scripts for the owning system and gathers all functions and parameters accessing this DI. Building the FunctionInfoTable and GPUScriptParameterInfos map.
```

<a id="sym-366347"></a>

## FNDIDummyUAV::FNDIDummyUAV

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 229 · function

```
FNDIDummyUAV::FNDIDummyUAV(EPixelFormat Fmt,uint32 InSize)
```

AST · строки 229–229

```
229 Инициализирует — :PixelFmt(Fmt), Size(InSize)
229 Пустое тело функции.
```

<a id="sym-366348"></a>

## FNDIDummyUAV::InitRHI

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 233 · function

```
void FNDIDummyUAV::InitRHI(FRHICommandListBase & RHICmdList)
```

AST · строки 233–236

```
235 Вызывает Buffer.Initialize(RHICmdList, TEXT("FNDIDummyUAV"), Size, 1, PixelFmt, BUF_Static)
```

<a id="sym-366349"></a>

## FNDIDummyUAV::ReleaseRHI

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 238 · function

```
void FNDIDummyUAV::ReleaseRHI()
```

Передаёт управление Buffer.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает Buffer.Release()
```

<a id="sym-366350"></a>

## NDIDataChannelUtilities::GetDummyUAVFloat

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 251 · prototype

```
const TGlobalResource<FNDIDummyUAV> & NDIDataChannelUtilities::GetDummyUAVFloat()
```

[Разбор связанной реализации](symbols-0368.md#sym-367724)

<a id="sym-366351"></a>

## NDIDataChannelUtilities::GetDummyUAVInt32

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 252 · prototype

```
const TGlobalResource<FNDIDummyUAV> & NDIDataChannelUtilities::GetDummyUAVInt32()
```

[Разбор связанной реализации](symbols-0368.md#sym-367725)

<a id="sym-366352"></a>

## NDIDataChannelUtilities::GetDummyUAVHalf

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 253 · prototype

```
const TGlobalResource<FNDIDummyUAV> & NDIDataChannelUtilities::GetDummyUAVHalf()
```

[Разбор связанной реализации](symbols-0368.md#sym-367726)

<a id="sym-366353"></a>

## NDIDataChannelUtilities::SortParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 255 · prototype

```
void NDIDataChannelUtilities::SortParameters(TArray<FNiagaraVariableBase> & Parameters)
```

[Разбор связанной реализации](symbols-0368.md#sym-367727)

<a id="sym-366354"></a>

## NDIDataChannelUtilities::GenerateDataChannelAccessHlsl

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 258 · prototype

```
void NDIDataChannelUtilities::GenerateDataChannelAccessHlsl(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,TConstArrayView<FString> CommonTemplateShaderCode,const TMap<FName,FString> & TemplateShaderMap,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367729)

<a id="sym-366355"></a>

## FNDIVariadicInputHandler::FNDIVariadicInputHandler

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 273 · function

```
FNDIVariadicInputHandler::FNDIVariadicInputHandler(FVectorVMExternalFunctionContext & Context,const FNDIDataChannel_FunctionToDataSetBinding * BindingPtr)
```

AST · строки 273–292

```
275 Если (BindingPtr)
277   Вызывает FloatInputs.Reserve(BindingPtr->NumFloatComponents)
278   Вызывает IntInputs.Reserve(BindingPtr->NumInt32Components)
279   Вызывает HalfInputs.Reserve(BindingPtr->NumHalfComponents)
280   Перебор — for (const FNDIDataChannelRegisterBinding& VMBinding : BindingPtr->VMRegisterBindings)
282     Выбор ветви — switch (VMBinding.GetDataType())
284       Ветка ENiagaraBaseTypes::Float
284         Вызывает FloatInputs.Emplace(Context)
284         Выходит из ближайшего цикла или switch — break;
285       Ветка ENiagaraBaseTypes::Int32
285         Вызывает IntInputs.Emplace(Context)
285         Выходит из ближайшего цикла или switch — break;
286       Ветка ENiagaraBaseTypes::Bool
286         Вызывает IntInputs.Emplace(Context)
286         Выходит из ближайшего цикла или switch — break;
287       Ветка ENiagaraBaseTypes::Half
287         Вызывает HalfInputs.Emplace(Context)
287         Выходит из ближайшего цикла или switch — break;
288       Ветка default
288         Вызывает check(0)
289     Операция — ;
```

<a id="sym-366356"></a>

## FNDIVariadicInputHandler::Reset

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 294 · function

```
void FNDIVariadicInputHandler::Reset()
```

AST · строки 294–299

```
296 Перебор — for (FNDIInputParam<float>& Input : FloatInputs)
296   Вызывает Input.Reset()
297 Перебор — for (FNDIInputParam<int32>& Input : IntInputs)
297   Вызывает Input.Reset()
298 Перебор — for (FNDIInputParam<FFloat16>& Input : HalfInputs)
298   Вызывает Input.Reset()
```

<a id="sym-366357"></a>

## FNDIVariadicInputHandler::Advance

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 301 · function

```
void FNDIVariadicInputHandler::Advance(int32 Count=1)
```

AST · строки 301–306

```
303 Перебор — for (FNDIInputParam<float>& Input : FloatInputs)
303   Вызывает Input.Advance(Count)
304 Перебор — for (FNDIInputParam<int32>& Input : IntInputs)
304   Вызывает Input.Advance(Count)
305 Перебор — for (FNDIInputParam<FFloat16>& Input : HalfInputs)
305   Вызывает Input.Advance(Count)
```

<a id="sym-366358"></a>

## FNDIVariadicInputHandler::Process

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 309 · function

```
bool FNDIVariadicInputHandler::Process(bool bProcess,int32 Count,const FNDIDataChannel_FunctionToDataSetBinding * BindingInfo,TFloatAction FloatFunc,TIntAction IntFunc,THalfAction HalfFunc)
```

AST · строки 309–330

```
311 Если (BindingInfo && bProcess)
314   Перебор — for (const FNDIDataChannelRegisterBinding& VMBinding : BindingInfo->VMRegisterBindings)
316     Выбор ветви — switch(VMBinding.GetDataType())
318       Ветка ENiagaraBaseTypes::Float
318         Вызывает FloatFunc(VMBinding, FloatInputs[VMBinding.GetFunctionRegisterIndex()])
318         Выходит из ближайшего цикла или switch — break;
319       Ветка ENiagaraBaseTypes::Int32
319         Вызывает IntFunc(VMBinding, IntInputs[VMBinding.GetFunctionRegisterIndex()])
319         Выходит из ближайшего цикла или switch — break;
320       Ветка ENiagaraBaseTypes::Bool
320         Вызывает IntFunc(VMBinding, IntInputs[VMBinding.GetFunctionRegisterIndex()])
320         Выходит из ближайшего цикла или switch — break;
321       Ветка ENiagaraBaseTypes::Half
321         Вызывает HalfFunc(VMBinding, HalfInputs[VMBinding.GetFunctionRegisterIndex()])
321         Выходит из ближайшего цикла или switch — break;
322       Ветка default
322         Вызывает check(0)
323     Операция — ;
325   Возвращает true
328 Вызывает Advance(Count)
329 Возвращает false
```

<a id="sym-366359"></a>

## FNDIVariadicOutputHandler::FNDIVariadicOutputHandler

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 341 · function

```
FNDIVariadicOutputHandler::FNDIVariadicOutputHandler(FVectorVMExternalFunctionContext & Context,const FNDIDataChannel_FunctionToDataSetBinding * BindingPtr)
```

AST · строки 341–361

```
344 Если (BindingPtr)
346   Вызывает FloatOutputs.Reserve(BindingPtr->NumFloatComponents)
347   Вызывает IntOutputs.Reserve(BindingPtr->NumInt32Components)
348   Вызывает HalfOutputs.Reserve(BindingPtr->NumHalfComponents)
349   Перебор — for (const FNDIDataChannelRegisterBinding& VMBinding : BindingPtr->VMRegisterBindings)
351     Выбор ветви — switch (VMBinding.GetDataType())
353       Ветка ENiagaraBaseTypes::Float
353         Вызывает FloatOutputs.Emplace(Context)
353         Выходит из ближайшего цикла или switch — break;
354       Ветка ENiagaraBaseTypes::Int32
354         Вызывает IntOutputs.Emplace(Context)
354         Выходит из ближайшего цикла или switch — break;
355       Ветка ENiagaraBaseTypes::Bool
355         Вызывает IntOutputs.Emplace(Context)
355         Выходит из ближайшего цикла или switch — break;
356       Ветка ENiagaraBaseTypes::Half
356         Вызывает HalfOutputs.Emplace(Context)
356         Выходит из ближайшего цикла или switch — break;
357       Ветка default
357         Вызывает check(0)
358     Операция — ;
```

<a id="sym-366360"></a>

## FNDIVariadicOutputHandler::Process

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 364 · function

```
bool FNDIVariadicOutputHandler::Process(bool bProcess,int32 Count,const FNDIDataChannel_FunctionToDataSetBinding * BindingInfo,TFloatAction FloatFunc,TIntAction IntFunc,THalfAction HalfFunc)
```

AST · строки 364–386

```
366 Если (BindingInfo && bProcess)
369   Перебор — for (const FNDIDataChannelRegisterBinding& VMBinding : BindingInfo->VMRegisterBindings)
371     Выбор ветви — switch (VMBinding.GetDataType())
373       Ветка ENiagaraBaseTypes::Float
373         Вызывает FloatFunc(VMBinding, FloatOutputs[VMBinding.GetFunctionRegisterIndex()])
373         Выходит из ближайшего цикла или switch — break;
374       Ветка ENiagaraBaseTypes::Int32
374         Вызывает IntFunc(VMBinding, IntOutputs[VMBinding.GetFunctionRegisterIndex()])
374         Выходит из ближайшего цикла или switch — break;
375       Ветка ENiagaraBaseTypes::Bool
375         Вызывает IntFunc(VMBinding, IntOutputs[VMBinding.GetFunctionRegisterIndex()])
375         Выходит из ближайшего цикла или switch — break;
376       Ветка ENiagaraBaseTypes::Half
376         Вызывает HalfFunc(VMBinding, HalfOutputs[VMBinding.GetFunctionRegisterIndex()])
376         Выходит из ближайшего цикла или switch — break;
377       Ветка default
377         Вызывает check(0)
378     Операция — ;
380   Возвращает true
383 Вызывает Fallback(Count)
385 Возвращает false
```

<a id="sym-366361"></a>

## FNDIVariadicOutputHandler::Fallback

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 388 · function

```
void FNDIVariadicOutputHandler::Fallback(int32 Count)
```

AST · строки 388–419

```
390 Если (Count > 0)
392   Цикл — for (int32 OutIdx = 0; OutIdx < FloatOutputs.Num(); ++OutIdx)
394     Если (FloatOutputs[OutIdx].IsValid())
396       Вызывает FMemory::Memzero(FloatOutputs[OutIdx].GetDest(), sizeof(float) * Count)
397       Вызывает FloatOutputs[OutIdx].Advance(Count)
401   Цикл — for (int32 OutIdx = 0; OutIdx < IntOutputs.Num(); ++OutIdx)
403     Если (IntOutputs[OutIdx].IsValid())
405       Вызывает FMemory::Memzero(IntOutputs[OutIdx].GetDest(), sizeof(int32) * Count)
406       Вызывает IntOutputs[OutIdx].Advance(Count)
410   Цикл — for (int32 OutIdx = 0; OutIdx < HalfOutputs.Num(); ++OutIdx)
412     Если (HalfOutputs[OutIdx].IsValid())
414       Вызывает FMemory::Memzero(HalfOutputs[OutIdx].GetDest(), sizeof(FFloat16) * Count)
415       Вызывает HalfOutputs[OutIdx].Advance(Count)
```

<a id="sym-366362"></a>

## FVariadicParameterGPUScriptInfo::Init

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelCommon.h, строка 443 · function

```
void FVariadicParameterGPUScriptInfo::Init(const FNDIDataChannelCompiledData & DICompiledData,const FNiagaraDataSetCompiledData & GPUDataSetCompiledData)
```

AST · строки 443–475

```
445 Записывает в bDirty значение true
448 Вызывает GPUScriptParameterTableOffsets.Reset()
449 Объявляет — constexpr int32 ElemsPerParam = 3;
450 Вызывает GPUScriptParameterOffsetTable.Reset(DICompiledData.GetTotalParams() * ElemsPerParam)
451 Перебор — for (auto& GPUParameterAccessInfoPair : DICompiledData.GetGPUScriptParameterInfos())
453   Объявляет — const FNDIDataChannel_GPUScriptParameterAccessInfo& ParamAccessInfo = GPUParameterAccessInfoPair.Value;
456   Записывает в GPUScriptParameterTableOffsets.FindOrAdd(GPUParameterAccessInfoPair.Key) значение GPUScriptParameterOffsetTable.Num()
459   Перебор — for (const FNiagaraVariableBase& Param : ParamAccessInfo.SortedParameters)
461     Если (const FNiagaraVariableLayoutInfo* LayoutInfo = GPUDataSetCompiledData.FindVariableLayoutInfo(Param))
463       Вызывает GPUScriptParameterOffsetTable.Add(LayoutInfo->GetNumFloatComponents() > 0 ? LayoutInfo->GetFloatComponentStart() : INDEX_NONE)
464       Вызывает GPUScriptParameterOffsetTable.Add(LayoutInfo->GetNumInt32Components() > 0 ? LayoutInfo->GetInt32ComponentStart() : INDEX_NONE)
467     Иначе
469       Вызывает GPUScriptParameterOffsetTable.Add(INDEX_NONE)
470       Вызывает GPUScriptParameterOffsetTable.Add(INDEX_NONE)
```

<a id="sym-366363"></a>

## UNiagaraDataInterfaceDataChannelRead::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 139 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::PostInitProperties()
```

[Разбор связанной реализации](symbols-0368.md#sym-367749)

Комментарий исходника

```
UObject Interface
```

<a id="sym-366364"></a>

## UNiagaraDataInterfaceDataChannelRead::BeginDestroy

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 140 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::BeginDestroy()
```

[Разбор связанной реализации](symbols-0368.md#sym-367750)

<a id="sym-366365"></a>

## UNiagaraDataInterfaceDataChannelRead::Serialize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 141 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0368.md#sym-367751)

<a id="sym-366366"></a>

## UNiagaraDataInterfaceDataChannelRead::PostLoad

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 142 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::PostLoad()
```

[Разбор связанной реализации](symbols-0368.md#sym-367752)

<a id="sym-366367"></a>

## UNiagaraDataInterfaceDataChannelRead::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 144 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0368.md#sym-367753)

<a id="sym-366368"></a>

## UNiagaraDataInterfaceDataChannelRead::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 149 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0368.md#sym-367775)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-366369"></a>

## UNiagaraDataInterfaceDataChannelRead::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 150 · function

```
bool UNiagaraDataInterfaceDataChannelRead::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 150–150

```
150 Возвращает true
```

<a id="sym-366370"></a>

## UNiagaraDataInterfaceDataChannelRead::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 152 · prototype

```
bool UNiagaraDataInterfaceDataChannelRead::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367807)

<a id="sym-366371"></a>

## UNiagaraDataInterfaceDataChannelRead::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 153 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367808)

<a id="sym-366372"></a>

## UNiagaraDataInterfaceDataChannelRead::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 154 · prototype

```
bool UNiagaraDataInterfaceDataChannelRead::GetFunctionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367809)

<a id="sym-366373"></a>

## UNiagaraDataInterfaceDataChannelRead::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 155 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367810)

<a id="sym-366374"></a>

## UNiagaraDataInterfaceDataChannelRead::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 157 · prototype

```
bool UNiagaraDataInterfaceDataChannelRead::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0368.md#sym-367811)

<a id="sym-366375"></a>

## UNiagaraDataInterfaceDataChannelRead::PostCompile

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 159 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::PostCompile(const UNiagaraSystem & OwningSystem)
```

[Разбор связанной реализации](symbols-0368.md#sym-367767)

<a id="sym-366376"></a>

## UNiagaraDataInterfaceDataChannelRead::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 163 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

[Разбор связанной реализации](symbols-0368.md#sym-367768)

<a id="sym-366377"></a>

## UNiagaraDataInterfaceDataChannelRead::ValidateFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 164 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::ValidateFunction(const FNiagaraFunctionSignature & Function,TArray<FText> & OutValidationErrors)
```

[Разбор связанной реализации](symbols-0368.md#sym-367770)

<a id="sym-366378"></a>

## UNiagaraDataInterfaceDataChannelRead::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 167 · prototype

```
bool UNiagaraDataInterfaceDataChannelRead::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367772)

<a id="sym-366379"></a>

## UNiagaraDataInterfaceDataChannelRead::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 169 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367812)

<a id="sym-366380"></a>

## UNiagaraDataInterfaceDataChannelRead::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 170 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367813)

<a id="sym-366381"></a>

## UNiagaraDataInterfaceDataChannelRead::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 172 · prototype

```
bool UNiagaraDataInterfaceDataChannelRead::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367755)

<a id="sym-366382"></a>

## UNiagaraDataInterfaceDataChannelRead::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 173 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367756)

<a id="sym-366383"></a>

## UNiagaraDataInterfaceDataChannelRead::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 174 · prototype

```
int32 UNiagaraDataInterfaceDataChannelRead::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367758)

<a id="sym-366384"></a>

## UNiagaraDataInterfaceDataChannelRead::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 175 · function

```
bool UNiagaraDataInterfaceDataChannelRead::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 175–175

```
175 Возвращает true
```

<a id="sym-366385"></a>

## UNiagaraDataInterfaceDataChannelRead::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 176 · function

```
bool UNiagaraDataInterfaceDataChannelRead::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 176–176

```
176 Возвращает true
```

<a id="sym-366386"></a>

## UNiagaraDataInterfaceDataChannelRead::HasPostStageTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 177 · function

```
bool UNiagaraDataInterfaceDataChannelRead::HasPostStageTick(ENiagaraScriptUsage Usage) const
```

AST · строки 177–177

```
177 Возвращает Usage == ENiagaraScriptUsage::EmitterUpdateScript || Usage == ENiagaraScriptUsage::SystemUpdateScript
```

<a id="sym-366387"></a>

## UNiagaraDataInterfaceDataChannelRead::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 178 · prototype

```
bool UNiagaraDataInterfaceDataChannelRead::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0368.md#sym-367759)

<a id="sym-366388"></a>

## UNiagaraDataInterfaceDataChannelRead::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 179 · prototype

```
bool UNiagaraDataInterfaceDataChannelRead::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0368.md#sym-367760)

<a id="sym-366389"></a>

## UNiagaraDataInterfaceDataChannelRead::PostStageTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 180 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::PostStageTick(FNDICpuPostStageContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367761)

<a id="sym-366390"></a>

## UNiagaraDataInterfaceDataChannelRead::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 181 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367762)

<a id="sym-366391"></a>

## UNiagaraDataInterfaceDataChannelRead::GetEmitterDependencies

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 182 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::GetEmitterDependencies(UNiagaraSystem * Asset,TArray<FVersionedNiagaraEmitter> & Dependencies) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367764)

<a id="sym-366392"></a>

## UNiagaraDataInterfaceDataChannelRead::HasTickGroupPrereqs

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 184 · prototype

```
bool UNiagaraDataInterfaceDataChannelRead::HasTickGroupPrereqs() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367765)

<a id="sym-366393"></a>

## UNiagaraDataInterfaceDataChannelRead::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 185 · prototype

```
ETickingGroup UNiagaraDataInterfaceDataChannelRead::CalculateTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367766)

<a id="sym-366394"></a>

## UNiagaraDataInterfaceDataChannelRead::PostSimulateCanOverlapFrames

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 188 · function

```
bool UNiagaraDataInterfaceDataChannelRead::PostSimulateCanOverlapFrames() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 188–188

```
188 Возвращает false
```

<a id="sym-366395"></a>

## UNiagaraDataInterfaceDataChannelRead::PostStageCanOverlapTickGroups

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 189 · function

```
bool UNiagaraDataInterfaceDataChannelRead::PostStageCanOverlapTickGroups() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 189–189

```
189 Возвращает false
```

<a id="sym-366396"></a>

## UNiagaraDataInterfaceDataChannelRead::RequiresCurrentFrameNDC

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 191 · function

```
bool UNiagaraDataInterfaceDataChannelRead::RequiresCurrentFrameNDC() const
```

AST · строки 191–191

```
191 Возвращает bReadCurrentFrame
```

<a id="sym-366397"></a>

## UNiagaraDataInterfaceDataChannelRead::GetGpuCountBufferEstimate

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 193 · function

```
uint32 UNiagaraDataInterfaceDataChannelRead::GetGpuCountBufferEstimate() const
```

AST · строки 193–193

```
193 Возвращает 1
```

<a id="sym-366398"></a>

## UNiagaraDataInterfaceDataChannelRead::Num

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 197 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::Num(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367778)

Комментарий исходника

```
Functions usable anywhere.
```

<a id="sym-366399"></a>

## UNiagaraDataInterfaceDataChannelRead::Read

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 198 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::Read(FVectorVMExternalFunctionContext & Context,int32 FuncIdx)
```

[Разбор связанной реализации](symbols-0368.md#sym-367781)

<a id="sym-366400"></a>

## UNiagaraDataInterfaceDataChannelRead::Consume

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 199 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::Consume(FVectorVMExternalFunctionContext & Context,int32 FuncIdx)
```

[Разбор связанной реализации](symbols-0368.md#sym-367785)

<a id="sym-366401"></a>

## UNiagaraDataInterfaceDataChannelRead::GetNDCSpawnData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 201 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::GetNDCSpawnData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367779)

<a id="sym-366402"></a>

## UNiagaraDataInterfaceDataChannelRead::SpawnConditional

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 204 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::SpawnConditional(FVectorVMExternalFunctionContext & Context,int32 FuncIndex)
```

[Разбор связанной реализации](symbols-0368.md#sym-367789)

Комментарий исходника

```
Emitter only functions.
```

<a id="sym-366403"></a>

## UNiagaraDataInterfaceDataChannelRead::SpawnDirect

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 207 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::SpawnDirect(FVectorVMExternalFunctionContext & Context,FName NDCVarName)
```

[Разбор связанной реализации](symbols-0368.md#sym-367805)

<a id="sym-366404"></a>

## UNiagaraDataInterfaceDataChannelRead::ScaleSpawnCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 210 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::ScaleSpawnCount(FVectorVMExternalFunctionContext & Context,FName NDCVarName)
```

[Разбор связанной реализации](symbols-0368.md#sym-367806)

<a id="sym-366405"></a>

## UNiagaraDataInterfaceDataChannelRead::GetCompiledData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 212 · function

```
FNDIDataChannelCompiledData & UNiagaraDataInterfaceDataChannelRead::GetCompiledData()
```

Границы Ctags · строки 212–212

```
212 Возвращает CompiledData
```

<a id="sym-366406"></a>

## UNiagaraDataInterfaceDataChannelRead::InitAccessContext

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 214 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::InitAccessContext()
```

[Разбор связанной реализации](symbols-0368.md#sym-367754)

<a id="sym-366407"></a>

## UNiagaraDataInterfaceDataChannelRead::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 218 · prototype

```
void UNiagaraDataInterfaceDataChannelRead::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367774)

<a id="sym-366408"></a>

## UNiagaraDataInterfaceDataChannelRead::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 220 · prototype

```
bool UNiagaraDataInterfaceDataChannelRead::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367773)

<a id="sym-366409"></a>

## UNiagaraDataInterfaceDataChannelRead::FindSourceDI

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 221 · prototype

```
UNiagaraDataInterfaceDataChannelWrite * UNiagaraDataInterfaceDataChannelRead::FindSourceDI() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367771)

<a id="sym-366410"></a>

## FNDIDataChannelRead_EmitterSpawnData::Reset

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 232 · function

```
void FNDIDataChannelRead_EmitterSpawnData::Reset()
```

AST · строки 232–236

```
234 Вызывает NDCSpawnData.Reset()
235 Вызывает FMemory::Memzero(NDCSpawnDataBuckets, sizeof(int32) * 16)
```

<a id="sym-366411"></a>

## FNDIDataChannelRead_EmitterSpawnInfo::Get

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 246 · function

```
uint32 FNDIDataChannelRead_EmitterSpawnInfo::Get() const
```

AST · строки 246–250

```
248 Объявляет — float Value = Count * Scale;
249 Возвращает static_cast<uint32>(Value > MAX_int32 ? MAX_int32 : Value)
```

<a id="sym-366412"></a>

## FNDIDataChannelRead_EmitterSpawnInfo::SetCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 252 · function

```
void FNDIDataChannelRead_EmitterSpawnInfo::SetCount(uint32 NewCount)
```

Выполняет присваивание Count из NewCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 252–252

```
252 Записывает в Count значение NewCount
```

<a id="sym-366413"></a>

## FNDIDataChannelRead_EmitterSpawnInfo::Append

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 253 · function

```
void FNDIDataChannelRead_EmitterSpawnInfo::Append(uint32 NewCount)
```

AST · строки 253–253

```
253 Обновляет Count операцией += с NewCount
```

<a id="sym-366414"></a>

## FNDIDataChannelRead_EmitterSpawnInfo::SetScale

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 254 · function

```
void FNDIDataChannelRead_EmitterSpawnInfo::SetScale(float NewScale)
```

Выполняет присваивание Scale из NewScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–254

```
254 Записывает в Scale значение NewScale
```

<a id="sym-366415"></a>

## FNDIDataChannelRead_EmitterSpawnInfo::ApplyScale

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 255 · function

```
void FNDIDataChannelRead_EmitterSpawnInfo::ApplyScale(float NewScale)
```

AST · строки 255–255

```
255 Обновляет Scale операцией *= с NewScale
```

<a id="sym-366416"></a>

## FNDIDataChannelRead_EmitterInstanceData::Reset

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 267 · function

```
void FNDIDataChannelRead_EmitterInstanceData::Reset()
```

AST · строки 267–271

```
269 Вызывает NDCSpawnCounts.Reset()
270 Вызывает NDCSpawnData.Reset()
```

<a id="sym-366417"></a>

## FNDIDataChannelReadInstanceData::~FNDIDataChannelReadInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 320 · prototype

```
FNDIDataChannelReadInstanceData::~FNDIDataChannelReadInstanceData()
```

[Разбор связанной реализации](symbols-0368.md#sym-367741)

<a id="sym-366418"></a>

## FNDIDataChannelReadInstanceData::GetReadBufferCPU

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 321 · prototype

```
FNiagaraDataBuffer * FNDIDataChannelReadInstanceData::GetReadBufferCPU(bool bPrevFrame) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367742)

<a id="sym-366419"></a>

## FNDIDataChannelReadInstanceData::Init

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 322 · prototype

```
bool FNDIDataChannelReadInstanceData::Init(UNiagaraDataInterfaceDataChannelRead * Interface,FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367743)

<a id="sym-366420"></a>

## FNDIDataChannelReadInstanceData::Cleanup

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 323 · prototype

```
void FNDIDataChannelReadInstanceData::Cleanup(UNiagaraDataInterfaceDataChannelRead * Interface,FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367744)

<a id="sym-366421"></a>

## FNDIDataChannelReadInstanceData::Tick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 324 · prototype

```
bool FNDIDataChannelReadInstanceData::Tick(UNiagaraDataInterfaceDataChannelRead * Interface,FNiagaraSystemInstance * Instance,bool bIsInit=false)
```

[Разбор связанной реализации](symbols-0368.md#sym-367746)

<a id="sym-366422"></a>

## FNDIDataChannelReadInstanceData::PostTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 325 · prototype

```
bool FNDIDataChannelReadInstanceData::PostTick(UNiagaraDataInterfaceDataChannelRead * Interface,FNiagaraSystemInstance * Instance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367747)

<a id="sym-366423"></a>

## FNDIDataChannelReadInstanceData::SetDataChannelData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 329 · prototype

```
void FNDIDataChannelReadInstanceData::SetDataChannelData(FNiagaraDataChannelDataPtr NewData,UNiagaraDataInterfaceDataChannelRead * Interface)
```

[Разбор связанной реализации](symbols-0368.md#sym-367745)

Комментарий исходника

```
Set the current NDC Data. In some cases we must unregister ourselves from the current data and register with the new.
TODO: move to a more handle based approach that will make this bookkeeping more robust.
```

<a id="sym-366424"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 334 · prototype

```
void FNiagaraDataInterfaceProxy_DataChannelRead::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367817)

<a id="sym-366425"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 335 · prototype

```
int32 FNiagaraDataInterfaceProxy_DataChannelRead::PerInstanceDataPassedToRenderThreadSize() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367818)

<a id="sym-366426"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::GetDispatchArgs

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 336 · prototype

```
void FNiagaraDataInterfaceProxy_DataChannelRead::GetDispatchArgs(const FNDIGpuComputeDispatchArgsGenContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367819)

<a id="sym-366427"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::PreStage

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 338 · prototype

```
void FNiagaraDataInterfaceProxy_DataChannelRead::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367814)

<a id="sym-366428"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::PostStage

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 339 · prototype

```
void FNiagaraDataInterfaceProxy_DataChannelRead::PostStage(const FNDIGpuComputePostStageContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367815)

<a id="sym-366429"></a>

## FNiagaraDataInterfaceProxy_DataChannelRead::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelRead.h, строка 340 · prototype

```
void FNiagaraDataInterfaceProxy_DataChannelRead::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367816)

<a id="sym-366430"></a>

## FNDIDataChannelWriteCompiledData::Init

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 38 · prototype

```
bool FNDIDataChannelWriteCompiledData::Init(const UNiagaraSystem * System,UNiagaraDataInterfaceDataChannelWrite * OwnerDI)
```

[Разбор связанной реализации](symbols-0368.md#sym-367824)

<a id="sym-366431"></a>

## UNiagaraDataInterfaceDataChannelWrite::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 168 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::PostInitProperties()
```

[Разбор связанной реализации](symbols-0368.md#sym-367833)

Комментарий исходника

```
UObject Interface
```

<a id="sym-366432"></a>

## UNiagaraDataInterfaceDataChannelWrite::PostLoad

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 169 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::PostLoad()
```

[Разбор связанной реализации](symbols-0368.md#sym-367834)

<a id="sym-366433"></a>

## UNiagaraDataInterfaceDataChannelWrite::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 172 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0368.md#sym-367835)

<a id="sym-366434"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 177 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0368.md#sym-367858)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-366435"></a>

## UNiagaraDataInterfaceDataChannelWrite::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 178 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 178–178

```
178 Возвращает true
```

<a id="sym-366436"></a>

## UNiagaraDataInterfaceDataChannelWrite::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 180 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367873)

<a id="sym-366437"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 181 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367874)

<a id="sym-366438"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 182 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::GetFunctionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367875)

<a id="sym-366439"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 183 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367876)

<a id="sym-366440"></a>

## UNiagaraDataInterfaceDataChannelWrite::PostCompile

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 185 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::PostCompile(const UNiagaraSystem & OwningSystem)
```

[Разбор связанной реализации](symbols-0368.md#sym-367842)

<a id="sym-366441"></a>

## UNiagaraDataInterfaceDataChannelWrite::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 187 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367877)

<a id="sym-366442"></a>

## UNiagaraDataInterfaceDataChannelWrite::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 188 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367878)

<a id="sym-366443"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 191 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::GetFeedback(UNiagaraSystem * InAsset,UNiagaraComponent * InComponent,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

[Разбор связанной реализации](symbols-0368.md#sym-367843)

<a id="sym-366444"></a>

## UNiagaraDataInterfaceDataChannelWrite::ValidateFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 192 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::ValidateFunction(const FNiagaraFunctionSignature & Function,TArray<FText> & OutValidationErrors)
```

[Разбор связанной реализации](symbols-0368.md#sym-367845)

<a id="sym-366445"></a>

## UNiagaraDataInterfaceDataChannelWrite::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 195 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367846)

<a id="sym-366446"></a>

## UNiagaraDataInterfaceDataChannelWrite::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 197 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367829)

<a id="sym-366447"></a>

## UNiagaraDataInterfaceDataChannelWrite::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 198 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367830)

<a id="sym-366448"></a>

## UNiagaraDataInterfaceDataChannelWrite::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 199 · prototype

```
int32 UNiagaraDataInterfaceDataChannelWrite::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367836)

<a id="sym-366449"></a>

## UNiagaraDataInterfaceDataChannelWrite::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 200 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 200–200

```
200 Возвращает true
```

<a id="sym-366450"></a>

## UNiagaraDataInterfaceDataChannelWrite::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 201 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 201–201

```
201 Возвращает true
```

<a id="sym-366451"></a>

## UNiagaraDataInterfaceDataChannelWrite::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 203 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0368.md#sym-367837)

<a id="sym-366452"></a>

## UNiagaraDataInterfaceDataChannelWrite::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 204 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0368.md#sym-367838)

<a id="sym-366453"></a>

## UNiagaraDataInterfaceDataChannelWrite::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 205 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367839)

<a id="sym-366454"></a>

## UNiagaraDataInterfaceDataChannelWrite::HasTickGroupPostreqs

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 207 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::HasTickGroupPostreqs() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367840)

<a id="sym-366455"></a>

## UNiagaraDataInterfaceDataChannelWrite::CalculateFinalTickGroup

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 208 · prototype

```
ETickingGroup UNiagaraDataInterfaceDataChannelWrite::CalculateFinalTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367841)

<a id="sym-366456"></a>

## UNiagaraDataInterfaceDataChannelWrite::PostSimulateCanOverlapFrames

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 211 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::PostSimulateCanOverlapFrames() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 211–211

```
211 Возвращает false
```

<a id="sym-366457"></a>

## UNiagaraDataInterfaceDataChannelWrite::PostStageCanOverlapTickGroups

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 213 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::PostStageCanOverlapTickGroups() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 213–213

```
213 Возвращает false
```

<a id="sym-366458"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetGpuCountBufferEstimate

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 215 · function

```
uint32 UNiagaraDataInterfaceDataChannelWrite::GetGpuCountBufferEstimate() const
```

AST · строки 215–215

```
215 Возвращает 1
```

<a id="sym-366459"></a>

## UNiagaraDataInterfaceDataChannelWrite::InitAccessContext

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 218 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::InitAccessContext()
```

[Разбор связанной реализации](symbols-0368.md#sym-367859)

<a id="sym-366460"></a>

## UNiagaraDataInterfaceDataChannelWrite::Num

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 220 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::Num(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367860)

<a id="sym-366461"></a>

## UNiagaraDataInterfaceDataChannelWrite::Allocate

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 221 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::Allocate(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367861)

<a id="sym-366462"></a>

## UNiagaraDataInterfaceDataChannelWrite::Write

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 222 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::Write(FVectorVMExternalFunctionContext & Context,int32 FuncIdx)
```

[Разбор связанной реализации](symbols-0368.md#sym-367862)

<a id="sym-366463"></a>

## UNiagaraDataInterfaceDataChannelWrite::Append

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 223 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::Append(FVectorVMExternalFunctionContext & Context,int32 FuncIdx)
```

[Разбор связанной реализации](symbols-0368.md#sym-367866)

<a id="sym-366464"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetCompiledData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 225 · function

```
const FNDIDataChannelWriteCompiledData & UNiagaraDataInterfaceDataChannelWrite::GetCompiledData() const
```

Границы Ctags · строки 225–225

```
225 Возвращает CompiledData
```

<a id="sym-366465"></a>

## UNiagaraDataInterfaceDataChannelWrite::ShouldPublish

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 227 · function

```
bool UNiagaraDataInterfaceDataChannelWrite::ShouldPublish() const
```

AST · строки 227–227

```
227 Возвращает bPublishToGame || bPublishToCPU || bPublishToGPU
```

<a id="sym-366466"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheBeginWrite

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 230 · prototype

```
UObject * UNiagaraDataInterfaceDataChannelWrite::SimCacheBeginWrite(UObject * SimCache,FNiagaraSystemInstance * NiagaraSystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367847)

Комментарий исходника

```
sim cache functions
```

<a id="sym-366467"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 231 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::SimCacheWriteFrame(UObject * StorageObject,int FrameIndex,FNiagaraSystemInstance * SystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367851)

<a id="sym-366468"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheEndWrite

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 232 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::SimCacheEndWrite(UObject * StorageObject) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367849)

<a id="sym-366469"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 233 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::SimCacheReadFrame(const FNiagaraSimCacheDataInterfaceReadContext & ReadContext)
```

[Разбор связанной реализации](symbols-0368.md#sym-367853)

<a id="sym-366470"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCachePostReadFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 234 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::SimCachePostReadFrame(void * OptionalPerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367854)

<a id="sym-366471"></a>

## UNiagaraDataInterfaceDataChannelWrite::SimCacheCompareFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 235 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::SimCacheCompareFrame(const UObject * LhsStorageObject,const UObject * RhsStorageObject,int FrameIndex,TOptional<float> Tolerance,FString & OutErrors) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367855)

<a id="sym-366472"></a>

## UNiagaraDataInterfaceDataChannelWrite::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 238 · prototype

```
void UNiagaraDataInterfaceDataChannelWrite::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367857)

<a id="sym-366473"></a>

## UNiagaraDataInterfaceDataChannelWrite::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 240 · prototype

```
bool UNiagaraDataInterfaceDataChannelWrite::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367856)

<a id="sym-366474"></a>

## FNiagaraDataInterfaceProxy_DataChannelWrite::FNiagaraDataInterfaceProxy_DataChannelWrite

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 248 · function

```
FNiagaraDataInterfaceProxy_DataChannelWrite::FNiagaraDataInterfaceProxy_DataChannelWrite()
```

AST · строки 248–251

```
249 Инициализирует — : FNiagaraDataInterfaceProxyRW()
250 Пустое тело функции.
```

<a id="sym-366475"></a>

## FNiagaraDataInterfaceProxy_DataChannelWrite::ConsumePerInstanceDataFromGameThread

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 253 · prototype

```
void FNiagaraDataInterfaceProxy_DataChannelWrite::ConsumePerInstanceDataFromGameThread(void * PerInstanceData,const FNiagaraSystemInstanceID & Instance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367879)

<a id="sym-366476"></a>

## FNiagaraDataInterfaceProxy_DataChannelWrite::PerInstanceDataPassedToRenderThreadSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 254 · prototype

```
int32 FNiagaraDataInterfaceProxy_DataChannelWrite::PerInstanceDataPassedToRenderThreadSize() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367880)

<a id="sym-366477"></a>

## FNiagaraDataInterfaceProxy_DataChannelWrite::PreStage

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 256 · prototype

```
void FNiagaraDataInterfaceProxy_DataChannelWrite::PreStage(const FNDIGpuComputePreStageContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367881)

<a id="sym-366478"></a>

## FNiagaraDataInterfaceProxy_DataChannelWrite::PostStage

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 257 · prototype

```
void FNiagaraDataInterfaceProxy_DataChannelWrite::PostStage(const FNDIGpuComputePostStageContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367882)

<a id="sym-366479"></a>

## FNiagaraDataInterfaceProxy_DataChannelWrite::PostSimulate

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataChannelWrite.h, строка 258 · prototype

```
void FNiagaraDataInterfaceProxy_DataChannelWrite::PostSimulate(const FNDIGpuComputePostSimulateContext & Context)
```

[Разбор связанной реализации](symbols-0368.md#sym-367883)

<a id="sym-366480"></a>

## UNiagaraDataInterfaceDataTable::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 23 · prototype

```
void UNiagaraDataInterfaceDataTable::PostInitProperties()
```

[Разбор связанной реализации](symbols-0368.md#sym-367923)

Комментарий исходника

```
UObject Interface
```

<a id="sym-366481"></a>

## UNiagaraDataInterfaceDataTable::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 27 · function

```
bool UNiagaraDataInterfaceDataTable::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 27–27

```
27 Возвращает true
```

<a id="sym-366482"></a>

## UNiagaraDataInterfaceDataTable::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 29 · prototype

```
bool UNiagaraDataInterfaceDataTable::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367924)

<a id="sym-366483"></a>

## UNiagaraDataInterfaceDataTable::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 30 · prototype

```
bool UNiagaraDataInterfaceDataTable::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367925)

<a id="sym-366484"></a>

## UNiagaraDataInterfaceDataTable::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 32 · prototype

```
bool UNiagaraDataInterfaceDataTable::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367926)

<a id="sym-366485"></a>

## UNiagaraDataInterfaceDataTable::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 33 · prototype

```
void UNiagaraDataInterfaceDataTable::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0368.md#sym-367927)

<a id="sym-366486"></a>

## UNiagaraDataInterfaceDataTable::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 34 · prototype

```
int32 UNiagaraDataInterfaceDataTable::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367929)

<a id="sym-366487"></a>

## UNiagaraDataInterfaceDataTable::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 37 · prototype

```
void UNiagaraDataInterfaceDataTable::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367930)

<a id="sym-366488"></a>

## UNiagaraDataInterfaceDataTable::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 40 · prototype

```
void UNiagaraDataInterfaceDataTable::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0368.md#sym-367931)

<a id="sym-366489"></a>

## UNiagaraDataInterfaceDataTable::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 42 · prototype

```
void UNiagaraDataInterfaceDataTable::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367934)

<a id="sym-366490"></a>

## UNiagaraDataInterfaceDataTable::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 43 · prototype

```
bool UNiagaraDataInterfaceDataTable::GetFunctionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0368.md#sym-367935)

<a id="sym-366491"></a>

## UNiagaraDataInterfaceDataTable::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 44 · prototype

```
bool UNiagaraDataInterfaceDataTable::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367936)

<a id="sym-366492"></a>

## UNiagaraDataInterfaceDataTable::PostCompile

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 45 · prototype

```
void UNiagaraDataInterfaceDataTable::PostCompile(const UNiagaraSystem & OwningSystem)
```

[Разбор связанной реализации](symbols-0368.md#sym-367937)

<a id="sym-366493"></a>

## UNiagaraDataInterfaceDataTable::GetGpuUseIndirectDispatch

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 48 · function

```
bool UNiagaraDataInterfaceDataTable::GetGpuUseIndirectDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–48

```
48 Возвращает true
```

<a id="sym-366494"></a>

## UNiagaraDataInterfaceDataTable::CreateShaderStorage

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 50 · prototype

```
FNiagaraDataInterfaceParametersCS * UNiagaraDataInterfaceDataTable::CreateShaderStorage(const FNiagaraDataInterfaceGPUParamInfo & ParameterInfo,const FShaderParameterMap & ParameterMap) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367940)

<a id="sym-366495"></a>

## UNiagaraDataInterfaceDataTable::GetShaderStorageType

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 51 · prototype

```
const FTypeLayoutDesc * UNiagaraDataInterfaceDataTable::GetShaderStorageType() const
```

[Разбор связанной реализации](symbols-0368.md#sym-367941)

<a id="sym-366496"></a>

## UNiagaraDataInterfaceDataTable::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 52 · prototype

```
void UNiagaraDataInterfaceDataTable::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367942)

<a id="sym-366497"></a>

## UNiagaraDataInterfaceDataTable::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 53 · prototype

```
void UNiagaraDataInterfaceDataTable::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0368.md#sym-367943)

<a id="sym-366498"></a>

## UNiagaraDataInterfaceDataTable::IsReadFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 57 · prototype

```
bool UNiagaraDataInterfaceDataTable::IsReadFunction(const FNiagaraFunctionSignature & Signature)
```

[Разбор связанной реализации](symbols-0368.md#sym-367944)

<a id="sym-366499"></a>

## UNiagaraDataInterfaceDataTable::GetVariablesFromDataTable

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDataTable.h, строка 58 · prototype

```
TArray<FNiagaraVariableBase> UNiagaraDataInterfaceDataTable::GetVariablesFromDataTable(const UDataTable * DataTable)
```

[Разбор связанной реализации](symbols-0368.md#sym-367945)

<a id="sym-366500"></a>

## FNiagaraDynamicMeshSection::operator ==

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 26 · function

```
bool FNiagaraDynamicMeshSection::operator ==(const FNiagaraDynamicMeshSection & Other) const
```

AST · строки 26–29

```
28 Возвращает NumTriangles == Other.NumTriangles && MaterialIndex == Other.MaterialIndex
```

<a id="sym-366501"></a>

## FNiagaraDynamicMeshMaterial::FNiagaraDynamicMeshMaterial

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 37 · prototype

```
FNiagaraDynamicMeshMaterial::FNiagaraDynamicMeshMaterial()
```

[Разбор связанной реализации](symbols-0369.md#sym-368097)

<a id="sym-366502"></a>

## FNiagaraDynamicMeshMaterial::operator ==

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 47 · function

```
bool FNiagaraDynamicMeshMaterial::operator ==(const FNiagaraDynamicMeshMaterial & Other) const
```

AST · строки 47–50

```
49 Возвращает Material == Other.Material && MaterialUserParamBinding == Other.MaterialUserParamBinding
```

<a id="sym-366503"></a>

## UNiagaraDataInterfaceDynamicMesh::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 96 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::PostInitProperties()
```

[Разбор связанной реализации](symbols-0369.md#sym-368099)

Комментарий исходника

```
UObject Interface
```

<a id="sym-366504"></a>

## UNiagaraDataInterfaceDynamicMesh::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 100 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0369.md#sym-368101)

Комментарий исходника

```
UNiagaraDataInterface Interface
```

<a id="sym-366505"></a>

## UNiagaraDataInterfaceDynamicMesh::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 101 · function

```
bool UNiagaraDataInterfaceDynamicMesh::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-366506"></a>

## UNiagaraDataInterfaceDynamicMesh::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 103 · prototype

```
int32 UNiagaraDataInterfaceDynamicMesh::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0369.md#sym-368102)

<a id="sym-366507"></a>

## UNiagaraDataInterfaceDynamicMesh::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 104 · prototype

```
bool UNiagaraDataInterfaceDynamicMesh::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368103)

<a id="sym-366508"></a>

## UNiagaraDataInterfaceDynamicMesh::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 105 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368104)

<a id="sym-366509"></a>

## UNiagaraDataInterfaceDynamicMesh::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 107 · function

```
bool UNiagaraDataInterfaceDynamicMesh::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-366510"></a>

## UNiagaraDataInterfaceDynamicMesh::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 108 · function

```
bool UNiagaraDataInterfaceDynamicMesh::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–108

```
108 Возвращает true
```

<a id="sym-366511"></a>

## UNiagaraDataInterfaceDynamicMesh::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 109 · prototype

```
bool UNiagaraDataInterfaceDynamicMesh::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0369.md#sym-368106)

<a id="sym-366512"></a>

## UNiagaraDataInterfaceDynamicMesh::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 110 · prototype

```
bool UNiagaraDataInterfaceDynamicMesh::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0369.md#sym-368107)

<a id="sym-366513"></a>

## UNiagaraDataInterfaceDynamicMesh::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 112 · prototype

```
bool UNiagaraDataInterfaceDynamicMesh::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368109)

<a id="sym-366514"></a>

## UNiagaraDataInterfaceDynamicMesh::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 113 · prototype

```
bool UNiagaraDataInterfaceDynamicMesh::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368110)

<a id="sym-366515"></a>

## UNiagaraDataInterfaceDynamicMesh::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 117 · prototype

```
bool UNiagaraDataInterfaceDynamicMesh::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368111)

<a id="sym-366516"></a>

## UNiagaraDataInterfaceDynamicMesh::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 118 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368112)

<a id="sym-366517"></a>

## UNiagaraDataInterfaceDynamicMesh::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 119 · prototype

```
bool UNiagaraDataInterfaceDynamicMesh::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368113)

<a id="sym-366518"></a>

## UNiagaraDataInterfaceDynamicMesh::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 121 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368114)

<a id="sym-366519"></a>

## UNiagaraDataInterfaceDynamicMesh::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 122 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368115)

<a id="sym-366520"></a>

## UNiagaraDataInterfaceDynamicMesh::GetRenderableMesh

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 126 · prototype

```
FNiagaraRenderableMeshPtr UNiagaraDataInterfaceDynamicMesh::GetRenderableMesh(FNiagaraSystemInstanceID SystemInstanceID)
```

[Разбор связанной реализации](symbols-0369.md#sym-368116)

Комментарий исходника

```
INiagaraRenderableMeshInterface Interface Begin
```

<a id="sym-366521"></a>

## UNiagaraDataInterfaceDynamicMesh::GetUsedMaterials

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 127 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::GetUsedMaterials(FNiagaraSystemInstanceID SystemInstanceID,TArray<UMaterialInterface * > & OutMaterials) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368117)

<a id="sym-366522"></a>

## UNiagaraDataInterfaceDynamicMesh::SimCacheBeginWrite

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 131 · prototype

```
UObject * UNiagaraDataInterfaceDynamicMesh::SimCacheBeginWrite(UObject * SimCache,FNiagaraSystemInstance * NiagaraSystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368118)

Комментарий исходника

```
~ INiagaraSimCacheCustomStorageInterface interface BEGIN
```

<a id="sym-366523"></a>

## UNiagaraDataInterfaceDynamicMesh::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 132 · prototype

```
bool UNiagaraDataInterfaceDynamicMesh::SimCacheWriteFrame(UObject * StorageObject,int FrameIndex,FNiagaraSystemInstance * SystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368119)

<a id="sym-366524"></a>

## UNiagaraDataInterfaceDynamicMesh::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 133 · prototype

```
bool UNiagaraDataInterfaceDynamicMesh::SimCacheReadFrame(const FNiagaraSimCacheDataInterfaceReadContext & ReadContext)
```

[Разбор связанной реализации](symbols-0369.md#sym-368122)

<a id="sym-366525"></a>

## UNiagaraDataInterfaceDynamicMesh::SimCacheCompareFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 134 · prototype

```
bool UNiagaraDataInterfaceDynamicMesh::SimCacheCompareFrame(const UObject * LhsStorageObject,const UObject * RhsStorageObject,int FrameIndex,TOptional<float> Tolerance,FString & OutErrors) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368125)

<a id="sym-366526"></a>

## UNiagaraDataInterfaceDynamicMesh::VMGetMeshProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 138 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMGetMeshProperties(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368126)

Комментарий исходника

```
VM Functions
```

<a id="sym-366527"></a>

## UNiagaraDataInterfaceDynamicMesh::VMGetSectionCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 139 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMGetSectionCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368127)

<a id="sym-366528"></a>

## UNiagaraDataInterfaceDynamicMesh::VMGetSectionData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 140 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMGetSectionData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368128)

<a id="sym-366529"></a>

## UNiagaraDataInterfaceDynamicMesh::VMGetLocalBounds

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 141 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMGetLocalBounds(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368129)

<a id="sym-366530"></a>

## UNiagaraDataInterfaceDynamicMesh::VMSetMeshProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 143 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMSetMeshProperties(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368130)

<a id="sym-366531"></a>

## UNiagaraDataInterfaceDynamicMesh::VMSetSectionCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 144 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMSetSectionCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368131)

<a id="sym-366532"></a>

## UNiagaraDataInterfaceDynamicMesh::VMSetSectionData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 145 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMSetSectionData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368132)

<a id="sym-366533"></a>

## UNiagaraDataInterfaceDynamicMesh::VMSetLocalBounds

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 146 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMSetLocalBounds(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368133)

<a id="sym-366534"></a>

## UNiagaraDataInterfaceDynamicMesh::VMClearAllSectionTriangles

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 148 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMClearAllSectionTriangles(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368134)

<a id="sym-366535"></a>

## UNiagaraDataInterfaceDynamicMesh::VMClearSectionTriangles

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 149 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMClearSectionTriangles(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368135)

<a id="sym-366536"></a>

## UNiagaraDataInterfaceDynamicMesh::VMAllocateSectionTriangles

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 150 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMAllocateSectionTriangles(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368136)

<a id="sym-366537"></a>

## UNiagaraDataInterfaceDynamicMesh::VMGetTriangleVertices

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 152 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMGetTriangleVertices(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368137)

<a id="sym-366538"></a>

## UNiagaraDataInterfaceDynamicMesh::VMGetVertexPosition

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 153 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMGetVertexPosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368138)

<a id="sym-366539"></a>

## UNiagaraDataInterfaceDynamicMesh::VMGetVertexTangentBasis

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 154 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMGetVertexTangentBasis(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368139)

<a id="sym-366540"></a>

## UNiagaraDataInterfaceDynamicMesh::VMGetVertexTexCoord

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 155 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMGetVertexTexCoord(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368140)

<a id="sym-366541"></a>

## UNiagaraDataInterfaceDynamicMesh::VMGetVertexColor

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 156 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMGetVertexColor(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368141)

<a id="sym-366542"></a>

## UNiagaraDataInterfaceDynamicMesh::VMGetVertexData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 157 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMGetVertexData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368142)

<a id="sym-366543"></a>

## UNiagaraDataInterfaceDynamicMesh::VMSetTriangleVertices

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 159 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMSetTriangleVertices(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368143)

<a id="sym-366544"></a>

## UNiagaraDataInterfaceDynamicMesh::VMSetVertexPosition

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 160 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMSetVertexPosition(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368144)

<a id="sym-366545"></a>

## UNiagaraDataInterfaceDynamicMesh::VMSetVertexTangentBasis

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 161 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMSetVertexTangentBasis(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368145)

<a id="sym-366546"></a>

## UNiagaraDataInterfaceDynamicMesh::VMSetVertexTexCoord

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 162 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMSetVertexTexCoord(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368146)

<a id="sym-366547"></a>

## UNiagaraDataInterfaceDynamicMesh::VMSetVertexColor

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 163 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMSetVertexColor(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368147)

<a id="sym-366548"></a>

## UNiagaraDataInterfaceDynamicMesh::VMSetVertexData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 164 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMSetVertexData(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368148)

<a id="sym-366549"></a>

## UNiagaraDataInterfaceDynamicMesh::VMAppendTriangle

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 166 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::VMAppendTriangle(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368149)

<a id="sym-366550"></a>

## UNiagaraDataInterfaceDynamicMesh::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMesh.h, строка 170 · prototype

```
void UNiagaraDataInterfaceDynamicMesh::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368100)

<a id="sym-366551"></a>

## FNDIDynamicMeshSimCacheSection::operator ==

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMeshSimCacheData.h, строка 28 · function

```
bool FNDIDynamicMeshSimCacheSection::operator ==(const FNDIDynamicMeshSimCacheSection & Other) const
```

AST · строки 28–35

```
30 Возвращает TriangleOffset == Other.TriangleOffset && MaxTriangles == Other.MaxTriangles && AllocatedTriangles == Other.AllocatedTriangles && Material == Other.Material
```

<a id="sym-366552"></a>

## FNDIDynamicMeshSimCacheFrame::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMeshSimCacheData.h, строка 79 · function

```
bool FNDIDynamicMeshSimCacheFrame::Equals(const FNDIDynamicMeshSimCacheFrame & Other,TConstArrayView<uint8> OtherIndexData,TConstArrayView<uint8> OtherVertexData) const
```

AST · строки 79–94

```
81 Возвращает NumTriangles == Other.NumTriangles && NumVertices == Other.NumVertices && NumTexCoords == Other.NumTexCoords && LocalBounds == Other.LocalBounds && VertexBufferSize == Other.VertexBufferSize && PositionOffset == Other.PositionOffset && TangentBasisOffset == Other.TangentBasisOffset && TexCoordOffset == Other.TexCoordOffset && ColorOffset == Other.ColorOffset&& Sections == Other.Sections && IndexData == OtherIndexData && VertexData == OtherVertexData
```

<a id="sym-366553"></a>

## FNDIDynamicMeshSimCacheFrame::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMeshSimCacheData.h, строка 96 · function

```
bool FNDIDynamicMeshSimCacheFrame::Equals(const FNDIDynamicMeshSimCacheFrame & Other) const
```

Возвращает результат Equals с аргументами Other, IndexData, VertexData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает Equals(Other, IndexData, VertexData)
```

<a id="sym-366554"></a>

## UNiagaraDataInterfaceDynamicMeshSimCacheData::ResizeFrames

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMeshSimCacheData.h, строка 118 · function

```
void UNiagaraDataInterfaceDynamicMeshSimCacheData::ResizeFrames(int FrameIndex)
```

AST · строки 118–128

```
120 Цикл с условием — while (CpuFrameIndices.Num() <= FrameIndex)
122   Вызывает CpuFrameIndices.Add(INDEX_NONE)
124 Цикл с условием — while (GpuFrameIndices.Num() <= FrameIndex)
126   Вызывает GpuFrameIndices.Add(INDEX_NONE)
```

<a id="sym-366555"></a>

## UNiagaraDataInterfaceDynamicMeshSimCacheData::FindOrCreateMesh

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMeshSimCacheData.h, строка 130 · function

```
int32 UNiagaraDataInterfaceDynamicMeshSimCacheData::FindOrCreateMesh(const FNDIDynamicMeshSimCacheFrame & MeshDesc,TConstArrayView<uint8> IndexData,TConstArrayView<uint8> VertexData)
```

AST · строки 130–150

```
132 Если (MeshDesc.VertexBufferSize == 0 || IndexData.Num() == 0 || VertexData.Num() == 0)
134   Возвращает INDEX_NONE
137 Если (UniqueFrames.Num() > 0)
139   Объявляет — const FNDIDynamicMeshSimCacheFrame& LastFrame = UniqueFrames.Last();
140   Если (LastFrame.Equals(MeshDesc, IndexData, VertexData))
142     Возвращает UniqueFrames.Num() - 1
146 Объявляет — const int32 MeshIndex = UniqueFrames.Add(MeshDesc);
147 Записывает в UniqueFrames[MeshIndex].IndexData значение IndexData
148 Записывает в UniqueFrames[MeshIndex].VertexData значение VertexData
149 Возвращает MeshIndex
```

<a id="sym-366556"></a>

## UNiagaraDataInterfaceDynamicMeshSimCacheData::GetFrameData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceDynamicMeshSimCacheData.h, строка 152 · function

```
const FNDIDynamicMeshSimCacheFrame * UNiagaraDataInterfaceDynamicMeshSimCacheData::GetFrameData(int32 FrameIndex,ENiagaraSimTarget SimTarget) const
```

AST · строки 152–164

```
154 Объявляет — int32 MeshIndex = INDEX_NONE;
155 Если (SimTarget == ENiagaraSimTarget::CPUSim)
157   Записывает в MeshIndex значение CpuFrameIndices.IsValidIndex(FrameIndex) ? CpuFrameIndices[FrameIndex] : INDEX_NONE
159 Иначе
159   Если (SimTarget == ENiagaraSimTarget::GPUComputeSim)
161     Записывает в MeshIndex значение GpuFrameIndices.IsValidIndex(FrameIndex) ? GpuFrameIndices[FrameIndex] : INDEX_NONE
163 Возвращает UniqueFrames.IsValidIndex(MeshIndex) ? &UniqueFrames[MeshIndex] : nullptr
```

<a id="sym-366557"></a>

## UNiagaraDataInterfaceMemoryBuffer::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 38 · prototype

```
void UNiagaraDataInterfaceMemoryBuffer::PostInitProperties()
```

[Разбор связанной реализации](symbols-0369.md#sym-368264)

Комментарий исходника

```
UObject Interface
```

<a id="sym-366558"></a>

## UNiagaraDataInterfaceMemoryBuffer::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 43 · prototype

```
void UNiagaraDataInterfaceMemoryBuffer::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368265)

<a id="sym-366559"></a>

## UNiagaraDataInterfaceMemoryBuffer::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 45 · prototype

```
void UNiagaraDataInterfaceMemoryBuffer::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0369.md#sym-368266)

<a id="sym-366560"></a>

## UNiagaraDataInterfaceMemoryBuffer::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 46 · function

```
bool UNiagaraDataInterfaceMemoryBuffer::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-366561"></a>

## UNiagaraDataInterfaceMemoryBuffer::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 48 · prototype

```
int32 UNiagaraDataInterfaceMemoryBuffer::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0369.md#sym-368267)

<a id="sym-366562"></a>

## UNiagaraDataInterfaceMemoryBuffer::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 49 · prototype

```
bool UNiagaraDataInterfaceMemoryBuffer::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368268)

<a id="sym-366563"></a>

## UNiagaraDataInterfaceMemoryBuffer::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 50 · prototype

```
void UNiagaraDataInterfaceMemoryBuffer::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368270)

<a id="sym-366564"></a>

## UNiagaraDataInterfaceMemoryBuffer::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 52 · function

```
bool UNiagaraDataInterfaceMemoryBuffer::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 52–52

```
52 Возвращает true
```

<a id="sym-366565"></a>

## UNiagaraDataInterfaceMemoryBuffer::HasPostSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 53 · function

```
bool UNiagaraDataInterfaceMemoryBuffer::HasPostSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 53–53

```
53 Возвращает true
```

<a id="sym-366566"></a>

## UNiagaraDataInterfaceMemoryBuffer::PerInstanceTickPostSimulate

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 54 · prototype

```
bool UNiagaraDataInterfaceMemoryBuffer::PerInstanceTickPostSimulate(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0369.md#sym-368272)

<a id="sym-366567"></a>

## UNiagaraDataInterfaceMemoryBuffer::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 56 · prototype

```
bool UNiagaraDataInterfaceMemoryBuffer::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368274)

<a id="sym-366568"></a>

## UNiagaraDataInterfaceMemoryBuffer::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 57 · prototype

```
bool UNiagaraDataInterfaceMemoryBuffer::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368275)

<a id="sym-366569"></a>

## UNiagaraDataInterfaceMemoryBuffer::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 61 · prototype

```
bool UNiagaraDataInterfaceMemoryBuffer::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368276)

<a id="sym-366570"></a>

## UNiagaraDataInterfaceMemoryBuffer::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 62 · prototype

```
void UNiagaraDataInterfaceMemoryBuffer::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368277)

<a id="sym-366571"></a>

## UNiagaraDataInterfaceMemoryBuffer::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 63 · prototype

```
bool UNiagaraDataInterfaceMemoryBuffer::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368278)

<a id="sym-366572"></a>

## UNiagaraDataInterfaceMemoryBuffer::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 65 · prototype

```
void UNiagaraDataInterfaceMemoryBuffer::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368280)

<a id="sym-366573"></a>

## UNiagaraDataInterfaceMemoryBuffer::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 66 · prototype

```
void UNiagaraDataInterfaceMemoryBuffer::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368281)

<a id="sym-366574"></a>

## UNiagaraDataInterfaceMemoryBuffer::SimCacheBeginWrite

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 70 · prototype

```
UObject * UNiagaraDataInterfaceMemoryBuffer::SimCacheBeginWrite(UObject * SimCache,FNiagaraSystemInstance * NiagaraSystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368282)

Комментарий исходника

```
~ INiagaraSimCacheCustomStorageInterface interface BEGIN
```

<a id="sym-366575"></a>

## UNiagaraDataInterfaceMemoryBuffer::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 71 · prototype

```
bool UNiagaraDataInterfaceMemoryBuffer::SimCacheWriteFrame(UObject * StorageObject,int FrameIndex,FNiagaraSystemInstance * SystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368283)

<a id="sym-366576"></a>

## UNiagaraDataInterfaceMemoryBuffer::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceMemoryBuffer.h, строка 73 · prototype

```
bool UNiagaraDataInterfaceMemoryBuffer::SimCacheReadFrame(const FNiagaraSimCacheDataInterfaceReadContext & ReadContext)
```

[Разбор связанной реализации](symbols-0369.md#sym-368286)

Комментарий исходника

```
virtual bool SimCacheEndWrite(UObject* StorageObject) const override;
```

<a id="sym-366577"></a>

## UNiagaraDataInterfacePropertyInterface::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 22 · prototype

```
void UNiagaraDataInterfacePropertyInterface::PostInitProperties()
```

[Разбор связанной реализации](symbols-0369.md#sym-368375)

Комментарий исходника

```
UObject Interface
```

<a id="sym-366578"></a>

## UNiagaraDataInterfacePropertyInterface::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 26 · function

```
bool UNiagaraDataInterfacePropertyInterface::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–26

```
26 Возвращает true
```

<a id="sym-366579"></a>

## UNiagaraDataInterfacePropertyInterface::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 28 · prototype

```
bool UNiagaraDataInterfacePropertyInterface::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368376)

<a id="sym-366580"></a>

## UNiagaraDataInterfacePropertyInterface::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 29 · prototype

```
bool UNiagaraDataInterfacePropertyInterface::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368377)

<a id="sym-366581"></a>

## UNiagaraDataInterfacePropertyInterface::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 31 · prototype

```
bool UNiagaraDataInterfacePropertyInterface::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368378)

<a id="sym-366582"></a>

## UNiagaraDataInterfacePropertyInterface::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 32 · prototype

```
void UNiagaraDataInterfacePropertyInterface::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368379)

<a id="sym-366583"></a>

## UNiagaraDataInterfacePropertyInterface::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 34 · function

```
bool UNiagaraDataInterfacePropertyInterface::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-366584"></a>

## UNiagaraDataInterfacePropertyInterface::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 35 · prototype

```
bool UNiagaraDataInterfacePropertyInterface::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0369.md#sym-368381)

<a id="sym-366585"></a>

## UNiagaraDataInterfacePropertyInterface::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 37 · prototype

```
int32 UNiagaraDataInterfacePropertyInterface::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0369.md#sym-368382)

<a id="sym-366586"></a>

## UNiagaraDataInterfacePropertyInterface::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 40 · prototype

```
void UNiagaraDataInterfacePropertyInterface::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368383)

<a id="sym-366587"></a>

## UNiagaraDataInterfacePropertyInterface::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 43 · prototype

```
void UNiagaraDataInterfacePropertyInterface::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0369.md#sym-368384)

<a id="sym-366588"></a>

## UNiagaraDataInterfacePropertyInterface::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 45 · prototype

```
void UNiagaraDataInterfacePropertyInterface::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368386)

<a id="sym-366589"></a>

## UNiagaraDataInterfacePropertyInterface::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 46 · prototype

```
bool UNiagaraDataInterfacePropertyInterface::GetFunctionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368387)

<a id="sym-366590"></a>

## UNiagaraDataInterfacePropertyInterface::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 47 · prototype

```
bool UNiagaraDataInterfacePropertyInterface::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368388)

<a id="sym-366591"></a>

## UNiagaraDataInterfacePropertyInterface::PostCompile

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 48 · prototype

```
void UNiagaraDataInterfacePropertyInterface::PostCompile(const UNiagaraSystem & OwningSystem)
```

[Разбор связанной реализации](symbols-0369.md#sym-368389)

<a id="sym-366592"></a>

## UNiagaraDataInterfacePropertyInterface::CreateShaderStorage

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 50 · prototype

```
FNiagaraDataInterfaceParametersCS * UNiagaraDataInterfacePropertyInterface::CreateShaderStorage(const FNiagaraDataInterfaceGPUParamInfo & ParameterInfo,const FShaderParameterMap & ParameterMap) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368390)

<a id="sym-366593"></a>

## UNiagaraDataInterfacePropertyInterface::GetShaderStorageType

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 51 · prototype

```
const FTypeLayoutDesc * UNiagaraDataInterfacePropertyInterface::GetShaderStorageType() const
```

[Разбор связанной реализации](symbols-0369.md#sym-368391)

<a id="sym-366594"></a>

## UNiagaraDataInterfacePropertyInterface::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 52 · prototype

```
void UNiagaraDataInterfacePropertyInterface::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368392)

<a id="sym-366595"></a>

## UNiagaraDataInterfacePropertyInterface::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 53 · prototype

```
void UNiagaraDataInterfacePropertyInterface::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368393)

<a id="sym-366596"></a>

## UNiagaraDataInterfacePropertyInterface::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 55 · prototype

```
void UNiagaraDataInterfacePropertyInterface::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368394)

<a id="sym-366597"></a>

## UNiagaraDataInterfacePropertyInterface::HasValidReference

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 59 · function

```
bool UNiagaraDataInterfacePropertyInterface::HasValidReference() const
```

AST · строки 59–62

```
61 Возвращает !InterfaceName.IsNone() && !InterfacePath.IsNone() && !InterfacePackage.IsNone()
```

<a id="sym-366598"></a>

## UNiagaraDataInterfacePropertyInterface::FindUsedVariables

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfacePropertyInterface.h, строка 64 · prototype

```
TArray<FNiagaraVariableBase> UNiagaraDataInterfacePropertyInterface::FindUsedVariables(UNiagaraSystem * OwningSystem)
```

[Разбор связанной реализации](symbols-0369.md#sym-368395)

<a id="sym-366599"></a>

## UNiagaraDataInterfaceSimpleCounter::SHADER_PARAMETER

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 26 · prototype

```
FShaderParameters, UNiagaraDataInterfaceSimpleCounter::SHADER_PARAMETER(int32,CountOffset)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-366600"></a>

## UNiagaraDataInterfaceSimpleCounter::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 31 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::PostInitProperties()
```

[Разбор связанной реализации](symbols-0369.md#sym-368554)

Комментарий исходника

```
UObject Interface
```

<a id="sym-366601"></a>

## UNiagaraDataInterfaceSimpleCounter::PostLoad

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 32 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::PostLoad()
```

[Разбор связанной реализации](symbols-0369.md#sym-368555)

<a id="sym-366602"></a>

## UNiagaraDataInterfaceSimpleCounter::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 34 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0369.md#sym-368556)

<a id="sym-366603"></a>

## UNiagaraDataInterfaceSimpleCounter::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 39 · function

```
bool UNiagaraDataInterfaceSimpleCounter::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-366604"></a>

## UNiagaraDataInterfaceSimpleCounter::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 41 · prototype

```
bool UNiagaraDataInterfaceSimpleCounter::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368557)

<a id="sym-366605"></a>

## UNiagaraDataInterfaceSimpleCounter::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 42 · prototype

```
bool UNiagaraDataInterfaceSimpleCounter::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368558)

<a id="sym-366606"></a>

## UNiagaraDataInterfaceSimpleCounter::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 44 · prototype

```
bool UNiagaraDataInterfaceSimpleCounter::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368559)

<a id="sym-366607"></a>

## UNiagaraDataInterfaceSimpleCounter::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 45 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368561)

<a id="sym-366608"></a>

## UNiagaraDataInterfaceSimpleCounter::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 46 · prototype

```
int32 UNiagaraDataInterfaceSimpleCounter::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0369.md#sym-368563)

<a id="sym-366609"></a>

## UNiagaraDataInterfaceSimpleCounter::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 48 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0369.md#sym-368565)

<a id="sym-366610"></a>

## UNiagaraDataInterfaceSimpleCounter::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 50 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368566)

<a id="sym-366611"></a>

## UNiagaraDataInterfaceSimpleCounter::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 51 · prototype

```
bool UNiagaraDataInterfaceSimpleCounter::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368567)

<a id="sym-366612"></a>

## UNiagaraDataInterfaceSimpleCounter::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 52 · prototype

```
bool UNiagaraDataInterfaceSimpleCounter::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368568)

<a id="sym-366613"></a>

## UNiagaraDataInterfaceSimpleCounter::GetGpuUseIndirectDispatch

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 55 · function

```
bool UNiagaraDataInterfaceSimpleCounter::GetGpuUseIndirectDispatch() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-366614"></a>

## UNiagaraDataInterfaceSimpleCounter::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 57 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368569)

<a id="sym-366615"></a>

## UNiagaraDataInterfaceSimpleCounter::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 58 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368570)

<a id="sym-366616"></a>

## UNiagaraDataInterfaceSimpleCounter::PushToRenderThreadImpl

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 59 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::PushToRenderThreadImpl()
```

[Разбор связанной реализации](symbols-0369.md#sym-368571)

<a id="sym-366617"></a>

## UNiagaraDataInterfaceSimpleCounter::SimCacheBeginWrite

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 63 · prototype

```
UObject * UNiagaraDataInterfaceSimpleCounter::SimCacheBeginWrite(UObject * SimCache,FNiagaraSystemInstance * NiagaraSystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368573)

Комментарий исходника

```
~ INiagaraSimCacheCustomStorageInterface interface BEGIN
```

<a id="sym-366618"></a>

## UNiagaraDataInterfaceSimpleCounter::SimCacheWriteFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 64 · prototype

```
bool UNiagaraDataInterfaceSimpleCounter::SimCacheWriteFrame(UObject * StorageObject,int FrameIndex,FNiagaraSystemInstance * SystemInstance,const void * OptionalPerInstanceData,FNiagaraSimCacheFeedbackContext & FeedbackContext) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368574)

<a id="sym-366619"></a>

## UNiagaraDataInterfaceSimpleCounter::SimCacheReadFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 65 · prototype

```
bool UNiagaraDataInterfaceSimpleCounter::SimCacheReadFrame(const FNiagaraSimCacheDataInterfaceReadContext & ReadContext)
```

[Разбор связанной реализации](symbols-0369.md#sym-368577)

<a id="sym-366620"></a>

## UNiagaraDataInterfaceSimpleCounter::SimCacheCompareFrame

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 66 · prototype

```
bool UNiagaraDataInterfaceSimpleCounter::SimCacheCompareFrame(const UObject * LhsStorageObject,const UObject * RhsStorageObject,int FrameIndex,TOptional<float> Tolerance,FString & OutErrors) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368579)

<a id="sym-366621"></a>

## UNiagaraDataInterfaceSimpleCounter::UpdateDIProxy

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 69 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::UpdateDIProxy()
```

[Разбор связанной реализации](symbols-0369.md#sym-368580)

<a id="sym-366622"></a>

## UNiagaraDataInterfaceSimpleCounter::VMGet

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 72 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::VMGet(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368581)

Комментарий исходника

```
VM functions
```

<a id="sym-366623"></a>

## UNiagaraDataInterfaceSimpleCounter::VMSet

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 73 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::VMSet(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368582)

<a id="sym-366624"></a>

## UNiagaraDataInterfaceSimpleCounter::VMExchange

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 74 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::VMExchange(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368583)

<a id="sym-366625"></a>

## UNiagaraDataInterfaceSimpleCounter::VMAdd

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 75 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::VMAdd(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368584)

<a id="sym-366626"></a>

## UNiagaraDataInterfaceSimpleCounter::VMIncrement

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 76 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::VMIncrement(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368585)

<a id="sym-366627"></a>

## UNiagaraDataInterfaceSimpleCounter::VMDecrement

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 77 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::VMDecrement(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368586)

<a id="sym-366628"></a>

## UNiagaraDataInterfaceSimpleCounter::GetNextValue_Deprecated

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 79 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::GetNextValue_Deprecated(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368587)

<a id="sym-366629"></a>

## UNiagaraDataInterfaceSimpleCounter::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSimpleCounter.h, строка 91 · prototype

```
void UNiagaraDataInterfaceSimpleCounter::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368564)

<a id="sym-366630"></a>

## UNiagaraDataInterfaceSocketReader::SHADER_PARAMETER

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 37 · prototype

```
FShaderParameters, UNiagaraDataInterfaceSocketReader::SHADER_PARAMETER(uint32,IsDataValid)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-366631"></a>

## UNiagaraDataInterfaceSocketReader::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 104 · prototype

```
void UNiagaraDataInterfaceSocketReader::PostInitProperties()
```

[Разбор связанной реализации](symbols-0369.md#sym-368601)

Комментарий исходника

```
UObject Interface
```

<a id="sym-366632"></a>

## UNiagaraDataInterfaceSocketReader::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 108 · function

```
bool UNiagaraDataInterfaceSocketReader::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 108–108

```
108 Возвращает true
```

<a id="sym-366633"></a>

## UNiagaraDataInterfaceSocketReader::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 110 · prototype

```
void UNiagaraDataInterfaceSocketReader::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0369.md#sym-368603)

<a id="sym-366634"></a>

## UNiagaraDataInterfaceSocketReader::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 112 · prototype

```
bool UNiagaraDataInterfaceSocketReader::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368604)

<a id="sym-366635"></a>

## UNiagaraDataInterfaceSocketReader::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 113 · prototype

```
void UNiagaraDataInterfaceSocketReader::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368605)

<a id="sym-366636"></a>

## UNiagaraDataInterfaceSocketReader::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 114 · prototype

```
bool UNiagaraDataInterfaceSocketReader::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368606)

<a id="sym-366637"></a>

## UNiagaraDataInterfaceSocketReader::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 116 · prototype

```
void UNiagaraDataInterfaceSocketReader::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368607)

<a id="sym-366638"></a>

## UNiagaraDataInterfaceSocketReader::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 117 · prototype

```
void UNiagaraDataInterfaceSocketReader::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368608)

<a id="sym-366639"></a>

## UNiagaraDataInterfaceSocketReader::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 119 · prototype

```
bool UNiagaraDataInterfaceSocketReader::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368609)

<a id="sym-366640"></a>

## UNiagaraDataInterfaceSocketReader::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 120 · prototype

```
void UNiagaraDataInterfaceSocketReader::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368612)

<a id="sym-366641"></a>

## UNiagaraDataInterfaceSocketReader::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 121 · prototype

```
int32 UNiagaraDataInterfaceSocketReader::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0369.md#sym-368614)

<a id="sym-366642"></a>

## UNiagaraDataInterfaceSocketReader::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 122 · prototype

```
bool UNiagaraDataInterfaceSocketReader::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0369.md#sym-368615)

<a id="sym-366643"></a>

## UNiagaraDataInterfaceSocketReader::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 124 · prototype

```
void UNiagaraDataInterfaceSocketReader::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368616)

<a id="sym-366644"></a>

## UNiagaraDataInterfaceSocketReader::HasTickGroupPrereqs

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 126 · function

```
bool UNiagaraDataInterfaceSocketReader::HasTickGroupPrereqs() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 126–126

```
126 Возвращает true
```

<a id="sym-366645"></a>

## UNiagaraDataInterfaceSocketReader::CalculateTickGroup

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 127 · prototype

```
ETickingGroup UNiagaraDataInterfaceSocketReader::CalculateTickGroup(const void * PerInstanceData) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368617)

<a id="sym-366646"></a>

## UNiagaraDataInterfaceSocketReader::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 129 · prototype

```
bool UNiagaraDataInterfaceSocketReader::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368618)

<a id="sym-366647"></a>

## UNiagaraDataInterfaceSocketReader::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 130 · prototype

```
bool UNiagaraDataInterfaceSocketReader::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368619)

<a id="sym-366648"></a>

## UNiagaraDataInterfaceSocketReader::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 132 · function

```
bool UNiagaraDataInterfaceSocketReader::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 132–132

```
132 Возвращает true
```

<a id="sym-366649"></a>

## UNiagaraDataInterfaceSocketReader::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 135 · prototype

```
void UNiagaraDataInterfaceSocketReader::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368620)

<a id="sym-366650"></a>

## UNiagaraDataInterfaceSocketReader::GetEditorSocketNames

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 141 · prototype

```
TArray<FName> UNiagaraDataInterfaceSocketReader::GetEditorSocketNames() const
```

[Разбор связанной реализации](symbols-0369.md#sym-368621)

Комментарий исходника

```
Returns a list of sockets if the editor preview asset is valid
```

<a id="sym-366651"></a>

## UNiagaraDataInterfaceSocketReader::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceSocketReader.h, строка 146 · prototype

```
void UNiagaraDataInterfaceSocketReader::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368602)

<a id="sym-366652"></a>

## FNDIStaticMeshSectionFilter::GENERATED_USTRUCT_BODY

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 38 · prototype

```
FNDIStaticMeshSectionFilter::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-366653"></a>

## FNDIStaticMeshSectionFilter::Init

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 47 · prototype

```
void FNDIStaticMeshSectionFilter::Init(class UNiagaraDataInterfaceStaticMesh * Owner,bool bAreaWeighted)
```

Реализация для этой записи пока не установлена.

<a id="sym-366654"></a>

## FNDIStaticMeshSectionFilter::CanEverReject

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 48 · function

```
bool FNDIStaticMeshSectionFilter::CanEverReject() const
```

AST · строки 48–48

```
48 Возвращает AllowedMaterialSlots.Num() > 0
```

<a id="sym-366655"></a>

## UNiagaraDataInterfaceStaticMesh::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 131 · prototype

```
void UNiagaraDataInterfaceStaticMesh::PostInitProperties()
```

[Разбор связанной реализации](symbols-0369.md#sym-368701)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-366656"></a>

## UNiagaraDataInterfaceStaticMesh::PostLoad

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 132 · prototype

```
void UNiagaraDataInterfaceStaticMesh::PostLoad()
```

[Разбор связанной реализации](symbols-0369.md#sym-368702)

<a id="sym-366657"></a>

## UNiagaraDataInterfaceStaticMesh::PostEditChangeProperty

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 134 · prototype

```
void UNiagaraDataInterfaceStaticMesh::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0369.md#sym-368703)

<a id="sym-366658"></a>

## UNiagaraDataInterfaceStaticMesh::CanEditChange

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 135 · prototype

```
bool UNiagaraDataInterfaceStaticMesh::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368704)

<a id="sym-366659"></a>

## UNiagaraDataInterfaceStaticMesh::CanBeInCluster

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 137 · function

```
bool UNiagaraDataInterfaceStaticMesh::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–137

```
137 Возвращает false
```

<a id="sym-366660"></a>

## UNiagaraDataInterfaceStaticMesh::InitPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 141 · prototype

```
bool UNiagaraDataInterfaceStaticMesh::InitPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368705)

Комментарий исходника

```
~ UNiagaraDataInterface interface
```

<a id="sym-366661"></a>

## UNiagaraDataInterfaceStaticMesh::DestroyPerInstanceData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 142 · prototype

```
void UNiagaraDataInterfaceStaticMesh::DestroyPerInstanceData(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368707)

<a id="sym-366662"></a>

## UNiagaraDataInterfaceStaticMesh::PerInstanceTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 143 · prototype

```
bool UNiagaraDataInterfaceStaticMesh::PerInstanceTick(void * PerInstanceData,FNiagaraSystemInstance * SystemInstance,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0369.md#sym-368709)

<a id="sym-366663"></a>

## UNiagaraDataInterfaceStaticMesh::PerInstanceDataSize

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 144 · prototype

```
int32 UNiagaraDataInterfaceStaticMesh::PerInstanceDataSize() const
```

[Разбор связанной реализации](symbols-0369.md#sym-368710)

<a id="sym-366664"></a>

## UNiagaraDataInterfaceStaticMesh::ProvidePerInstanceDataForRenderThread

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 146 · prototype

```
void UNiagaraDataInterfaceStaticMesh::ProvidePerInstanceDataForRenderThread(void * DataForRenderThread,void * PerInstanceData,const FNiagaraSystemInstanceID & SystemInstance)
```

[Разбор связанной реализации](symbols-0369.md#sym-368711)

<a id="sym-366665"></a>

## UNiagaraDataInterfaceStaticMesh::FunctionNeedsCpuAccess

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 148 · prototype

```
bool UNiagaraDataInterfaceStaticMesh::FunctionNeedsCpuAccess(FName InName)
```

[Разбор связанной реализации](symbols-0369.md#sym-368721)

<a id="sym-366666"></a>

## UNiagaraDataInterfaceStaticMesh::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 151 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368723)

<a id="sym-366667"></a>

## UNiagaraDataInterfaceStaticMesh::UpgradeFunctionCall

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 152 · prototype

```
bool UNiagaraDataInterfaceStaticMesh::UpgradeFunctionCall(FNiagaraFunctionSignature & FunctionSignature)
```

[Разбор связанной реализации](symbols-0369.md#sym-368722)

<a id="sym-366668"></a>

## UNiagaraDataInterfaceStaticMesh::GetVMExternalFunction

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 154 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetVMExternalFunction(const FVMExternalFunctionBindingInfo & BindingInfo,void * InstanceData,FVMExternalFunction & OutFunc)
```

[Разбор связанной реализации](symbols-0369.md#sym-368724)

<a id="sym-366669"></a>

## UNiagaraDataInterfaceStaticMesh::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 155 · function

```
bool UNiagaraDataInterfaceStaticMesh::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 155–155

```
155 Возвращает true
```

<a id="sym-366670"></a>

## UNiagaraDataInterfaceStaticMesh::RequiresEarlyViewData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 156 · prototype

```
bool UNiagaraDataInterfaceStaticMesh::RequiresEarlyViewData() const
```

[Разбор связанной реализации](symbols-0369.md#sym-368725)

<a id="sym-366671"></a>

## UNiagaraDataInterfaceStaticMesh::HasPreSimulateTick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 157 · function

```
bool UNiagaraDataInterfaceStaticMesh::HasPreSimulateTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 157–157

```
157 Возвращает true
```

<a id="sym-366672"></a>

## UNiagaraDataInterfaceStaticMesh::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 160 · prototype

```
bool UNiagaraDataInterfaceStaticMesh::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368726)

<a id="sym-366673"></a>

## UNiagaraDataInterfaceStaticMesh::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 161 · prototype

```
void UNiagaraDataInterfaceStaticMesh::ModifyCompilationEnvironment(EShaderPlatform ShaderPlatform,struct FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368727)

<a id="sym-366674"></a>

## UNiagaraDataInterfaceStaticMesh::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 162 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368728)

<a id="sym-366675"></a>

## UNiagaraDataInterfaceStaticMesh::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 163 · prototype

```
bool UNiagaraDataInterfaceStaticMesh::GetFunctionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,const FNiagaraDataInterfaceGeneratedFunction & FunctionInfo,int FunctionInstanceIndex,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368729)

<a id="sym-366676"></a>

## UNiagaraDataInterfaceStaticMesh::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 165 · prototype

```
void UNiagaraDataInterfaceStaticMesh::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368730)

<a id="sym-366677"></a>

## UNiagaraDataInterfaceStaticMesh::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 166 · prototype

```
void UNiagaraDataInterfaceStaticMesh::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368731)

<a id="sym-366678"></a>

## UNiagaraDataInterfaceStaticMesh::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 168 · prototype

```
bool UNiagaraDataInterfaceStaticMesh::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368732)

<a id="sym-366679"></a>

## UNiagaraDataInterfaceStaticMesh::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 171 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368712)

<a id="sym-366680"></a>

## UNiagaraDataInterfaceStaticMesh::GetVertexSamplingFunctions

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 172 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetVertexSamplingFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & BaseSignature) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368713)

<a id="sym-366681"></a>

## UNiagaraDataInterfaceStaticMesh::GetTriangleSamplingFunctions

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 173 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetTriangleSamplingFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & BaseSignature) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368714)

<a id="sym-366682"></a>

## UNiagaraDataInterfaceStaticMesh::GetSocketSamplingFunctions

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 174 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetSocketSamplingFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & BaseSignature) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368715)

<a id="sym-366683"></a>

## UNiagaraDataInterfaceStaticMesh::GetSectionFunctions

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 175 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetSectionFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & BaseSignature) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368716)

<a id="sym-366684"></a>

## UNiagaraDataInterfaceStaticMesh::GetMiscFunctions

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 176 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetMiscFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & BaseSignature) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368717)

<a id="sym-366685"></a>

## UNiagaraDataInterfaceStaticMesh::GetUVMappingFunctions

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 177 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetUVMappingFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & BaseSignature) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368718)

<a id="sym-366686"></a>

## UNiagaraDataInterfaceStaticMesh::GetDistanceFieldFunctions

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 178 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetDistanceFieldFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & BaseSignature) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368719)

<a id="sym-366687"></a>

## UNiagaraDataInterfaceStaticMesh::GetDeprecatedFunctions

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 179 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetDeprecatedFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & BaseSignature) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368720)

<a id="sym-366688"></a>

## UNiagaraDataInterfaceStaticMesh::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 181 · prototype

```
bool UNiagaraDataInterfaceStaticMesh::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368733)

<a id="sym-366689"></a>

## UNiagaraDataInterfaceStaticMesh::DrawDebugHud

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 184 · prototype

```
void UNiagaraDataInterfaceStaticMesh::DrawDebugHud(FNDIDrawDebugHudContext & DebugHudContext) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368734)

<a id="sym-366690"></a>

## UNiagaraDataInterfaceStaticMesh::GetFeedback

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 187 · prototype

```
void UNiagaraDataInterfaceStaticMesh::GetFeedback(UNiagaraSystem * Asset,UNiagaraComponent * Component,TArray<FNiagaraDataInterfaceError> & OutErrors,TArray<FNiagaraDataInterfaceFeedback> & OutWarnings,TArray<FNiagaraDataInterfaceFeedback> & OutInfo)
```

[Разбор связанной реализации](symbols-0369.md#sym-368735)

<a id="sym-366691"></a>

## UNiagaraDataInterfaceStaticMesh::ResolveStaticMesh

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 192 · prototype

```
UStaticMesh * UNiagaraDataInterfaceStaticMesh::ResolveStaticMesh(UObject * & OutComponent,class FNiagaraSystemInstance * SystemInstance=nullptr,UObject * ParameterBindingValue=nullptr) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368741)

<a id="sym-366692"></a>

## UNiagaraDataInterfaceStaticMesh::SetSourceComponentFromBlueprints

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 193 · prototype

```
void UNiagaraDataInterfaceStaticMesh::SetSourceComponentFromBlueprints(UStaticMeshComponent * ComponentToUse)
```

[Разбор связанной реализации](symbols-0369.md#sym-368742)

<a id="sym-366693"></a>

## UNiagaraDataInterfaceStaticMesh::SetDefaultMeshFromBlueprints

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 194 · prototype

```
void UNiagaraDataInterfaceStaticMesh::SetDefaultMeshFromBlueprints(UStaticMesh * MeshToUse)
```

[Разбор связанной реализации](symbols-0369.md#sym-368747)

<a id="sym-366694"></a>

## UNiagaraDataInterfaceStaticMesh::SetNiagaraStaticMeshDIInstanceIndex

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 197 · prototype

```
void UNiagaraDataInterfaceStaticMesh::SetNiagaraStaticMeshDIInstanceIndex(UNiagaraComponent * NiagaraSystem,const FName UserParameterName,int32 NewInstanceIndex)
```

[Разбор связанной реализации](symbols-0369.md#sym-368743)

<a id="sym-366695"></a>

## UNiagaraDataInterfaceStaticMesh::UnbindSourceDelegates

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 201 · prototype

```
void UNiagaraDataInterfaceStaticMesh::UnbindSourceDelegates()
```

[Разбор связанной реализации](symbols-0369.md#sym-368745)

Комментарий исходника

```
Bind/unbind delegates to release references to the source actor & component.
```

<a id="sym-366696"></a>

## UNiagaraDataInterfaceStaticMesh::BindSourceDelegates

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 202 · prototype

```
void UNiagaraDataInterfaceStaticMesh::BindSourceDelegates()
```

[Разбор связанной реализации](symbols-0369.md#sym-368744)

<a id="sym-366697"></a>

## UNiagaraDataInterfaceStaticMesh::OnSourceEndPlay

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 205 · prototype

```
void UNiagaraDataInterfaceStaticMesh::OnSourceEndPlay(AActor * InSource,EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-0369.md#sym-368746)

<a id="sym-366698"></a>

## UNiagaraDataInterfaceStaticMesh::VMIsValidVertex

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 208 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMIsValidVertex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368750)

Комментарий исходника

```
VM Vertex Sampling
```

<a id="sym-366699"></a>

## UNiagaraDataInterfaceStaticMesh::VMRandomVertex

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 209 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMRandomVertex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368751)

<a id="sym-366700"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetVertexCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 210 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetVertexCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368752)

<a id="sym-366701"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetVertex

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 213 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetVertex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368753)

<a id="sym-366702"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetVertexInterpolated

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 215 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetVertexInterpolated(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368754)

<a id="sym-366703"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetVertexColor

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 216 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetVertexColor(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368755)

<a id="sym-366704"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetVertexUV

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 217 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetVertexUV(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368756)

<a id="sym-366705"></a>

## UNiagaraDataInterfaceStaticMesh::VMIsValidTriangle

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 220 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMIsValidTriangle(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368757)

Комментарий исходника

```
VM Triangle Sampling
```

<a id="sym-366706"></a>

## UNiagaraDataInterfaceStaticMesh::VMRandomTriangle

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 222 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMRandomTriangle(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368758)

<a id="sym-366707"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriangleCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 223 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriangleCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368759)

<a id="sym-366708"></a>

## UNiagaraDataInterfaceStaticMesh::VMIsValidFilteredTriangle

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 225 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMIsValidFilteredTriangle(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368760)

<a id="sym-366709"></a>

## UNiagaraDataInterfaceStaticMesh::VMRandomFilteredTriangle

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 226 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMRandomFilteredTriangle(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368761)

<a id="sym-366710"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetFilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 227 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetFilteredTriangleCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368762)

<a id="sym-366711"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetFilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 228 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetFilteredTriangleAt(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368763)

<a id="sym-366712"></a>

## UNiagaraDataInterfaceStaticMesh::VMIsValidUnfilteredTriangle

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 230 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMIsValidUnfilteredTriangle(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368764)

<a id="sym-366713"></a>

## UNiagaraDataInterfaceStaticMesh::VMRandomUnfilteredTriangle

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 231 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMRandomUnfilteredTriangle(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368765)

<a id="sym-366714"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredTriangleCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 232 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredTriangleCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368766)

<a id="sym-366715"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredTriangleAt

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 233 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredTriangleAt(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368767)

<a id="sym-366716"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriangle

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 236 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriangle(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368768)

<a id="sym-366717"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriangleInterpolated

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 238 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriangleInterpolated(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368769)

<a id="sym-366718"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriangleColor

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 239 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriangleColor(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368770)

<a id="sym-366719"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriangleUV

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 240 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriangleUV(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368771)

<a id="sym-366720"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriangleIndices

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 242 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriangleIndices(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368772)

<a id="sym-366721"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetSocketCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 245 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetSocketCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368773)

Комментарий исходника

```
Socket Functions
```

<a id="sym-366722"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetFilteredSocketCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 246 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetFilteredSocketCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368774)

<a id="sym-366723"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSocketCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 247 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSocketCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368775)

<a id="sym-366724"></a>

## UNiagaraDataInterfaceStaticMesh::VMRandomSocket

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 248 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMRandomSocket(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368776)

<a id="sym-366725"></a>

## UNiagaraDataInterfaceStaticMesh::VMRandomFilteredSocket

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 249 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMRandomFilteredSocket(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368777)

<a id="sym-366726"></a>

## UNiagaraDataInterfaceStaticMesh::VMRandomUnfilteredSocket

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 250 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMRandomUnfilteredSocket(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368778)

<a id="sym-366727"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetSocketTransform

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 252 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetSocketTransform(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368779)

<a id="sym-366728"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetSocketTransformInterpolated

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 254 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetSocketTransformInterpolated(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368780)

<a id="sym-366729"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetFilteredSocketTransform

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 256 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetFilteredSocketTransform(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368781)

<a id="sym-366730"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetFilteredSocketTransformInterpolated

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 258 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetFilteredSocketTransformInterpolated(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368782)

<a id="sym-366731"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSocketTransform

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 260 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSocketTransform(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368783)

<a id="sym-366732"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSocketTransformInterpolated

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 262 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSocketTransformInterpolated(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368784)

<a id="sym-366733"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetFilteredSocket

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 263 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetFilteredSocket(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368785)

<a id="sym-366734"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSocket

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 264 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSocket(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368786)

<a id="sym-366735"></a>

## UNiagaraDataInterfaceStaticMesh::VMIsValidSection

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 267 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMIsValidSection(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368787)

Комментарий исходника

```
Section functions
```

<a id="sym-366736"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetSectionTriangleCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 268 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetSectionTriangleCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368788)

<a id="sym-366737"></a>

## UNiagaraDataInterfaceStaticMesh::VMRandomSectionTriangle

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 270 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMRandomSectionTriangle(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368789)

<a id="sym-366738"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetSectionTriangleAt

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 271 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetSectionTriangleAt(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368790)

<a id="sym-366739"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetFilteredSectionAt

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 273 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetFilteredSectionAt(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368791)

<a id="sym-366740"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSectionAt

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 274 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSectionAt(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368792)

<a id="sym-366741"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetSectionCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 276 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetSectionCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368793)

<a id="sym-366742"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetFilteredSectionCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 277 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetFilteredSectionCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368794)

<a id="sym-366743"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSectionCount

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 278 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetUnfilteredSectionCount(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368795)

<a id="sym-366744"></a>

## UNiagaraDataInterfaceStaticMesh::VMRandomSection

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 281 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMRandomSection(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368796)

<a id="sym-366745"></a>

## UNiagaraDataInterfaceStaticMesh::VMRandomFilteredSection

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 283 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMRandomFilteredSection(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368797)

<a id="sym-366746"></a>

## UNiagaraDataInterfaceStaticMesh::VMRandomUnfilteredSection

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 284 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMRandomUnfilteredSection(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368798)

<a id="sym-366747"></a>

## UNiagaraDataInterfaceStaticMesh::VMIsValid

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 287 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMIsValid(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368799)

Комментарий исходника

```
VM Misc Functions
```

<a id="sym-366748"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetPreSkinnedLocalBounds

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 289 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetPreSkinnedLocalBounds(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368748)

<a id="sym-366749"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetMeshBounds

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 291 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetMeshBounds(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368749)

<a id="sym-366750"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetLocalToWorld

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 293 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetLocalToWorld(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368800)

<a id="sym-366751"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetLocalToWorldInverseTransposed

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 294 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetLocalToWorldInverseTransposed(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368801)

<a id="sym-366752"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetWorldVelocity

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 295 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetWorldVelocity(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368802)

<a id="sym-366753"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetInstanceIndex

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 296 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetInstanceIndex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368803)

<a id="sym-366754"></a>

## UNiagaraDataInterfaceStaticMesh::VMSetInstanceIndex

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 297 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMSetInstanceIndex(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368804)

<a id="sym-366755"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriangleCoordAtUV

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 300 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriangleCoordAtUV(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368805)

Комментарий исходника

```
VM UV mapping functions
```

<a id="sym-366756"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriangleCoordInAabb

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 301 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriangleCoordInAabb(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368806)

<a id="sym-366757"></a>

## UNiagaraDataInterfaceStaticMesh::VMBuildUvMapping

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 302 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMBuildUvMapping(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368807)

<a id="sym-366758"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetVertexPosition_Deprecated

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 306 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetVertexPosition_Deprecated(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368808)

Комментарий исходника

```
Deprecated VM Functions
```

<a id="sym-366759"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriPosition_Deprecated

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 308 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriPosition_Deprecated(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368809)

<a id="sym-366760"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriPositionAndVelocity_Deprecated

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 310 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriPositionAndVelocity_Deprecated(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368810)

<a id="sym-366761"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriangleTangentBasis_Deprecated

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 312 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriangleTangentBasis_Deprecated(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368811)

<a id="sym-366762"></a>

## UNiagaraDataInterfaceStaticMesh::VMGetTriangleNormal_Deprecated

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 314 · prototype

```
void UNiagaraDataInterfaceStaticMesh::VMGetTriangleNormal_Deprecated(FVectorVMExternalFunctionContext & Context)
```

[Разбор связанной реализации](symbols-0369.md#sym-368812)

<a id="sym-366763"></a>

## FNDI_StaticMesh_GeneratedData::GetCachedUvMapping

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 323 · prototype

```
FStaticMeshUvMappingHandle FNDI_StaticMesh_GeneratedData::GetCachedUvMapping(TWeakObjectPtr<UStaticMesh> & InMeshObject,int32 InLodIndex,int32 InUvSetIndex,FMeshUvMappingUsage Usage,bool bNeedsDataImmediately)
```

[Разбор связанной реализации](symbols-0369.md#sym-368814)

<a id="sym-366764"></a>

## FNDI_StaticMesh_GeneratedData::Tick

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 325 · prototype

```
void FNDI_StaticMesh_GeneratedData::Tick(ETickingGroup TickGroup,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0369.md#sym-368813)

<a id="sym-366765"></a>

## FNDI_StaticMesh_GeneratedData::GetTypeHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMesh.h, строка 327 · function

```
TypeHash FNDI_StaticMesh_GeneratedData::GetTypeHash()
```

AST · строки 327–331

```
329 Объявляет — static const TypeHash Hash = FCrc::Strihash_DEPRECATED(TEXT("FNDI_StaticMesh_GeneratedData"));
330 Возвращает Hash
```

<a id="sym-366766"></a>

## FNDIStaticMeshIndirectCompiledData::Init

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 31 · prototype

```
void FNDIStaticMeshIndirectCompiledData::Init(const UNiagaraSystem * System,UNiagaraDataInterface * OwnerDI)
```

[Разбор связанной реализации](symbols-0369.md#sym-368819)

<a id="sym-366767"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::PostInitProperties

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 46 · prototype

```
void UNiagaraDataInterfaceStaticMeshIndirect::PostInitProperties()
```

[Разбор связанной реализации](symbols-0369.md#sym-368822)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-366768"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::GetCommonHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 51 · prototype

```
void UNiagaraDataInterfaceStaticMeshIndirect::GetCommonHLSL(FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368829)

<a id="sym-366769"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::PostCompile

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 52 · prototype

```
void UNiagaraDataInterfaceStaticMeshIndirect::PostCompile(const UNiagaraSystem & OwningSystem)
```

[Разбор связанной реализации](symbols-0369.md#sym-368828)

<a id="sym-366770"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::CanExecuteOnTarget

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 54 · function

```
bool UNiagaraDataInterfaceStaticMeshIndirect::CanExecuteOnTarget(ENiagaraSimTarget Target) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-366771"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::RequiresEarlyViewData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 55 · prototype

```
bool UNiagaraDataInterfaceStaticMeshIndirect::RequiresEarlyViewData() const
```

[Разбор связанной реализации](symbols-0369.md#sym-368827)

<a id="sym-366772"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::AppendCompileHash

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 58 · prototype

```
bool UNiagaraDataInterfaceStaticMeshIndirect::AppendCompileHash(FNiagaraCompileHashVisitor * InVisitor) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368830)

<a id="sym-366773"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::ModifyCompilationEnvironment

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 59 · prototype

```
void UNiagaraDataInterfaceStaticMeshIndirect::ModifyCompilationEnvironment(EShaderPlatform ShaderPlatform,struct FShaderCompilerEnvironment & OutEnvironment) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368831)

<a id="sym-366774"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::GetParameterDefinitionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 60 · prototype

```
void UNiagaraDataInterfaceStaticMeshIndirect::GetParameterDefinitionHLSL(const FNiagaraDataInterfaceGPUParamInfo & ParamInfo,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368832)

<a id="sym-366775"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::GetFunctionHLSL

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 61 · prototype

```
bool UNiagaraDataInterfaceStaticMeshIndirect::GetFunctionHLSL(const FNiagaraDataInterfaceHlslGenerationContext & HlslGenContext,FString & OutHLSL)
```

[Разбор связанной реализации](symbols-0369.md#sym-368833)

<a id="sym-366776"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::BuildShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 63 · prototype

```
void UNiagaraDataInterfaceStaticMeshIndirect::BuildShaderParameters(FNiagaraShaderParametersBuilder & ShaderParametersBuilder) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368834)

<a id="sym-366777"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::SetShaderParameters

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 64 · prototype

```
void UNiagaraDataInterfaceStaticMeshIndirect::SetShaderParameters(const FNiagaraDataInterfaceSetShaderParametersContext & Context) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368835)

<a id="sym-366778"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::Equals

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 66 · prototype

```
bool UNiagaraDataInterfaceStaticMeshIndirect::Equals(const UNiagaraDataInterface * Other) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368823)

<a id="sym-366779"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::GetFunctionsInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 69 · prototype

```
void UNiagaraDataInterfaceStaticMeshIndirect::GetFunctionsInternal(TArray<FNiagaraFunctionSignature> & OutFunctions) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368825)

<a id="sym-366780"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::GetDistanceFieldFunctions

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 70 · prototype

```
void UNiagaraDataInterfaceStaticMeshIndirect::GetDistanceFieldFunctions(TArray<FNiagaraFunctionSignature> & OutFunctions,const FNiagaraFunctionSignature & BaseSignature) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368826)

<a id="sym-366781"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::CopyToInternal

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 72 · prototype

```
bool UNiagaraDataInterfaceStaticMeshIndirect::CopyToInternal(UNiagaraDataInterface * Destination) const
```

[Разбор связанной реализации](symbols-0369.md#sym-368824)

<a id="sym-366782"></a>

## UNiagaraDataInterfaceStaticMeshIndirect::GetCompiledData

Plugins/FX/Niagara/Source/Niagara/Internal/DataInterface/NiagaraDataInterfaceStaticMeshIndirect.h, строка 76 · function

```
const FNDIStaticMeshIndirectCompiledData & UNiagaraDataInterfaceStaticMeshIndirect::GetCompiledData() const
```

Границы Ctags · строки 76–76

```
76 Возвращает CompiledData
```

<a id="sym-366783"></a>

## NiagaraAnalytics::RecordEvent

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraAnalytics.cpp, строка 9 · function

```
void NiagaraAnalytics::RecordEvent(FString && EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 9–15

```
11 Если (FEngineAnalytics::IsAvailable())
13   Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.Usage.Niagara.") + MoveTemp(EventName), Attributes)
```

<a id="sym-366784"></a>

## NiagaraAnalytics::RecordEvent

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraAnalytics.cpp, строка 17 · function

```
void NiagaraAnalytics::RecordEvent(FString && EventName,const FString & AttributeName,const FString & AttributeValue)
```

AST · строки 17–22

```
19 Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
20 Вызывает Attributes.Add(FAnalyticsEventAttribute(AttributeName, AttributeValue))
21 Вызывает RecordEvent(MoveTemp(EventName), Attributes)
```

<a id="sym-366785"></a>

## NiagaraAnalytics::IsPluginAsset

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraAnalytics.cpp, строка 24 · function

```
bool NiagaraAnalytics::IsPluginAsset(const UObject * Obj)
```

AST · строки 24–32

```
26 Если (IsValid(Obj) && Obj->IsAsset() && Obj->GetPackage())
28   Объявляет — FString Name = Obj->GetPackage()->GetName();
29   Возвращает Name.StartsWith(TEXT("/Niagara/"), ESearchCase::CaseSensitive) || Name.StartsWith(TEXT("/NiagaraFluids/"), ESearchCase::CaseSensitive)
31 Возвращает false
```

<a id="sym-366786"></a>

## NiagaraAnalytics::IsPluginClass

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraAnalytics.cpp, строка 34 · function

```
bool NiagaraAnalytics::IsPluginClass(const UClass * Class)
```

AST · строки 34–42

```
36 Если (Class)
38   Объявляет — FString Name = Class->GetPackage()->GetName();
39   Возвращает Name == TEXT("/Script/Niagara") || Name == TEXT("/Script/NiagaraFluids")
41 Возвращает false
```

<a id="sym-366787"></a>

## NiagaraAnalytics::RecordEvent

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraAnalytics.h, строка 10 · prototype

```
void NiagaraAnalytics::RecordEvent(FString && EventName,const TArray<FAnalyticsEventAttribute> & Attributes=TArray<FAnalyticsEventAttribute> ())
```

[Разбор связанной реализации](symbols-0367.md#sym-366783)

<a id="sym-366788"></a>

## NiagaraAnalytics::RecordEvent

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraAnalytics.h, строка 12 · prototype

```
void NiagaraAnalytics::RecordEvent(FString && EventName,const FString & AttributeName,const FString & AttributeValue)
```

[Разбор связанной реализации](symbols-0367.md#sym-366784)

<a id="sym-366789"></a>

## NiagaraAnalytics::IsPluginAsset

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraAnalytics.h, строка 15 · prototype

```
bool NiagaraAnalytics::IsPluginAsset(const UObject * Obj)
```

[Разбор связанной реализации](symbols-0367.md#sym-366785)

Комментарий исходника

```
Checks if the provided object is part of a Niagara plugin and can safely be reported on (e.g. the asset name)
```

<a id="sym-366790"></a>

## NiagaraAnalytics::IsPluginClass

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraAnalytics.h, строка 18 · prototype

```
bool NiagaraAnalytics::IsPluginClass(const UClass * Class)
```

[Разбор связанной реализации](symbols-0367.md#sym-366786)

Комментарий исходника

```
Checks if the provided class is part of a Niagara plugin and can safely be reported on (e.g. the asset name)
```

<a id="sym-366791"></a>

## FNiagaraBoundsCalculatorHelper::FNiagaraBoundsCalculatorHelper

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraBoundsCalculatorHelper.h, строка 15 · prototype

```
FNiagaraBoundsCalculatorHelper::FNiagaraBoundsCalculatorHelper()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366792"></a>

## FNiagaraBoundsCalculatorHelper::FNiagaraBoundsCalculatorHelper

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraBoundsCalculatorHelper.h, строка 16 · function

```
FNiagaraBoundsCalculatorHelper::FNiagaraBoundsCalculatorHelper(const FVector & InMeshExtents,const FVector & InMaxLocalMeshOffset,const FVector & InMaxWorldMeshOffset,bool bInLocalSpace)
```

AST · строки 16–21

```
17 Инициализирует — : MeshExtents(InMeshExtents) , MaxLocalMeshOffset(InMaxLocalMeshOffset) , MaxWorldMeshOffset(InMaxWorldMeshOffset) , bLocalSpace(bInLocalSpace)
21 Пустое тело функции.
```

<a id="sym-366793"></a>

## FNiagaraBoundsCalculatorHelper::InitAccessors

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraBoundsCalculatorHelper.h, строка 23 · function

```
void FNiagaraBoundsCalculatorHelper::InitAccessors(const FNiagaraDataSetCompiledData * CompiledData)
```

AST · строки 23–43

```
25 Объявляет — static const FName PositionName(TEXT("Position"));
26 Объявляет — static const FName SpriteSizeName(TEXT("SpriteSize"));
27 Объявляет — static const FName ScaleName(TEXT("Scale"));
28 Объявляет — static const FName RibbonWidthName(TEXT("RibbonWidth"));
30 Вызывает PositionAccessor.Init(CompiledData, PositionName)
31 Если (bUsedWithSprites)
33   Вызывает SpriteSizeAccessor.Init(CompiledData, SpriteSizeName)
35 Если (bUsedWithMeshes)
37   Вызывает ScaleAccessor.Init(CompiledData, ScaleName)
39 Если (bUsedWithRibbons)
41   Вызывает RibbonWidthAccessor.Init(CompiledData, RibbonWidthName)
```

<a id="sym-366794"></a>

## FNiagaraBoundsCalculatorHelper::CalculateBounds

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraBoundsCalculatorHelper.h, строка 45 · function

```
FBox FNiagaraBoundsCalculatorHelper::CalculateBounds(const FTransform & SystemTransform,const FNiagaraDataSet & DataSet,const int32 NumInstances) const
```

AST · строки 45–112

```
47 Если (!NumInstances || !PositionAccessor.IsValid())
49   Возвращает FBox(ForceInit)
52 Объявляет — constexpr float kDefaultSize = 50.0f;
54 Объявляет — FNiagaraPosition BoundsMin(ForceInitToZero);
55 Объявляет — FNiagaraPosition BoundsMax(ForceInitToZero);
56 Вызывает PositionAccessor.GetReader(DataSet).GetMinMax(BoundsMin, BoundsMax)
57 Объявляет — FBox Bounds(BoundsMin, BoundsMax);
59 Объявляет — float MaxSize = KINDA_SMALL_NUMBER;
60 Если (bUsedWithMeshes)
62   Объявляет — FVector3f MaxScale(1.0f, 1.0f, 1.0f);
63   Если (ScaleAccessor.IsValid())
65     Записывает в MaxScale значение ScaleAccessor.GetReader(DataSet).GetMax()
70   Объявляет — const FVector ScaledExtents = MeshExtents * FVector(MaxScale);
71   Записывает в MaxSize значение FMath::Max(MaxSize, float(ScaledExtents.Size()))
73   Объявляет — FVector MaxTransformedOffset;
74   Если (bLocalSpace)
76     Записывает в MaxTransformedOffset значение MaxLocalMeshOffset.ComponentMax(SystemTransform.InverseTransformVector(MaxWorldMeshOffset))
78   Иначе
80     Записывает в MaxTransformedOffset значение MaxWorldMeshOffset.ComponentMax(SystemTransform.TransformVector(MaxLocalMeshOffset))
84   Записывает в Bounds.Max значение Bounds.Max.ComponentMax(Bounds.Max + MaxTransformedOffset)
85   Записывает в Bounds.Min значение Bounds.Min.ComponentMin(Bounds.Min - MaxTransformedOffset)
88 Если (bUsedWithSprites)
90   Объявляет — float MaxSpriteSize = kDefaultSize;
92   Если (SpriteSizeAccessor.IsValid())
94     Объявляет — const FVector2f MaxSpriteSize2D = SpriteSizeAccessor.GetReader(DataSet).GetMax();
95     Записывает в MaxSpriteSize значение FMath::Max(MaxSpriteSize2D.X, MaxSpriteSize2D.Y)
97   Записывает в MaxSize значение FMath::Max(MaxSize, FMath::IsNearlyZero(MaxSpriteSize) ? 1.0f : MaxSpriteSize)
100 Если (bUsedWithRibbons)
102   Объявляет — float MaxRibbonWidth = kDefaultSize;
103   Если (RibbonWidthAccessor.IsValid())
105     Записывает в MaxRibbonWidth значение RibbonWidthAccessor.GetReader(DataSet).GetMax()
108   Записывает в MaxSize значение FMath::Max(MaxSize, FMath::IsNearlyZero(MaxRibbonWidth) ? 1.0f : MaxRibbonWidth)
111 Возвращает Bounds.ExpandBy(MaxSize)
```

<a id="sym-366795"></a>

## FNiagaraEmitterInstanceImpl::FNiagaraEmitterInstanceImpl

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 47 · prototype

```
FNiagaraEmitterInstanceImpl::FNiagaraEmitterInstanceImpl(FNiagaraSystemInstance * InParentSystemInstance)
```

[Разбор связанной реализации](symbols-0373.md#sym-372970)

<a id="sym-366796"></a>

## FNiagaraEmitterInstanceImpl::~FNiagaraEmitterInstanceImpl

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 48 · prototype

```
FNiagaraEmitterInstanceImpl::~FNiagaraEmitterInstanceImpl()
```

[Разбор связанной реализации](symbols-0373.md#sym-372971)

<a id="sym-366797"></a>

## FNiagaraEmitterInstanceImpl::Init

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 51 · prototype

```
void FNiagaraEmitterInstanceImpl::Init(int32 InEmitterIndex)
```

[Разбор связанной реализации](symbols-0373.md#sym-372977)

Комментарий исходника

```
FNiagaraEmitterInstance Impl
```

<a id="sym-366798"></a>

## FNiagaraEmitterInstanceImpl::ResetSimulation

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 52 · prototype

```
void FNiagaraEmitterInstanceImpl::ResetSimulation(bool bKillExisting=true)
```

[Разбор связанной реализации](symbols-0373.md#sym-372979)

<a id="sym-366799"></a>

## FNiagaraEmitterInstanceImpl::SetEmitterEnable

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 53 · prototype

```
void FNiagaraEmitterInstanceImpl::SetEmitterEnable(bool bNewEnableState)
```

[Разбор связанной реализации](symbols-0373.md#sym-372995)

<a id="sym-366800"></a>

## FNiagaraEmitterInstanceImpl::HandleCompletion

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 54 · prototype

```
bool FNiagaraEmitterInstanceImpl::HandleCompletion(bool bForce=false)
```

[Разбор связанной реализации](symbols-0373.md#sym-372996)

<a id="sym-366801"></a>

## FNiagaraEmitterInstanceImpl::OnPooledReuse

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 55 · prototype

```
void FNiagaraEmitterInstanceImpl::OnPooledReuse()
```

[Разбор связанной реализации](symbols-0373.md#sym-372980)

<a id="sym-366802"></a>

## FNiagaraEmitterInstanceImpl::AsStateful

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 56 · function

```
FNiagaraEmitterInstanceImpl * FNiagaraEmitterInstanceImpl::AsStateful()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 56–56

```
56 Возвращает this
```

<a id="sym-366803"></a>

## FNiagaraEmitterInstanceImpl::GetRenderers

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 57 · prototype

```
TConstArrayView<UNiagaraRendererProperties * > FNiagaraEmitterInstanceImpl::GetRenderers() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372987)

<a id="sym-366804"></a>

## FNiagaraEmitterInstanceImpl::BindParameters

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 58 · prototype

```
void FNiagaraEmitterInstanceImpl::BindParameters(bool bExternalOnly)
```

[Разбор связанной реализации](symbols-0373.md#sym-372989)

<a id="sym-366805"></a>

## FNiagaraEmitterInstanceImpl::UnbindParameters

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 59 · prototype

```
void FNiagaraEmitterInstanceImpl::UnbindParameters(bool bExternalOnly)
```

[Разбор связанной реализации](symbols-0373.md#sym-372988)

<a id="sym-366806"></a>

## FNiagaraEmitterInstanceImpl::RebindParameterCollection

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 60 · prototype

```
void FNiagaraEmitterInstanceImpl::RebindParameterCollection(UNiagaraParameterCollectionInstance * OldCollection,UNiagaraParameterCollectionInstance * NewCollection)
```

[Разбор связанной реализации](symbols-0373.md#sym-372990)

<a id="sym-366807"></a>

## FNiagaraEmitterInstanceImpl::ShouldTick

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 61 · prototype

```
bool FNiagaraEmitterInstanceImpl::ShouldTick() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372999)

<a id="sym-366808"></a>

## FNiagaraEmitterInstanceImpl::PreTick

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 62 · prototype

```
void FNiagaraEmitterInstanceImpl::PreTick()
```

[Разбор связанной реализации](symbols-0373.md#sym-373000)

<a id="sym-366809"></a>

## FNiagaraEmitterInstanceImpl::Tick

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 63 · prototype

```
void FNiagaraEmitterInstanceImpl::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0374.md#sym-373004)

<a id="sym-366810"></a>

## FNiagaraEmitterInstanceImpl::PostTick

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 66 · prototype

```
void FNiagaraEmitterInstanceImpl::PostTick()
```

[Разбор связанной реализации](symbols-0373.md#sym-372994)

<a id="sym-366811"></a>

## FNiagaraEmitterInstanceImpl::InitDITickLists

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 68 · prototype

```
void FNiagaraEmitterInstanceImpl::InitDITickLists()
```

[Разбор связанной реализации](symbols-0373.md#sym-372978)

<a id="sym-366812"></a>

## FNiagaraEmitterInstanceImpl::DirtyDataInterfaces

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 70 · prototype

```
void FNiagaraEmitterInstanceImpl::DirtyDataInterfaces()
```

[Разбор связанной реализации](symbols-0373.md#sym-372986)

<a id="sym-366813"></a>

## FNiagaraEmitterInstanceImpl::IsAllowedToExecute

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 72 · prototype

```
bool FNiagaraEmitterInstanceImpl::IsAllowedToExecute() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372976)

<a id="sym-366814"></a>

## FNiagaraEmitterInstanceImpl::TickRapidIterationParameters

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 75 · prototype

```
void FNiagaraEmitterInstanceImpl::TickRapidIterationParameters()
```

[Разбор связанной реализации](symbols-0373.md#sym-372998)

<a id="sym-366815"></a>

## FNiagaraEmitterInstanceImpl::RequiresPersistentIDs

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 78 · prototype

```
bool FNiagaraEmitterInstanceImpl::RequiresPersistentIDs() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372997)

<a id="sym-366816"></a>

## FNiagaraEmitterInstanceImpl::CalculateEventSpawnCount

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 80 · prototype

```
uint32 FNiagaraEmitterInstanceImpl::CalculateEventSpawnCount(const FNiagaraEventScriptProperties & EventHandlerProps,TArray<int32,TInlineAllocator<16>> & EventSpawnCounts,FNiagaraDataSet * EventSet)
```

[Разбор связанной реализации](symbols-0374.md#sym-373008)

<a id="sym-366817"></a>

## FNiagaraEmitterInstanceImpl::CalculateFixedBounds

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 84 · prototype

```
void FNiagaraEmitterInstanceImpl::CalculateFixedBounds(const FTransform & ToWorldSpace)
```

[Разбор связанной реализации](symbols-0373.md#sym-372993)

Комментарий исходника

```
Potentially reads back data from the GPU which will introduce a stall and should only be used for debug purposes.
```

<a id="sym-366818"></a>

## FNiagaraEmitterInstanceImpl::GetScalabilitySettings

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 87 · function

```
const FNiagaraEmitterScalabilitySettings & FNiagaraEmitterInstanceImpl::GetScalabilitySettings() const
```

Границы Ctags · строки 87–87

```
87 Вызывает check(VersionedEmitter.GetEmitterData() != nullptr)
87 Возвращает VersionedEmitter.GetEmitterData()->GetScalabilitySettings()
```

<a id="sym-366819"></a>

## FNiagaraEmitterInstanceImpl::SetExecutionState

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 90 · prototype

```
void FNiagaraEmitterInstanceImpl::SetExecutionState(ENiagaraExecutionState InState)
```

[Разбор связанной реализации](symbols-0374.md#sym-373009)

Комментарий исходника

```
ENiagaraExecutionState GetExecutionState() { return ExecutionState; }
```

<a id="sym-366820"></a>

## FNiagaraEmitterInstanceImpl::GetSpawnExecutionContext

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 92 · function

```
FNiagaraScriptExecutionContext & FNiagaraEmitterInstanceImpl::GetSpawnExecutionContext()
```

Границы Ctags · строки 92–92

```
92 Возвращает SpawnExecContext
```

<a id="sym-366821"></a>

## FNiagaraEmitterInstanceImpl::GetUpdateExecutionContext

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 93 · function

```
FNiagaraScriptExecutionContext & FNiagaraEmitterInstanceImpl::GetUpdateExecutionContext()
```

Границы Ctags · строки 93–93

```
93 Возвращает UpdateExecContext
```

<a id="sym-366822"></a>

## FNiagaraEmitterInstanceImpl::GetEventExecutionContexts

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 94 · prototype

```
TArrayView<FNiagaraScriptExecutionContext> FNiagaraEmitterInstanceImpl::GetEventExecutionContexts()
```

[Разбор связанной реализации](symbols-0373.md#sym-372973)

<a id="sym-366823"></a>

## FNiagaraEmitterInstanceImpl::GetCachedIDName

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 96 · function

```
FName FNiagaraEmitterInstanceImpl::GetCachedIDName() const
```

AST · строки 96–96

```
96 Возвращает CachedIDName
```

<a id="sym-366824"></a>

## FNiagaraEmitterInstanceImpl::GetSpawnInfo

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 98 · function

```
TArray<FNiagaraSpawnInfo> & FNiagaraEmitterInstanceImpl::GetSpawnInfo()
```

Границы Ctags · строки 98–98

```
98 Возвращает SpawnInfos
```

<a id="sym-366825"></a>

## FNiagaraEmitterInstanceImpl::IsReadyToRun

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 100 · prototype

```
bool FNiagaraEmitterInstanceImpl::IsReadyToRun() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372974)

<a id="sym-366826"></a>

## FNiagaraEmitterInstanceImpl::Dump

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 102 · prototype

```
void FNiagaraEmitterInstanceImpl::Dump() const
```

[Разбор связанной реализации](symbols-0373.md#sym-372975)

<a id="sym-366827"></a>

## FNiagaraEmitterInstanceImpl::WaitForDebugInfo

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 104 · prototype

```
bool FNiagaraEmitterInstanceImpl::WaitForDebugInfo()
```

[Разбор связанной реализации](symbols-0374.md#sym-373001)

<a id="sym-366828"></a>

## FNiagaraEmitterInstanceImpl::HasTicked

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 106 · function

```
bool FNiagaraEmitterInstanceImpl::HasTicked() const
```

Результат определяет оператор > для левого операнда TickCount и правого операнда 0.

AST · строки 106–106

```
106 Возвращает TickCount > 0
```

<a id="sym-366829"></a>

## FNiagaraEmitterInstanceImpl::GetRandomSeed

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 108 · function

```
int32 FNiagaraEmitterInstanceImpl::GetRandomSeed() const
```

AST · строки 108–108

```
108 Возвращает RandomSeed
```

<a id="sym-366830"></a>

## FNiagaraEmitterInstanceImpl::GetInstanceSeed

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 109 · function

```
int32 FNiagaraEmitterInstanceImpl::GetInstanceSeed() const
```

AST · строки 109–109

```
109 Возвращает InstanceSeed
```

<a id="sym-366831"></a>

## FNiagaraEmitterInstanceImpl::SetParticleComponentActive

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 111 · prototype

```
void FNiagaraEmitterInstanceImpl::SetParticleComponentActive(FObjectKey ComponentKey,int32 ParticleID) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372981)

<a id="sym-366832"></a>

## FNiagaraEmitterInstanceImpl::IsParticleComponentActive

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 113 · prototype

```
bool FNiagaraEmitterInstanceImpl::IsParticleComponentActive(FObjectKey ComponentKey,int32 ParticleID) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372982)

<a id="sym-366833"></a>

## FNiagaraEmitterInstanceImpl::UpdatePSOStatus

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 115 · prototype

```
void FNiagaraEmitterInstanceImpl::UpdatePSOStatus()
```

[Разбор связанной реализации](symbols-0373.md#sym-372984)

<a id="sym-366834"></a>

## FNiagaraEmitterInstanceImpl::CheckForErrors

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 118 · prototype

```
void FNiagaraEmitterInstanceImpl::CheckForErrors()
```

[Разбор связанной реализации](symbols-0373.md#sym-372983)

<a id="sym-366835"></a>

## FNiagaraEmitterInstanceImpl::BuildConstantBufferTable

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 120 · prototype

```
void FNiagaraEmitterInstanceImpl::BuildConstantBufferTable(const FNiagaraScriptExecutionContext & ExecContext,FScriptExecutionConstantBufferTable & ConstantBufferTable) const
```

[Разбор связанной реализации](symbols-0374.md#sym-373010)

<a id="sym-366836"></a>

## FNiagaraEmitterInstanceImpl::InternalCalculateDynamicBounds

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraEmitterInstanceImpl.h, строка 125 · prototype

```
FBox FNiagaraEmitterInstanceImpl::InternalCalculateDynamicBounds(int32 ParticleCount) const
```

[Разбор связанной реализации](symbols-0373.md#sym-372992)

Комментарий исходника

```
Generate emitter bounds
```

<a id="sym-366837"></a>

## FNiagaraRenderThreadDeletor::operator ()

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRenderThreadDeletor.h, строка 13 · function

```
void FNiagaraRenderThreadDeletor::operator ()(TType * ObjectToDelete) const
```

AST · строки 13–29

```
15 Если (IsInRenderingThread())
17   Операция — delete ObjectToDelete
19 Иначе
21   Вызывает ENQUEUE_RENDER_COMMAND(NiagaraRenderThreadDeletor) ( [ObjectToDelete](FRHICommandListImmediate&) { delete ObjectToDelete; } )
```

<a id="sym-366838"></a>

## FNiagaraRenderThreadDeletor::operator ()::__anona67405030102

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRenderThreadDeletor.h, строка 24 · function

```
FNiagaraRenderThreadDeletor::operator ()::__anona67405030102(FRHICommandListImmediate&)
```

Лямбда AST · строки 24–26

```
23 Захват лямбды — [ObjectToDelete]
25 Операция — delete ObjectToDelete
```

<a id="sym-366839"></a>

## FNiagaraRendererReadbackResult::FNiagaraRendererReadbackResult

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 143 · function

```
FNiagaraRendererReadbackResult::FNiagaraRendererReadbackResult()
```

AST · строки 143–149

```
145 Цикл — for (int i = 0; i < UE_ARRAY_COUNT(VertexTexCoordBindings); ++i)
147   Записывает в VertexTexCoordBindings[i] значение int(ENiagaraRendererReadbackAttribute::TexCoord0U) + i
```

<a id="sym-366840"></a>

## FNiagaraRendererReadbackResult::HasPosition

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 151 · function

```
bool FNiagaraRendererReadbackResult::HasPosition() const
```

Результат определяет оператор != для левого операнда VertexPositionOffset и правого операнда INDEX_NONE.

AST · строки 151–151

```
151 Возвращает VertexPositionOffset != INDEX_NONE
```

<a id="sym-366841"></a>

## FNiagaraRendererReadbackResult::HasColor

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 152 · function

```
bool FNiagaraRendererReadbackResult::HasColor() const
```

Результат определяет оператор != для левого операнда VertexColorOffset и правого операнда INDEX_NONE.

AST · строки 152–152

```
152 Возвращает VertexColorOffset != INDEX_NONE
```

<a id="sym-366842"></a>

## FNiagaraRendererReadbackResult::HasTangentBasis

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 153 · function

```
bool FNiagaraRendererReadbackResult::HasTangentBasis() const
```

Результат определяет оператор != для левого операнда VertexTangentBasisOffset и правого операнда INDEX_NONE.

AST · строки 153–153

```
153 Возвращает VertexTangentBasisOffset != INDEX_NONE
```

<a id="sym-366843"></a>

## FNiagaraRendererReadbackResult::HasTexCoords

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 154 · function

```
bool FNiagaraRendererReadbackResult::HasTexCoords() const
```

Результат определяет оператор != для левого операнда VertexTexCoordOffset и правого операнда INDEX_NONE.

AST · строки 154–154

```
154 Возвращает VertexTexCoordOffset != INDEX_NONE
```

<a id="sym-366844"></a>

## FNiagaraRendererReadbackResult::GetPosition

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 156 · prototype

```
FVector3f FNiagaraRendererReadbackResult::GetPosition(uint32 Vertex) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374239)

<a id="sym-366845"></a>

## FNiagaraRendererReadbackResult::GetColor

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 157 · prototype

```
FLinearColor FNiagaraRendererReadbackResult::GetColor(uint32 Vertex) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374240)

<a id="sym-366846"></a>

## FNiagaraRendererReadbackResult::GetTangentX

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 158 · prototype

```
FVector3f FNiagaraRendererReadbackResult::GetTangentX(uint32 Vertex) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374241)

<a id="sym-366847"></a>

## FNiagaraRendererReadbackResult::GetTangentY

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 159 · prototype

```
FVector3f FNiagaraRendererReadbackResult::GetTangentY(uint32 Vertex) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374242)

<a id="sym-366848"></a>

## FNiagaraRendererReadbackResult::GetTangentZ

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 160 · prototype

```
FVector3f FNiagaraRendererReadbackResult::GetTangentZ(uint32 Vertex) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374243)

<a id="sym-366849"></a>

## FNiagaraRendererReadbackResult::GetTexCoord

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 161 · prototype

```
FVector2f FNiagaraRendererReadbackResult::GetTexCoord(uint32 Vertex,uint32 TexCoordIndex) const
```

[Разбор связанной реализации](symbols-0375.md#sym-374244)

<a id="sym-366850"></a>

## NiagaraRendererReadback::EnqueueReadback

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 186 · prototype

```
void NiagaraRendererReadback::EnqueueReadback(TConstArrayView<UNiagaraComponent * > Components,FNiagaraRendererReadbackComplete Callback,const FNiagaraRendererReadbackParameters & Parameters=FNiagaraRendererReadbackParameters ())
```

[Разбор связанной реализации](symbols-0375.md#sym-374245)

Комментарий исходника

```
Capture the next frame's renderer data for the provided components
These functions are expected to be called on the Game Thread
The Callback will also be invoked on the GameThread once complete
```

<a id="sym-366851"></a>

## NiagaraRendererReadback::EnqueueReadback

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 187 · prototype

```
void NiagaraRendererReadback::EnqueueReadback(UNiagaraComponent * Component,FNiagaraRendererReadbackComplete Callback,const FNiagaraRendererReadbackParameters & Parameters=FNiagaraRendererReadbackParameters ())
```

Реализация для этой записи пока не установлена.

<a id="sym-366852"></a>

## NiagaraRendererReadback::EnqueueReadback

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 189 · prototype

```
void NiagaraRendererReadback::EnqueueReadback(UWorld * World,FNiagaraRendererReadbackComplete Callback,const FNiagaraRendererReadbackParameters & Parameters=FNiagaraRendererReadbackParameters ())
```

[Разбор связанной реализации](symbols-0375.md#sym-374247)

Комментарий исходника

```
Capture the next frame's renderer data for the provided world
```

<a id="sym-366853"></a>

## NiagaraRendererReadback::BeginCapture

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 191 · function

```
void NiagaraRendererReadback::BeginCapture()
```

AST · строки 191–191

```
191 Операция — ++GIsCapturing
```

<a id="sym-366854"></a>

## NiagaraRendererReadback::IsCapturing

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 192 · function

```
bool NiagaraRendererReadback::IsCapturing()
```

Результат определяет оператор != для левого операнда GIsCapturing и правого операнда 0.

AST · строки 192–192

```
192 Возвращает GIsCapturing != 0
```

<a id="sym-366855"></a>

## NiagaraRendererReadback::CaptureMeshBatch

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 193 · prototype

```
void NiagaraRendererReadback::CaptureMeshBatch(const FSceneView * View,const FNiagaraSceneProxy * SceneProxy,const FMeshBatch & MeshBatch,uint32 NumInstances,uint32 NumVerticesPerInstance)
```

[Разбор связанной реализации](symbols-0375.md#sym-374248)

<a id="sym-366856"></a>

## NiagaraRendererReadback::EndCapture

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraRendererReadback.h, строка 194 · function

```
void NiagaraRendererReadback::EndCapture()
```

AST · строки 194–194

```
194 Операция — --GIsCapturing
```

<a id="sym-366857"></a>

## UNiagaraSimCacheDebugData::CaptureFrame

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraSimCacheDebugData.h, строка 29 · prototype

```
void UNiagaraSimCacheDebugData::CaptureFrame(FNiagaraSimCacheHelper & Helper,int FrameNumber)
```

[Разбор связанной реализации](symbols-0375.md#sym-374808)

<a id="sym-366858"></a>

## FNiagaraSystemStateData::IScriptResolver::~IScriptResolver

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraSystemEmitterState.h, строка 91 · prototype

```
FNiagaraSystemStateData::IScriptResolver::~IScriptResolver()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366859"></a>

## FNiagaraSystemStateData::IScriptResolver::ResolveData

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraSystemEmitterState.h, строка 92 · prototype

```
void FNiagaraSystemStateData::IScriptResolver::ResolveData(FNiagaraSystemStateData &) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-366860"></a>

## FNiagaraEmitterStateData::PostSerialize

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraSystemEmitterState.h, строка 171 · prototype

```
void FNiagaraEmitterStateData::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0376.md#sym-375165)

<a id="sym-366861"></a>

## FNiagaraSystemMemReport::FNode::FNode

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraSystemMemReport.h, строка 21 · prototype

```
FNiagaraSystemMemReport::FNode::FNode(UObject * Object,uint32 InDepth)
```

[Разбор связанной реализации](symbols-0376.md#sym-375330)

<a id="sym-366862"></a>

## FNiagaraSystemMemReport::FNode::FNode

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraSystemMemReport.h, строка 22 · prototype

```
FNiagaraSystemMemReport::FNode::FNode(FName CustomName,uint32 InDepth,uint32 ByteSize)
```

[Разбор связанной реализации](symbols-0376.md#sym-375331)

<a id="sym-366863"></a>

## FNiagaraSystemMemReport::GenerateReport

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraSystemMemReport.h, строка 31 · prototype

```
void FNiagaraSystemMemReport::GenerateReport(EReportType ReportType,UNiagaraSystem * System)
```

[Разбор связанной реализации](symbols-0376.md#sym-375332)

<a id="sym-366864"></a>

## FNiagaraSystemMemReport::GetNodes

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraSystemMemReport.h, строка 33 · function

```
TConstArrayView<FNode> FNiagaraSystemMemReport::GetNodes() const
```

AST · строки 33–33

```
33 Возвращает Nodes
```

<a id="sym-366865"></a>

## FNiagaraSystemMemReport::GetDataInterfaceSizeBytes

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraSystemMemReport.h, строка 34 · function

```
uint64 FNiagaraSystemMemReport::GetDataInterfaceSizeBytes() const
```

AST · строки 34–34

```
34 Возвращает DataInterfaceSizeBytes
```

<a id="sym-366866"></a>

## FNiagaraSystemMemReport::GatherResourceMemory

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraSystemMemReport.h, строка 37 · prototype

```
uint64 FNiagaraSystemMemReport::GatherResourceMemory(EReportType ReportType,UNiagaraSystem * OwningSystem,UObject * Object,uint32 Depth)
```

[Разбор связанной реализации](symbols-0376.md#sym-375333)

<a id="sym-366867"></a>

## FNiagaraInsights::Update

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraTrace.h, строка 21 · prototype

```
void FNiagaraInsights::Update()
```

[Разбор связанной реализации](symbols-0376.md#sym-375450)

<a id="sym-366868"></a>

## FNiagaraInsights::IsChannelActive

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraTrace.h, строка 22 · prototype

```
bool FNiagaraInsights::IsChannelActive()
```

[Разбор связанной реализации](symbols-0376.md#sym-375451)

<a id="sym-366869"></a>

## FNiagaraInsights::NotifyComponentActivate

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraTrace.h, строка 24 · prototype

```
void FNiagaraInsights::NotifyComponentActivate(const UNiagaraComponent * Component,bool bReset,bool bIsScalabilityCull,bool bAwaitingActivationDueToNotReady)
```

[Разбор связанной реализации](symbols-0376.md#sym-375452)

<a id="sym-366870"></a>

## FNiagaraInsights::NotifyComponentDeactivate

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraTrace.h, строка 25 · prototype

```
void FNiagaraInsights::NotifyComponentDeactivate(const UNiagaraComponent * Component,bool bImmediate,bool bIsScalabilityCull)
```

[Разбор связанной реализации](symbols-0376.md#sym-375453)

<a id="sym-366871"></a>

## FNiagaraInsights::NotifyComponentComplete

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraTrace.h, строка 26 · prototype

```
void FNiagaraInsights::NotifyComponentComplete(const UNiagaraComponent * Component,bool bExternalCompletion)
```

[Разбор связанной реализации](symbols-0376.md#sym-375454)

<a id="sym-366872"></a>

## FNiagaraInsights::NotifyDataChannelPublish

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraTrace.h, строка 28 · prototype

```
void FNiagaraInsights::NotifyDataChannelPublish(const FNiagaraDataChannelPublishRequest & Request,bool bGpuRequest)
```

[Разбор связанной реализации](symbols-0376.md#sym-375455)

<a id="sym-366873"></a>

## FNiagaraInsights::NotifyDataChannelWrite

Plugins/FX/Niagara/Source/Niagara/Internal/NiagaraTrace.h, строка 29 · prototype

```
void FNiagaraInsights::NotifyDataChannelWrite(const UObject * DataChannel,const TCHAR * SourceName,int32 Count,bool bVisibleToGame,bool bVisibleToCPU,bool bVisibleToGPU)
```

[Разбор связанной реализации](symbols-0376.md#sym-375456)

<a id="sym-366874"></a>

## FNiagaraStatelessExpressionColor::GetOutputTypeDef

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 16 · function

```
FNiagaraTypeDefinition FNiagaraStatelessExpressionColor::GetOutputTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetColorDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FNiagaraTypeDefinition::GetColorDef()
```

<a id="sym-366875"></a>

## FNiagaraStatelessExpressionColor::Build

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 17 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionColor::Build(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375788)

<a id="sym-366876"></a>

## FNiagaraStatelessExpressionColor::Evaluate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 18 · function

```
void FNiagaraStatelessExpressionColor::Evaluate(const FEvaluateContext & Context,void * ValueAddress) const
```

AST · строки 18–18

```
18 Записывает в *static_cast<FLinearColor*>(ValueAddress) значение EvaluateInternal(Context)
```

<a id="sym-366877"></a>

## FNiagaraStatelessExpressionColor::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 20 · function

```
FInstancedStruct FNiagaraStatelessExpressionColor::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 20–20

```
20 Вызывает checkNoEntry()
20 Возвращает FInstancedStruct()
```

<a id="sym-366878"></a>

## FNiagaraStatelessExpressionColor::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 21 · function

```
FLinearColor FNiagaraStatelessExpressionColor::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 21–21

```
21 Вызывает checkNoEntry()
21 Возвращает FLinearColor::Black
```

<a id="sym-366879"></a>

## FNiagaraStatelessExpressionColorConstant::~FNiagaraStatelessExpressionColorConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 31 · prototype

```
FNiagaraStatelessExpressionColorConstant::~FNiagaraStatelessExpressionColorConstant()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366880"></a>

## FNiagaraStatelessExpressionColorConstant::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 32 · prototype

```
FLinearColor FNiagaraStatelessExpressionColorConstant::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375789)

<a id="sym-366881"></a>

## FNiagaraStatelessExpressionColorConstant::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 33 · prototype

```
bool FNiagaraStatelessExpressionColorConstant::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375790)

<a id="sym-366882"></a>

## FNiagaraStatelessExpressionColorBinding::~FNiagaraStatelessExpressionColorBinding

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 46 · prototype

```
FNiagaraStatelessExpressionColorBinding::~FNiagaraStatelessExpressionColorBinding()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366883"></a>

## FNiagaraStatelessExpressionColorBinding::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 47 · function

```
bool FNiagaraStatelessExpressionColorBinding::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-366884"></a>

## FNiagaraStatelessExpressionColorBinding::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 48 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionColorBinding::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375791)

<a id="sym-366885"></a>

## FNiagaraStatelessExpressionColorBinding::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 49 · prototype

```
FLinearColor FNiagaraStatelessExpressionColorBinding::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375792)

<a id="sym-366886"></a>

## FNiagaraStatelessExpressionColorAdd::FNiagaraStatelessExpressionColorAdd

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 64 · prototype

```
FNiagaraStatelessExpressionColorAdd::FNiagaraStatelessExpressionColorAdd()
```

[Разбор связанной реализации](symbols-0376.md#sym-375793)

<a id="sym-366887"></a>

## FNiagaraStatelessExpressionColorAdd::~FNiagaraStatelessExpressionColorAdd

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 65 · prototype

```
FNiagaraStatelessExpressionColorAdd::~FNiagaraStatelessExpressionColorAdd()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366888"></a>

## FNiagaraStatelessExpressionColorAdd::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 66 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionColorAdd::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375794)

<a id="sym-366889"></a>

## FNiagaraStatelessExpressionColorAdd::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 67 · prototype

```
FLinearColor FNiagaraStatelessExpressionColorAdd::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375795)

<a id="sym-366890"></a>

## FNiagaraStatelessExpressionColorAdd::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 68 · prototype

```
bool FNiagaraStatelessExpressionColorAdd::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375796)

<a id="sym-366891"></a>

## FNiagaraStatelessExpressionColorSubtract::FNiagaraStatelessExpressionColorSubtract

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 84 · prototype

```
FNiagaraStatelessExpressionColorSubtract::FNiagaraStatelessExpressionColorSubtract()
```

[Разбор связанной реализации](symbols-0376.md#sym-375797)

<a id="sym-366892"></a>

## FNiagaraStatelessExpressionColorSubtract::~FNiagaraStatelessExpressionColorSubtract

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 85 · prototype

```
FNiagaraStatelessExpressionColorSubtract::~FNiagaraStatelessExpressionColorSubtract()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366893"></a>

## FNiagaraStatelessExpressionColorSubtract::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 86 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionColorSubtract::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375798)

<a id="sym-366894"></a>

## FNiagaraStatelessExpressionColorSubtract::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 87 · prototype

```
FLinearColor FNiagaraStatelessExpressionColorSubtract::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375799)

<a id="sym-366895"></a>

## FNiagaraStatelessExpressionColorSubtract::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 88 · prototype

```
bool FNiagaraStatelessExpressionColorSubtract::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375800)

<a id="sym-366896"></a>

## FNiagaraStatelessExpressionColorMultiply::FNiagaraStatelessExpressionColorMultiply

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 104 · prototype

```
FNiagaraStatelessExpressionColorMultiply::FNiagaraStatelessExpressionColorMultiply()
```

[Разбор связанной реализации](symbols-0376.md#sym-375801)

<a id="sym-366897"></a>

## FNiagaraStatelessExpressionColorMultiply::~FNiagaraStatelessExpressionColorMultiply

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 105 · prototype

```
FNiagaraStatelessExpressionColorMultiply::~FNiagaraStatelessExpressionColorMultiply()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366898"></a>

## FNiagaraStatelessExpressionColorMultiply::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 106 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionColorMultiply::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375802)

<a id="sym-366899"></a>

## FNiagaraStatelessExpressionColorMultiply::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 107 · prototype

```
FLinearColor FNiagaraStatelessExpressionColorMultiply::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375803)

<a id="sym-366900"></a>

## FNiagaraStatelessExpressionColorMultiply::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 108 · prototype

```
bool FNiagaraStatelessExpressionColorMultiply::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375804)

<a id="sym-366901"></a>

## FNiagaraStatelessExpressionColorDivide::FNiagaraStatelessExpressionColorDivide

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 124 · prototype

```
FNiagaraStatelessExpressionColorDivide::FNiagaraStatelessExpressionColorDivide()
```

[Разбор связанной реализации](symbols-0376.md#sym-375805)

<a id="sym-366902"></a>

## FNiagaraStatelessExpressionColorDivide::~FNiagaraStatelessExpressionColorDivide

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 125 · prototype

```
FNiagaraStatelessExpressionColorDivide::~FNiagaraStatelessExpressionColorDivide()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366903"></a>

## FNiagaraStatelessExpressionColorDivide::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 126 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionColorDivide::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375806)

<a id="sym-366904"></a>

## FNiagaraStatelessExpressionColorDivide::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 127 · prototype

```
FLinearColor FNiagaraStatelessExpressionColorDivide::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375807)

<a id="sym-366905"></a>

## FNiagaraStatelessExpressionColorDivide::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionColor.h, строка 128 · prototype

```
bool FNiagaraStatelessExpressionColorDivide::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375808)

<a id="sym-366906"></a>

## FNiagaraStatelessExpressionFloat::GetOutputTypeDef

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 16 · function

```
FNiagaraTypeDefinition FNiagaraStatelessExpressionFloat::GetOutputTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetFloatDef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FNiagaraTypeDefinition::GetFloatDef()
```

<a id="sym-366907"></a>

## FNiagaraStatelessExpressionFloat::Build

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 17 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionFloat::Build(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375809)

<a id="sym-366908"></a>

## FNiagaraStatelessExpressionFloat::Evaluate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 18 · function

```
void FNiagaraStatelessExpressionFloat::Evaluate(const FEvaluateContext & Context,void * ValueAddress) const
```

AST · строки 18–18

```
18 Записывает в *static_cast<float*>(ValueAddress) значение EvaluateInternal(Context)
```

<a id="sym-366909"></a>

## FNiagaraStatelessExpressionFloat::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 20 · function

```
FInstancedStruct FNiagaraStatelessExpressionFloat::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 20–20

```
20 Вызывает checkNoEntry()
20 Возвращает FInstancedStruct()
```

<a id="sym-366910"></a>

## FNiagaraStatelessExpressionFloat::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 21 · function

```
float FNiagaraStatelessExpressionFloat::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 21–21

```
21 Вызывает checkNoEntry()
21 Возвращает 0.0f
```

<a id="sym-366911"></a>

## FNiagaraStatelessExpressionFloatConstant::~FNiagaraStatelessExpressionFloatConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 31 · prototype

```
FNiagaraStatelessExpressionFloatConstant::~FNiagaraStatelessExpressionFloatConstant()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366912"></a>

## FNiagaraStatelessExpressionFloatConstant::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 32 · prototype

```
float FNiagaraStatelessExpressionFloatConstant::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375810)

<a id="sym-366913"></a>

## FNiagaraStatelessExpressionFloatConstant::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 33 · prototype

```
bool FNiagaraStatelessExpressionFloatConstant::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375811)

<a id="sym-366914"></a>

## FNiagaraStatelessExpressionFloatBinding::~FNiagaraStatelessExpressionFloatBinding

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 46 · prototype

```
FNiagaraStatelessExpressionFloatBinding::~FNiagaraStatelessExpressionFloatBinding()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366915"></a>

## FNiagaraStatelessExpressionFloatBinding::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 47 · function

```
bool FNiagaraStatelessExpressionFloatBinding::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-366916"></a>

## FNiagaraStatelessExpressionFloatBinding::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 48 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionFloatBinding::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375812)

<a id="sym-366917"></a>

## FNiagaraStatelessExpressionFloatBinding::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 49 · prototype

```
float FNiagaraStatelessExpressionFloatBinding::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375813)

<a id="sym-366918"></a>

## FNiagaraStatelessExpressionFloatAdd::FNiagaraStatelessExpressionFloatAdd

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 64 · prototype

```
FNiagaraStatelessExpressionFloatAdd::FNiagaraStatelessExpressionFloatAdd()
```

[Разбор связанной реализации](symbols-0376.md#sym-375814)

<a id="sym-366919"></a>

## FNiagaraStatelessExpressionFloatAdd::~FNiagaraStatelessExpressionFloatAdd

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 65 · prototype

```
FNiagaraStatelessExpressionFloatAdd::~FNiagaraStatelessExpressionFloatAdd()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366920"></a>

## FNiagaraStatelessExpressionFloatAdd::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 66 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionFloatAdd::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375815)

<a id="sym-366921"></a>

## FNiagaraStatelessExpressionFloatAdd::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 67 · prototype

```
float FNiagaraStatelessExpressionFloatAdd::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375816)

<a id="sym-366922"></a>

## FNiagaraStatelessExpressionFloatAdd::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 68 · prototype

```
bool FNiagaraStatelessExpressionFloatAdd::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375817)

<a id="sym-366923"></a>

## FNiagaraStatelessExpressionFloatSubtract::FNiagaraStatelessExpressionFloatSubtract

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 84 · prototype

```
FNiagaraStatelessExpressionFloatSubtract::FNiagaraStatelessExpressionFloatSubtract()
```

[Разбор связанной реализации](symbols-0376.md#sym-375818)

<a id="sym-366924"></a>

## FNiagaraStatelessExpressionFloatSubtract::~FNiagaraStatelessExpressionFloatSubtract

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 85 · prototype

```
FNiagaraStatelessExpressionFloatSubtract::~FNiagaraStatelessExpressionFloatSubtract()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366925"></a>

## FNiagaraStatelessExpressionFloatSubtract::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 86 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionFloatSubtract::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375819)

<a id="sym-366926"></a>

## FNiagaraStatelessExpressionFloatSubtract::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 87 · prototype

```
float FNiagaraStatelessExpressionFloatSubtract::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375820)

<a id="sym-366927"></a>

## FNiagaraStatelessExpressionFloatSubtract::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 88 · prototype

```
bool FNiagaraStatelessExpressionFloatSubtract::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375821)

<a id="sym-366928"></a>

## FNiagaraStatelessExpressionFloatMultiply::FNiagaraStatelessExpressionFloatMultiply

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 104 · prototype

```
FNiagaraStatelessExpressionFloatMultiply::FNiagaraStatelessExpressionFloatMultiply()
```

[Разбор связанной реализации](symbols-0376.md#sym-375822)

<a id="sym-366929"></a>

## FNiagaraStatelessExpressionFloatMultiply::~FNiagaraStatelessExpressionFloatMultiply

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 105 · prototype

```
FNiagaraStatelessExpressionFloatMultiply::~FNiagaraStatelessExpressionFloatMultiply()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366930"></a>

## FNiagaraStatelessExpressionFloatMultiply::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 106 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionFloatMultiply::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375823)

<a id="sym-366931"></a>

## FNiagaraStatelessExpressionFloatMultiply::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 107 · prototype

```
float FNiagaraStatelessExpressionFloatMultiply::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375824)

<a id="sym-366932"></a>

## FNiagaraStatelessExpressionFloatMultiply::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 108 · prototype

```
bool FNiagaraStatelessExpressionFloatMultiply::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375825)

<a id="sym-366933"></a>

## FNiagaraStatelessExpressionFloatDivide::FNiagaraStatelessExpressionFloatDivide

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 124 · prototype

```
FNiagaraStatelessExpressionFloatDivide::FNiagaraStatelessExpressionFloatDivide()
```

[Разбор связанной реализации](symbols-0376.md#sym-375826)

<a id="sym-366934"></a>

## FNiagaraStatelessExpressionFloatDivide::~FNiagaraStatelessExpressionFloatDivide

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 125 · prototype

```
FNiagaraStatelessExpressionFloatDivide::~FNiagaraStatelessExpressionFloatDivide()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366935"></a>

## FNiagaraStatelessExpressionFloatDivide::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 126 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionFloatDivide::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375827)

<a id="sym-366936"></a>

## FNiagaraStatelessExpressionFloatDivide::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 127 · prototype

```
float FNiagaraStatelessExpressionFloatDivide::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375828)

<a id="sym-366937"></a>

## FNiagaraStatelessExpressionFloatDivide::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionFloat.h, строка 128 · prototype

```
bool FNiagaraStatelessExpressionFloatDivide::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375829)

<a id="sym-366938"></a>

## FNiagaraStatelessExpressionVec2::GetOutputTypeDef

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 16 · function

```
FNiagaraTypeDefinition FNiagaraStatelessExpressionVec2::GetOutputTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetVec2Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FNiagaraTypeDefinition::GetVec2Def()
```

<a id="sym-366939"></a>

## FNiagaraStatelessExpressionVec2::Build

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 17 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec2::Build(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375830)

<a id="sym-366940"></a>

## FNiagaraStatelessExpressionVec2::Evaluate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 18 · function

```
void FNiagaraStatelessExpressionVec2::Evaluate(const FEvaluateContext & Context,void * ValueAddress) const
```

AST · строки 18–18

```
18 Записывает в *static_cast<FVector2f*>(ValueAddress) значение EvaluateInternal(Context)
```

<a id="sym-366941"></a>

## FNiagaraStatelessExpressionVec2::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 20 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec2::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 20–20

```
20 Вызывает checkNoEntry()
20 Возвращает FInstancedStruct()
```

<a id="sym-366942"></a>

## FNiagaraStatelessExpressionVec2::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 21 · function

```
FVector2f FNiagaraStatelessExpressionVec2::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 21–21

```
21 Вызывает checkNoEntry()
21 Возвращает FVector2f::ZeroVector
```

<a id="sym-366943"></a>

## FNiagaraStatelessExpressionVec2Constant::~FNiagaraStatelessExpressionVec2Constant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 31 · prototype

```
FNiagaraStatelessExpressionVec2Constant::~FNiagaraStatelessExpressionVec2Constant()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366944"></a>

## FNiagaraStatelessExpressionVec2Constant::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 32 · prototype

```
FVector2f FNiagaraStatelessExpressionVec2Constant::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375831)

<a id="sym-366945"></a>

## FNiagaraStatelessExpressionVec2Constant::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 33 · prototype

```
bool FNiagaraStatelessExpressionVec2Constant::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375832)

<a id="sym-366946"></a>

## FNiagaraStatelessExpressionVec2Binding::~FNiagaraStatelessExpressionVec2Binding

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 46 · prototype

```
FNiagaraStatelessExpressionVec2Binding::~FNiagaraStatelessExpressionVec2Binding()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366947"></a>

## FNiagaraStatelessExpressionVec2Binding::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 47 · function

```
bool FNiagaraStatelessExpressionVec2Binding::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-366948"></a>

## FNiagaraStatelessExpressionVec2Binding::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 48 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec2Binding::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375833)

<a id="sym-366949"></a>

## FNiagaraStatelessExpressionVec2Binding::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 49 · prototype

```
FVector2f FNiagaraStatelessExpressionVec2Binding::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375834)

<a id="sym-366950"></a>

## FNiagaraStatelessExpressionVec2Add::FNiagaraStatelessExpressionVec2Add

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 64 · prototype

```
FNiagaraStatelessExpressionVec2Add::FNiagaraStatelessExpressionVec2Add()
```

[Разбор связанной реализации](symbols-0376.md#sym-375835)

<a id="sym-366951"></a>

## FNiagaraStatelessExpressionVec2Add::~FNiagaraStatelessExpressionVec2Add

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 65 · prototype

```
FNiagaraStatelessExpressionVec2Add::~FNiagaraStatelessExpressionVec2Add()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366952"></a>

## FNiagaraStatelessExpressionVec2Add::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 66 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec2Add::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375836)

<a id="sym-366953"></a>

## FNiagaraStatelessExpressionVec2Add::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 67 · prototype

```
FVector2f FNiagaraStatelessExpressionVec2Add::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375837)

<a id="sym-366954"></a>

## FNiagaraStatelessExpressionVec2Add::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 68 · prototype

```
bool FNiagaraStatelessExpressionVec2Add::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375838)

<a id="sym-366955"></a>

## FNiagaraStatelessExpressionVec2Subtract::FNiagaraStatelessExpressionVec2Subtract

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 84 · prototype

```
FNiagaraStatelessExpressionVec2Subtract::FNiagaraStatelessExpressionVec2Subtract()
```

[Разбор связанной реализации](symbols-0376.md#sym-375839)

<a id="sym-366956"></a>

## FNiagaraStatelessExpressionVec2Subtract::~FNiagaraStatelessExpressionVec2Subtract

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 85 · prototype

```
FNiagaraStatelessExpressionVec2Subtract::~FNiagaraStatelessExpressionVec2Subtract()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366957"></a>

## FNiagaraStatelessExpressionVec2Subtract::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 86 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec2Subtract::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375840)

<a id="sym-366958"></a>

## FNiagaraStatelessExpressionVec2Subtract::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 87 · prototype

```
FVector2f FNiagaraStatelessExpressionVec2Subtract::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375841)

<a id="sym-366959"></a>

## FNiagaraStatelessExpressionVec2Subtract::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 88 · prototype

```
bool FNiagaraStatelessExpressionVec2Subtract::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375842)

<a id="sym-366960"></a>

## FNiagaraStatelessExpressionVec2Multiply::FNiagaraStatelessExpressionVec2Multiply

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 104 · prototype

```
FNiagaraStatelessExpressionVec2Multiply::FNiagaraStatelessExpressionVec2Multiply()
```

[Разбор связанной реализации](symbols-0376.md#sym-375843)

<a id="sym-366961"></a>

## FNiagaraStatelessExpressionVec2Multiply::~FNiagaraStatelessExpressionVec2Multiply

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 105 · prototype

```
FNiagaraStatelessExpressionVec2Multiply::~FNiagaraStatelessExpressionVec2Multiply()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366962"></a>

## FNiagaraStatelessExpressionVec2Multiply::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 106 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec2Multiply::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375844)

<a id="sym-366963"></a>

## FNiagaraStatelessExpressionVec2Multiply::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 107 · prototype

```
FVector2f FNiagaraStatelessExpressionVec2Multiply::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375845)

<a id="sym-366964"></a>

## FNiagaraStatelessExpressionVec2Multiply::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 108 · prototype

```
bool FNiagaraStatelessExpressionVec2Multiply::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375846)

<a id="sym-366965"></a>

## FNiagaraStatelessExpressionVec2Divide::FNiagaraStatelessExpressionVec2Divide

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 124 · prototype

```
FNiagaraStatelessExpressionVec2Divide::FNiagaraStatelessExpressionVec2Divide()
```

[Разбор связанной реализации](symbols-0376.md#sym-375847)

<a id="sym-366966"></a>

## FNiagaraStatelessExpressionVec2Divide::~FNiagaraStatelessExpressionVec2Divide

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 125 · prototype

```
FNiagaraStatelessExpressionVec2Divide::~FNiagaraStatelessExpressionVec2Divide()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366967"></a>

## FNiagaraStatelessExpressionVec2Divide::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 126 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec2Divide::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375848)

<a id="sym-366968"></a>

## FNiagaraStatelessExpressionVec2Divide::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 127 · prototype

```
FVector2f FNiagaraStatelessExpressionVec2Divide::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375849)

<a id="sym-366969"></a>

## FNiagaraStatelessExpressionVec2Divide::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec2.h, строка 128 · prototype

```
bool FNiagaraStatelessExpressionVec2Divide::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375850)

<a id="sym-366970"></a>

## FNiagaraStatelessExpressionVec3::GetOutputTypeDef

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 16 · function

```
FNiagaraTypeDefinition FNiagaraStatelessExpressionVec3::GetOutputTypeDef() const
```

Возвращает результат FNiagaraTypeDefinition::GetVec3Def без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает FNiagaraTypeDefinition::GetVec3Def()
```

<a id="sym-366971"></a>

## FNiagaraStatelessExpressionVec3::Build

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 17 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec3::Build(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375851)

<a id="sym-366972"></a>

## FNiagaraStatelessExpressionVec3::Evaluate

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 18 · function

```
void FNiagaraStatelessExpressionVec3::Evaluate(const FEvaluateContext & Context,void * ValueAddress) const
```

AST · строки 18–18

```
18 Записывает в *static_cast<FVector3f*>(ValueAddress) значение EvaluateInternal(Context)
```

<a id="sym-366973"></a>

## FNiagaraStatelessExpressionVec3::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 20 · function

```
FInstancedStruct FNiagaraStatelessExpressionVec3::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

AST · строки 20–20

```
20 Вызывает checkNoEntry()
20 Возвращает FInstancedStruct()
```

<a id="sym-366974"></a>

## FNiagaraStatelessExpressionVec3::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 21 · function

```
FVector3f FNiagaraStatelessExpressionVec3::EvaluateInternal(const FEvaluateContext & Context) const
```

AST · строки 21–21

```
21 Вызывает checkNoEntry()
21 Возвращает FVector3f::ZeroVector
```

<a id="sym-366975"></a>

## FNiagaraStatelessExpressionVec3Constant::~FNiagaraStatelessExpressionVec3Constant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 31 · prototype

```
FNiagaraStatelessExpressionVec3Constant::~FNiagaraStatelessExpressionVec3Constant()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366976"></a>

## FNiagaraStatelessExpressionVec3Constant::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 32 · prototype

```
FVector3f FNiagaraStatelessExpressionVec3Constant::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375852)

<a id="sym-366977"></a>

## FNiagaraStatelessExpressionVec3Constant::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 33 · prototype

```
bool FNiagaraStatelessExpressionVec3Constant::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375853)

<a id="sym-366978"></a>

## FNiagaraStatelessExpressionVec3Binding::~FNiagaraStatelessExpressionVec3Binding

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 46 · prototype

```
FNiagaraStatelessExpressionVec3Binding::~FNiagaraStatelessExpressionVec3Binding()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366979"></a>

## FNiagaraStatelessExpressionVec3Binding::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 47 · function

```
bool FNiagaraStatelessExpressionVec3Binding::IsConstant() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-366980"></a>

## FNiagaraStatelessExpressionVec3Binding::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 48 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec3Binding::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375854)

<a id="sym-366981"></a>

## FNiagaraStatelessExpressionVec3Binding::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 49 · prototype

```
FVector3f FNiagaraStatelessExpressionVec3Binding::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375855)

<a id="sym-366982"></a>

## FNiagaraStatelessExpressionVec3Add::FNiagaraStatelessExpressionVec3Add

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 64 · prototype

```
FNiagaraStatelessExpressionVec3Add::FNiagaraStatelessExpressionVec3Add()
```

[Разбор связанной реализации](symbols-0376.md#sym-375856)

<a id="sym-366983"></a>

## FNiagaraStatelessExpressionVec3Add::~FNiagaraStatelessExpressionVec3Add

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 65 · prototype

```
FNiagaraStatelessExpressionVec3Add::~FNiagaraStatelessExpressionVec3Add()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366984"></a>

## FNiagaraStatelessExpressionVec3Add::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 66 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec3Add::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375857)

<a id="sym-366985"></a>

## FNiagaraStatelessExpressionVec3Add::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 67 · prototype

```
FVector3f FNiagaraStatelessExpressionVec3Add::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375858)

<a id="sym-366986"></a>

## FNiagaraStatelessExpressionVec3Add::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 68 · prototype

```
bool FNiagaraStatelessExpressionVec3Add::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375859)

<a id="sym-366987"></a>

## FNiagaraStatelessExpressionVec3Subtract::FNiagaraStatelessExpressionVec3Subtract

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 84 · prototype

```
FNiagaraStatelessExpressionVec3Subtract::FNiagaraStatelessExpressionVec3Subtract()
```

[Разбор связанной реализации](symbols-0376.md#sym-375860)

<a id="sym-366988"></a>

## FNiagaraStatelessExpressionVec3Subtract::~FNiagaraStatelessExpressionVec3Subtract

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 85 · prototype

```
FNiagaraStatelessExpressionVec3Subtract::~FNiagaraStatelessExpressionVec3Subtract()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366989"></a>

## FNiagaraStatelessExpressionVec3Subtract::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 86 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec3Subtract::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375861)

<a id="sym-366990"></a>

## FNiagaraStatelessExpressionVec3Subtract::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 87 · prototype

```
FVector3f FNiagaraStatelessExpressionVec3Subtract::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375862)

<a id="sym-366991"></a>

## FNiagaraStatelessExpressionVec3Subtract::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 88 · prototype

```
bool FNiagaraStatelessExpressionVec3Subtract::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375863)

<a id="sym-366992"></a>

## FNiagaraStatelessExpressionVec3Multiply::FNiagaraStatelessExpressionVec3Multiply

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 104 · prototype

```
FNiagaraStatelessExpressionVec3Multiply::FNiagaraStatelessExpressionVec3Multiply()
```

[Разбор связанной реализации](symbols-0376.md#sym-375864)

<a id="sym-366993"></a>

## FNiagaraStatelessExpressionVec3Multiply::~FNiagaraStatelessExpressionVec3Multiply

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 105 · prototype

```
FNiagaraStatelessExpressionVec3Multiply::~FNiagaraStatelessExpressionVec3Multiply()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366994"></a>

## FNiagaraStatelessExpressionVec3Multiply::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 106 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec3Multiply::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375865)

<a id="sym-366995"></a>

## FNiagaraStatelessExpressionVec3Multiply::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 107 · prototype

```
FVector3f FNiagaraStatelessExpressionVec3Multiply::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375866)

<a id="sym-366996"></a>

## FNiagaraStatelessExpressionVec3Multiply::IsConstant

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 108 · prototype

```
bool FNiagaraStatelessExpressionVec3Multiply::IsConstant() const
```

[Разбор связанной реализации](symbols-0376.md#sym-375867)

<a id="sym-366997"></a>

## FNiagaraStatelessExpressionVec3Divide::FNiagaraStatelessExpressionVec3Divide

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 124 · prototype

```
FNiagaraStatelessExpressionVec3Divide::FNiagaraStatelessExpressionVec3Divide()
```

[Разбор связанной реализации](symbols-0376.md#sym-375868)

<a id="sym-366998"></a>

## FNiagaraStatelessExpressionVec3Divide::~FNiagaraStatelessExpressionVec3Divide

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 125 · prototype

```
FNiagaraStatelessExpressionVec3Divide::~FNiagaraStatelessExpressionVec3Divide()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-366999"></a>

## FNiagaraStatelessExpressionVec3Divide::BuildInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 126 · prototype

```
FInstancedStruct FNiagaraStatelessExpressionVec3Divide::BuildInternal(const FNiagaraStatelessEmitterDataBuildContext & BuildContext) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375869)

<a id="sym-367000"></a>

## FNiagaraStatelessExpressionVec3Divide::EvaluateInternal

Plugins/FX/Niagara/Source/Niagara/Internal/Stateless/Expressions/NiagaraStatelessExpressionVec3.h, строка 127 · prototype

```
FVector3f FNiagaraStatelessExpressionVec3Divide::EvaluateInternal(const FEvaluateContext & Context) const
```

[Разбор связанной реализации](symbols-0376.md#sym-375870)

